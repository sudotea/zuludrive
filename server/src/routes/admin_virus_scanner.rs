use axum::Json;
use axum::extract::State;

use crate::auth::admin_session::AdminSession;
use crate::services::virus_scan::{self, ScannerStatus};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/admin/virus-scanner",
    operation_id = "admin_virus_scanner_status",
    tag = "admin_virus_scanner",
    responses((status = 200, body = ScannerStatus))
)]
pub async fn status(State(state): State<AppState>, _admin: AdminSession) -> Json<ScannerStatus> {
    Json(virus_scan::status(&state.config.clamav).await)
}
