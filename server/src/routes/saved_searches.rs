use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::auth::current_session::CurrentSession;
use crate::db::saved_searches::SavedSearch;
use crate::error::AppResult;
use crate::services::saved_searches::{self, SavedSearchInput, SavedSearchRename};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/me/saved-searches",
    operation_id = "saved_searches_list",
    tag = "saved_searches",
    responses((status = 200, body = Vec<SavedSearch>))
)]
pub async fn list(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<Vec<SavedSearch>>> {
    Ok(Json(saved_searches::list(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/me/saved-searches",
    operation_id = "saved_searches_create",
    tag = "saved_searches",
    request_body = SavedSearchInput,
    responses((status = 201, body = SavedSearch))
)]
pub async fn create(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<SavedSearchInput>,
) -> AppResult<(StatusCode, Json<SavedSearch>)> {
    let saved = saved_searches::create(&state.database, &current_session.user, body).await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/me/saved-searches/{search_id}",
    operation_id = "saved_searches_rename",
    tag = "saved_searches",
    params(("search_id" = String, Path)),
    request_body = SavedSearchRename,
    responses((status = 204, description = "Done"))
)]
pub async fn rename(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(search_id): Path<String>,
    Json(body): Json<SavedSearchRename>,
) -> AppResult<StatusCode> {
    saved_searches::rename(&state.database, &current_session.user, &search_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/saved-searches/{search_id}",
    operation_id = "saved_searches_delete",
    tag = "saved_searches",
    params(("search_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(search_id): Path<String>,
) -> AppResult<StatusCode> {
    saved_searches::delete(&state.database, &current_session.user, &search_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
