use axum::body::Body;
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
    CONTENT_SECURITY_POLICY, CONTENT_TYPE, ETAG, IF_NONE_MATCH, IF_RANGE, RANGE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use tokio_util::io::ReaderStream;

use crate::error::AppResult;
use crate::http::disposition::{DispositionKind, SANDBOXED_SVG_POLICY, content_disposition, is_safe_inline, is_svg};
use crate::http::range::{RangeRequest, parse_range};
use crate::http::{header_matches_etag, set_header};
use crate::models::version::FileVersion;
use crate::storage::BlobStore;

const DEFAULT_MIME: &str = "application/octet-stream";
const ZIP_MIME: &str = "application/zip";
const DOWNLOAD_CACHE_CONTROL: &str = "private, no-cache";
const ARCHIVE_CACHE_CONTROL: &str = "no-store";

pub async fn file_response(
    blob_store: &BlobStore,
    file_name: &str,
    version: &FileVersion,
    request_headers: &HeaderMap,
    wants_inline: bool,
) -> AppResult<Response> {
    let total_size = version.size_bytes.max(0) as u64;
    let etag = format!("\"{}\"", version.sha256);

    if header_matches_etag(request_headers, IF_NONE_MATCH, &etag) {
        return Ok(not_modified(&etag));
    }

    let range_header = request_headers.get(RANGE).and_then(|value| value.to_str().ok());
    let range_allowed = request_headers.get(IF_RANGE).is_none()
        || header_matches_etag(request_headers, IF_RANGE, &etag);
    let range_request = if range_allowed {
        parse_range(range_header, total_size)
    } else {
        RangeRequest::Full
    };

    let byte_range = match range_request {
        RangeRequest::Full => None,
        RangeRequest::Partial(byte_range) => Some(byte_range),
        RangeRequest::Unsatisfiable => return Ok(range_not_satisfiable(total_size)),
    };

    let reader = blob_store.open(&version.blob_id, byte_range).await?;
    let mime = version.mime.as_deref().unwrap_or(DEFAULT_MIME);
    let disposition_kind = if wants_inline && is_safe_inline(mime) {
        DispositionKind::Inline
    } else {
        DispositionKind::Attachment
    };
    let content_length = byte_range.map_or(total_size, |byte_range| byte_range.length());

    let mut response = Response::new(Body::from_stream(ReaderStream::new(reader)));
    if byte_range.is_some() {
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
    }

    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, mime);
    set_header(headers, CONTENT_LENGTH, &content_length.to_string());
    set_header(headers, ACCEPT_RANGES, "bytes");
    set_header(headers, ETAG, &etag);
    set_header(headers, CACHE_CONTROL, DOWNLOAD_CACHE_CONTROL);
    set_header(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    set_header(headers, CONTENT_DISPOSITION, &content_disposition(disposition_kind, file_name));
    if is_svg(mime) {
        set_header(headers, CONTENT_SECURITY_POLICY, SANDBOXED_SVG_POLICY);
    }
    if let Some(byte_range) = byte_range {
        let content_range = format!(
            "bytes {}-{}/{}",
            byte_range.start, byte_range.end_inclusive, total_size
        );
        set_header(headers, CONTENT_RANGE, &content_range);
    }

    Ok(response)
}

pub fn archive_response(body: Body, file_name: &str) -> Response {
    let mut response = Response::new(body);
    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, ZIP_MIME);
    set_header(
        headers,
        CONTENT_DISPOSITION,
        &content_disposition(DispositionKind::Attachment, file_name),
    );
    set_header(headers, CACHE_CONTROL, ARCHIVE_CACHE_CONTROL);
    set_header(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    response
}

pub fn parse_id_list(ids: &str) -> Vec<String> {
    ids.split(',')
        .map(str::trim)
        .filter(|node_id| !node_id.is_empty())
        .map(String::from)
        .collect()
}

fn not_modified(etag: &str) -> Response {
    let mut response = StatusCode::NOT_MODIFIED.into_response();
    let headers = response.headers_mut();
    set_header(headers, ETAG, etag);
    set_header(headers, CACHE_CONTROL, DOWNLOAD_CACHE_CONTROL);
    response
}

fn range_not_satisfiable(total_size: u64) -> Response {
    let mut response = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
    set_header(
        response.headers_mut(),
        CONTENT_RANGE,
        &format!("bytes */{total_size}"),
    );
    response
}
