pub mod clamd;

use std::time::Duration;

use serde::Serialize;
use serde_json::json;

use crate::config::ClamavConfig;
use crate::db::audit::AuditEntry;
use crate::error::{AppError, AppResult};
use crate::models::settings::VirusScanScope;
use crate::services::audit;
use crate::state::AppState;
use clamd::Verdict;

const VIRUS_FOUND_ACTION: &str = "upload.virus_found";
const STATUS_CHECK_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanPlan {
    Skip,
    Scan,
    RejectTooLarge,
}

pub struct UploadToScan<'a> {
    pub blob_id: &'a str,
    pub size_bytes: u64,
    pub file_name: &'a str,
    pub uploaded_by: &'a str,
    pub from_public_link: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ScannerStatus {
    pub enabled: bool,
    pub address: Option<String>,
    pub version: Option<String>,
    pub error: Option<String>,
    pub max_scan_bytes: u64,
    pub fail_open: bool,
}

pub fn plan(config: &ClamavConfig, scope: VirusScanScope, size_bytes: u64, from_public_link: bool) -> ScanPlan {
    if !config.is_enabled() {
        return ScanPlan::Skip;
    }
    if scope == VirusScanScope::PublicLinksOnly && !from_public_link {
        return ScanPlan::Skip;
    }
    if size_bytes > config.max_scan_bytes {
        return if from_public_link { ScanPlan::RejectTooLarge } else { ScanPlan::Skip };
    }
    ScanPlan::Scan
}

async fn scan_stored_blob(state: &AppState, blob_id: &str) -> anyhow::Result<Verdict> {
    let config = &state.config.clamav;
    let address = config.address.as_deref().unwrap_or_default();
    let work = async {
        let mut connection = clamd::connect(address).await?;
        let mut content = state.blob_store.open(blob_id, None).await?;
        clamd::scan(&mut *connection, &mut content).await
    };
    tokio::time::timeout(Duration::from_secs(config.timeout_seconds), work)
        .await
        .map_err(|_| anyhow::anyhow!("clamd did not answer within {} seconds", config.timeout_seconds))?
}

async fn record_infection(state: &AppState, upload: &UploadToScan<'_>, signature: &str) {
    tracing::warn!(
        file_name = upload.file_name,
        signature,
        from_public_link = upload.from_public_link,
        "rejected an upload because a virus was found"
    );
    let entry = AuditEntry {
        actor_user_id: (!upload.from_public_link).then_some(upload.uploaded_by),
        action: VIRUS_FOUND_ACTION,
        target_kind: None,
        target_id: None,
        client_ip: None,
        details: Some(json!({
            "file_name": upload.file_name,
            "signature": signature,
            "from_public_link": upload.from_public_link,
            "link_owner": upload.from_public_link.then_some(upload.uploaded_by),
        })),
    };
    if let Err(error) = audit::record(&state.database, entry).await {
        tracing::warn!(%error, "failed to record a virus finding in the audit log");
    }
}

pub async fn check_upload(state: &AppState, upload: UploadToScan<'_>) -> AppResult<()> {
    let config = &state.config.clamav;
    match plan(config, state.settings().virus_scan_scope, upload.size_bytes, upload.from_public_link) {
        ScanPlan::Skip => return Ok(()),
        ScanPlan::RejectTooLarge => return Err(AppError::FileTooLarge),
        ScanPlan::Scan => {}
    }

    match scan_stored_blob(state, upload.blob_id).await {
        Ok(Verdict::Clean) => Ok(()),
        Ok(Verdict::Infected(signature)) => {
            record_infection(state, &upload, &signature).await;
            Err(AppError::VirusFound(signature))
        }
        Err(error) if config.fail_open && !upload.from_public_link => {
            tracing::warn!(error = format!("{error:#}"), "virus scan failed, accepting the upload because fail_open is on");
            Ok(())
        }
        Err(error) => {
            tracing::error!(error = format!("{error:#}"), "virus scan failed, rejecting the upload");
            Err(AppError::VirusScanUnavailable)
        }
    }
}

pub async fn status(config: &ClamavConfig) -> ScannerStatus {
    let mut status = ScannerStatus {
        enabled: config.is_enabled(),
        address: config.address.clone().filter(|_| config.is_enabled()),
        version: None,
        error: None,
        max_scan_bytes: config.max_scan_bytes,
        fail_open: config.fail_open,
    };
    let Some(address) = status.address.clone() else {
        return status;
    };
    let check = async {
        let mut connection = clamd::connect(&address).await?;
        clamd::version(&mut *connection).await
    };
    match tokio::time::timeout(STATUS_CHECK_TIMEOUT, check).await {
        Ok(Ok(version)) => status.version = Some(version),
        Ok(Err(error)) => status.error = Some(format!("{error:#}")),
        Err(_) => status.error = Some("clamd did not answer in time".to_string()),
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: u64 = 1000;

    fn enabled() -> ClamavConfig {
        ClamavConfig {
            address: Some("clamav:3310".to_string()),
            max_scan_bytes: LIMIT,
            ..ClamavConfig::default()
        }
    }

    #[test]
    fn nothing_is_scanned_without_an_address() {
        let config = ClamavConfig::default();
        assert_eq!(plan(&config, VirusScanScope::AllUploads, 10, true), ScanPlan::Skip);
    }

    #[test]
    fn scope_decides_which_uploads_are_scanned() {
        let config = enabled();
        assert_eq!(plan(&config, VirusScanScope::AllUploads, 10, false), ScanPlan::Scan);
        assert_eq!(plan(&config, VirusScanScope::PublicLinksOnly, 10, false), ScanPlan::Skip);
        assert_eq!(plan(&config, VirusScanScope::PublicLinksOnly, 10, true), ScanPlan::Scan);
    }

    #[test]
    fn large_public_uploads_are_refused_but_large_private_ones_skip() {
        let config = enabled();
        assert_eq!(plan(&config, VirusScanScope::AllUploads, LIMIT + 1, true), ScanPlan::RejectTooLarge);
        assert_eq!(plan(&config, VirusScanScope::AllUploads, LIMIT + 1, false), ScanPlan::Skip);
        assert_eq!(plan(&config, VirusScanScope::AllUploads, LIMIT, false), ScanPlan::Scan);
    }
}
