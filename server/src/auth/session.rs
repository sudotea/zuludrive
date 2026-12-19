use std::net::IpAddr;
use std::time::Duration;

use axum::http::HeaderMap;
use axum::http::header::USER_AGENT;
use axum_extra::extract::cookie::{Cookie, SameSite};

use crate::auth::tokens::{generate_token, hash_token};
use crate::clock::now_unix;
use crate::db::Database;
use crate::db::sessions::{self, NewSession, SessionRecord};
use crate::error::AppResult;
use crate::ids::new_id;
use crate::state::AppState;

pub const SESSION_COOKIE_NAME: &str = "zuludrive_session";
const TOUCH_INTERVAL_SECONDS: i64 = 60;
const MAX_USER_AGENT_CHARACTERS: usize = 512;
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60 * 60);

pub struct CreatedSession {
    pub token: String,
    pub csrf_token: String,
    pub expires_at: i64,
}

pub async fn create(
    state: &AppState,
    user_id: &str,
    client_ip: IpAddr,
    user_agent: Option<&str>,
) -> AppResult<CreatedSession> {
    let token = generate_token();
    let csrf_token = generate_token();
    let token_hash = hash_token(&token);
    let session_id = new_id();
    let client_ip = client_ip.to_string();
    let now = now_unix();
    let expires_at = now + state.config.session_absolute_timeout_seconds();

    let new_session = NewSession {
        id: &session_id,
        token_hash: &token_hash,
        user_id,
        csrf_token: &csrf_token,
        client_ip: &client_ip,
        user_agent,
        created_at: now,
        expires_at,
    };
    sessions::insert(&state.database.writer, &new_session).await?;

    Ok(CreatedSession {
        token,
        csrf_token,
        expires_at,
    })
}

pub fn is_active(session: &SessionRecord, now: i64, idle_timeout_seconds: i64) -> bool {
    session.expires_at > now && session.last_seen_at + idle_timeout_seconds > now
}

pub fn needs_touch(session: &SessionRecord, now: i64) -> bool {
    now - session.last_seen_at >= TOUCH_INTERVAL_SECONDS
}

pub fn user_agent_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(|agent| agent.chars().take(MAX_USER_AGENT_CHARACTERS).collect())
}

pub fn session_cookie(token: String, expires_at: i64, secure: bool) -> Cookie<'static> {
    let max_age_seconds = (expires_at - now_unix()).max(0);

    Cookie::build((SESSION_COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(max_age_seconds))
        .build()
}

pub fn removal_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE_NAME, ""))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::ZERO)
        .build()
}

pub fn spawn_cleanup_task(database: Database, idle_timeout_seconds: i64) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
        loop {
            interval.tick().await;
            let now = now_unix();
            match sessions::delete_expired(&database.writer, now, now - idle_timeout_seconds).await {
                Ok(0) => {}
                Ok(removed) => tracing::debug!(removed, "deleted expired sessions"),
                Err(error) => tracing::warn!(%error, "failed to delete expired sessions"),
            }
        }
    });
}
