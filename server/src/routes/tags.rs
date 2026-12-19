use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::current_session::CurrentSession;
use crate::db::tags::TagSummary;
use crate::error::AppResult;
use crate::models::node::{NodeView, TagView};
use crate::services::files::tags::{self, NewTag, TagChanges};
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ItemTagsBody {
    tag_ids: Vec<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct FolderColorBody {
    color: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/tags",
    operation_id = "tags_list",
    tag = "tags",
    responses((status = 200, body = Vec<TagSummary>))
)]
pub async fn list(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<Vec<TagSummary>>> {
    Ok(Json(tags::list(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/tags",
    operation_id = "tags_create",
    tag = "tags",
    request_body = NewTag,
    responses((status = 201, body = TagView))
)]
pub async fn create(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<NewTag>,
) -> AppResult<(StatusCode, Json<TagView>)> {
    let tag = tags::create(&state.database, &current_session.user, body).await?;
    Ok((StatusCode::CREATED, Json(tag)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/tags/{tag_id}",
    operation_id = "tags_update",
    tag = "tags",
    params(("tag_id" = String, Path)),
    request_body = TagChanges,
    responses((status = 200, body = TagView))
)]
pub async fn update(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(tag_id): Path<String>,
    Json(body): Json<TagChanges>,
) -> AppResult<Json<TagView>> {
    Ok(Json(tags::update(&state.database, &current_session.user, &tag_id, body).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/tags/{tag_id}",
    operation_id = "tags_delete",
    tag = "tags",
    params(("tag_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(tag_id): Path<String>,
) -> AppResult<StatusCode> {
    tags::delete(&state.database, &current_session.user, &tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/tags/{tag_id}/items",
    operation_id = "tags_items",
    tag = "tags",
    params(("tag_id" = String, Path)),
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn items(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(tag_id): Path<String>,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(tags::items_with_tag(&state.database, &current_session.user, &tag_id).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/nodes/{id}/tags",
    operation_id = "tags_set_item_tags",
    tag = "tags",
    params(("id" = String, Path)),
    request_body = ItemTagsBody,
    responses((status = 204, description = "Done"))
)]
pub async fn set_item_tags(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<ItemTagsBody>,
) -> AppResult<StatusCode> {
    tags::set_item_tags(&state.database, &current_session.user, &node_id, body.tag_ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/api/v1/nodes/{id}/color",
    operation_id = "tags_set_folder_color",
    tag = "tags",
    params(("id" = String, Path)),
    request_body = FolderColorBody,
    responses((status = 204, description = "Done"))
)]
pub async fn set_folder_color(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<FolderColorBody>,
) -> AppResult<StatusCode> {
    tags::set_folder_color(&state.database, &current_session.user, &node_id, body.color).await?;
    Ok(StatusCode::NO_CONTENT)
}
