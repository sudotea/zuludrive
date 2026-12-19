use sqlx::AnyExecutor;

pub async fn get<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str, key: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT value FROM user_preferences WHERE user_id = $1 AND key = $2")
        .bind(user_id)
        .bind(key)
        .fetch_optional(executor)
        .await
}

pub async fn put<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    key: &str,
    value: &str,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO user_preferences (user_id, key, value, updated_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (user_id, key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(user_id)
    .bind(key)
    .bind(value)
    .bind(updated_at)
    .execute(executor)
    .await?;
    Ok(())
}
