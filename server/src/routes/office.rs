use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::state::AppState;
use crate::models::node::NodeView;
use crate::services::files::blank_documents::{self, NewBlankDocument};
use crate::wopi::{self, OfficeMode, OfficeSession};

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct OfficeSessionQuery {
    #[serde(default)]
    mode: OfficeMode,
}

#[utoipa::path(
    post,
    path = "/api/v1/files/{id}/office-session",
    operation_id = "office_start_session",
    tag = "office",
    params(("id" = String, Path), OfficeSessionQuery),
    responses((status = 200, body = OfficeSession))
)]
pub async fn start_session(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    Query(query): Query<OfficeSessionQuery>,
) -> AppResult<Json<OfficeSession>> {
    Ok(Json(wopi::start_session(&state, &current_session.user, &file_id, query.mode).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/files/blank",
    operation_id = "office_create_blank",
    tag = "office",
    request_body = NewBlankDocument,
    responses((status = 201, body = NodeView))
)]
pub async fn create_blank(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<NewBlankDocument>,
) -> AppResult<(StatusCode, Json<NodeView>)> {
    let node = blank_documents::create(&state, &current_session.user, body).await?;
    Ok((StatusCode::CREATED, Json(NodeView::from(&node))))
}
