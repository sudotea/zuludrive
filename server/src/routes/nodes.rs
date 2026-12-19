use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::db::audit::AuditEntry;
use crate::db::nodes;
use crate::error::AppResult;
use crate::models::node::{Node, NodeView};
use crate::services::activity::{self, actions as activity_actions};
use crate::services::audit::{self, actions, target_kinds};
use crate::services::files::access::NodeRef;
use crate::services::files::changes::{self, NodeChanges};
use crate::services::files::copy::{self, CopyRequest};
use crate::services::files::folders;
use crate::services::files::listing::{self, ChildrenPage, NodeDetails};
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::trash;
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ChildrenQuery {
    cursor: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CreateFolderBody {
    parent_id: String,
    name: String,
    #[serde(default)]
    on_conflict: OnConflict,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct UpdateNodeBody {
    name: Option<String>,
    parent_id: Option<String>,
    #[serde(default)]
    on_conflict: OnConflict,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DeleteQuery {
    #[serde(default)]
    permanent: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CopyBody {
    parent_id: String,
    name: Option<String>,
    #[serde(default)]
    on_conflict: OnConflict,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WriteResponse {
    node: NodeView,
    outcome: WriteOutcome,
}

fn write_response(node: &Node, outcome: WriteOutcome) -> (StatusCode, Json<WriteResponse>) {
    let status = if outcome == WriteOutcome::Created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    let body = WriteResponse {
        node: NodeView::from(node),
        outcome,
    };
    (status, Json(body))
}

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}",
    operation_id = "nodes_show",
    tag = "nodes",
    params(("id" = String, Path)),
    responses((status = 200, body = NodeDetails))
)]
pub async fn show(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_reference): Path<String>,
) -> AppResult<Json<NodeDetails>> {
    let node_ref = NodeRef::parse(&node_reference)?;
    let details = listing::node_details(&state.database, &current_session.user, &node_ref).await?;
    Ok(Json(details))
}

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/children",
    operation_id = "nodes_children",
    tag = "nodes",
    params(("id" = String, Path), ChildrenQuery),
    responses((status = 200, body = ChildrenPage))
)]
pub async fn children(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_reference): Path<String>,
    Query(query): Query<ChildrenQuery>,
) -> AppResult<Json<ChildrenPage>> {
    let node_ref = NodeRef::parse(&node_reference)?;
    let page = listing::list_children(
        &state.database,
        &current_session.user,
        &node_ref,
        query.cursor.as_deref(),
        query.limit,
    )
    .await?;
    Ok(Json(page))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes",
    operation_id = "nodes_create_folder",
    tag = "nodes",
    request_body = CreateFolderBody,
    responses((status = 201, body = WriteResponse), (status = 200, body = WriteResponse))
)]
pub async fn create_folder(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<CreateFolderBody>,
) -> AppResult<(StatusCode, Json<WriteResponse>)> {
    let parent = NodeRef::parse(&body.parent_id)?;
    let (folder, outcome) = folders::create_folder(
        &state.database,
        &current_session.user,
        &parent,
        &body.name,
        body.on_conflict,
    )
    .await?;
    if outcome == WriteOutcome::Created {
        activity::record(&state, &folder, Some(&current_session.user.id), activity_actions::CREATED_FOLDER, json!({})).await;
    }
    Ok(write_response(&folder, outcome))
}

#[utoipa::path(
    patch,
    path = "/api/v1/nodes/{id}",
    operation_id = "nodes_update",
    tag = "nodes",
    params(("id" = String, Path)),
    request_body = UpdateNodeBody,
    responses((status = 200, body = NodeView))
)]
pub async fn update(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<UpdateNodeBody>,
) -> AppResult<Json<NodeView>> {
    let parent = body.parent_id.as_deref().map(NodeRef::parse).transpose()?;
    let node_changes = NodeChanges {
        name: body.name,
        parent,
        on_conflict: body.on_conflict,
    };
    let before = nodes::find_by_id(&state.database.reader, &node_id).await?;
    let node = changes::update_node(&state.database, &current_session.user, &node_id, node_changes, &state.settings().blocked_file_extensions).await?;
    if let Some(before) = before {
        let actor = Some(current_session.user.id.as_str());
        if before.parent_id != node.parent_id {
            activity::folder_changed(&state, before.parent_id.as_deref(), before.owner_user_id.as_deref());
            activity::record(&state, &node, actor, activity_actions::MOVED, json!({ "from": before.parent_id })).await;
        }
        if before.name != node.name {
            activity::record(&state, &node, actor, activity_actions::RENAMED, json!({ "from": before.name, "to": node.name }))
                .await;
        }
    }
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/nodes/{id}",
    operation_id = "nodes_delete",
    tag = "nodes",
    params(("id" = String, Path), DeleteQuery),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Query(query): Query<DeleteQuery>,
) -> AppResult<StatusCode> {
    let user = &current_session.user;

    if !query.permanent {
        let trashed = trash::move_to_trash(&state.database, user, &node_id).await?;
        activity::record(&state, &trashed, Some(&user.id), activity_actions::TRASHED, json!({})).await;
        return Ok(StatusCode::NO_CONTENT);
    }

    let deleted = trash::delete_permanently(&state.database, &state.blob_store, user, &node_id).await?;
    activity::folder_changed(&state, deleted.parent_id.as_deref(), deleted.owner_user_id.as_deref());
    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action: actions::NODE_DELETED,
            target_kind: Some(target_kinds::NODE),
            target_id: Some(&deleted.id),
            client_ip: Some(client_ip.to_string()),
            details: Some(json!({ "name": deleted.name, "kind": deleted.kind })),
        },
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/restore",
    operation_id = "nodes_restore",
    tag = "nodes",
    params(("id" = String, Path)),
    responses((status = 200, body = NodeView))
)]
pub async fn restore(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<NodeView>> {
    let node = trash::restore(&state.database, &current_session.user, &node_id).await?;
    activity::record(&state, &node, Some(&current_session.user.id), activity_actions::RESTORED, json!({})).await;
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/copy",
    operation_id = "nodes_copy",
    tag = "nodes",
    params(("id" = String, Path)),
    request_body = CopyBody,
    responses((status = 201, body = WriteResponse), (status = 200, body = WriteResponse))
)]
pub async fn copy(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<CopyBody>,
) -> AppResult<(StatusCode, Json<WriteResponse>)> {
    let request = CopyRequest {
        target: NodeRef::parse(&body.parent_id)?,
        name: body.name,
        on_conflict: body.on_conflict,
    };
    let (copied, outcome) = copy::copy_node(&state.database, &current_session.user, &node_id, request, &state.settings().blocked_file_extensions).await?;
    activity::record(&state, &copied, Some(&current_session.user.id), activity_actions::COPIED, json!({ "from": node_id })).await;
    Ok(write_response(&copied, outcome))
}

#[utoipa::path(
    get,
    path = "/api/v1/trash",
    operation_id = "nodes_trash_list",
    tag = "nodes",
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn trash_list(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<NodeView>>> {
    let items = listing::list_trash(&state.database, &current_session.user).await?;
    Ok(Json(items))
}
