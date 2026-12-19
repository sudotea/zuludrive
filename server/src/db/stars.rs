use sqlx::AnyExecutor;

pub async fn add<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    node_id: &str,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO stars (user_id, node_id, created_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(node_id)
        .bind(created_at)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn remove<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str, node_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM stars WHERE user_id = $1 AND node_id = $2")
        .bind(user_id)
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn starred_node_ids<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT node_id FROM stars WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(executor)
        .await
}
