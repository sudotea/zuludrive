use axum::body::{Body, to_bytes};
use axum::http::header::{CONTENT_TYPE, ETAG, LOCATION};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use percent_encoding::percent_decode_str;

use crate::clock::now_unix;
use crate::db::versions;
use crate::http::file_response::file_response;
use crate::ids::new_id;
use crate::remote_access::drive::{Drive, Entry, FsError};
use crate::remote_access::paths;
use crate::routes::files::declared_length;
use crate::services::files::naming::WriteOutcome;
use crate::webdav::responses::{self, DAV_PREFIX, Resource, href_for};
use crate::webdav::xml;

const MAX_XML_BODY_BYTES: usize = 256 * 1024;
const MULTISTATUS: u16 = 207;
const XML_CONTENT_TYPE: &str = "application/xml; charset=utf-8";

pub struct DavError(pub StatusCode);

impl From<FsError> for DavError {
    fn from(error: FsError) -> Self {
        Self(match error {
            FsError::NotFound => StatusCode::NOT_FOUND,
            FsError::PermissionDenied => StatusCode::FORBIDDEN,
            FsError::AlreadyExists => StatusCode::METHOD_NOT_ALLOWED,
            FsError::Failure(message) => {
                tracing::warn!(%message, "a WebDAV request failed");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        })
    }
}

impl IntoResponse for DavError {
    fn into_response(self) -> Response {
        self.0.into_response()
    }
}

pub type DavResult = Result<Response, DavError>;

pub fn segments_from_path(path: &str) -> Option<Vec<String>> {
    let relative = path.strip_prefix(DAV_PREFIX)?;
    let mut decoded_parts = Vec::new();
    for part in relative.split('/') {
        let decoded = percent_decode_str(part).decode_utf8().ok()?;
        if decoded.contains('/') {
            return None;
        }
        decoded_parts.push(decoded.into_owned());
    }
    Some(paths::segments(&decoded_parts.join("/")))
}

fn xml_response(status: StatusCode, body: String) -> Response {
    let mut response = (status, body).into_response();
    response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static(XML_CONTENT_TYPE));
    response
}

fn multistatus_code() -> StatusCode {
    StatusCode::from_u16(MULTISTATUS).expect("207 is a valid status")
}

