use axum::Json;
use axum::extract::State;
use serde::Serialize;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::routes::admin::record;
use crate::services::storage_settings::{self, StorageSettingsInput, StorageSettingsView};
use crate::state::AppState;

const STORAGE_SAVED: &str = "admin.storage_saved";
const STORAGE_RESET: &str = "admin.storage_reset";
const TARGET_KIND: &str = "settings";
const TARGET_ID: &str = "storage";

#[derive(Serialize, utoipa::ToSchema)]
pub struct StorageTestResult {
    ok: bool,
}

async fn current_view(state: &AppState) -> AppResult<StorageSettingsView> {
    let saved = storage_settings::load_saved(&state.database, &state.secret_key).await?;
    Ok(storage_settings::view(&state.config.storage, state.blob_store.label(), saved.as_ref()))
}

async fn current_storage(state: &AppState) -> AppResult<crate::config::StorageConfig> {
    let saved = storage_settings::load_saved(&state.database, &state.secret_key).await?;
    Ok(saved.unwrap_or_else(|| state.config.storage.clone()))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/storage",
    operation_id = "admin_storage_get_storage",
    tag = "admin_storage",
    responses((status = 200, body = StorageSettingsView))
)]
pub async fn get_storage(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<StorageSettingsView>> {
    Ok(Json(current_view(&state).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/storage/test",
    operation_id = "admin_storage_test_storage",
    tag = "admin_storage",
    request_body = StorageSettingsInput,
    responses((status = 200, body = StorageTestResult))
)]
pub async fn test_storage(
    State(state): State<AppState>,
    _admin: AdminSession,
    Json(body): Json<StorageSettingsInput>,
) -> AppResult<Json<StorageTestResult>> {
    let current = current_storage(&state).await?;
    let candidate = storage_settings::candidate_from_input(body, &current)?;
    storage_settings::test(&state.config, &candidate).await?;
    Ok(Json(StorageTestResult { ok: true }))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/storage",
    operation_id = "admin_storage_save_storage",
    tag = "admin_storage",
    request_body = StorageSettingsInput,
    responses((status = 200, body = StorageSettingsView))
)]
pub async fn save_storage(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<StorageSettingsInput>,
) -> AppResult<Json<StorageSettingsView>> {
    let current = current_storage(&state).await?;
    let candidate = storage_settings::candidate_from_input(body, &current)?;
    storage_settings::test(&state.config, &candidate).await?;
    storage_settings::save(&state.database, &state.secret_key, &candidate, &admin.user.id).await?;
    record(
        &state,
        &admin.user.id,
        STORAGE_SAVED,
        TARGET_KIND,
        TARGET_ID,
        client_ip,
        json!({ "kind": candidate.kind, "bucket": candidate.s3.bucket, "endpoint": candidate.s3.endpoint }),
    )
    .await?;
    Ok(Json(current_view(&state).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/storage",
    operation_id = "admin_storage_reset_storage",
    tag = "admin_storage",
    responses((status = 200, body = StorageSettingsView))
)]
pub async fn reset_storage(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
) -> AppResult<Json<StorageSettingsView>> {
    storage_settings::clear(&state.database).await?;
    record(&state, &admin.user.id, STORAGE_RESET, TARGET_KIND, TARGET_ID, client_ip, json!({})).await?;
    Ok(Json(current_view(&state).await?))
}
