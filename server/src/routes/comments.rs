use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::comments::{self, CommentEdit, CommentList, CommentView, NewCommentInput, ResolveInput};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/comments",
    operation_id = "comments_list",
    tag = "comments",
    params(("id" = String, Path)),
    responses((status = 200, body = CommentList))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<CommentList>> {
    Ok(Json(comments::list(&state, &current_session.user, &node_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/comments",
    operation_id = "comments_add",
    tag = "comments",
    params(("id" = String, Path)),
    request_body = NewCommentInput,
    responses((status = 201, body = CommentView))
)]
pub async fn add(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<NewCommentInput>,
) -> AppResult<(StatusCode, Json<CommentView>)> {
    let comment = comments::add(&state, &current_session.user, &node_id, body).await?;
    Ok((StatusCode::CREATED, Json(comment)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/comments/{comment_id}",
    operation_id = "comments_edit",
    tag = "comments",
    params(("comment_id" = String, Path)),
    request_body = CommentEdit,
    responses((status = 204, description = "Done"))
)]
pub async fn edit(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(comment_id): Path<String>,
    Json(body): Json<CommentEdit>,
) -> AppResult<StatusCode> {
    comments::edit(&state, &current_session.user, &comment_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/comments/{comment_id}",
    operation_id = "comments_delete",
    tag = "comments",
    params(("comment_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(comment_id): Path<String>,
) -> AppResult<StatusCode> {
    comments::delete(&state, &current_session.user, &comment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/api/v1/comments/{comment_id}/resolved",
    operation_id = "comments_resolve",
    tag = "comments",
    params(("comment_id" = String, Path)),
    request_body = ResolveInput,
    responses((status = 204, description = "Done"))
)]
pub async fn resolve(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(comment_id): Path<String>,
    Json(body): Json<ResolveInput>,
) -> AppResult<StatusCode> {
    comments::resolve(&state, &current_session.user, &comment_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
