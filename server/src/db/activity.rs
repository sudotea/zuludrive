use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivityRow {
    pub id: i64,
    pub node_id: String,
    pub node_name: String,
    pub node_kind: String,
    pub actor_user_id: Option<String>,
    pub actor_name: Option<String>,
    pub actor_avatar_blob_id: Option<String>,
    pub action: String,
    pub details: String,
    pub created_at: i64,
}

pub struct NewActivity<'a> {
    pub node_id: &'a str,
    pub parent_id: Option<&'a str>,
    pub actor_user_id: Option<&'a str>,
    pub action: &'a str,
    pub details: &'a str,
    pub created_at: i64,
}

pub async fn insert(pool: &AnyPool, activity: &NewActivity<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_activity (node_id, parent_id, actor_user_id, action, details, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(activity.node_id)
    .bind(activity.parent_id)
    .bind(activity.actor_user_id)
    .bind(activity.action)
    .bind(activity.details)
    .bind(activity.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_for_node(pool: &AnyPool, node_id: &str, limit: i64) -> sqlx::Result<Vec<ActivityRow>> {
    sqlx::query_as::<_, ActivityRow>(
        "SELECT a.id, a.node_id, n.name AS node_name, n.kind AS node_kind, a.actor_user_id, \
         u.display_name AS actor_name, u.avatar_blob_id AS actor_avatar_blob_id, a.action, a.details, a.created_at \
         FROM node_activity a JOIN nodes n ON n.id = a.node_id LEFT JOIN users u ON u.id = a.actor_user_id \
         WHERE a.node_id = $1 OR a.parent_id = $2 ORDER BY a.created_at DESC, a.id DESC LIMIT $3",
    )
    .bind(node_id)
    .bind(node_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}
