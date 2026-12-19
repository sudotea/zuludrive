use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::http::header::{AUTHORIZATION, WWW_AUTHENTICATE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::auth::tokens::hash_token;
use crate::db::users;
use crate::models::user::User;
use crate::remote_access::login::{self, Protocol};
use crate::state::AppState;

const REMEMBER_FOR: Duration = Duration::from_secs(5 * 60);
const MAX_REMEMBERED: usize = 10_000;
const CHALLENGE: &str = "Basic realm=\"ZuluDrive\", charset=\"UTF-8\"";

struct RememberedLogin {
    user_id: String,
    signed_in_at: Instant,
}

static REMEMBERED: LazyLock<Mutex<HashMap<String, RememberedLogin>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn credentials(headers: &HeaderMap) -> Option<(String, String)> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let encoded = value.strip_prefix("Basic ").or_else(|| value.strip_prefix("basic "))?;
    let decoded = String::from_utf8(STANDARD.decode(encoded.trim()).ok()?).ok()?;
    let (email, password) = decoded.split_once(':')?;
    Some((email.to_string(), password.to_string()))
}

fn remembered_user_id(key: &str) -> Option<String> {
    let mut remembered = REMEMBERED.lock().expect("webdav login lock poisoned");
    match remembered.get(key) {
        Some(login) if login.signed_in_at.elapsed() < REMEMBER_FOR => Some(login.user_id.clone()),
        Some(_) => {
            remembered.remove(key);
            None
        }
        None => None,
    }
}

fn remember(key: String, user_id: &str) {
    let mut remembered = REMEMBERED.lock().expect("webdav login lock poisoned");
    if remembered.len() >= MAX_REMEMBERED {
        remembered.retain(|_, login| login.signed_in_at.elapsed() < REMEMBER_FOR);
    }
    remembered.insert(
        key,
        RememberedLogin {
            user_id: user_id.to_string(),
            signed_in_at: Instant::now(),
        },
    );
}

pub async fn authenticate(state: &AppState, headers: &HeaderMap, client_ip: IpAddr) -> Option<User> {
    let (email, password) = credentials(headers)?;
    let key = hash_token(&format!("{email}:{password}"));
    if let Some(user_id) = remembered_user_id(&key) {
        let user = users::find_by_id(&state.database.reader, &user_id).await.ok().flatten();
        if let Some(user) = user.filter(|user| !user.is_disabled()) {
            return Some(user);
        }
    }
    let user = login::by_password(state, Protocol::WebDav, &email, &password, client_ip).await?;
    remember(key, &user.id);
    Some(user)
}

pub fn challenge() -> Response {
    let mut response = StatusCode::UNAUTHORIZED.into_response();
    response
        .headers_mut()
        .insert(WWW_AUTHENTICATE, HeaderValue::from_static(CHALLENGE));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_credentials_are_read() {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_static("Basic YW5uQGV4YW1wbGUuY29tOnNlY3JldDpwYXJ0"));
        assert_eq!(
            credentials(&headers),
            Some(("ann@example.com".to_string(), "secret:part".to_string()))
        );
        headers.insert(AUTHORIZATION, HeaderValue::from_static("Bearer token"));
        assert_eq!(credentials(&headers), None);
    }
}
