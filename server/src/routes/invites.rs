use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::auth::session::user_agent_from_headers;
use crate::error::AppResult;
use crate::routes::session::{SessionResponse, end_previous_session, signed_in_response};
use crate::services::invites::{self, CreatedInvite, InviteInfo, InviteRequest, InviteView, NewAccountDetails};
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct TokenBody {
    token: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AcceptBody {
    token: String,
    #[serde(flatten)]
    details: NewAccountDetails,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/invites",
    operation_id = "invites_list",
    tag = "invites",
    responses((status = 200, body = Vec<InviteView>))
)]
pub async fn list(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<Vec<InviteView>>> {
    Ok(Json(invites::list_pending(&state).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/invites",
    operation_id = "invites_create",
    tag = "invites",
    request_body = InviteRequest,
    responses((status = 201, body = CreatedInvite))
)]
pub async fn create(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<InviteRequest>,
) -> AppResult<(StatusCode, Json<CreatedInvite>)> {
    let created = invites::create(&state, &admin.user, body, client_ip).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/invites/{invite_id}",
    operation_id = "invites_revoke",
    tag = "invites",
    params(("invite_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn revoke(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(invite_id): Path<String>,
) -> AppResult<StatusCode> {
    invites::revoke(&state, &admin.user, &invite_id, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/invites/info",
    operation_id = "invites_info",
    tag = "invites",
    request_body = TokenBody,
    responses((status = 200, body = InviteInfo))
)]
pub async fn info(State(state): State<AppState>, Json(body): Json<TokenBody>) -> AppResult<Json<InviteInfo>> {
    Ok(Json(invites::info(&state, &body.token).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/invites/accept",
    operation_id = "invites_accept",
    tag = "invites",
    request_body = AcceptBody,
    responses((status = 200, body = SessionResponse))
)]
pub async fn accept(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<AcceptBody>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    end_previous_session(&state, &cookies).await?;
    let user_agent = user_agent_from_headers(&headers);
    let (user, session) = invites::accept(&state, &body.token, body.details, client_ip, user_agent.as_deref()).await?;
    Ok(signed_in_response(&state, cookies, &user, session))
}

#[utoipa::path(
    post,
    path = "/api/v1/signup",
    operation_id = "invites_sign_up",
    tag = "invites",
    request_body = NewAccountDetails,
    responses((status = 200, body = SessionResponse))
)]
pub async fn sign_up(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<NewAccountDetails>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    end_previous_session(&state, &cookies).await?;
    let user_agent = user_agent_from_headers(&headers);
    let (user, session) = invites::sign_up(&state, body, client_ip, user_agent.as_deref()).await?;
    Ok(signed_in_response(&state, cookies, &user, session))
}
