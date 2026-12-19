use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, ETAG, IF_NONE_MATCH, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use tokio_util::io::ReaderStream;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::http::{header_matches_etag, set_header};
use crate::services::files::download;
use crate::services::previews::{self, PreviewSize, StoredPreview};
use crate::services::sharing::public;
use crate::state::AppState;

const PREVIEW_CACHE_CONTROL: &str = "private, max-age=604800";

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ThumbnailQuery {
    size: Option<String>,
}

pub async fn preview_response(state: &AppState, stored: StoredPreview, request_headers: &HeaderMap) -> AppResult<Response> {
    let etag = format!("\"{}\"", stored.blob_id);
    if header_matches_etag(request_headers, IF_NONE_MATCH, &etag) {
        let mut response = StatusCode::NOT_MODIFIED.into_response();
        set_header(response.headers_mut(), ETAG, &etag);
        return Ok(response);
    }

    let reader = state.blob_store.open(&stored.blob_id, None).await?;
    let mut response = Response::new(Body::from_stream(ReaderStream::new(reader)));
    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, &stored.mime);
    set_header(headers, ETAG, &etag);
    set_header(headers, CACHE_CONTROL, PREVIEW_CACHE_CONTROL);
    set_header(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    set_header(headers, CONTENT_SECURITY_POLICY, "sandbox");
    Ok(response)
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/thumbnail",
    operation_id = "previews_thumbnail",
    tag = "previews",
    params(("id" = String, Path), ThumbnailQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn thumbnail(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    Query(query): Query<ThumbnailQuery>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let size = PreviewSize::parse(query.size.as_deref())?;
    let target = download::find_target(&state.database, &current_session.user, &file_id, None).await?;
    let stored = previews::thumbnail(&state, &target.version, size).await?;
    preview_response(&state, stored, &request_headers).await
}

#[utoipa::path(
    put,
    path = "/api/v1/files/{id}/thumbnail",
    operation_id = "previews_upload_thumbnail",
    tag = "previews",
    params(("id" = String, Path)),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 204, description = "Done"))
)]
pub async fn upload_thumbnail(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    body: Body,
) -> AppResult<StatusCode> {
    previews::store_client_thumbnail(&state, &current_session.user, &file_id, body.into_data_stream()).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/files/{file_id}/thumbnail",
    operation_id = "previews_shared_thumbnail",
    tag = "previews",
    params(("token" = String, Path), ("file_id" = String, Path), ThumbnailQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn shared_thumbnail(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path((token, file_id)): Path<(String, String)>,
    Query(query): Query<ThumbnailQuery>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let size = PreviewSize::parse(query.size.as_deref())?;
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let (_, version) = public::file_version(&state.database, &access, &file_id).await?;
    let stored = previews::thumbnail(&state, &version, size).await?;
    preview_response(&state, stored, &request_headers).await
}
