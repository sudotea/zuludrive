use serde::Serialize;

use crate::services::admin::environment::{self, EnvironmentVariable};
use crate::state::AppState;


#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct About {
    pub name: &'static str,
    pub version: &'static str,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub storage_backend: &'static str,
    pub data_dir: String,
    pub database_path: String,
    pub public_url: Option<String>,
    pub bind_address: String,
    pub secure_cookies: bool,
    pub trusted_proxy_count: usize,
    pub oidc_providers: Vec<String>,
    pub session_idle_timeout_minutes: i64,
    pub session_absolute_timeout_days: i64,
    pub started_at: i64,
    pub sftp_address: Option<String>,
    pub sftp_fingerprint: Option<String>,
    pub environment: Vec<EnvironmentVariable>,
}

pub fn load(state: &AppState) -> About {
    let config = &state.config;
    let uptime_seconds = state.started_at.elapsed().as_secs() as i64;
    About {
        name: "ZuluDrive",
        version: env!("CARGO_PKG_VERSION"),
        operating_system: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        storage_backend: state.blob_store.label(),
        data_dir: config.data_dir.display().to_string(),
        database_path: config.database_location(),
        public_url: config.public_url.clone(),
        bind_address: config.bind_address.to_string(),
        secure_cookies: config.uses_secure_cookies(),
        trusted_proxy_count: config.trusted_proxies.len(),
        oidc_providers: crate::services::oidc::all_providers(config, &state.oidc)
            .into_iter()
            .map(|provider| provider.display_name)
            .collect(),
        session_idle_timeout_minutes: config.session_idle_timeout_minutes,
        session_absolute_timeout_days: config.session_absolute_timeout_days,
        started_at: crate::clock::now_unix() - uptime_seconds,
        sftp_address: config.sftp.enabled.then(|| config.sftp.bind_address.to_string()),
        sftp_fingerprint: state.sftp_fingerprint.clone(),
        environment: environment::list(),
    }
}
