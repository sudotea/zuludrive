use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::clock::now_unix;
use crate::db::{users, versions};
use crate::error::{AppError, AppResult};
use crate::http::file_response::file_response;
use crate::models::node::{Node, Owner};
use crate::models::user::User;
use crate::services::activity::{self, actions as activity_actions};
use crate::services::files::access::{self, Access, FolderLocation};
use crate::services::files::naming::OnConflict;
use crate::services::files::upload::{self, UploadTarget};
use crate::state::AppState;
use crate::wopi::locks::{self, LockResult};
use crate::wopi::token::{self, AccessGrant};

const OVERRIDE_HEADER: &str = "x-wopi-override";
const LOCK_HEADER: &str = "x-wopi-lock";
const OLD_LOCK_HEADER: &str = "x-wopi-oldlock";
const ITEM_VERSION_HEADER: &str = "x-wopi-itemversion";
const TIMESTAMP_HEADERS: [&str; 2] = ["x-cool-wopi-timestamp", "x-lool-wopi-timestamp"];
const DOCUMENT_CHANGED_STATUS: u16 = 1010;

#[derive(Deserialize)]
pub struct TokenQuery {
    access_token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct CheckFileInfo {
    base_file_name: String,
    owner_id: String,
    size: i64,
    user_id: String,
    user_friendly_name: String,
    version: String,
    user_can_write: bool,
    read_only: bool,
    user_can_not_write_relative: bool,
    supports_update: bool,
    supports_locks: bool,
    supports_get_lock: bool,
    supports_extended_lock_length: bool,
    last_modified_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    post_message_origin: Option<String>,
    close_post_message: bool,
    enable_share: bool,
    breadcrumb_doc_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_extra_info: Option<serde_json::Value>,
}

struct Authorized {
    grant: AccessGrant,
    user: User,
    node: Node,
}

async fn authorize(state: &AppState, file_id: &str, access_token: &str) -> AppResult<Authorized> {
    let grant = token::verify(&state.secret_key, access_token, file_id, now_unix()).ok_or(AppError::Unauthorized)?;
    let user = users::find_by_id(&state.database.reader, &grant.user_id)
        .await?
        .filter(|user| !user.is_disabled())
        .ok_or(AppError::Unauthorized)?;
    let needed = match (grant.can_write, grant.suggest_only) {
        (true, true) => Access::Comment,
        (true, false) => Access::Edit,
        (false, _) => Access::View,
    };
    let node = access::load_node(&state.database, &user, file_id, needed).await?;
    if !node.is_file() {
        return Err(AppError::NotFound);
    }
    Ok(Authorized { grant, user, node })
}

fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn with_header(mut response: Response, name: &'static str, value: &str) -> Response {
    if let Ok(value) = HeaderValue::from_str(value) {
        response.headers_mut().insert(HeaderName::from_static(name), value);
    }
    response
}

fn lock_response(result: LockResult) -> Response {
    match result {
        LockResult::Done => StatusCode::OK.into_response(),
        LockResult::Conflict(current) => with_header(StatusCode::CONFLICT.into_response(), LOCK_HEADER, &current),
    }
}

fn iso_time(unix_seconds: i64) -> String {
    OffsetDateTime::from_unix_timestamp(unix_seconds)
        .ok()
        .and_then(|date| date.format(&Rfc3339).ok())
        .unwrap_or_default()
}

async fn version_time(state: &AppState, node: &Node) -> AppResult<String> {
    let created_at = match node.current_version_id.as_deref() {
        Some(version_id) => versions::created_at(&state.database.reader, version_id).await?,
        None => None,
    };
    Ok(iso_time(created_at.unwrap_or(node.updated_at)))
}

fn changed_elsewhere_response() -> Response {
    let body = json!({ "COOLStatusCode": DOCUMENT_CHANGED_STATUS, "LOOLStatusCode": DOCUMENT_CHANGED_STATUS });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

pub async fn check_file_info(
    State(state): State<AppState>,
    Path(file_id): Path<String>,
    Query(query): Query<TokenQuery>,
) -> AppResult<Json<CheckFileInfo>> {
    let Authorized { grant, user, node } = authorize(&state, &file_id, &query.access_token).await?;
    let owner_id = match node.owner() {
        Owner::User(user_id) => user_id,
        Owner::Group(group_id) => group_id,
    };
    let display_name = if user.display_name.trim().is_empty() { user.email.clone() } else { user.display_name.clone() };
    let public_url = state.config.public_url.as_deref().map(|address| address.trim_end_matches('/').to_string());
    let user_extra_info = match (&public_url, &user.avatar_blob_id) {
        (Some(public_url), Some(_)) => Some(json!({ "avatar": format!("{public_url}/api/v1/users/{}/avatar", user.id) })),
        _ => None,
    };
    Ok(Json(CheckFileInfo {
        base_file_name: node.name.clone(),
        owner_id,
        size: node.size_bytes,
        user_id: user.id.clone(),
        user_friendly_name: display_name,
        version: node.current_version_id.clone().unwrap_or_default(),
        user_can_write: grant.can_write,
        read_only: !grant.can_write,
        user_can_not_write_relative: true,
        supports_update: true,
        supports_locks: true,
        supports_get_lock: true,
        supports_extended_lock_length: true,
        last_modified_time: version_time(&state, &node).await?,
        post_message_origin: public_url
            .as_deref()
            .and_then(|public_url| url::Url::parse(public_url).ok().map(|parsed| parsed.origin().ascii_serialization())),
        close_post_message: true,
        enable_share: grant.can_write && !grant.suggest_only,
        breadcrumb_doc_name: node.name.clone(),
        user_extra_info,
    }))
}

pub async fn get_file(
    State(state): State<AppState>,
    Path(file_id): Path<String>,
    Query(query): Query<TokenQuery>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let Authorized { node, .. } = authorize(&state, &file_id, &query.access_token).await?;
    let version_id = node.current_version_id.as_deref().ok_or(AppError::NotFound)?;
    let version = versions::find_for_node(&state.database.reader, &node.id, version_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let response = file_response(&state.blob_store, &node.name, &version, &request_headers, false).await?;
    Ok(with_header(response, ITEM_VERSION_HEADER, version_id))
}

pub async fn put_file(
    State(state): State<AppState>,
    Path(file_id): Path<String>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
    body: Body,
) -> AppResult<Response> {
    if header_text(&headers, OVERRIDE_HEADER) != Some("PUT") {
        return Ok(StatusCode::NOT_IMPLEMENTED.into_response());
    }
    let Authorized { grant, user, node } = authorize(&state, &file_id, &query.access_token).await?;
    if !grant.can_write {
        return Err(AppError::Unauthorized);
    }
    if let LockResult::Conflict(current) = locks::may_write(&node.id, header_text(&headers, LOCK_HEADER)) {
        return Ok(lock_response(LockResult::Conflict(current)));
    }
    let expected_time = TIMESTAMP_HEADERS.iter().find_map(|name| header_text(&headers, name));
    if let Some(expected_time) = expected_time {
        if expected_time != version_time(&state, &node).await? {
            return Ok(changed_elsewhere_response());
        }
    }

    let location = FolderLocation::parent_of(&node);
    let target = UploadTarget {
        location: &location,
        created_by: &user.id,
        name: &node.name,
        on_conflict: OnConflict::Replace,
        declared_length: crate::routes::files::declared_length(&headers),
        max_file_bytes: None,
        from_public_link: false,
    };
    let (saved, _) = upload::upload_into(&state, target, body.into_data_stream()).await?;
    activity::record(&state, &saved, Some(&user.id), activity_actions::UPLOADED_NEW_VERSION, json!({ "via": "office" })).await;
    let body = json!({ "LastModifiedTime": version_time(&state, &saved).await? });
    let version = saved.current_version_id.unwrap_or_default();
    Ok(with_header(Json(body).into_response(), ITEM_VERSION_HEADER, &version))
}

pub async fn file_operation(
    State(state): State<AppState>,
    Path(file_id): Path<String>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let Authorized { grant, node, .. } = authorize(&state, &file_id, &query.access_token).await?;
    let operation = header_text(&headers, OVERRIDE_HEADER).unwrap_or_default();
    if operation == "GET_LOCK" {
        let current = locks::current(&node.id).unwrap_or_default();
        return Ok(with_header(StatusCode::OK.into_response(), LOCK_HEADER, &current));
    }
    if !grant.can_write {
        return Err(AppError::Unauthorized);
    }
    let lock_id = header_text(&headers, LOCK_HEADER).unwrap_or_default();
    if lock_id.is_empty() && matches!(operation, "LOCK" | "REFRESH_LOCK" | "UNLOCK") {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    let result = match (operation, header_text(&headers, OLD_LOCK_HEADER)) {
        ("LOCK", Some(old_lock_id)) => locks::relock(&node.id, old_lock_id, lock_id),
        ("LOCK", None) => locks::lock(&node.id, lock_id),
        ("REFRESH_LOCK", _) => locks::refresh(&node.id, lock_id),
        ("UNLOCK", _) => locks::unlock(&node.id, lock_id),
        _ => return Ok(StatusCode::NOT_IMPLEMENTED.into_response()),
    };
    let version = node.current_version_id.unwrap_or_default();
    Ok(with_header(lock_response(result), ITEM_VERSION_HEADER, &version))
}
