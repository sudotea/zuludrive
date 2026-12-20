use sqlx::AnyExecutor;

use crate::db::Flag;

pub const ROLE_MEMBER: &str = "member";
pub const ROLE_MANAGER: &str = "manager";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GroupSummary {
    pub id: String,
    pub name: String,
    pub role: String,
    pub member_count: i64,
    pub created_at: i64,
    pub icon: String,
    pub color: String,
    pub description: String,
    pub trash_retention_days: Option<i64>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GroupMemberRow {
    pub user_id: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub added_at: i64,
    pub avatar_blob_id: Option<String>,
}

pub async fn is_member<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str, user_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS (SELECT 1 FROM group_members WHERE group_id = $1 AND user_id = $2)")
        .bind(group_id)
        .bind(user_id)
        .fetch_one(executor)
        .await
        .map(bool::from)
}

pub async fn quota_bytes<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<Option<i64>> {
    let quota: Option<Option<i64>> = sqlx::query_scalar("SELECT quota_bytes FROM user_groups WHERE id = $1")
        .bind(group_id)
        .fetch_optional(executor)
        .await?;
    Ok(quota.flatten())
}

pub async fn name_of<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT name FROM user_groups WHERE id = $1")
        .bind(group_id)
        .fetch_optional(executor)
        .await
}

pub async fn exists<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS (SELECT 1 FROM user_groups WHERE id = $1)")
        .bind(group_id)
        .fetch_one(executor)
        .await
        .map(bool::from)
}

pub async fn member_role<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    user_id: &str,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT role FROM group_members WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .fetch_optional(executor)
        .await
}

pub async fn list_for_user<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<GroupSummary>> {
    sqlx::query_as::<_, GroupSummary>(
        "SELECT g.id, g.name, m.role, \
         (SELECT COUNT(*) FROM group_members counted WHERE counted.group_id = g.id) AS member_count, \
         g.created_at, g.icon, g.color, g.description, g.trash_retention_days \
         FROM user_groups g JOIN group_members m ON m.group_id = g.id \
         WHERE m.user_id = $1 ORDER BY LOWER(g.name)",
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn list_members<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<Vec<GroupMemberRow>> {
    sqlx::query_as::<_, GroupMemberRow>(
        "SELECT u.id AS user_id, u.display_name, u.email, m.role, m.added_at, u.avatar_blob_id \
         FROM group_members m JOIN users u ON u.id = m.user_id \
         WHERE m.group_id = $1 ORDER BY m.role DESC, LOWER(u.display_name)",
    )
    .bind(group_id)
    .fetch_all(executor)
    .await
}

pub async fn count_managers<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM group_members WHERE group_id = $1 AND role = 'manager'")
        .bind(group_id)
        .fetch_one(executor)
        .await
}

pub async fn insert<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    name: &str,
    quota_bytes: Option<i64>,
    created_by: &str,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO user_groups (id, name, quota_bytes, created_by, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(group_id)
    .bind(name)
    .bind(quota_bytes)
    .bind(created_by)
    .bind(created_at)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub struct GroupAppearance<'a> {
    pub name: &'a str,
    pub description: &'a str,
    pub icon: &'a str,
    pub color: &'a str,
}

pub async fn update<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    appearance: &GroupAppearance<'_>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE user_groups SET name = $1, description = $2, icon = $3, color = $4, updated_at = $5 WHERE id = $6")
        .bind(appearance.name)
        .bind(appearance.description)
        .bind(appearance.icon)
        .bind(appearance.color)
        .bind(updated_at)
        .bind(group_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_trash_retention<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    retention_days: Option<i64>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE user_groups SET trash_retention_days = $1, updated_at = $2 WHERE id = $3")
        .bind(retention_days)
        .bind(updated_at)
        .bind(group_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM user_groups WHERE id = $1")
        .bind(group_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn owns_nodes<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS (SELECT 1 FROM nodes WHERE owner_group_id = $1)")
        .bind(group_id)
        .fetch_one(executor)
        .await
        .map(bool::from)
}

pub async fn upsert_member<'e, E: AnyExecutor<'e>>(
    executor: E,
    group_id: &str,
    user_id: &str,
    role: &str,
    added_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO group_members (group_id, user_id, role, added_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (group_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(role)
    .bind(added_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn remove_member<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM group_members WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}
