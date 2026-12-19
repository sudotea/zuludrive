use axum::extract::{FromRequestParts, OriginalUri};
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;

use crate::auth::csrf::verify_csrf_token;
use crate::auth::session::{self, SESSION_COOKIE_NAME};
use crate::auth::tokens::hash_token;
use crate::clock::now_unix;
use crate::db::{sessions, users};
use crate::error::AppError;
use crate::models::user::User;
use crate::services::two_factor::setup_required;
use crate::state::AppState;

const PATHS_ALLOWED_BEFORE_PASSWORD_CHANGE: &[&str] = &[
    "/api/v1/session",
    "/api/v1/me/password",
    "/api/v1/me/preferences",
    "/api/v1/users/",
];

const PATHS_ALLOWED_BEFORE_TWO_FACTOR_SETUP: &[&str] = &[
    "/api/v1/session",
    "/api/v1/me/two-factor",
    "/api/v1/me/passkeys",
    "/api/v1/me/preferences",
    "/api/v1/users/",
];

fn path_is_allowed(parts: &Parts, allowed_paths: &[&str]) -> bool {
    let path = parts
        .extensions
        .get::<OriginalUri>()
        .map(|original| original.0.path())
        .unwrap_or_else(|| parts.uri.path());
    allowed_paths.iter().any(|allowed| path.starts_with(allowed))
}

pub struct CurrentSession {
    pub user: User,
    pub session_id: String,
    pub csrf_token: String,
}

impl FromRequestParts<AppState> for CurrentSession {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let cookies = CookieJar::from_headers(&parts.headers);
        let token = cookies
            .get(SESSION_COOKIE_NAME)
            .map(|cookie| cookie.value().to_string())
            .ok_or(AppError::Unauthorized)?;

        let session = sessions::find_by_token_hash(&state.database.reader, &hash_token(&token))
            .await?
            .ok_or(AppError::Unauthorized)?;

        let now = now_unix();
        if !session::is_active(&session, now, state.config.session_idle_timeout_seconds()) {
            sessions::delete(&state.database.writer, &session.id).await?;
            return Err(AppError::Unauthorized);
        }

        if !parts.method.is_safe() {
            verify_csrf_token(&parts.headers, &session.csrf_token)?;
        }

        let user = users::find_by_id(&state.database.reader, &session.user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;

        if user.is_disabled() {
            sessions::delete(&state.database.writer, &session.id).await?;
            return Err(AppError::Unauthorized);
        }

        let max_password_age = state.settings().password_max_age_days;
        if user.needs_new_password(max_password_age, now) && !path_is_allowed(parts, PATHS_ALLOWED_BEFORE_PASSWORD_CHANGE) {
            return Err(AppError::PasswordChangeRequired);
        }

        if setup_required(&user, &state.settings()) && !path_is_allowed(parts, PATHS_ALLOWED_BEFORE_TWO_FACTOR_SETUP) {
            return Err(AppError::TwoFactorSetupRequired);
        }

        if session::needs_touch(&session, now) {
            sessions::touch(&state.database.writer, &session.id, now).await?;
        }

        Ok(Self {
            user,
            session_id: session.id,
            csrf_token: session.csrf_token,
        })
    }
}
