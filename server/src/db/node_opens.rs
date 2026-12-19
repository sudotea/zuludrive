use sqlx::AnyPool;

const MIN_SECONDS_BETWEEN_UPDATES: i64 = 60;

pub async fn record(pool: &AnyPool, user_id: &str, node_id: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_opens (user_id, node_id, opened_at) VALUES ($1, $2, $3) \
         ON CONFLICT(user_id, node_id) DO UPDATE SET opened_at = excluded.opened_at \
         WHERE node_opens.opened_at < excluded.opened_at - $4",
    )
    .bind(user_id)
    .bind(node_id)
    .bind(now)
    .bind(MIN_SECONDS_BETWEEN_UPDATES)
    .execute(pool)
    .await?;
    Ok(())
}
