use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::auth::session::{self, CreatedSession, SESSION_COOKIE_NAME};
use crate::auth::tokens::hash_token;
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::sessions;
use crate::error::AppResult;
use crate::models::user::{User, UserProfile};
use crate::services::audit::{self, actions};
use crate::services::login::{self as login_service, LoginOutcome, LoginRequest, SecondFactorRequest};
use crate::services::two_factor::setup::is_setup_required;
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LoginBody {
    email: String,
    password: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SecondFactorBody {
    challenge_token: String,
    code: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SessionResponse {
    user: UserProfile,
    csrf_token: String,
    two_factor_setup_required: bool,
    password_change_required: bool,
    password_expired: bool,
}

fn session_response(state: &AppState, user: &User, csrf_token: String) -> SessionResponse {
    let max_password_age = state.settings().password_max_age_days;
    let now = now_unix();
    SessionResponse {
        two_factor_setup_required: is_setup_required(state, user),
        password_change_required: user.needs_new_password(max_password_age, now),
        password_expired: !user.must_change_password && user.password_has_expired(max_password_age, now),
        user: UserProfile::from(user),
        csrf_token,
    }
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SecondFactorChallenge {
    two_factor_required: bool,
    challenge_token: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(untagged)]
pub enum LoginResponse {
    SignedIn(SessionResponse),
    SecondFactorRequired(SecondFactorChallenge),
}

#[utoipa::path(
    get,
    path = "/api/v1/session",
    operation_id = "session_current",
    tag = "session",
    responses((status = 200, body = SessionResponse))
)]
pub async fn current(State(state): State<AppState>, current_session: CurrentSession) -> Json<SessionResponse> {
    Json(session_response(&state, &current_session.user, current_session.csrf_token))
}

#[utoipa::path(
    post,
    path = "/api/v1/session",
    operation_id = "session_login",
    tag = "session",
    request_body = LoginBody,
    responses((status = 200, body = LoginResponse))
)]
pub async fn login(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<LoginBody>,
) -> AppResult<(CookieJar, Json<LoginResponse>)> {
    end_previous_session(&state, &cookies).await?;

    let outcome = login_service::login(
        &state,
        LoginRequest {
            email: body.email,
            password: body.password,
            client_ip,
            user_agent: session::user_agent_from_headers(&headers),
        },
    )
    .await?;

    match outcome {
        LoginOutcome::SignedIn { user, session } => {
            let (cookies, Json(response)) = signed_in_response(&state, cookies, &user, session);
            Ok((cookies, Json(LoginResponse::SignedIn(response))))
        }
        LoginOutcome::SecondFactorRequired { challenge_token } => Ok((
            cookies,
            Json(LoginResponse::SecondFactorRequired(SecondFactorChallenge {
                two_factor_required: true,
                challenge_token,
            })),
        )),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/session/two-factor",
    operation_id = "session_second_factor",
    tag = "session",
    request_body = SecondFactorBody,
    responses((status = 200, body = SessionResponse))
)]
pub async fn second_factor(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<SecondFactorBody>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    let (user, created_session) = login_service::complete_second_factor(
        &state,
        SecondFactorRequest {
            challenge_token: body.challenge_token,
            code: body.code,
            client_ip,
            user_agent: session::user_agent_from_headers(&headers),
        },
    )
    .await?;

    Ok(signed_in_response(&state, cookies, &user, created_session))
}

#[utoipa::path(
    delete,
    path = "/api/v1/session",
    operation_id = "session_logout",
    tag = "session",
    responses((status = 204, description = "Done"))
)]
pub async fn logout(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    cookies: CookieJar,
) -> AppResult<(CookieJar, StatusCode)> {
    sessions::delete(&state.database.writer, &current_session.session_id).await?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&current_session.user.id),
            action: actions::LOGOUT,
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;

    let removal = session::removal_cookie(state.config.uses_secure_cookies());
    Ok((cookies.add(removal), StatusCode::NO_CONTENT))
}

pub async fn end_previous_session(state: &AppState, cookies: &CookieJar) -> AppResult<()> {
    if let Some(previous_cookie) = cookies.get(SESSION_COOKIE_NAME) {
        let previous_hash = hash_token(previous_cookie.value());
        sessions::delete_by_token_hash(&state.database.writer, &previous_hash).await?;
    }
    Ok(())
}

pub fn signed_in_response(
    state: &AppState,
    cookies: CookieJar,
    user: &User,
    created_session: CreatedSession,
) -> (CookieJar, Json<SessionResponse>) {
    let cookie = session::session_cookie(
        created_session.token,
        created_session.expires_at,
        state.config.uses_secure_cookies(),
    );

    let response = session_response(state, user, created_session.csrf_token);

    (cookies.add(cookie), Json(response))
}
