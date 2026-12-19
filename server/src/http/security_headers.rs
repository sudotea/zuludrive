use axum::extract::{Request, State};
use axum::http::header::{
    CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY, X_CONTENT_TYPE_OPTIONS,
    X_FRAME_OPTIONS,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;

use crate::services::preview_links;
use crate::state::AppState;

fn app_content_policy(preview_origin: &str, office_origin: &str) -> String {
    format!(
        "default-src 'self'; \
         script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
         style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: blob:{preview_origin}; \
         media-src 'self' blob:{preview_origin}; \
         font-src 'self' data: blob:; \
         connect-src 'self'{preview_origin}; \
         frame-src 'self' blob:{preview_origin}{office_origin}; \
         worker-src 'self' blob:; \
         object-src 'none'; \
         base-uri 'self'; \
         form-action 'self'{office_origin}; \
         frame-ancestors 'self'"
    )
}

fn app_policy_header(state: &AppState) -> HeaderValue {
    let preview_origin = preview_links::active()
        .map(|links| format!(" {}", links.origin()))
        .unwrap_or_default();
    let office_origin = crate::wopi::office_origin(state)
        .map(|origin| format!(" {origin}"))
        .unwrap_or_default();
    HeaderValue::from_str(&app_content_policy(&preview_origin, &office_origin))
        .unwrap_or_else(|_| HeaderValue::from_static("default-src 'self'; frame-ancestors 'self'"))
}
const OTHER_CONTENT_POLICY: &str = "frame-ancestors 'self'";
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=(), payment=()";
const STRICT_TRANSPORT: &str = "max-age=31536000";

fn insert_if_missing(headers: &mut HeaderMap, name: HeaderName, value: &'static str) {
    if !headers.contains_key(&name) {
        headers.insert(name, HeaderValue::from_static(value));
    }
}

fn is_html(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"))
}

pub async fn add_security_headers(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    if !headers.contains_key(CONTENT_SECURITY_POLICY) {
        let content_policy = if is_html(headers) {
            app_policy_header(&state)
        } else {
            HeaderValue::from_static(OTHER_CONTENT_POLICY)
        };
        headers.insert(CONTENT_SECURITY_POLICY, content_policy);
    }
    insert_if_missing(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    insert_if_missing(headers, X_FRAME_OPTIONS, "SAMEORIGIN");
    insert_if_missing(headers, REFERRER_POLICY, "same-origin");
    insert_if_missing(headers, HeaderName::from_static("x-robots-tag"), "noindex, nofollow");
    insert_if_missing(headers, HeaderName::from_static("cross-origin-opener-policy"), "same-origin");
    insert_if_missing(headers, HeaderName::from_static("permissions-policy"), PERMISSIONS_POLICY);
    if state.config.uses_secure_cookies() {
        insert_if_missing(headers, STRICT_TRANSPORT_SECURITY, STRICT_TRANSPORT);
    }
    response
}
