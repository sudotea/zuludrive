use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::services::password_reset;
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ResetRequestBody {
    email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ResetCompleteBody {
    token: String,
    password: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/password-reset",
    operation_id = "password_reset_request",
    tag = "password_reset",
    request_body = ResetRequestBody,
    responses((status = 204, description = "Done"))
)]
pub async fn request(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    Json(body): Json<ResetRequestBody>,
) -> AppResult<StatusCode> {
    password_reset::request(&state, &body.email, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/password-reset/complete",
    operation_id = "password_reset_complete",
    tag = "password_reset",
    request_body = ResetCompleteBody,
    responses((status = 204, description = "Done"))
)]
pub async fn complete(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    Json(body): Json<ResetCompleteBody>,
) -> AppResult<StatusCode> {
    password_reset::complete(&state, &body.token, body.password, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}
