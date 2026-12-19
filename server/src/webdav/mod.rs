pub mod auth;
pub mod methods;
pub mod responses;
pub mod xml;

use axum::extract::{Request, State};
use axum::http::header::ALLOW;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::auth::client_ip::ClientIp;
use crate::remote_access::drive::Drive;
use crate::state::AppState;
use methods::{DavError, Transfer};

const ALLOWED_METHODS: &str = "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, PROPPATCH, MKCOL, COPY, MOVE, LOCK, UNLOCK";

fn options_response() -> Response {
    let mut response = StatusCode::OK.into_response();
    let headers = response.headers_mut();
    headers.insert(HeaderName::from_static("dav"), HeaderValue::from_static("1, 2"));
    headers.insert(ALLOW, HeaderValue::from_static(ALLOWED_METHODS));
    headers.insert(HeaderName::from_static("ms-author-via"), HeaderValue::from_static("DAV"));
    response
}

pub async fn handle(State(state): State<AppState>, ClientIp(client_ip): ClientIp, request: Request) -> Response {
    if !state.config.webdav.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    let method = request.method().as_str().to_ascii_uppercase();
    if method == "OPTIONS" {
        return options_response();
    }
    let Some(user) = auth::authenticate(&state, request.headers(), client_ip).await else {
        return auth::challenge();
    };
    let Some(segments) = methods::segments_from_path(request.uri().path()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let drive = Drive {
        state: state.clone(),
        user,
        via: "webdav",
    };
    let (parts, body) = request.into_parts();
    let headers = &parts.headers;

    let result = match method.as_str() {
        "PROPFIND" => methods::propfind(&drive, &segments, headers).await,
        "GET" | "HEAD" => methods::get(&drive, &segments, headers).await,
        "PUT" => methods::put(&drive, &segments, headers, body).await,
        "DELETE" => methods::delete(&drive, &segments).await,
        "MKCOL" => methods::make_collection(&drive, &segments, body).await,
        "MOVE" => methods::transfer(&drive, &segments, headers, Transfer::Move).await,
        "COPY" => methods::transfer(&drive, &segments, headers, Transfer::Copy).await,
        "LOCK" => methods::lock(&drive, &segments).await,
        "UNLOCK" => Ok(StatusCode::NO_CONTENT.into_response()),
        "PROPPATCH" => methods::proppatch(&drive, &segments, body).await,
        _ => Err(DavError(StatusCode::METHOD_NOT_ALLOWED)),
    };
    result.unwrap_or_else(IntoResponse::into_response)
}
