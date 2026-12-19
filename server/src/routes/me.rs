use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::response::Response;
use serde::Serialize;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::http::file_response::archive_response;
use crate::http::set_header;
use crate::models::user::UserProfile;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::profile::account::{self, PasswordChange, ProfileUpdate, SessionView};
use crate::services::profile::avatar;
use crate::services::profile::data_export;
use crate::services::profile::overview::{self, MyLinkView, StorageDetails};
use crate::services::profile::preferences::{self, UserPreferences};
use crate::state::AppState;

const AVATAR_CACHE_CONTROL: &str = "private, max-age=86400";

#[derive(Serialize, utoipa::ToSchema)]
pub struct EndedSessions {
    ended: u64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmptiedTrash {
    deleted: usize,
}

#[utoipa::path(
    get,
    path = "/api/v1/me/storage",
    operation_id = "me_storage",
    tag = "me",
    responses((status = 200, body = StorageDetails))
)]
pub async fn storage(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<StorageDetails>> {
    Ok(Json(overview::storage(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/me",
    operation_id = "me_profile",
    tag = "me",
    responses((status = 200, body = UserProfile))
)]
pub async fn profile(current_session: CurrentSession) -> Json<UserProfile> {
    Json(UserProfile::from(&current_session.user))
}

#[utoipa::path(
    patch,
    path = "/api/v1/me",
    operation_id = "me_update_profile",
    tag = "me",
    request_body = ProfileUpdate,
    responses((status = 200, body = UserProfile))
)]
pub async fn update_profile(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<ProfileUpdate>,
) -> AppResult<Json<UserProfile>> {
    Ok(Json(account::update_profile(&state.database, &current_session.user, body).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/me/password",
    operation_id = "me_change_password",
    tag = "me",
    request_body = PasswordChange,
    responses((status = 200, body = EndedSessions))
)]
pub async fn change_password(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<PasswordChange>,
) -> AppResult<Json<EndedSessions>> {
    let ended = account::change_password(
        &state.database,
        &current_session.user,
        &current_session.session_id,
        body,
    )
    .await?;
    Ok(Json(EndedSessions { ended }))
}

#[utoipa::path(
    get,
    path = "/api/v1/me/sessions",
    operation_id = "me_sessions",
    tag = "me",
    responses((status = 200, body = Vec<SessionView>))
)]
pub async fn sessions(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<Vec<SessionView>>> {
    Ok(Json(
        account::list_sessions(&state.database, &current_session.user, &current_session.session_id).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/sessions/{session_id}",
    operation_id = "me_end_session",
    tag = "me",
    params(("session_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn end_session(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(session_id): Path<String>,
) -> AppResult<StatusCode> {
    account::end_session(&state.database, &current_session.user, &session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/sessions",
    operation_id = "me_end_other_sessions",
    tag = "me",
    responses((status = 200, body = EndedSessions))
)]
pub async fn end_other_sessions(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<EndedSessions>> {
    let ended =
        account::end_other_sessions(&state.database, &current_session.user, &current_session.session_id).await?;
    Ok(Json(EndedSessions { ended }))
}

#[utoipa::path(
    get,
    path = "/api/v1/me/preferences",
    operation_id = "me_get_preferences",
    tag = "me",
    responses((status = 200, body = UserPreferences))
)]
pub async fn get_preferences(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<UserPreferences>> {
    Ok(Json(preferences::load(&state.database, &current_session.user.id).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/me/preferences",
    operation_id = "me_save_preferences",
    tag = "me",
    request_body = UserPreferences,
    responses((status = 200, body = UserPreferences))
)]
pub async fn save_preferences(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Json(body): Json<UserPreferences>,
) -> AppResult<Json<UserPreferences>> {
    Ok(Json(preferences::save(&state.database, &current_session.user.id, &body).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/me/avatar",
    operation_id = "me_upload_avatar",
    tag = "me",
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 200, body = UserProfile))
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    current_session: CurrentSession,
    body: Body,
) -> AppResult<Json<UserProfile>> {
    let profile = avatar::replace(
        &state.database,
        &state.blob_store,
        &current_session.user,
        body.into_data_stream(),
    )
    .await?;
    Ok(Json(profile))
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/avatar",
    operation_id = "me_remove_avatar",
    tag = "me",
    responses((status = 204, description = "Done"))
)]
pub async fn remove_avatar(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<StatusCode> {
    avatar::remove(&state.database, &state.blob_store, &current_session.user).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/users/{user_id}/avatar",
    operation_id = "me_avatar_image",
    tag = "me",
    params(("user_id" = String, Path)),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn avatar_image(
    State(state): State<AppState>,
    _current_session: CurrentSession,
    Path(user_id): Path<String>,
) -> AppResult<Response> {
    let image = avatar::load(&state.database, &state.blob_store, &user_id).await?;
    let mut response = Response::new(Body::from(image.bytes));
    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, image.mime);
    set_header(headers, CACHE_CONTROL, AVATAR_CACHE_CONTROL);
    set_header(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    Ok(response)
}

#[utoipa::path(
    get,
    path = "/api/v1/me/links",
    operation_id = "me_links",
    tag = "me",
    responses((status = 200, body = Vec<MyLinkView>))
)]
pub async fn links(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<Vec<MyLinkView>>> {
    Ok(Json(overview::my_links(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/trash",
    operation_id = "me_empty_trash",
    tag = "me",
    responses((status = 200, body = EmptiedTrash))
)]
pub async fn empty_trash(State(state): State<AppState>, current_session: CurrentSession) -> AppResult<Json<EmptiedTrash>> {
    let deleted = overview::empty_trash(&state.database, &state.blob_store, &current_session.user).await?;
    Ok(Json(EmptiedTrash { deleted }))
}

#[utoipa::path(
    get,
    path = "/api/v1/me/data-export",
    operation_id = "me_data_export",
    tag = "me",
    responses((status = 200, description = "Personal data as a zip file", content_type = "application/zip"))
)]
pub async fn data_export(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
) -> AppResult<Response> {
    let user = &current_session.user;
    let body = data_export::export(&state.database, user).await?;
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::PERSONAL_DATA_EXPORTED,
            target_kind: target_kinds::USER,
            target_id: &user.id,
            client_ip,
            details: serde_json::json!({}),
        },
    )
    .await?;
    Ok(archive_response(body, data_export::EXPORT_FILE_NAME))
}
