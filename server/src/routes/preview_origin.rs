use axum::extract::{Path, Request, State};
use axum::http::header::{ACCESS_CONTROL_ALLOW_ORIGIN, HOST, VARY};
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::clock::now_unix;
use crate::db::{nodes, versions};
use crate::error::{AppError, AppResult};
use crate::http::file_response::file_response;
use crate::models::node::Node;
use crate::models::version::FileVersion;
use crate::routes::previews::preview_response;
use crate::services::preview_links::{self, PREVIEW_PATH_PREFIX, PreviewLinks};
use crate::services::previews::{self, PreviewSize};
use crate::state::AppState;

const HEALTH_PATH: &str = "/healthz";

pub async fn separate_hosts(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let is_preview_path = path.starts_with(PREVIEW_PATH_PREFIX);
    let Some(links) = preview_links::active() else {
        if is_preview_path {
            return AppError::NotFound.into_response();
        }
        return next.run(request).await;
    };
    let is_preview_host = request
        .headers()
        .get(HOST)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|host| host.eq_ignore_ascii_case(links.host()));
    if path != HEALTH_PATH && is_preview_host != is_preview_path {
        return AppError::NotFound.into_response();
    }
    next.run(request).await
}

async fn granted_file(state: &AppState, token: &str) -> AppResult<(&'static PreviewLinks, Node, FileVersion)> {
    let links = preview_links::active().ok_or(AppError::NotFound)?;
    let grant = links.verify(token, now_unix()).ok_or(AppError::NotFound)?;
    let node = nodes::find_by_id(&state.database.reader, &grant.file_id)
        .await?
        .filter(|node| node.is_file() && node.trashed_at.is_none())
        .ok_or(AppError::NotFound)?;
    let version = versions::find_for_node(&state.database.reader, &node.id, &grant.version_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((links, node, version))
}

fn allow_app(links: &PreviewLinks, mut response: Response) -> Response {
    let headers = response.headers_mut();
    if let Ok(origin) = HeaderValue::from_str(links.allowed_caller()) {
        headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    }
    headers.insert(VARY, HeaderValue::from_static("Origin"));
    response
}

pub async fn thumbnail(
    State(state): State<AppState>,
    Path((token, size)): Path<(String, String)>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let size = PreviewSize::parse(Some(&size))?;
    let (links, _, version) = granted_file(&state, &token).await?;
    let stored = previews::thumbnail(&state, &version, size).await?;
    Ok(allow_app(links, preview_response(&state, stored, &request_headers).await?))
}

pub async fn content(
    State(state): State<AppState>,
    Path(token): Path<String>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let (links, node, version) = granted_file(&state, &token).await?;
    let response = file_response(&state.blob_store, &node.name, &version, &request_headers, true).await?;
    Ok(allow_app(links, response))
}
