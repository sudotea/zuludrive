use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::session::user_agent_from_headers;
use crate::error::AppResult;
use crate::http::file_response::file_response;
use crate::models::node::NodeView;
use crate::routes::files::expected_version_id;
use crate::services::activity::{self, actions as activity_actions};
use crate::services::comments::guest::{self, GuestCommentInput};
use crate::services::comments::{CommentList, CommentView, ResolveInput};
use crate::services::sharing::public::{self, Visitor, actions};
use crate::services::sharing::shared_editing;
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct GuestQuery {
    name: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/text",
    operation_id = "public_shares_text",
    tag = "public_shares",
    params(("token" = String, Path)),
    responses((status = 200, description = "The shared file as text", content_type = "text/plain"))
)]
pub async fn text(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> AppResult<Response> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let (file, version) = shared_editing::text_version(&state, &access).await?;
    let mut response = file_response(&state.blob_store, &file.name, &version, &headers, false).await?;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    Ok(response)
}

#[utoipa::path(
    put,
    path = "/api/v1/public/shares/{token}/text",
    operation_id = "public_shares_save_text",
    tag = "public_shares",
    params(("token" = String, Path), GuestQuery),
    request_body(content = String, description = "The new text", content_type = "text/plain"),
    responses((status = 200, body = NodeView))
)]
pub async fn save_text(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(query): Query<GuestQuery>,
    body: Body,
) -> AppResult<Json<NodeView>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let guest_name = guest::clean_guest_name(&query.name)?;
    let expected_version = expected_version_id(&headers);
    let node = shared_editing::save_text(&state, &access, expected_version.as_deref(), body.into_data_stream()).await?;
    let details = json!({ "editor": true, "guest_name": guest_name });
    activity::record(&state, &node, None, activity_actions::UPLOADED_NEW_VERSION, details).await;
    Ok(Json(NodeView::from(&node)))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/comments",
    operation_id = "public_shares_comments",
    tag = "public_shares",
    params(("token" = String, Path)),
    responses((status = 200, body = CommentList))
)]
pub async fn comments(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path(token): Path<String>,
) -> AppResult<Json<CommentList>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    Ok(Json(guest::list(&state, &access).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/shares/{token}/comments",
    operation_id = "public_shares_add_comment",
    tag = "public_shares",
    params(("token" = String, Path)),
    request_body = GuestCommentInput,
    responses((status = 201, body = CommentView))
)]
pub async fn add_comment(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(token): Path<String>,
    Json(body): Json<GuestCommentInput>,
) -> AppResult<(StatusCode, Json<CommentView>)> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let guest_name = guest::clean_guest_name(&body.guest_name)?;
    let comment = guest::add(&state, &access, &guest_name, body).await?;

    let user_agent = user_agent_from_headers(&headers);
    let visitor = Visitor {
        client_ip,
        user_agent: user_agent.as_deref(),
        uploader_name: Some(&guest_name),
    };
    public::log_access(&state.database, &access.share, &visitor, actions::COMMENTED, Some(&access.root.id)).await;
    Ok((StatusCode::CREATED, Json(comment)))
}

#[utoipa::path(
    put,
    path = "/api/v1/public/shares/{token}/comments/{comment_id}/resolved",
    operation_id = "public_shares_resolve_comment",
    tag = "public_shares",
    params(("token" = String, Path), ("comment_id" = String, Path)),
    request_body = ResolveInput,
    responses((status = 204, description = "Done"))
)]
pub async fn resolve_comment(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path((token, comment_id)): Path<(String, String)>,
    Json(body): Json<ResolveInput>,
) -> AppResult<StatusCode> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    guest::resolve(&state, &access, &comment_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
