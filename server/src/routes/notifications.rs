use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::activity::{self, ActivityView};
use crate::services::notifications::{self, NotificationList};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/notifications",
    operation_id = "notifications_list",
    tag = "notifications",
    responses((status = 200, body = NotificationList))
)]
pub async fn list(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<NotificationList>> {
    Ok(Json(notifications::list(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/{notification_id}/read",
    operation_id = "notifications_mark_read",
    tag = "notifications",
    params(("notification_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn mark_read(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(notification_id): Path<String>,
) -> AppResult<StatusCode> {
    notifications::mark_read(&state, &current_session.user, Some(&notification_id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/read",
    operation_id = "notifications_mark_all_read",
    tag = "notifications",
    responses((status = 204, description = "Done"))
)]
pub async fn mark_all_read(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<StatusCode> {
    notifications::mark_read(&state, &current_session.user, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/activity",
    operation_id = "notifications_node_activity",
    tag = "notifications",
    params(("id" = String, Path)),
    responses((status = 200, body = Vec<ActivityView>))
)]
pub async fn node_activity(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<Vec<ActivityView>>> {
    Ok(Json(activity::list(&state, &current_session.user, &node_id).await?))
}
