use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::two_factor::setup::{
    self, AuthenticatorSetup, CodeConfirmation, PasswordConfirmation, RecoveryCodes, TwoFactorStatus,
};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/me/two-factor",
    operation_id = "two_factor_status",
    tag = "two_factor",
    responses((status = 200, body = TwoFactorStatus))
)]
pub async fn status(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<TwoFactorStatus>> {
    Ok(Json(setup::status(&state, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/two-factor/setup",
    operation_id = "two_factor_begin",
    tag = "two_factor",
    responses((status = 200, body = AuthenticatorSetup))
)]
pub async fn begin(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<AuthenticatorSetup>> {
    Ok(Json(setup::begin(&state, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/two-factor/confirm",
    operation_id = "two_factor_confirm",
    tag = "two_factor",
    request_body = CodeConfirmation,
    responses((status = 200, body = RecoveryCodes))
)]
pub async fn confirm(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<CodeConfirmation>,
) -> AppResult<Json<RecoveryCodes>> {
    Ok(Json(setup::confirm(&state, &current_session.user, body, client_ip).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/two-factor/disable",
    operation_id = "two_factor_disable",
    tag = "two_factor",
    request_body = PasswordConfirmation,
    responses((status = 204, description = "Done"))
)]
pub async fn disable(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<PasswordConfirmation>,
) -> AppResult<StatusCode> {
    setup::disable(&state, &current_session.user, body, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/me/two-factor/recovery-codes",
    operation_id = "two_factor_regenerate_codes",
    tag = "two_factor",
    request_body = PasswordConfirmation,
    responses((status = 200, body = RecoveryCodes))
)]
pub async fn regenerate_codes(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<PasswordConfirmation>,
) -> AppResult<Json<RecoveryCodes>> {
    Ok(Json(setup::regenerate_codes(&state, &current_session.user, body, client_ip).await?))
}
