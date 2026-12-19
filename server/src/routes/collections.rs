use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::auth::current_session::CurrentSession;
use crate::clock::now_unix;
use crate::error::AppResult;
use crate::models::node::NodeView;
use crate::models::settings::{AnnouncementLevel, RegistrationMode};
use crate::search::query::SearchQuery;
use crate::search::run::{self as search_run, DEFAULT_PAGE_SIZE, SearchResults, SearchScope};
use crate::search::syntax::{self, SearchClock};
use crate::services::files::collections;
use crate::services::files::photos::{self, PhotoKind, PhotoPage};
use crate::services::branding::{self, AssetVersions};
use crate::services::{passkeys, password_reset, time_zone};
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PhotosQuery {
    cursor: Option<String>,
    #[serde(default)]
    kind: PhotoKind,
    #[serde(default)]
    starred: bool,
}

#[utoipa::path(
    get,
    path = "/api/v1/photos",
    operation_id = "collections_photos",
    tag = "collections",
    params(PhotosQuery),
    responses((status = 200, body = PhotoPage))
)]
pub async fn photos(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Query(query): Query<PhotosQuery>,
) -> AppResult<Json<PhotoPage>> {
    Ok(Json(photos::page(&state.database, &current_session.user, query.kind, query.starred, query.cursor.as_deref()).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/recent",
    operation_id = "collections_recent",
    tag = "collections",
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn recent(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(collections::recent(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/starred",
    operation_id = "collections_starred",
    tag = "collections",
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn starred(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(collections::starred(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/shared",
    operation_id = "collections_shared_with_me",
    tag = "collections",
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn shared_with_me(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(collections::shared_with_me(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/search",
    operation_id = "collections_search",
    tag = "collections",
    params(("q" = Option<String>, Query, description = "Search text, may include filters such as type:pdf")),
    responses((status = 200, body = SearchResults))
)]
pub async fn search(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Query(params): Query<Vec<(String, String)>>,
) -> AppResult<Json<SearchResults>> {
    let now = now_unix();
    let clock = SearchClock {
        now,
        utc_offset_seconds: time_zone::utc_offset_seconds(&state.settings().time_zone, now),
    };
    let mut query = SearchQuery::default();
    let mut offset = 0;
    let mut page_size = DEFAULT_PAGE_SIZE;
    for (key, value) in &params {
        match key.as_str() {
            "q" => syntax::parse_into(&mut query, value, clock),
            "offset" => offset = value.parse().unwrap_or(0),
            "limit" => page_size = value.parse().unwrap_or(DEFAULT_PAGE_SIZE),
            other => {
                syntax::apply(&mut query, other, value, clock);
            }
        }
    }
    let scope = SearchScope {
        include_content: state.settings().content_search_enabled,
        page_size,
        offset,
    };
    Ok(Json(search_run::run(&state.database, &current_session.user, &query, scope).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/opened",
    operation_id = "collections_record_opened",
    tag = "collections",
    params(("id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn record_opened(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<StatusCode> {
    collections::record_opened(&state.database, &current_session.user, &node_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/api/v1/nodes/{id}/star",
    operation_id = "collections_add_star",
    tag = "collections",
    params(("id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn add_star(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<StatusCode> {
    collections::set_starred(&state.database, &current_session.user, &node_id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/nodes/{id}/star",
    operation_id = "collections_remove_star",
    tag = "collections",
    params(("id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn remove_star(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<StatusCode> {
    collections::set_starred(&state.database, &current_session.user, &node_id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/shared-by-me",
    operation_id = "collections_shared_by_me",
    tag = "collections",
    responses((status = 200, body = Vec<NodeView>))
)]
pub async fn shared_by_me(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<NodeView>>> {
    Ok(Json(collections::shared_by_me(&state.database, &current_session.user).await?))
}

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct SiteInfo {
    site_name: String,
    time_zone: String,
    brand_color: String,
    brand_color_for_everyone: bool,
    sign_in_message: String,
    password_login_enabled: bool,
    branding: AssetVersions,
    password_reset_available: bool,
    registration_open: bool,
    passkeys_available: bool,
    office_editing_available: bool,
    webdav_enabled: bool,
    drive_download_allowed: bool,
    people_directory_enabled: bool,
    trash_retention_days: Option<i64>,
    announcement_message: String,
    announcement_level: AnnouncementLevel,
}

#[utoipa::path(
    get,
    path = "/api/v1/site",
    operation_id = "collections_site",
    tag = "collections",
    responses((status = 200, body = SiteInfo))
)]
pub async fn site(State(state): State<AppState>) -> AppResult<Json<SiteInfo>> {
    let settings = state.settings();
    Ok(Json(SiteInfo {
        site_name: settings.site_name,
        time_zone: settings.time_zone,
        brand_color: settings.brand_color,
        brand_color_for_everyone: settings.brand_color_for_everyone,
        sign_in_message: settings.sign_in_message,
        password_login_enabled: settings.password_login_enabled,
        branding: branding::versions(&state.database).await?,
        password_reset_available: password_reset::is_available(&state).await,
        registration_open: settings.registration_mode == RegistrationMode::Open && settings.password_login_enabled,
        passkeys_available: passkeys::is_available(&state),
        office_editing_available: crate::wopi::is_available(&state),
        webdav_enabled: state.config.webdav.enabled,
        drive_download_allowed: settings.allow_drive_download,
        people_directory_enabled: settings.people_directory_enabled,
        trash_retention_days: settings.trash_retention_days,
        announcement_message: settings.announcement_message,
        announcement_level: settings.announcement_level,
    }))
}
