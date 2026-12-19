use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::db::audit::AuditEntry;
use crate::error::AppResult;
use crate::services::audit::{self, actions, target_kinds};
use crate::services::sharing::links::{self, CreateLinkRequest, CreatedLink, ShareView};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/shares",
    operation_id = "shares_list",
    tag = "shares",
    params(("id" = String, Path)),
    responses((status = 200, body = Vec<ShareView>))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<Vec<ShareView>>> {
    Ok(Json(links::list(&state.database, &current_session.user, &node_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/shares",
    operation_id = "shares_create",
    tag = "shares",
    params(("id" = String, Path)),
    request_body = CreateLinkRequest,
    responses((status = 201, body = CreatedLink))
)]
pub async fn create(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<CreateLinkRequest>,
) -> AppResult<(StatusCode, Json<CreatedLink>)> {
    let link_type = body.link_type;
    let settings = state.settings();
    let created = links::create(&state.database, &settings, &current_session.user, &node_id, body).await?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&current_session.user.id),
            action: actions::SHARE_CREATED,
            target_kind: Some(target_kinds::NODE),
            target_id: Some(&node_id),
            client_ip: Some(client_ip.to_string()),
            details: Some(json!({
                "share_id": created.share.id,
                "link_type": link_type.as_str(),
                "has_password": created.share.has_password,
                "expires_at": created.share.expires_at,
            })),
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/shares/{share_id}",
    operation_id = "shares_revoke",
    tag = "shares",
    params(("share_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn revoke(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(share_id): Path<String>,
) -> AppResult<StatusCode> {
    let node_id = links::revoke(&state.database, &current_session.user, &share_id).await?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&current_session.user.id),
            action: actions::SHARE_REVOKED,
            target_kind: Some(target_kinds::NODE),
            target_id: Some(&node_id),
            client_ip: Some(client_ip.to_string()),
            details: Some(json!({ "share_id": share_id })),
        },
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/shares/{share_id}/access-log",
    operation_id = "shares_access_log",
    tag = "shares",
    params(("share_id" = String, Path)),
    responses((status = 200, body = Vec<links::AccessLogView>))
)]
pub async fn access_log(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(share_id): Path<String>,
) -> AppResult<Json<Vec<links::AccessLogView>>> {
    Ok(Json(links::access_log(&state.database, &current_session.user, &share_id).await?))
}
