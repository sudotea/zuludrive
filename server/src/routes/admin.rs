use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;

use crate::auth::admin_session::AdminSession;
use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::models::settings::ServerSettings;
use crate::db::mail_log::{self, MailLogEntry};
use crate::services::admin::about::{self, About};
use crate::services::admin::audit_log::{self, AuditPage, AuditQuery};
use crate::services::admin::maintenance::{self, BackupEntry, BackupResult, FsckSummary};
use crate::services::admin::performance::{self, Performance, PerformanceRange};
use crate::services::admin::quotas::{self, ApplyDefaultQuotaRequest, ApplyDefaultQuotaResult};
use crate::services::admin::groups::{self, AdminGroupView};
use crate::services::admin::overview::{self, Overview};
use crate::services::admin::users::{self, AdminUserView, CreateUserRequest, UpdateUserRequest};
use crate::services::audit::{self, ActionRecord, target_kinds};
use crate::services::previews::sweeper;
use crate::services::mail::sender::{self, kinds};
use crate::services::mail::settings::{self as mail_settings, MailStatus};
use crate::services::mail::templates::{self, Branding, MailPreview};
use crate::services::settings;
use crate::state::AppState;

mod admin_actions {
    pub const USER_CREATED: &str = "admin.user_created";
    pub const USER_UPDATED: &str = "admin.user_updated";
    pub const USER_PASSWORD_SET: &str = "admin.user_password_set";
    pub const USER_PASSWORD_RESET: &str = "admin.user_password_reset";
    pub const USER_SIGNED_OUT: &str = "admin.user_signed_out";
    pub const USER_DELETED: &str = "admin.user_deleted";
    pub const GROUP_QUOTA_SET: &str = "admin.group_quota_set";
    pub const DEFAULT_QUOTA_APPLIED: &str = "admin.default_quota_applied";
    pub const GROUP_DELETED: &str = "admin.group_deleted";
    pub const SETTINGS_CHANGED: &str = "admin.settings_changed";
    pub const PREVIEWS_CLEARED: &str = "admin.previews_cleared";
    pub const STORAGE_CHECKED: &str = "admin.storage_checked";
    pub const BACKUP_CREATED: &str = "admin.backup_created";
    pub const SEARCH_INDEX_REBUILT: &str = "admin.search_index_rebuilt";
    pub const SETTINGS_TARGET_ID: &str = "server";
    pub const SETTINGS_TARGET_KIND: &str = "settings";
}

