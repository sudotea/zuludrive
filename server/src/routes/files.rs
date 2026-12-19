use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{CONTENT_LENGTH, IF_MATCH};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::current_session::CurrentSession;
use crate::error::{AppError, AppResult};
use crate::http::file_response::{archive_response, file_response, parse_id_list};
use crate::models::node::NodeView;
use crate::services::files::access::NodeRef;
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::upload::{self, UploadRequest};
use crate::services::files::{archive, download, editing};
use crate::services::activity::{self, actions as activity_actions};
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ArchiveQuery {
    ids: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UploadQuery {
    parent: String,
    name: String,
    #[serde(default)]
    on_conflict: OnConflict,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct UploadResponse {
    pub node: NodeView,
    pub outcome: WriteOutcome,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ContentQuery {
    version: Option<String>,
    #[serde(default)]
    inline: bool,
}

pub fn expected_version_id(headers: &HeaderMap) -> Option<String> {
    headers
        .get(IF_MATCH)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().trim_matches('"').to_string())
        .filter(|value| !value.is_empty() && value != "*")
}

pub fn declared_length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
}

pub fn upload_status(outcome: WriteOutcome) -> StatusCode {
    if outcome == WriteOutcome::Created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    }
}

#[utoipa::path(
    put,
    path = "/api/v1/files",
    operation_id = "files_upload",
    tag = "files",
    params(UploadQuery),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 201, body = UploadResponse), (status = 200, body = UploadResponse))
)]
pub async fn upload(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Query(query): Query<UploadQuery>,
    headers: HeaderMap,
    body: Body,
) -> AppResult<(StatusCode, Json<UploadResponse>)> {
    let request = UploadRequest {
        parent: NodeRef::parse(&query.parent)?,
        name: query.name,
        on_conflict: query.on_conflict,
        declared_length: declared_length(&headers),
    };

    let (node, outcome) =
        upload::upload(&state, &current_session.user, request, body.into_data_stream()).await?;

    let action = match outcome {
        WriteOutcome::Created => Some(activity_actions::UPLOADED),
        WriteOutcome::Replaced => Some(activity_actions::UPLOADED_NEW_VERSION),
        WriteOutcome::Skipped => None,
    };
    if let Some(action) = action {
        activity::record(&state, &node, Some(&current_session.user.id), action, json!({})).await;
    }

    let response = UploadResponse {
        node: NodeView::from(&node),
        outcome,
    };
    Ok((upload_status(outcome), Json(response)))
}

#[utoipa::path(
    put,
    path = "/api/v1/files/{id}/content",
    operation_id = "files_save_content",
    tag = "files",
    params(("id" = String, Path)),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 200, body = NodeView))
)]
pub async fn save_content(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> AppResult<Json<NodeView>> {
    let expected_version = expected_version_id(&headers);
    let node = editing::save_text(
        &state,
        &current_session.user,
        &file_id,
        expected_version.as_deref(),
        body.into_data_stream(),
    )
    .await?;
    activity::record(&state, &node, Some(&current_session.user.id), activity_actions::UPLOADED_NEW_VERSION, json!({ "editor": true })).await;
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/content",
    operation_id = "files_content",
    tag = "files",
    params(("id" = String, Path), ContentQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn content(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    Query(query): Query<ContentQuery>,
    request_headers: HeaderMap,
) -> AppResult<Response> {
    let target = download::find_target(
        &state.database,
        &current_session.user,
        &file_id,
        query.version.as_deref(),
    )
    .await?;

    file_response(
        &state.blob_store,
        &target.node.name,
        &target.version,
        &request_headers,
        query.inline,
    )
    .await
}

#[utoipa::path(
    get,
    path = "/api/v1/archive/drive",
    operation_id = "files_drive_archive",
    tag = "files",
    responses((status = 200, description = "File content", content_type = "application/zip"))
)]
pub async fn drive_archive(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Response> {
    if !state.settings().allow_drive_download {
        return Err(AppError::Forbidden("An admin has turned off downloading a whole drive".to_string()));
    }
    let plan = archive::plan_whole_drive(&state.database, &current_session.user).await?;
    let body = archive::stream_archive(state.blob_store.clone(), plan.entries);
    Ok(archive_response(body, &plan.file_name))
}

#[utoipa::path(
    get,
    path = "/api/v1/archive",
    operation_id = "files_archive",
    tag = "files",
    params(ArchiveQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn archive(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Query(query): Query<ArchiveQuery>,
) -> AppResult<Response> {
    let node_ids = parse_id_list(&query.ids);
    let plan = archive::plan_archive(&state.database, &current_session.user, &node_ids).await?;
    let body = archive::stream_archive(state.blob_store.clone(), plan.entries);
    Ok(archive_response(body, &plan.file_name))
}
