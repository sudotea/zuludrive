use sqlx::AnyExecutor;

use crate::db::Flag;
use crate::db::query_builder::QueryBuilder;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OverviewRow {
    pub user_count: i64,
    pub active_user_count: i64,
    pub group_count: i64,
    pub file_count: i64,
    pub folder_count: i64,
    pub version_count: i64,
    pub stored_bytes: i64,
    pub trashed_count: i64,
    pub active_link_count: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AdminUserRow {
    pub id: String,
    pub email: String,
    pub display_name: String,
    #[sqlx(try_from = "Flag")]
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub disabled_at: Option<i64>,
    pub last_login_at: Option<i64>,
    pub created_at: i64,
    pub used_bytes: i64,
    pub two_factor_enabled_at: Option<i64>,
    pub avatar_blob_id: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AdminGroupRow {
    pub id: String,
    pub name: String,
    pub quota_bytes: Option<i64>,
    pub member_count: i64,
    pub used_bytes: i64,
    pub created_by_name: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AuditRow {
    pub id: i64,
    pub action: String,
    pub target_kind: Option<String>,
    pub target_id: Option<String>,
    pub client_ip: Option<String>,
    pub details: Option<String>,
    pub created_at: i64,
    pub actor_name: Option<String>,
    pub actor_email: Option<String>,
}

pub struct AuditFilter<'a> {
    pub action_prefix: Option<&'a str>,
    pub actor_pattern: Option<&'a str>,
    pub before_id: Option<i64>,
    pub limit: i64,
}

pub struct UserFields<'a> {
    pub display_name: &'a str,
    pub email: &'a str,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub disabled_at: Option<i64>,
}

const USAGE_SUBQUERY: &str = "CAST(COALESCE((SELECT SUM(v.size_bytes) FROM file_versions v \
     JOIN nodes n ON n.id = v.node_id WHERE n.owner_user_id = u.id), 0) AS BIGINT)";

pub async fn overview<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<OverviewRow> {
    sqlx::query_as::<_, OverviewRow>(
        "SELECT \
         (SELECT COUNT(*) FROM users) AS user_count, \
         (SELECT COUNT(*) FROM users WHERE disabled_at IS NULL) AS active_user_count, \
         (SELECT COUNT(*) FROM user_groups) AS group_count, \
         (SELECT COUNT(*) FROM nodes WHERE kind = 'file' AND trashed_at IS NULL) AS file_count, \
         (SELECT COUNT(*) FROM nodes WHERE kind = 'folder' AND trashed_at IS NULL) AS folder_count, \
         (SELECT COUNT(*) FROM file_versions) AS version_count, \
         (SELECT CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) FROM file_versions) AS stored_bytes, \
         (SELECT COUNT(*) FROM nodes WHERE trashed_at IS NOT NULL) AS trashed_count, \
         (SELECT COUNT(*) FROM shares WHERE revoked_at IS NULL) AS active_link_count, \
         (SELECT COUNT(*) FROM sessions) AS session_count",
    )
    .fetch_one(executor)
    .await
}

pub async fn list_users<'e, E: AnyExecutor<'e>>(
    executor: E,
    like_pattern: Option<&str>,
) -> sqlx::Result<Vec<AdminUserRow>> {
    let mut query = QueryBuilder::new(format!(
        "SELECT u.id, u.email, u.display_name, u.is_admin, u.quota_bytes, u.disabled_at, \
         u.last_login_at, u.created_at, {USAGE_SUBQUERY} AS used_bytes, u.two_factor_enabled_at, u.avatar_blob_id FROM users u"
    ));
    if let Some(pattern) = like_pattern {
        query
            .push(" WHERE LOWER(u.email) LIKE LOWER(")
            .push_bind(pattern.to_string())
            .push(") ESCAPE '\\' OR LOWER(u.display_name) LIKE LOWER(")
            .push_bind(pattern.to_string())
            .push(") ESCAPE '\\'");
    }
    query.push(" ORDER BY u.created_at");
    query.build_query_as::<AdminUserRow>().fetch_all(executor).await
}

pub async fn find_user<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Option<AdminUserRow>> {
    let sql = format!(
        "SELECT u.id, u.email, u.display_name, u.is_admin, u.quota_bytes, u.disabled_at, \
         u.last_login_at, u.created_at, {USAGE_SUBQUERY} AS used_bytes, u.two_factor_enabled_at, u.avatar_blob_id FROM users u WHERE u.id = $1"
    );
    sqlx::query_as::<_, AdminUserRow>(&sql)
        .bind(user_id)
        .fetch_optional(executor)
        .await
}

pub async fn count_active_admins<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE is_admin = 1 AND disabled_at IS NULL")
        .fetch_one(executor)
        .await
}

