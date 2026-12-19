use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::error::AppResult;
use crate::services::accounts::normalize_email;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::groups::{self, GroupChanges, GroupView, MemberRole, MemberView};
use crate::services::notifications::{self, Notice, kinds_of};
use crate::state::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct GroupNameBody {
    name: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AddMemberBody {
    email: String,
    #[serde(default = "default_member_role")]
    role: MemberRole,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct MemberRoleBody {
    role: MemberRole,
}

fn default_member_role() -> MemberRole {
    MemberRole::Member
}

#[utoipa::path(
    get,
    path = "/api/v1/groups",
    operation_id = "groups_list",
    tag = "groups",
    responses((status = 200, body = Vec<GroupView>))
)]
pub async fn list(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<Vec<GroupView>>> {
    Ok(Json(groups::list_mine(&state.database, &current_session.user).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/groups",
    operation_id = "groups_create",
    tag = "groups",
    request_body = GroupNameBody,
    responses((status = 201, body = GroupView))
)]
pub async fn create(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Json(body): Json<GroupNameBody>,
) -> AppResult<(StatusCode, Json<GroupView>)> {
    let user = &current_session.user;
    let settings = state.settings();
    let group = groups::create(&state.database, &settings, user, &body.name).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GROUP_CREATED,
            target_kind: target_kinds::GROUP,
            target_id: &group.id,
            client_ip,
            details: json!({ "name": group.name }),
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(group)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/groups/{group_id}",
    operation_id = "groups_update",
    tag = "groups",
    params(("group_id" = String, Path)),
    request_body = GroupChanges,
    responses((status = 200, body = GroupView))
)]
pub async fn update(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
    Json(body): Json<GroupChanges>,
) -> AppResult<Json<GroupView>> {
    Ok(Json(groups::update(&state.database, &current_session.user, &group_id, body).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/groups/{group_id}",
    operation_id = "groups_delete",
    tag = "groups",
    params(("group_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
) -> AppResult<StatusCode> {
    let user = &current_session.user;
    groups::delete(&state.database, user, &group_id).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::GROUP_DELETED,
            target_kind: target_kinds::GROUP,
            target_id: &group_id,
            client_ip,
            details: json!({}),
        },
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/groups/{group_id}/members",
    operation_id = "groups_members",
    tag = "groups",
    params(("group_id" = String, Path)),
    responses((status = 200, body = Vec<MemberView>))
)]
pub async fn members(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
) -> AppResult<Json<Vec<MemberView>>> {
    Ok(Json(groups::members(&state.database, &current_session.user, &group_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/groups/{group_id}/members",
    operation_id = "groups_add_member",
    tag = "groups",
    params(("group_id" = String, Path)),
    request_body = AddMemberBody,
    responses((status = 200, body = Vec<MemberView>))
)]
pub async fn add_member(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(group_id): Path<String>,
    Json(body): Json<AddMemberBody>,
) -> AppResult<Json<Vec<MemberView>>> {
    let user = &current_session.user;
    let members = groups::add_member(&state.database, user, &group_id, &body.email, body.role).await?;
    record_member_change(&state, &user.id, &group_id, client_ip, "added").await?;
    let added_email = normalize_email(&body.email);
    if let Some(added) = members.iter().find(|member| member.email == added_email) {
        let group_name = groups::list_mine(&state.database, user)
            .await?
            .into_iter()
            .find(|group| group.id == group_id)
            .map(|group| group.name)
            .unwrap_or_default();
        notifications::notify(
            &state,
            &added.user_id,
            Notice {
                kind: kinds_of::ADDED_TO_GROUP,
                title: format!("{} added you to {group_name}", user.display_name),
                body: String::new(),
                link: Some("/groups".to_string()),
                actor: Some(user),
            },
        )
        .await;
    }
    Ok(Json(members))
}

#[utoipa::path(
    patch,
    path = "/api/v1/groups/{group_id}/members/{member_id}",
    operation_id = "groups_set_member_role",
    tag = "groups",
    params(("group_id" = String, Path), ("member_id" = String, Path)),
    request_body = MemberRoleBody,
    responses((status = 200, body = Vec<MemberView>))
)]
pub async fn set_member_role(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path((group_id, member_id)): Path<(String, String)>,
    Json(body): Json<MemberRoleBody>,
) -> AppResult<Json<Vec<MemberView>>> {
    let user = &current_session.user;
    let members = groups::set_member_role(&state.database, user, &group_id, &member_id, body.role).await?;
    record_member_change(&state, &user.id, &group_id, client_ip, "role_changed").await?;
    Ok(Json(members))
}

#[utoipa::path(
    delete,
    path = "/api/v1/groups/{group_id}/members/{member_id}",
    operation_id = "groups_remove_member",
    tag = "groups",
    params(("group_id" = String, Path), ("member_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn remove_member(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path((group_id, member_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    let user = &current_session.user;
    groups::remove_member(&state.database, user, &group_id, &member_id).await?;
    record_member_change(&state, &user.id, &group_id, client_ip, "removed").await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn record_member_change(
    state: &AppState,
    actor_user_id: &str,
    group_id: &str,
    client_ip: std::net::IpAddr,
    change: &str,
) -> AppResult<()> {
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id,
            action: actions::GROUP_MEMBERS_CHANGED,
            target_kind: target_kinds::GROUP,
            target_id: group_id,
            client_ip,
            details: json!({ "change": change }),
        },
    )
    .await?;
    Ok(())
}
