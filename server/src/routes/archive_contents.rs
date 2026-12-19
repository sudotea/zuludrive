use axum::Json;
use axum::extract::{Path, State};
use axum_extra::extract::cookie::CookieJar;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::files::download;
use crate::services::previews::archive_contents::{self, ArchiveContents};
use crate::services::sharing::public;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/entries",
    operation_id = "archive_contents_owned",
    tag = "archive_contents",
    params(("id" = String, Path)),
    responses((status = 200, body = ArchiveContents))
)]
pub async fn owned(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
) -> AppResult<Json<ArchiveContents>> {
    let target = download::find_target(&state.database, &current_session.user, &file_id, None).await?;
    Ok(Json(archive_contents::list(&state.blob_store, &target.node.name, &target.version).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/files/{file_id}/entries",
    operation_id = "archive_contents_shared",
    tag = "archive_contents",
    params(("token" = String, Path), ("file_id" = String, Path)),
    responses((status = 200, body = ArchiveContents))
)]
pub async fn shared(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path((token, file_id)): Path<(String, String)>,
) -> AppResult<Json<ArchiveContents>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let (file, version) = public::file_version(&state.database, &access, &file_id).await?;
    Ok(Json(archive_contents::list(&state.blob_store, &file.name, &version).await?))
}
