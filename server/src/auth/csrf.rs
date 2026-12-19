use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::http::header::{HOST, ORIGIN};
use axum::middleware::Next;
use axum::response::Response;

use crate::auth::tokens::tokens_match;
use crate::error::AppError;
use crate::state::AppState;

pub const CSRF_HEADER: &str = "x-csrf-token";

pub fn verify_csrf_token(headers: &HeaderMap, expected_token: &str) -> Result<(), AppError> {
    let provided_token = headers
        .get(CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::Forbidden("Missing CSRF token".to_string()))?;

    if tokens_match(provided_token, expected_token) {
        Ok(())
    } else {
        Err(AppError::Forbidden("Invalid CSRF token".to_string()))
    }
}

pub async fn require_same_origin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if request.method().is_safe() {
        return Ok(next.run(request).await);
    }

    if let Some(origin) = request.headers().get(ORIGIN) {
        let origin = origin.to_str().unwrap_or_default();
        let host = request
            .headers()
            .get(HOST)
            .and_then(|value| value.to_str().ok())
            .or_else(|| request.uri().authority().map(|authority| authority.as_str()));

        if !origin_is_allowed(origin, host, state.config.public_url.as_deref()) {
            return Err(AppError::Forbidden("Request origin is not allowed".to_string()));
        }
    }

    Ok(next.run(request).await)
}

fn matches_public_url(origin: &str, public_url: Option<&str>) -> bool {
    public_url.is_some_and(|public_url| {
        let public_origin = url::Url::parse(public_url)
            .map(|parsed| parsed.origin().ascii_serialization())
            .unwrap_or_else(|_| public_url.trim_end_matches('/').to_string());
        origin.trim_end_matches('/').eq_ignore_ascii_case(&public_origin)
    })
}

fn matches_requested_host(origin: &str, host: Option<&str>) -> bool {
    host.is_some_and(|host| {
        origin
            .split_once("://")
            .is_some_and(|(_, origin_host)| origin_host.trim_end_matches('/').eq_ignore_ascii_case(host))
    })
}

pub fn origin_is_allowed(origin: &str, host: Option<&str>, public_url: Option<&str>) -> bool {
    matches_public_url(origin, public_url) || matches_requested_host(origin, host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_host_is_allowed() {
        assert!(origin_is_allowed("http://localhost:5173", Some("localhost:5173"), None));
    }

    #[test]
    fn different_host_is_rejected() {
        assert!(!origin_is_allowed("https://evil.example", Some("drive.example.com"), None));
    }

    #[test]
    fn null_origin_is_rejected() {
        assert!(!origin_is_allowed("null", Some("drive.example.com"), None));
    }

    #[test]
    fn public_url_or_the_requested_host_is_allowed() {
        let public_url = Some("https://drive.example.com/");
        assert!(origin_is_allowed("https://drive.example.com", Some("internal:8080"), public_url));
        assert!(origin_is_allowed("http://localhost:8080", Some("localhost:8080"), public_url));
        assert!(!origin_is_allowed("https://evil.example", Some("localhost:8080"), public_url));
    }
}
