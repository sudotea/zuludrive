use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};

use crate::auth::admin_session::AdminSession;
use crate::error::AppResult;
use crate::state::AppState;
use crate::wopi::{self, discovery};

#[derive(Serialize, utoipa::ToSchema)]
pub struct OfficeStatus {
    pub config_server_url: Option<String>,
    pub effective_server_url: Option<String>,
    pub public_url: Option<String>,
    pub is_available: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct OfficeTestRequest {
    pub server_url: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct OfficeTestResult {
    pub is_reachable: bool,
    pub file_type_count: usize,
    pub message: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/office",
    operation_id = "admin_office_status",
    tag = "admin",
    responses((status = 200, body = OfficeStatus))
)]
pub async fn status(State(state): State<AppState>, _admin: AdminSession) -> Json<OfficeStatus> {
    Json(OfficeStatus {
        config_server_url: state.config.office.server_url.clone(),
        effective_server_url: wopi::server_url(&state),
        public_url: state.config.public_url.clone(),
        is_available: wopi::is_available(&state),
    })
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/office/test",
    operation_id = "admin_office_test",
    tag = "admin",
    request_body = OfficeTestRequest,
    responses((status = 200, body = OfficeTestResult))
)]
pub async fn test(
    State(_state): State<AppState>,
    _admin: AdminSession,
    Json(body): Json<OfficeTestRequest>,
) -> AppResult<Json<OfficeTestResult>> {
    let address = body.server_url.trim().trim_end_matches('/');
    Ok(Json(match discovery::fetch(address).await {
        Ok(actions) => {
            let mut extensions: Vec<&str> = actions.iter().map(|action| action.extension.as_str()).collect();
            extensions.sort_unstable();
            extensions.dedup();
            OfficeTestResult {
                is_reachable: true,
                file_type_count: extensions.len(),
                message: format!("Connected. The office server can open {} kinds of files.", extensions.len()),
            }
        }
        Err(error) => OfficeTestResult {
            is_reachable: false,
            file_type_count: 0,
            message: format!("{error:#}"),
        },
    }))
}
