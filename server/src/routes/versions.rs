use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::models::node::NodeView;
use crate::services::files::versions::{self, VersionView};
use crate::services::activity::{self, actions as activity_actions};
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct UpdateVersionBody {
    #[serde(default)]
    keep_forever: Option<bool>,
    #[serde(default)]
    label: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/versions",
    operation_id = "versions_list",
    tag = "versions",
    params(("id" = String, Path)),
    responses((status = 200, body = Vec<VersionView>))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
) -> AppResult<Json<Vec<VersionView>>> {
    Ok(Json(versions::list(&state.database, &current_session.user, &file_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/files/{id}/versions/{version_id}/restore",
    operation_id = "versions_restore",
    tag = "versions",
    params(("id" = String, Path), ("version_id" = String, Path)),
    responses((status = 200, body = NodeView))
)]
pub async fn restore(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path((file_id, version_id)): Path<(String, String)>,
) -> AppResult<Json<NodeView>> {
    let file = versions::restore(&state.database, &current_session.user, &file_id, &version_id).await?;
    activity::record(
        &state,
        &file,
        Some(&current_session.user.id),
        activity_actions::VERSION_RESTORED,
        serde_json::json!({ "version_id": version_id }),
    )
    .await;
    Ok(Json(NodeView::from(&file)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/files/{id}/versions/{version_id}",
    operation_id = "versions_update",
    tag = "versions",
    params(("id" = String, Path), ("version_id" = String, Path)),
    request_body = UpdateVersionBody,
    responses((status = 204, description = "Done"))
)]
pub async fn update(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path((file_id, version_id)): Path<(String, String)>,
    Json(body): Json<UpdateVersionBody>,
) -> AppResult<StatusCode> {
    if let Some(label) = body.label.as_deref() {
        versions::set_label(&state.database, &current_session.user, &file_id, &version_id, label).await?;
    }
    if let Some(keep_forever) = body.keep_forever {
        versions::set_keep_forever(&state.database, &current_session.user, &file_id, &version_id, keep_forever)
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/files/{id}/versions/{version_id}",
    operation_id = "versions_delete",
    tag = "versions",
    params(("id" = String, Path), ("version_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path((file_id, version_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    versions::delete(
        &state.database,
        &state.blob_store,
        &current_session.user,
        &file_id,
        &version_id,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