pub async fn update_user<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    fields: &UserFields<'_>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE users SET display_name = $1, email = $2, is_admin = $3, \
         quota_is_custom = CASE WHEN quota_bytes IS NOT DISTINCT FROM $4 THEN quota_is_custom ELSE 1 END, quota_bytes = $5, \
         disabled_at = $6, updated_at = $7 WHERE id = $8",
    )
    .bind(fields.display_name)
    .bind(fields.email)
    .bind(Flag(fields.is_admin))
    .bind(fields.quota_bytes)
    .bind(fields.quota_bytes)
    .bind(fields.disabled_at)
    .bind(updated_at)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn blob_ids_owned_by<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT DISTINCT v.blob_id FROM file_versions v JOIN nodes n ON n.id = v.node_id \
         WHERE n.owner_user_id = $1",
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_nodes_owned_by<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM nodes WHERE owner_user_id = $1")
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn move_root_nodes<'e, E: AnyExecutor<'e>>(
    executor: E,
    from_user_id: &str,
    into_folder_id: &str,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE nodes SET parent_id = $1 WHERE owner_user_id = $2 AND parent_id IS NULL AND id <> $3")
        .bind(into_folder_id)
        .bind(from_user_id)
        .bind(into_folder_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn change_owner<'e, E: AnyExecutor<'e>>(executor: E, from_user_id: &str, to_user_id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE nodes SET owner_user_id = $1 WHERE owner_user_id = $2")
        .bind(to_user_id)
        .bind(from_user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_user<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn list_groups<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<Vec<AdminGroupRow>> {
    sqlx::query_as::<_, AdminGroupRow>(
        "SELECT g.id, g.name, g.quota_bytes, \
         (SELECT COUNT(*) FROM group_members m WHERE m.group_id = g.id) AS member_count, \
         CAST(COALESCE((SELECT SUM(v.size_bytes) FROM file_versions v JOIN nodes n ON n.id = v.node_id \
            WHERE n.owner_group_id = g.id), 0) AS BIGINT) AS used_bytes, \
         u.display_name AS created_by_name, g.created_at \
         FROM user_groups g LEFT JOIN users u ON u.id = g.created_by \
         ORDER BY LOWER(g.name)",
    )
    .fetch_all(executor)
    .await
}

pub async fn set_group_quota<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    quota_bytes: Option<i64>,
    updated_at: i64,
) -> sqlx::Result<u64> {
    let result = sqlx::query("UPDATE user_groups SET quota_bytes = $1, quota_is_custom = 1, updated_at = $2 WHERE id = $3")
        .bind(quota_bytes)
        .bind(updated_at)
        .bind(group_id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}

pub async fn apply_user_quota<'e, E: AnyExecutor<'e>>(
    executor: E,
    quota_bytes: i64,
    include_existing_limits: bool,
    updated_at: i64,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "UPDATE users SET quota_bytes = $1, quota_is_custom = 0, updated_at = $2 \
         WHERE ($3 = 1 OR quota_is_custom = 0) AND quota_bytes IS DISTINCT FROM $4",
    )
    .bind(quota_bytes)
    .bind(updated_at)
    .bind(Flag(include_existing_limits))
    .bind(quota_bytes)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn apply_group_quota<'e, E: AnyExecutor<'e>>(
    executor: E,
    quota_bytes: i64,
    include_existing_limits: bool,
    updated_at: i64,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "UPDATE user_groups SET quota_bytes = $1, quota_is_custom = 0, updated_at = $2 \
         WHERE ($3 = 1 OR quota_is_custom = 0) AND quota_bytes IS DISTINCT FROM $4",
    )
    .bind(quota_bytes)
    .bind(updated_at)
    .bind(Flag(include_existing_limits))
    .bind(quota_bytes)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn list_audit<'e, E: AnyExecutor<'e>>(executor: E, filter: &AuditFilter<'_>) -> sqlx::Result<Vec<AuditRow>> {
    let mut query = QueryBuilder::new(
        "SELECT a.id, a.action, a.target_kind, a.target_id, a.client_ip, a.details, a.created_at, \
         u.display_name AS actor_name, u.email AS actor_email \
         FROM audit_log a LEFT JOIN users u ON u.id = a.actor_user_id WHERE 1 = 1",
    );
    if let Some(prefix) = filter.action_prefix {
        query.push(" AND a.action LIKE ").push_bind(format!("{prefix}%"));
    }
    if let Some(pattern) = filter.actor_pattern {
        query
            .push(" AND (LOWER(u.email) LIKE LOWER(")
            .push_bind(pattern.to_string())
            .push(") ESCAPE '\\' OR LOWER(u.display_name) LIKE LOWER(")
            .push_bind(pattern.to_string())
            .push(") ESCAPE '\\')");
    }
    if let Some(before_id) = filter.before_id {
        query.push(" AND a.id < ").push_bind(before_id);
    }
    query.push(" ORDER BY a.id DESC LIMIT ").push_bind(filter.limit);
    query.build_query_as::<AuditRow>().fetch_all(executor).await
}