const MAIL_LOG_PAGE_SIZE: i64 = 100;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PerformanceQuery {
    #[serde(default)]
    range: PerformanceRange,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct FsckBody {
    #[serde(default)]
    repair: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct TestMailBody {
    to: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct MailLogQuery {
    status: Option<String>,
    before: Option<i64>,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UserListQuery {
    q: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PasswordBody {
    password: String,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct TemporaryPassword {
    temporary_password: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DeleteUserQuery {
    transfer_to: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct GroupQuotaBody {
    quota_bytes: Option<i64>,
}

pub(super) async fn record(
    state: &AppState,
    actor_user_id: &str,
    action: &str,
    target_kind: &str,
    target_id: &str,
    client_ip: std::net::IpAddr,
    details: serde_json::Value,
) -> AppResult<()> {
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id,
            action,
            target_kind,
            target_id,
            client_ip,
            details,
        },
    )
    .await?;
    Ok(())
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/overview",
    operation_id = "admin_overview",
    tag = "admin",
    responses((status = 200, body = Overview))
)]
pub async fn overview(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<Overview>> {
    Ok(Json(overview::load(&state).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/users",
    operation_id = "admin_list_users",
    tag = "admin",
    params(UserListQuery),
    responses((status = 200, body = Vec<AdminUserView>))
)]
pub async fn list_users(
    State(state): State<AppState>,
    _admin: AdminSession,
    Query(query): Query<UserListQuery>,
) -> AppResult<Json<Vec<AdminUserView>>> {
    Ok(Json(users::list(&state.database, query.q.as_deref()).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/users",
    operation_id = "admin_create_user",
    tag = "admin",
    request_body = CreateUserRequest,
    responses((status = 201, body = AdminUserView))
)]
pub async fn create_user(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<CreateUserRequest>,
) -> AppResult<(StatusCode, Json<AdminUserView>)> {
    let created = users::create(&state.database, &state.settings(), body).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_CREATED,
        target_kinds::USER,
        &created.id,
        client_ip,
        json!({ "email": created.email, "is_admin": created.is_admin }),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/users/{user_id}",
    operation_id = "admin_update_user",
    tag = "admin",
    params(("user_id" = String, Path)),
    request_body = UpdateUserRequest,
    responses((status = 200, body = AdminUserView))
)]
pub async fn update_user(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(user_id): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> AppResult<Json<AdminUserView>> {
    let updated = users::update(&state.database, &admin.user, &user_id, body).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_UPDATED,
        target_kinds::USER,
        &updated.id,
        client_ip,
        json!({
            "is_admin": updated.is_admin,
            "is_disabled": updated.is_disabled,
            "quota_bytes": updated.quota_bytes
        }),
    )
    .await?;
    Ok(Json(updated))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/users/{user_id}/password",
    operation_id = "admin_set_password",
    tag = "admin",
    params(("user_id" = String, Path)),
    request_body = PasswordBody,
    responses((status = 204, description = "Done"))
)]
pub async fn set_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(user_id): Path<String>,
    Json(body): Json<PasswordBody>,
) -> AppResult<StatusCode> {
    users::set_password(&state.database, &user_id, body.password).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_PASSWORD_SET,
        target_kinds::USER,
        &user_id,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/users/{user_id}",
    operation_id = "admin_delete_user",
    tag = "admin",
    params(("user_id" = String, Path), DeleteUserQuery),
    responses((status = 204, description = "Done"))
)]
pub async fn delete_user(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(user_id): Path<String>,
    Query(query): Query<DeleteUserQuery>,
) -> AppResult<StatusCode> {
    let transfer_to = query.transfer_to.as_deref().filter(|value| !value.is_empty());
    let deleted = users::delete(&state.database, &state.blob_store, &admin.user, &user_id, transfer_to).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_DELETED,
        target_kinds::USER,
        &deleted.id,
        client_ip,
        json!({ "email": deleted.email, "transferred_to": transfer_to }),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/groups",
    operation_id = "admin_list_groups",
    tag = "admin",
    responses((status = 200, body = Vec<AdminGroupView>))
)]
pub async fn list_groups(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<Vec<AdminGroupView>>> {
    Ok(Json(groups::list(&state.database).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/groups/{group_id}/quota",
    operation_id = "admin_set_group_quota",
    tag = "admin",
    params(("group_id" = String, Path)),
    request_body = GroupQuotaBody,
    responses((status = 204, description = "Done"))
)]
pub async fn set_group_quota(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(group_id): Path<String>,
    Json(body): Json<GroupQuotaBody>,
) -> AppResult<StatusCode> {
    groups::set_quota(&state.database, &group_id, body.quota_bytes).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::GROUP_QUOTA_SET,
        target_kinds::GROUP,
        &group_id,
        client_ip,
        json!({ "quota_bytes": body.quota_bytes }),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/quotas/apply-default",
    operation_id = "admin_apply_default_quota",
    tag = "admin",
    request_body = ApplyDefaultQuotaRequest,
    responses((status = 200, body = ApplyDefaultQuotaResult))
)]
pub async fn apply_default_quota(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<ApplyDefaultQuotaRequest>,
) -> AppResult<Json<ApplyDefaultQuotaResult>> {
    let result = quotas::apply_default(&state.database, &state.settings(), &body).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::DEFAULT_QUOTA_APPLIED,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        json!({
            "target": body.target,
            "include_existing_limits": body.include_existing_limits,
            "quota_bytes": result.quota_bytes,
            "updated": result.updated,
        }),
    )
    .await?;
    Ok(Json(result))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/previews/clear",
    operation_id = "admin_clear_previews",
    tag = "admin",
    responses((status = 202, description = "Done"))
)]
pub async fn clear_previews(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
) -> AppResult<StatusCode> {
    sweeper::spawn_clear_all(state.database.clone(), state.blob_store.clone());
    record(
        &state,
        &admin.user.id,
        admin_actions::PREVIEWS_CLEARED,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/users/{user_id}/temporary-password",
    operation_id = "admin_reset_password",
    tag = "admin",
    params(("user_id" = String, Path)),
    responses((status = 200, body = TemporaryPassword))
)]
pub async fn reset_password(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(user_id): Path<String>,
) -> AppResult<Json<TemporaryPassword>> {
    let temporary_password = users::reset_to_temporary_password(&state.database, &user_id).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_PASSWORD_RESET,
        target_kinds::USER,
        &user_id,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(Json(TemporaryPassword { temporary_password }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/users/{user_id}/sessions",
    operation_id = "admin_sign_out_user",
    tag = "admin",
    params(("user_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn sign_out_user(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(user_id): Path<String>,
) -> AppResult<StatusCode> {
    users::sign_out_everywhere(&state.database, &user_id).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::USER_SIGNED_OUT,
        target_kinds::USER,
        &user_id,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/mail",
    operation_id = "admin_mail_status",
    tag = "admin",
    responses((status = 200, body = MailStatus))
)]
pub async fn mail_status(State(state): State<AppState>, _admin: AdminSession) -> Json<MailStatus> {
    Json(mail_settings::status(&state))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/mail/test",
    operation_id = "admin_send_test_mail",
    tag = "admin",
    request_body = TestMailBody,
    responses((status = 204, description = "Done"))
)]
pub async fn send_test_mail(
    State(state): State<AppState>,
    AdminSession(admin): AdminSession,
    Json(body): Json<TestMailBody>,
) -> AppResult<StatusCode> {
    let branding = Branding::from_settings(&state.settings());
    let mail = templates::test_message(&branding, &admin.user.display_name)?;
    sender::send(&state, body.to.trim(), kinds::TEST, mail).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/mail/previews",
    operation_id = "admin_mail_previews",
    tag = "admin",
    responses((status = 200, body = Vec<MailPreview>))
)]
pub async fn mail_previews(
    State(state): State<AppState>,
    AdminSession(admin): AdminSession,
) -> AppResult<Json<Vec<MailPreview>>> {
    let branding = Branding::from_settings(&state.settings());
    let public_url = state.config.public_url.clone().unwrap_or_else(|| "https://drive.example.com".to_string());
    Ok(Json(templates::previews(&branding, &admin.user.display_name, &public_url)?))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/maintenance/fsck",
    operation_id = "admin_check_storage",
    tag = "admin",
    request_body = FsckBody,
    responses((status = 200, body = FsckSummary))
)]
pub async fn check_storage(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<FsckBody>,
) -> AppResult<Json<FsckSummary>> {
    let summary = maintenance::check_storage(&state, body.repair).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::STORAGE_CHECKED,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        json!({ "repair": body.repair, "removed": summary.removed_unused_count, "missing": summary.missing_count }),
    )
    .await?;
    Ok(Json(summary))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/maintenance/backups",
    operation_id = "admin_create_backup",
    tag = "admin",
    responses((status = 200, body = BackupResult))
)]
pub async fn create_backup(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
) -> AppResult<Json<BackupResult>> {
    let result = maintenance::back_up_now(&state).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::BACKUP_CREATED,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        json!({ "directory": result.directory }),
    )
    .await?;
    Ok(Json(result))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/groups/{group_id}",
    operation_id = "admin_delete_group",
    tag = "admin",
    params(("group_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn delete_group(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Path(group_id): Path<String>,
) -> AppResult<StatusCode> {
    groups::delete(&state.database, &group_id).await?;
    record(
        &state,
        &admin.user.id,
        admin_actions::GROUP_DELETED,
        target_kinds::GROUP,
        &group_id,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/maintenance/search-index",
    operation_id = "admin_rebuild_search_index",
    tag = "admin",
    responses((status = 204, description = "Done"))
)]
pub async fn rebuild_search_index(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
) -> AppResult<StatusCode> {
    crate::search::index::rebuild(&state.database).await?;
    crate::services::content_index::nudge(&state);
    record(
        &state,
        &admin.user.id,
        admin_actions::SEARCH_INDEX_REBUILT,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        json!({}),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/maintenance/backups",
    operation_id = "admin_backups",
    tag = "admin",
    responses((status = 200, body = Vec<BackupEntry>))
)]
pub async fn backups(State(state): State<AppState>, _admin: AdminSession) -> Json<Vec<BackupEntry>> {
    Json(maintenance::list_backups(&state).await)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/performance",
    operation_id = "admin_performance",
    tag = "admin",
    params(PerformanceQuery),
    responses((status = 200, body = Performance))
)]
pub async fn performance(
    State(state): State<AppState>,
    _admin: AdminSession,
    Query(query): Query<PerformanceQuery>,
) -> AppResult<Json<Performance>> {
    Ok(Json(performance::load(&state, query.range).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/about",
    operation_id = "admin_about",
    tag = "admin",
    responses((status = 200, body = About))
)]
pub async fn about(State(state): State<AppState>, _admin: AdminSession) -> Json<About> {
    Json(about::load(&state))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/mail-log",
    operation_id = "admin_mail_log",
    tag = "admin",
    params(MailLogQuery),
    responses((status = 200, body = Vec<MailLogEntry>))
)]
pub async fn mail_log(
    State(state): State<AppState>,
    _admin: AdminSession,
    Query(query): Query<MailLogQuery>,
) -> AppResult<Json<Vec<MailLogEntry>>> {
    let status = query.status.as_deref().filter(|status| matches!(*status, "sent" | "failed"));
    Ok(Json(
        mail_log::list(&state.database.reader, status, query.before, MAIL_LOG_PAGE_SIZE).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/settings",
    operation_id = "admin_get_settings",
    tag = "admin",
    responses((status = 200, body = ServerSettings))
)]
pub async fn get_settings(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<ServerSettings>> {
    Ok(Json(state.settings()))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/settings",
    operation_id = "admin_update_settings",
    tag = "admin",
    request_body = ServerSettings,
    responses((status = 200, body = ServerSettings))
)]
pub async fn update_settings(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    AdminSession(admin): AdminSession,
    Json(body): Json<ServerSettings>,
) -> AppResult<Json<ServerSettings>> {
    let saved = settings::save(&state.database, &body, &admin.user.id).await?;
    state.replace_settings(saved.clone());
    record(
        &state,
        &admin.user.id,
        admin_actions::SETTINGS_CHANGED,
        admin_actions::SETTINGS_TARGET_KIND,
        admin_actions::SETTINGS_TARGET_ID,
        client_ip,
        serde_json::to_value(&saved).unwrap_or_default(),
    )
    .await?;
    Ok(Json(saved))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/audit",
    operation_id = "admin_audit",
    tag = "admin",
    params(AuditQuery),
    responses((status = 200, body = AuditPage))
)]
pub async fn audit(
    State(state): State<AppState>,
    _admin: AdminSession,
    Query(query): Query<AuditQuery>,
) -> AppResult<Json<AuditPage>> {
    Ok(Json(audit_log::list(&state.database, &query).await?))
}
