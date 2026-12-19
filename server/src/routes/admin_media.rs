use axum::Json;
use axum::extract::State;

use crate::auth::admin_session::AdminSession;
use crate::services::media_encoding::{self, MediaToolsStatus};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/admin/media-tools",
    operation_id = "admin_media_status",
    tag = "admin_media",
    responses((status = 200, body = MediaToolsStatus))
)]
pub async fn status(State(state): State<AppState>, _admin: AdminSession) -> Json<MediaToolsStatus> {
    Json(media_encoding::status(&state))
}
