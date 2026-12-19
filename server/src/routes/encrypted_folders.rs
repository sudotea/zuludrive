use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::models::node::NodeView;
use crate::services::activity;
use crate::services::files::encryption::{self, ChangeFolderKey, CreateEncryptedFolder, FolderKeyView};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/api/v1/encrypted-folders",
    operation_id = "encrypted_folders_create",
    tag = "encrypted_folders",
    request_body = CreateEncryptedFolder,
    responses((status = 201, body = NodeView))
)]
pub async fn create(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<CreateEncryptedFolder>,
) -> AppResult<(StatusCode, Json<NodeView>)> {
    let folder = encryption::create(&state.database, &current_session.user, body).await?;
    activity::folder_changed(&state, folder.parent_id.as_deref(), folder.owner_user_id.as_deref());
    Ok((StatusCode::CREATED, Json(NodeView::from(&folder))))
}

#[utoipa::path(
    get,
    path = "/api/v1/encrypted-folders/{id}/key",
    operation_id = "encrypted_folders_key",
    tag = "encrypted_folders",
    params(("id" = String, Path)),
    responses((status = 200, body = FolderKeyView))
)]
pub async fn key(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(folder_id): Path<String>,
) -> AppResult<Json<FolderKeyView>> {
    Ok(Json(encryption::key(&state.database, &current_session.user, &folder_id).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/encrypted-folders/{id}/key",
    operation_id = "encrypted_folders_change_key",
    tag = "encrypted_folders",
    params(("id" = String, Path)),
    request_body = ChangeFolderKey,
    responses((status = 204, description = "Done"))
)]
pub async fn change_key(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(folder_id): Path<String>,
    Json(body): Json<ChangeFolderKey>,
) -> AppResult<StatusCode> {
    encryption::change_key(&state.database, &current_session.user, &folder_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
