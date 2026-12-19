use axum::extract::{Path, State};
use axum::response::Response;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::http::file_response::archive_response;
use crate::services::admin::{backup_archive, maintenance};
use crate::services::audit::{self, ActionRecord};
use crate::state::AppState;

const BACKUP_DOWNLOADED: &str = "admin.backup_downloaded";
const SETTINGS_TARGET_KIND: &str = "settings";
const SETTINGS_TARGET_ID: &str = "server";

#[utoipa::path(
    get,
    path = "/api/v1/admin/maintenance/backups/{kind}/{name}/download",
    operation_id = "admin_backups_download",
    tag = "admin",
    params(("kind" = String, Path), ("name" = String, Path)),
    responses((status = 200, description = "File content", content_type = "application/zip"))
)]
pub async fn download(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path((kind, name)): Path<(String, String)>,
) -> AppResult<Response> {
    let folder = maintenance::backup_folder(&state, &kind, &name).await?;
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &admin.user.id,
            action: BACKUP_DOWNLOADED,
            target_kind: SETTINGS_TARGET_KIND,
            target_id: SETTINGS_TARGET_ID,
            client_ip,
            details: json!({ "backup": format!("{kind}/{name}") }),
        },
    )
    .await?;
    Ok(archive_response(backup_archive::stream_folder(folder), &format!("{name}.zip")))
}
