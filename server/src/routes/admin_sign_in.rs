use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::routes::admin::record;
use crate::services::oidc::managed::{self, ProviderInput, ProviderList};
use crate::state::AppState;

const PROVIDER_ADDED: &str = "admin.sign_in_provider_added";
const PROVIDER_UPDATED: &str = "admin.sign_in_provider_updated";
const PROVIDER_REMOVED: &str = "admin.sign_in_provider_removed";
const TARGET_KIND: &str = "sign_in_provider";

#[utoipa::path(
    get,
    path = "/api/v1/admin/sign-in-providers",
    operation_id = "admin_sign_in_list_providers",
    tag = "admin_sign_in",
    responses((status = 200, body = ProviderList))
)]
pub async fn list_providers(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<ProviderList>> {
    Ok(Json(managed::list(&state).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/sign-in-providers",
    operation_id = "admin_sign_in_create_provider",
    tag = "admin_sign_in",
    request_body = ProviderInput,
    responses((status = 200, body = ProviderList))
)]
pub async fn create_provider(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<ProviderInput>,
) -> AppResult<Json<ProviderList>> {
    managed::create(&state, &body).await?;
    let provider_id = body.id.trim().to_lowercase();
    record(
        &state,
        &admin.user.id,
        PROVIDER_ADDED,
        TARGET_KIND,
        &provider_id,
        client_ip,
        json!({ "display_name": body.display_name, "issuer_url": body.issuer_url }),
    )
    .await?;
    Ok(Json(managed::list(&state).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/sign-in-providers/{provider_id}",
    operation_id = "admin_sign_in_update_provider",
    tag = "admin_sign_in",
    params(("provider_id" = String, Path)),
    request_body = ProviderInput,
    responses((status = 200, body = ProviderList))
)]
pub async fn update_provider(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(provider_id): Path<String>,
    Json(body): Json<ProviderInput>,
) -> AppResult<Json<ProviderList>> {
    managed::update(&state, &provider_id, &body).await?;
    record(
        &state,
        &admin.user.id,
        PROVIDER_UPDATED,
        TARGET_KIND,
        &provider_id,
        client_ip,
        json!({
            "display_name": body.display_name,
            "enabled": body.enabled,
            "auto_create_accounts": body.auto_create_accounts,
            "secret_changed": body.client_secret.as_deref().is_some_and(|secret| !secret.trim().is_empty()),
        }),
    )
    .await?;
    Ok(Json(managed::list(&state).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/sign-in-providers/{provider_id}",
    operation_id = "admin_sign_in_delete_provider",
    tag = "admin_sign_in",
    params(("provider_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete_provider(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(provider_id): Path<String>,
) -> AppResult<StatusCode> {
    managed::delete(&state, &provider_id).await?;
    record(&state, &admin.user.id, PROVIDER_REMOVED, TARGET_KIND, &provider_id, client_ip, json!({})).await?;
    Ok(StatusCode::NO_CONTENT)
}
