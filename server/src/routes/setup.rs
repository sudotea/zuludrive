use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};

use crate::auth::client_ip::ClientIp;
use crate::auth::session::user_agent_from_headers;
use crate::db::audit::AuditEntry;
use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::routes::session::{SessionResponse, end_previous_session, signed_in_response};
use crate::services::accounts::{self, NewAccount};
use crate::services::audit::{self, actions, target_kinds};
use crate::services::login::start_session;
use crate::state::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SetupStatus {
    needs_setup: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SetupBody {
    email: String,
    #[serde(default)]
    display_name: String,
    password: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/setup",
    operation_id = "setup_status",
    tag = "setup",
    responses((status = 200, body = SetupStatus))
)]
pub async fn status(State(state): State<AppState>) -> AppResult<Json<SetupStatus>> {
    let user_count = users::count(&state.database.reader).await?;
    Ok(Json(SetupStatus {
        needs_setup: user_count == 0,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/setup",
    operation_id = "setup_complete",
    tag = "setup",
    request_body = SetupBody,
    responses((status = 200, body = SessionResponse))
)]
pub async fn complete(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(body): Json<SetupBody>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    let account = NewAccount {
        email: body.email,
        display_name: body.display_name,
        password: body.password,
        is_admin: true,
        quota_bytes: None,
    };

    let admin = accounts::create_first_admin(&state.database, account)
        .await?
        .ok_or_else(|| AppError::Conflict("Setup is already complete".to_string()))?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&admin.id),
            action: actions::SETUP_ADMIN_CREATED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&admin.id),
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;

    end_previous_session(&state, &cookies).await?;
    let user_agent = user_agent_from_headers(&headers);
    let created_session = start_session(&state, &admin, client_ip, user_agent.as_deref()).await?;

    Ok(signed_in_response(&state, cookies, &admin, created_session))
}
