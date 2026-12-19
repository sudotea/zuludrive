use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, ETAG, IF_NONE_MATCH, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::{AppError, AppResult};
use crate::http::set_header;
use crate::routes::admin::record;
use crate::services::branding::{self, BrandingAsset};
use crate::state::AppState;

const ASSET_CACHE_CONTROL: &str = "public, max-age=3600, must-revalidate";
const ASSET_UPDATED: &str = "admin.branding_image_updated";
const ASSET_REMOVED: &str = "admin.branding_image_removed";
const TARGET_KIND: &str = "branding";

fn parse_asset(value: &str) -> AppResult<BrandingAsset> {
    BrandingAsset::parse(value).ok_or(AppError::NotFound)
}

#[utoipa::path(
    get,
    path = "/api/v1/branding/{asset}",
    operation_id = "branding_asset",
    tag = "branding",
    params(("asset" = String, Path)),
    responses((status = 200, description = "File content", content_type = "application/octet-stream"))
)]
pub async fn asset(
    State(state): State<AppState>,
    request_headers: HeaderMap,
    Path(asset_name): Path<String>,
) -> AppResult<Response> {
    let asset = parse_asset(&asset_name)?;
    let stored = branding::load(&state.database, asset).await?;
    let etag = format!("\"{}-{}\"", asset.as_str(), stored.updated_at);

    let is_unchanged = request_headers
        .get(IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == etag);
    let mut response = if is_unchanged {
        let mut not_modified = Response::new(Body::empty());
        *not_modified.status_mut() = StatusCode::NOT_MODIFIED;
        not_modified
    } else {
        Response::new(Body::from(stored.bytes))
    };

    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, &stored.mime);
    set_header(headers, CACHE_CONTROL, ASSET_CACHE_CONTROL);
    set_header(headers, ETAG, &etag);
    set_header(headers, X_CONTENT_TYPE_OPTIONS, "nosniff");
    set_header(headers, CONTENT_SECURITY_POLICY, "sandbox");
    Ok(response)
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/branding/{asset}",
    operation_id = "branding_upload_asset",
    tag = "branding",
    params(("asset" = String, Path)),
    request_body(content = String, description = "Raw bytes", content_type = "application/octet-stream"),
    responses((status = 204, description = "Done"))
)]
pub async fn upload_asset(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(asset_name): Path<String>,
    body: Body,
) -> AppResult<StatusCode> {
    let asset = parse_asset(&asset_name)?;
    branding::replace(&state.database, asset, body.into_data_stream()).await?;
    record(
        &state,
        &admin.user.id,
        ASSET_UPDATED,
        TARGET_KIND,
        asset.as_str(),
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/branding/{asset}",
    operation_id = "branding_remove_asset",
    tag = "branding",
    params(("asset" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn remove_asset(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(asset_name): Path<String>,
) -> AppResult<StatusCode> {
    let asset = parse_asset(&asset_name)?;
    branding::remove(&state.database, asset).await?;
    record(
        &state,
        &admin.user.id,
        ASSET_REMOVED,
        TARGET_KIND,
        asset.as_str(),
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
