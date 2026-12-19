use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::models::node::NodeView;
use crate::services::files::locks;
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SetLockBody {
    password: String,
    #[serde(default)]
    current_password: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LockPasswordBody {
    password: String,
}

#[utoipa::path(
    put,
    path = "/api/v1/nodes/{id}/lock",
    operation_id = "locks_set",
    tag = "locks",
    params(("id" = String, Path)),
    request_body = SetLockBody,
    responses((status = 200, body = NodeView))
)]
pub async fn set(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<SetLockBody>,
) -> AppResult<Json<NodeView>> {
    let node = locks::set_password(
        &state.database,
        &state.share_limits.passwords,
        &current_session.user,
        &node_id,
        body.current_password.as_deref(),
        &body.password,
    )
    .await?;
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/lock/remove",
    operation_id = "locks_remove",
    tag = "locks",
    params(("id" = String, Path)),
    request_body = LockPasswordBody,
    responses((status = 200, body = NodeView))
)]
pub async fn remove(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<LockPasswordBody>,
) -> AppResult<Json<NodeView>> {
    let node = locks::remove_password(
        &state.database,
        &state.share_limits.passwords,
        &current_session.user,
        &node_id,
        &body.password,
    )
    .await?;
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/unlock",
    operation_id = "locks_unlock",
    tag = "locks",
    params(("id" = String, Path)),
    request_body = LockPasswordBody,
    responses((status = 204, description = "Unlocked for an hour"))
)]
pub async fn unlock(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<LockPasswordBody>,
) -> AppResult<StatusCode> {
    locks::unlock(
        &state.database,
        &state.share_limits.passwords,
        &current_session.user,
        &node_id,
        &body.password,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/relock",
    operation_id = "locks_relock",
    tag = "locks",
    params(("id" = String, Path)),
    responses((status = 204, description = "Locked again"))
)]
pub async fn relock(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<StatusCode> {
    locks::lock_again(&state.database, &current_session.user, &node_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
