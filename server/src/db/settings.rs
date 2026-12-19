use sqlx::AnyExecutor;

pub async fn get<'e, E: AnyExecutor<'e>>(executor: E, key: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT value FROM server_settings WHERE key = $1")
        .bind(key)
        .fetch_optional(executor)
        .await
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, key: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM server_settings WHERE key = $1")
        .bind(key)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn put<'e, E: AnyExecutor<'e>>(
    executor: E,
    key: &str,
    value: &str,
    updated_by: &str,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO server_settings (key, value, updated_by, updated_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (key) DO UPDATE SET value = excluded.value, updated_by = excluded.updated_by, \
         updated_at = excluded.updated_at",
    )
    .bind(key)
    .bind(value)
    .bind(updated_by)
    .bind(updated_at)
    .execute(executor)
    .await?;
    Ok(())
}
