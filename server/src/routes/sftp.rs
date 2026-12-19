use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::profile::sftp_access::{self, CreatedAppPassword, NewAppPasswordRequest, NewKeyRequest, SftpAccess};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/me/sftp",
    operation_id = "sftp_overview",
    tag = "sftp",
    responses((status = 200, body = SftpAccess))
)]
pub async fn overview(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<SftpAccess>> {
    Ok(Json(sftp_access::overview(&state, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/ssh-keys",
    operation_id = "sftp_add_key",
    tag = "sftp",
    request_body = NewKeyRequest,
    responses((status = 201, description = "Done"))
)]
pub async fn add_key(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<NewKeyRequest>,
) -> AppResult<StatusCode> {
    sftp_access::add_key(&state, &current_session.user, body, client_ip).await?;
    Ok(StatusCode::CREATED)
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/ssh-keys/{key_id}",
    operation_id = "sftp_remove_key",
    tag = "sftp",
    params(("key_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn remove_key(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(key_id): Path<String>,
) -> AppResult<StatusCode> {
    sftp_access::remove_key(&state, &current_session.user, &key_id, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/me/app-passwords",
    operation_id = "sftp_create_app_password",
    tag = "sftp",
    request_body = NewAppPasswordRequest,
    responses((status = 201, body = CreatedAppPassword))
)]
pub async fn create_app_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<NewAppPasswordRequest>,
) -> AppResult<(StatusCode, Json<CreatedAppPassword>)> {
    let created = sftp_access::create_app_password(&state, &current_session.user, body, client_ip).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/app-passwords/{password_id}",
    operation_id = "sftp_revoke_app_password",
    tag = "sftp",
    params(("password_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn revoke_app_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(password_id): Path<String>,
) -> AppResult<StatusCode> {
    sftp_access::revoke_app_password(&state, &current_session.user, &password_id, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}
