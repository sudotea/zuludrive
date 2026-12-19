use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::{Database, admin};
use crate::error::{AppError, AppResult};
use crate::models::settings::ServerSettings;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QuotaTarget {
    Users,
    Groups,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ApplyDefaultQuotaRequest {
    pub target: QuotaTarget,
    #[serde(default)]
    pub include_existing_limits: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ApplyDefaultQuotaResult {
    pub updated: u64,
    pub quota_bytes: i64,
}

pub async fn apply_default(
    database: &Database,
    settings: &ServerSettings,
    request: &ApplyDefaultQuotaRequest,
) -> AppResult<ApplyDefaultQuotaResult> {
    let default_quota = match request.target {
        QuotaTarget::Users => settings.default_user_quota_bytes,
        QuotaTarget::Groups => settings.default_group_quota_bytes,
    };
    let Some(quota_bytes) = default_quota else {
        return Err(AppError::Validation(
            "Set and save a default quota before applying it".to_string(),
        ));
    };

    let now = now_unix();
    let updated = match request.target {
        QuotaTarget::Users => {
            admin::apply_user_quota(&database.writer, quota_bytes, request.include_existing_limits, now).await?
        }
        QuotaTarget::Groups => {
            admin::apply_group_quota(&database.writer, quota_bytes, request.include_existing_limits, now).await?
        }
    };
    Ok(ApplyDefaultQuotaResult { updated, quota_bytes })
}
