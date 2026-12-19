use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderName, StatusCode};
use serde_json::json;

use crate::auth::current_session::CurrentSession;
use crate::error::{AppError, AppResult};
use crate::models::node::NodeView;
use crate::routes::files::{UploadResponse, upload_status};
use crate::services::activity::{self, actions as activity_actions};
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::resumable::{self, CreateUpload, UploadProgress};
use crate::state::AppState;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct FinishBody {
    on_conflict: Option<OnConflict>,
}

const UPLOAD_OFFSET_HEADER: HeaderName = HeaderName::from_static("upload-offset");

#[utoipa::path(
    post,
    path = "/api/v1/uploads",
    operation_id = "uploads_create",
    tag = "uploads",
    request_body = CreateUpload,
    responses((status = 201, body = UploadProgress))
)]
pub async fn create(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<CreateUpload>,
) -> AppResult<(StatusCode, Json<UploadProgress>)> {
    let created = resumable::create(&state, &current_session.user, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = "/api/v1/uploads/{upload_id}",
    operation_id = "uploads_status",
    tag = "uploads",
    params(("upload_id" = String, Path)),
    responses((status = 200, body = UploadProgress))
)]
pub async fn status(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(upload_id): Path<String>,
) -> AppResult<Json<UploadProgress>> {
    Ok(Json(resumable::status(&state, &current_session.user, &upload_id).await?))
}

#[utoipa::path(
    patch,
    path = "/api/v1/uploads/{upload_id}",
    operation_id = "uploads_append",
    tag = "uploads",
    params(("upload_id" = String, Path)),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 200, body = UploadProgress))
)]
pub async fn append(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(upload_id): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> AppResult<Json<UploadProgress>> {
    let offset = headers
        .get(UPLOAD_OFFSET_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| AppError::Validation("Send the Upload-Offset header".to_string()))?;
    let progress = resumable::append(&state, &current_session.user, &upload_id, offset, body.into_data_stream()).await?;
    Ok(Json(progress))
}

#[utoipa::path(
    post,
    path = "/api/v1/uploads/{upload_id}/finish",
    operation_id = "uploads_finish",
    tag = "uploads",
    params(("upload_id" = String, Path)),
    request_body = FinishBody,
    responses((status = 201, body = UploadResponse), (status = 200, body = UploadResponse))
)]
pub async fn finish(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(upload_id): Path<String>,
    Json(body): Json<FinishBody>,
) -> AppResult<(StatusCode, Json<UploadResponse>)> {
    let (node, outcome) = resumable::finish(&state, &current_session.user, &upload_id, body.on_conflict).await?;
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
    delete,
    path = "/api/v1/uploads/{upload_id}",
    operation_id = "uploads_cancel",
    tag = "uploads",
    params(("upload_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(upload_id): Path<String>,
) -> AppResult<StatusCode> {
    resumable::cancel(&state, &current_session.user, &upload_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
