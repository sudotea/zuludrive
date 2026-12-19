use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::db::{groups, nodes};
use crate::error::AppResult;
use crate::models::user::User;
use crate::services::accounts::{self, PersonView};
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::notifications::{self, Notice, kinds_of};
use crate::services::sharing::people::{self, AddGrantRequest, GrantRole, GrantView, Principal};
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PeopleQuery {
    #[serde(default)]
    q: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ChangeRoleBody {
    role: GrantRole,
}

#[utoipa::path(
    get,
    path = "/api/v1/people",
    operation_id = "people_search",
    tag = "people",
    params(PeopleQuery),
    responses((status = 200, body = Vec<PersonView>))
)]
pub async fn search(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Query(query): Query<PeopleQuery>,
) -> AppResult<Json<Vec<PersonView>>> {
    let user = &current_session.user;
    if !state.settings().people_directory_enabled && !user.is_admin {
        return Ok(Json(Vec::new()));
    }
    Ok(Json(accounts::search_people(&state.database, user, &query.q).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/owner",
    operation_id = "people_owner",
    tag = "people",
    params(("id" = String, Path)),
    responses((status = 200, body = Principal))
)]
pub async fn owner(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<Principal>> {
    Ok(Json(people::owner(&state.database, &current_session.user, &node_id).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/nodes/{id}/grants",
    operation_id = "people_list",
    tag = "people",
    params(("id" = String, Path)),
    responses((status = 200, body = Vec<GrantView>))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
) -> AppResult<Json<Vec<GrantView>>> {
    Ok(Json(people::list(&state.database, &current_session.user, &node_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/nodes/{id}/grants",
    operation_id = "people_add",
    tag = "people",
    params(("id" = String, Path)),
    request_body = AddGrantRequest,
    responses((status = 201, body = GrantView))
)]
pub async fn add(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(node_id): Path<String>,
    Json(body): Json<AddGrantRequest>,
) -> AppResult<(StatusCode, Json<GrantView>)> {
    let user = &current_session.user;
    let change = people::add(&state.database, user, &node_id, body).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GRANT_ADDED,
            target_kind: target_kinds::NODE,
            target_id: &change.node_id,
            client_ip,
            details: json!({ "grant_id": change.grant.id, "role": change.grant.role }),
        },
    )
    .await?;

    notify_grantees(&state, user, &change.node_id, &change.grant.principal).await?;
    Ok((StatusCode::CREATED, Json(change.grant)))
}

async fn notify_grantees(state: &AppState, actor: &User, node_id: &str, principal: &Principal) -> AppResult<()> {
    let Some(node) = nodes::find_by_id(&state.database.reader, node_id).await? else {
        return Ok(());
    };
    let recipients = match principal {
        Principal::User { id, .. } => vec![id.clone()],
        Principal::Group { id, .. } => groups::list_members(&state.database.reader, id)
            .await?
            .into_iter()
            .map(|member| member.user_id)
            .collect(),
    };
    let link = if node.is_folder() {
        format!("/folder/{}", node.id)
    } else {
        "/shared".to_string()
    };
    for recipient in recipients {
        notifications::notify(
            state,
            &recipient,
            Notice {
                kind: kinds_of::SHARED_WITH_YOU,
                title: format!("{} shared \"{}\" with you", actor.display_name, node.name),
                body: String::new(),
                link: Some(link.clone()),
                actor: Some(actor),
            },
        )
        .await;
    }
    Ok(())
}

#[utoipa::path(
    patch,
    path = "/api/v1/grants/{grant_id}",
    operation_id = "people_change_role",
    tag = "people",
    params(("grant_id" = String, Path)),
    request_body = ChangeRoleBody,
    responses((status = 200, body = GrantView))
)]
pub async fn change_role(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(grant_id): Path<String>,
    Json(body): Json<ChangeRoleBody>,
) -> AppResult<Json<GrantView>> {
    let user = &current_session.user;
    let change = people::change_role(&state.database, user, &grant_id, body.role).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GRANT_CHANGED,
            target_kind: target_kinds::NODE,
            target_id: &change.node_id,
            client_ip,
            details: json!({ "grant_id": change.grant.id, "role": change.grant.role }),
        },
    )
    .await?;

    Ok(Json(change.grant))
}

#[utoipa::path(
    delete,
    path = "/api/v1/grants/{grant_id}",
    operation_id = "people_remove",
    tag = "people",
    params(("grant_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn remove(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(grant_id): Path<String>,
) -> AppResult<StatusCode> {
    let user = &current_session.user;
    let node_id = people::remove(&state.database, user, &grant_id).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GRANT_REMOVED,
            target_kind: target_kinds::NODE,
            target_id: &node_id,
            client_ip,
            details: json!({ "grant_id": grant_id }),
        },
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}