async fn read_small_body(body: Body) -> Result<String, DavError> {
    let bytes = to_bytes(body, MAX_XML_BODY_BYTES)
        .await
        .map_err(|_| DavError(StatusCode::PAYLOAD_TOO_LARGE))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn conflict_if_missing(error: FsError) -> DavError {
    match error {
        FsError::NotFound => DavError(StatusCode::CONFLICT),
        other => DavError::from(other),
    }
}

pub async fn propfind(drive: &Drive, segments: &[String], headers: &HeaderMap) -> DavResult {
    let depth_zero = headers.get("depth").and_then(|value| value.to_str().ok()) == Some("0");
    let entry = drive.lookup(segments).await?;
    let mut resources = Vec::new();
    let is_folder = match &entry {
        Entry::Root => {
            resources.push(Resource::root(now_unix()));
            true
        }
        Entry::Item(node) => {
            let parent = &segments[..segments.len() - 1];
            resources.push(Resource::for_node(parent, node));
            node.is_folder()
        }
    };
    if is_folder && !depth_zero {
        for child in drive.list(segments).await? {
            resources.push(Resource::for_node(segments, &child));
        }
    }
    Ok(xml_response(multistatus_code(), responses::multistatus(&resources)))
}

pub async fn get(drive: &Drive, segments: &[String], headers: &HeaderMap) -> DavResult {
    let Entry::Item(node) = drive.lookup(segments).await? else {
        return Err(DavError(StatusCode::METHOD_NOT_ALLOWED));
    };
    if node.is_folder() {
        return Err(DavError(StatusCode::METHOD_NOT_ALLOWED));
    }
    let version_id = node.current_version_id.as_deref().ok_or(DavError(StatusCode::NOT_FOUND))?;
    let version = versions::find_for_node(&drive.state.database.reader, &node.id, version_id)
        .await
        .map_err(FsError::from)?
        .ok_or(DavError(StatusCode::NOT_FOUND))?;
    file_response(&drive.state.blob_store, &node.name, &version, headers, false)
        .await
        .map_err(|error| DavError::from(FsError::from(error)))
}

pub async fn put(drive: &Drive, segments: &[String], headers: &HeaderMap, body: Body) -> DavResult {
    if segments.is_empty() {
        return Err(DavError(StatusCode::METHOD_NOT_ALLOWED));
    }
    if let Ok(Entry::Item(existing)) = drive.lookup(segments).await {
        if existing.is_folder() {
            return Err(DavError(StatusCode::METHOD_NOT_ALLOWED));
        }
    }
    let (node, outcome) = drive
        .write_stream(segments, body.into_data_stream(), declared_length(headers))
        .await
        .map_err(conflict_if_missing)?;
    let status = if matches!(outcome, WriteOutcome::Created) { StatusCode::CREATED } else { StatusCode::NO_CONTENT };
    let mut response = status.into_response();
    if let Some(etag) = node.current_version_id.and_then(|version| HeaderValue::from_str(&format!("\"{version}\"")).ok()) {
        response.headers_mut().insert(ETAG, etag);
    }
    Ok(response)
}

pub async fn delete(drive: &Drive, segments: &[String]) -> DavResult {
    let Entry::Item(node) = drive.lookup(segments).await? else {
        return Err(DavError(StatusCode::FORBIDDEN));
    };
    drive.trash(segments, node.is_folder()).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn make_collection(drive: &Drive, segments: &[String], body: Body) -> DavResult {
    if !read_small_body(body).await?.trim().is_empty() {
        return Err(DavError(StatusCode::UNSUPPORTED_MEDIA_TYPE));
    }
    if segments.is_empty() || drive.lookup(segments).await.is_ok() {
        return Err(DavError(StatusCode::METHOD_NOT_ALLOWED));
    }
    drive.make_folder(segments).await.map_err(conflict_if_missing)?;
    Ok(StatusCode::CREATED.into_response())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    Move,
    Copy,
}

fn destination_segments(headers: &HeaderMap) -> Option<Vec<String>> {
    let destination = headers.get("destination")?.to_str().ok()?;
    let path = match destination.find("://") {
        Some(scheme_end) => {
            let after_scheme = &destination[scheme_end + 3..];
            &after_scheme[after_scheme.find('/')?..]
        }
        None => destination,
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    segments_from_path(path)
}

pub async fn transfer(drive: &Drive, source: &[String], headers: &HeaderMap, kind: Transfer) -> DavResult {
    let destination = destination_segments(headers).ok_or(DavError(StatusCode::BAD_REQUEST))?;
    if source.is_empty() || destination.is_empty() {
        return Err(DavError(StatusCode::FORBIDDEN));
    }
    if destination == source || destination.starts_with(source) {
        return Err(DavError(StatusCode::FORBIDDEN));
    }
    let may_overwrite = headers.get("overwrite").and_then(|value| value.to_str().ok()) != Some("F");

    let Entry::Item(_) = drive.lookup(source).await? else {
        return Err(DavError(StatusCode::FORBIDDEN));
    };
    let existing = match drive.lookup(&destination).await {
        Ok(Entry::Item(node)) => Some(node),
        Ok(Entry::Root) => return Err(DavError(StatusCode::FORBIDDEN)),
        Err(_) => None,
    };
    if let Some(existing) = &existing {
        if !may_overwrite {
            return Err(DavError(StatusCode::PRECONDITION_FAILED));
        }
        drive.trash(&destination, existing.is_folder()).await?;
    }

    match kind {
        Transfer::Move => drive.rename(source, &destination).await.map_err(conflict_if_missing)?,
        Transfer::Copy => {
            drive.copy(source, &destination).await.map_err(conflict_if_missing)?;
        }
    }
    let status = if existing.is_some() { StatusCode::NO_CONTENT } else { StatusCode::CREATED };
    let mut response = status.into_response();
    if let Ok(location) = HeaderValue::from_str(&href_for(&destination, false)) {
        response.headers_mut().insert(LOCATION, location);
    }
    Ok(response)
}

pub async fn lock(drive: &Drive, segments: &[String]) -> DavResult {
    let mut status = StatusCode::OK;
    if !segments.is_empty() {
        if let Err(FsError::NotFound) = drive.lookup(segments).await {
            drive
                .write_stream(segments, futures_util::stream::empty::<Result<axum::body::Bytes, std::io::Error>>(), Some(0))
                .await
                .map_err(conflict_if_missing)?;
            status = StatusCode::CREATED;
        }
    }
    let token = format!("opaquelocktoken:{}", new_id());
    let href = href_for(segments, false);
    let mut response = xml_response(status, responses::lock_discovery(&href, &token));
    if let Ok(header) = HeaderValue::from_str(&format!("<{token}>")) {
        response.headers_mut().insert(HeaderName::from_static("lock-token"), header);
    }
    Ok(response)
}

pub async fn proppatch(drive: &Drive, segments: &[String], body: Body) -> DavResult {
    drive.lookup(segments).await?;
    let request = read_small_body(body).await?;
    let properties = xml::requested_properties(&request);
    let href = href_for(segments, false);
    Ok(xml_response(multistatus_code(), responses::proppatch(&href, &properties)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_paths_are_decoded() {
        assert_eq!(segments_from_path("/dav/My%20Docs/a.txt"), Some(vec!["My Docs".to_string(), "a.txt".to_string()]));
        assert_eq!(segments_from_path("/dav/"), Some(Vec::new()));
        assert_eq!(segments_from_path("/dav/a%2Fb"), None);
        assert_eq!(segments_from_path("/other"), None);
    }

    #[test]
    fn destinations_accept_full_addresses() {
        let mut headers = HeaderMap::new();
        headers.insert("destination", HeaderValue::from_static("https://drive.example.com/dav/new%20name.txt"));
        assert_eq!(destination_segments(&headers), Some(vec!["new name.txt".to_string()]));
        headers.insert("destination", HeaderValue::from_static("/dav/folder/"));
        assert_eq!(destination_segments(&headers), Some(vec!["folder".to_string()]));
    }
}
