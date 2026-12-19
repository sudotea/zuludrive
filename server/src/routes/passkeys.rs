use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use webauthn_rs::prelude::PublicKeyCredential;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::auth::session;
use crate::error::AppResult;
use crate::routes::session::{SessionResponse, end_previous_session, signed_in_response};
use crate::services::passkeys::manage::{self, PasskeyList, RemoveRequest, RenameRequest};
use crate::services::passkeys::registration::{self, FinishRegistration, RegisteredPasskey};
use crate::services::passkeys::sign_in::{self, ClientDetails, SecondFactorOptions};
use crate::services::passkeys::PasskeyChallenge;
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ChallengeBody {
    challenge_token: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PasswordlessFinishBody {
    ceremony_token: String,
    #[schema(value_type = Object)]
    credential: PublicKeyCredential,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SecondFactorFinishBody {
    challenge_token: String,
    ceremony_token: String,
    #[schema(value_type = Object)]
    credential: PublicKeyCredential,
}

#[utoipa::path(
    get,
    path = "/api/v1/me/passkeys",
    operation_id = "passkeys_list",
    tag = "passkeys",
    responses((status = 200, body = PasskeyList))
)]
pub async fn list(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<PasskeyList>> {
    Ok(Json(manage::list(&state, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/passkeys/register",
    operation_id = "passkeys_begin_registration",
    tag = "passkeys",
    responses((status = 200, body = PasskeyChallenge))
)]
pub async fn begin_registration(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<PasskeyChallenge>> {
    Ok(Json(registration::begin(&state, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/passkeys/register/finish",
    operation_id = "passkeys_finish_registration",
    tag = "passkeys",
    request_body = FinishRegistration,
    responses((status = 201, body = RegisteredPasskey))
)]
pub async fn finish_registration(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<FinishRegistration>,
) -> AppResult<(StatusCode, Json<RegisteredPasskey>)> {
    let registered = registration::finish(&state, &current_session.user, body, client_ip).await?;
    Ok((StatusCode::CREATED, Json(registered)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/me/passkeys/{passkey_id}",
    operation_id = "passkeys_rename",
    tag = "passkeys",
    params(("passkey_id" = String, Path)),
    request_body = RenameRequest,
    responses((status = 204, description = "Done"))
)]
pub async fn rename(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(passkey_id): Path<String>,
    Json(body): Json<RenameRequest>,
) -> AppResult<StatusCode> {
    manage::rename(&state, &current_session.user, &passkey_id, body, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/passkeys/{passkey_id}",
    operation_id = "passkeys_remove",
    tag = "passkeys",
    params(("passkey_id" = String, Path)),
    request_body = RemoveRequest,
    responses((status = 204, description = "Done"))
)]
pub async fn remove(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(passkey_id): Path<String>,
    Json(body): Json<RemoveRequest>,
) -> AppResult<StatusCode> {
    manage::remove(&state, &current_session.user, &passkey_id, body, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/session/passkey",
    operation_id = "passkeys_start_passwordless",
    tag = "passkeys",
    responses((status = 200, body = PasskeyChallenge))
)]
pub async fn start_passwordless(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
) -> AppResult<Json<PasskeyChallenge>> {
    Ok(Json(sign_in::start_passwordless(&state, client_ip)?))
}

#[utoipa::path(
    post,
    path = "/api/v1/session/passkey/finish",
    operation_id = "passkeys_finish_passwordless",
    tag = "passkeys",
    request_body = PasswordlessFinishBody,
    responses((status = 200, body = SessionResponse))
)]
pub async fn finish_passwordless(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<PasswordlessFinishBody>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    end_previous_session(&state, &cookies).await?;
    let client = ClientDetails {
        client_ip,
        user_agent: session::user_agent_from_headers(&headers),
    };
    let (user, created_session) =
        sign_in::finish_passwordless(&state, &body.ceremony_token, &body.credential, client).await?;
    Ok(signed_in_response(&state, cookies, &user, created_session))
}

#[utoipa::path(
    post,
    path = "/api/v1/session/two-factor/options",
    operation_id = "passkeys_second_factor_options",
    tag = "passkeys",
    request_body = ChallengeBody,
    responses((status = 200, body = SecondFactorOptions))
)]
pub async fn second_factor_options(
    State(state): State<AppState>,
    Json(body): Json<ChallengeBody>,
) -> AppResult<Json<SecondFactorOptions>> {
    Ok(Json(sign_in::second_factor_options(&state, &body.challenge_token).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/session/two-factor/passkey",
    operation_id = "passkeys_start_second_factor",
    tag = "passkeys",
    request_body = ChallengeBody,
    responses((status = 200, body = PasskeyChallenge))
)]
pub async fn start_second_factor(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    Json(body): Json<ChallengeBody>,
) -> AppResult<Json<PasskeyChallenge>> {
    Ok(Json(sign_in::start_second_factor(&state, &body.challenge_token, client_ip).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/session/two-factor/passkey/finish",
    operation_id = "passkeys_finish_second_factor",
    tag = "passkeys",
    request_body = SecondFactorFinishBody,
    responses((status = 200, body = SessionResponse))
)]
pub async fn finish_second_factor(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<SecondFactorFinishBody>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    let client = ClientDetails {
        client_ip,
        user_agent: session::user_agent_from_headers(&headers),
    };
    let (user, created_session) = sign_in::finish_second_factor(
        &state,
        &body.challenge_token,
        &body.ceremony_token,
        &body.credential,
        client,
    )
    .await?;
    Ok(signed_in_response(&state, cookies, &user, created_session))
}
