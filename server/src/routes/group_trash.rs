use axum::Json;
use axum::extract::{Path, State};
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::models::node::NodeView;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::group_trash::{self, EmptiedGroupTrash, GroupTrashSettings};
use crate::services::groups::GroupView;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/groups/{group_id}/trash",
    operation_id = "group_trash_list",
    tag = "groups",
    params(("group_id" = String, Path)),
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(group_trash::list(&state.database, &current_session.user, &group_id).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/groups/{group_id}/trash",
    operation_id = "group_trash_empty",
    tag = "groups",
    params(("group_id" = String, Path)),
    responses((status = 200, body = EmptiedGroupTrash))
)]
pub async fn empty(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
) -> AppResult<Json<EmptiedGroupTrash>> {
    let user = &current_session.user;
    let emptied = group_trash::empty(&state.database, &state.blob_store, user, &group_id).await?;
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GROUP_TRASH_EMPTIED,
            target_kind: target_kinds::GROUP,
            target_id: &group_id,
            client_ip,
            details: json!({ "deleted": emptied.deleted }),
        },
    )
    .await?;
    Ok(Json(emptied))
}

#[utoipa::path(
    put,
    path = "/api/v1/groups/{group_id}/trash/settings",
    operation_id = "group_trash_save_settings",
    tag = "groups",
    params(("group_id" = String, Path)),
    request_body = GroupTrashSettings,
    responses((status = 200, body = GroupView))
)]
pub async fn save_settings(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
    Json(body): Json<GroupTrashSettings>,
) -> AppResult<Json<GroupView>> {
    Ok(Json(group_trash::save_settings(&state.database, &current_session.user, &group_id, body).await?))
}
