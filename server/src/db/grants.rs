use sqlx::AnyExecutor;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GrantRow {
    pub id: String,
    pub node_id: String,
    pub role: String,
    pub user_id: Option<String>,
    pub group_id: Option<String>,
    pub user_name: Option<String>,
    pub user_email: Option<String>,
    pub user_avatar_blob_id: Option<String>,
    pub group_name: Option<String>,
    pub created_at: i64,
}

pub struct NewGrant<'a> {
    pub id: &'a str,
    pub node_id: &'a str,
    pub user_id: Option<&'a str>,
    pub group_id: Option<&'a str>,
    pub role: &'a str,
    pub created_by: &'a str,
    pub created_at: i64,
}

const GRANT_SELECT: &str = "SELECT g.id, g.node_id, g.role, g.user_id, g.group_id, \
     u.display_name AS user_name, u.email AS user_email, u.avatar_blob_id AS user_avatar_blob_id, grp.name AS group_name, g.created_at \
     FROM node_grants g \
     LEFT JOIN users u ON u.id = g.user_id \
     LEFT JOIN user_groups grp ON grp.id = g.group_id";

pub async fn list_for_node<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<GrantRow>> {
    let sql = format!("{GRANT_SELECT} WHERE g.node_id = $1 ORDER BY g.created_at");
    sqlx::query_as::<_, GrantRow>(&sql)
        .bind(node_id)
        .fetch_all(executor)
        .await
}

pub async fn find<'e, E: AnyExecutor<'e>>(executor: E, grant_id: &str) -> sqlx::Result<Option<GrantRow>> {
    let sql = format!("{GRANT_SELECT} WHERE g.id = $1");
    sqlx::query_as::<_, GrantRow>(&sql)
        .bind(grant_id)
        .fetch_optional(executor)
        .await
}

pub async fn upsert<'e, E: AnyExecutor<'e>>(executor: E, grant: &NewGrant<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_grants (id, node_id, user_id, group_id, role, created_by, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (node_id, COALESCE(user_id, group_id)) DO UPDATE SET role = excluded.role",
    )
    .bind(grant.id)
    .bind(grant.node_id)
    .bind(grant.user_id)
    .bind(grant.group_id)
    .bind(grant.role)
    .bind(grant.created_by)
    .bind(grant.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_role<'e, E: AnyExecutor<'e>>(executor: E, grant_id: &str, role: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE node_grants SET role = $1 WHERE id = $2")
        .bind(role)
        .bind(grant_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, grant_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM node_grants WHERE id = $1")
        .bind(grant_id)
        .execute(executor)
        .await?;
    Ok(())
}
