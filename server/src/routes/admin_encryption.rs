use axum::Json;
use axum::extract::State;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::routes::admin::record;
use crate::services::storage_encryption::{self, EncryptionStatus};
use crate::state::AppState;

const ENCRYPTION_APPLIED: &str = "admin.encryption_applied";
const TARGET_KIND: &str = "settings";
const TARGET_ID: &str = "storage";

#[utoipa::path(
    get,
    path = "/api/v1/admin/encryption",
    operation_id = "admin_encryption_status",
    tag = "admin_encryption",
    responses((status = 200, body = EncryptionStatus))
)]
pub async fn status(State(state): State<AppState>, _admin: AdminSession) -> Json<EncryptionStatus> {
    Json(storage_encryption::status(&state))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/encryption/apply",
    operation_id = "admin_encryption_apply",
    tag = "admin_encryption",
    responses((status = 200, body = EncryptionStatus))
)]
pub async fn apply(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
) -> AppResult<Json<EncryptionStatus>> {
    storage_encryption::start(&state)?;
    let status = storage_encryption::status(&state);
    record(
        &state,
        &admin.user.id,
        ENCRYPTION_APPLIED,
        TARGET_KIND,
        TARGET_ID,
        client_ip,
        json!({ "encrypted": status.is_enabled, "key_id": status.key_id }),
    )
    .await?;
    Ok(Json(status))
}
