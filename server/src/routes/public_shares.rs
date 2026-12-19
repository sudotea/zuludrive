use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::REFERRER_POLICY;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;

use crate::auth::client_ip::ClientIp;
use crate::auth::session::user_agent_from_headers;
use crate::error::{AppError, AppResult};
use crate::http::disposition::is_safe_inline;
use crate::http::file_response::{archive_response, file_response, parse_id_list};
use crate::models::node::NodeView;
use crate::routes::files::{UploadResponse, declared_length, upload_status};
use crate::services::files::archive;
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::upload::{self, UploadTarget};
use crate::services::activity::{self, actions as activity_actions};
use crate::services::notifications::{self, Notice, kinds_of};
use crate::services::sharing::public::{self, ShareInfo, SharedFolder, Visitor, actions};
use crate::services::sharing::uploader_name::{self, UploaderNameMode};
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct UnlockBody {
    password: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ContentQuery {
    #[serde(default)]
    inline: bool,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ArchiveQuery {
    ids: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UploadQuery {
    folder: String,
    name: String,
    #[serde(default)]
    uploader: Option<String>,
}

pub async fn no_referrer(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}",
    operation_id = "public_shares_info",
    tag = "public_shares",
    params(("token" = String, Path)),
    responses((status = 200, body = ShareInfo))
)]
pub async fn info(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> AppResult<Json<ShareInfo>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let user_agent = user_agent_from_headers(&headers);
    let visitor = Visitor {
        client_ip,
        user_agent: user_agent.as_deref(),
        uploader_name: None,
    };
    public::log_access(&state.database, &access.share, &visitor, actions::OPENED, None).await;
    Ok(Json(public::info(&state.database, &access).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/shares/{token}/unlock",
    operation_id = "public_shares_unlock",
    tag = "public_shares",
    params(("token" = String, Path)),
    request_body = UnlockBody,
    responses((status = 204, description = "Done"))
)]
pub async fn unlock(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
    Json(body): Json<UnlockBody>,
) -> AppResult<(CookieJar, StatusCode)> {
    let user_agent = user_agent_from_headers(&headers);
    let visitor = Visitor {
        client_ip,
        user_agent: user_agent.as_deref(),
        uploader_name: None,
    };
    let cookie = public::unlock(&state, &token, body.password, &visitor).await?;
    Ok((cookies.add(cookie), StatusCode::NO_CONTENT))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/folders/{folder_id}",
    operation_id = "public_shares_folder",
    tag = "public_shares",
    params(("token" = String, Path), ("folder_id" = String, Path)),
    responses((status = 200, body = SharedFolder))
)]
pub async fn folder(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path((token, folder_id)): Path<(String, String)>,
) -> AppResult<Json<SharedFolder>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    Ok(Json(public::folder(&state.database, &access, &folder_id).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/files/{file_id}/content",
    operation_id = "public_shares_content",
    tag = "public_shares",
    params(("token" = String, Path), ("file_id" = String, Path), ContentQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn content(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    request_headers: HeaderMap,
    Path((token, file_id)): Path<(String, String)>,
    Query(query): Query<ContentQuery>,
) -> AppResult<Response> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let (file, version) = public::file_version(&state.database, &access, &file_id).await?;

    let wants_safe_inline =
        query.inline && is_safe_inline(version.mime.as_deref().unwrap_or_default());
    if !access.link_type.allows_download() && !wants_safe_inline {
        return Err(AppError::Forbidden("Downloads are turned off for this link".to_string()));
    }

    if !wants_safe_inline {
        public::count_download(&state, &access, client_ip).await?;
        let user_agent = user_agent_from_headers(&request_headers);
        let visitor = Visitor {
            client_ip,
            user_agent: user_agent.as_deref(),
            uploader_name: None,
        };
        public::log_access(&state.database, &access.share, &visitor, actions::DOWNLOADED, Some(&file.id)).await;
    }

    file_response(&state.blob_store, &file.name, &version, &request_headers, query.inline).await
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/archive",
    operation_id = "public_shares_archive",
    tag = "public_shares",
    params(("token" = String, Path), ArchiveQuery),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn archive(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(query): Query<ArchiveQuery>,
) -> AppResult<Response> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    if !access.link_type.allows_download() {
        return Err(AppError::Forbidden("Downloads are turned off for this link".to_string()));
    }

    let node_ids = parse_id_list(&query.ids);
    archive::check_selection_size(&node_ids)?;
    let mut selected_nodes = Vec::with_capacity(node_ids.len());
    for node_id in &node_ids {
        selected_nodes.push(public::find_in_share(&state.database, &access, node_id).await?);
    }

    public::count_download(&state, &access, client_ip).await?;
    let user_agent = user_agent_from_headers(&headers);
    let visitor = Visitor {
        client_ip,
        user_agent: user_agent.as_deref(),
        uploader_name: None,
    };
    public::log_access(&state.database, &access.share, &visitor, actions::ARCHIVE_DOWNLOADED, None).await;

    let plan = archive::plan_for_nodes(&state.database, &selected_nodes).await?;
    let body = archive::stream_archive(state.blob_store.clone(), plan.entries);
    Ok(archive_response(body, &plan.file_name))
}

#[utoipa::path(
    put,
    path = "/api/v1/public/shares/{token}/files",
    operation_id = "public_shares_upload",
    tag = "public_shares",
    params(("token" = String, Path), UploadQuery),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 201, body = UploadResponse), (status = 200, body = UploadResponse))
)]
pub async fn upload(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(query): Query<UploadQuery>,
    body: Body,
) -> AppResult<(StatusCode, Json<UploadResponse>)> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let location = public::upload_location(&state.database, &access, &query.folder).await?;
    let uploader_mode = UploaderNameMode::parse(&access.share.uploader_name);
    let uploader = uploader_name::clean(uploader_mode, query.uploader.as_deref())?;

    let target = UploadTarget {
        location: &location,
        created_by: &access.share.created_by,
        name: &query.name,
        on_conflict: OnConflict::KeepBoth,
        declared_length: declared_length(&headers),
        max_file_bytes: access.share.max_file_bytes.and_then(|bytes| u64::try_from(bytes).ok()),
        from_public_link: true,
    };
    let (node, outcome) = upload::upload_into(&state, target, body.into_data_stream()).await?;

    let user_agent = user_agent_from_headers(&headers);
    let visitor = Visitor {
        client_ip,
        user_agent: user_agent.as_deref(),
        uploader_name: uploader.as_deref(),
    };
    public::log_access(&state.database, &access.share, &visitor, actions::UPLOADED, Some(&node.id)).await;
    if outcome != WriteOutcome::Skipped {
        let uploaded_by = uploader.as_deref().unwrap_or("Someone");
        activity::record(
            &state,
            &node,
            None,
            activity_actions::UPLOADED_BY_LINK,
            serde_json::json!({ "uploader_name": uploader }),
        )
        .await;
        notifications::notify(
            &state,
            &access.share.created_by,
            Notice {
                kind: kinds_of::LINK_UPLOAD,
                title: format!("New upload to {}", access.root.name),
                body: format!("{uploaded_by} uploaded {} through your share link.", node.name),
                link: Some(folder_link(node.parent_id.as_deref())),
                actor: None,
            },
        )
        .await;
    }

    let response = UploadResponse {
        node: NodeView::from(&node),
        outcome,
    };
    Ok((upload_status(outcome), Json(response)))
}

fn folder_link(folder_id: Option<&str>) -> String {
    folder_id.map_or_else(|| "/".to_string(), |folder_id| format!("/folder/{folder_id}"))
}
