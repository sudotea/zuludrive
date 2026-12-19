use sqlx::AnyPool;

pub async fn replace_for_user(
    pool: &AnyPool,
    user_id: &str,
    token_hash: &str,
    expires_at: i64,
    created_at: i64,
) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM password_reset_tokens WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    sqlx::query("INSERT INTO password_reset_tokens (token_hash, user_id, expires_at, created_at) VALUES ($1, $2, $3, $4)")
        .bind(token_hash)
        .bind(user_id)
        .bind(expires_at)
        .bind(created_at)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await
}

pub async fn take_valid(pool: &AnyPool, token_hash: &str, now: i64) -> sqlx::Result<Option<String>> {
    let user_id: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM password_reset_tokens WHERE token_hash = $1 AND expires_at > $2")
            .bind(token_hash)
            .bind(now)
            .fetch_optional(pool)
            .await?;
    if let Some(user_id) = &user_id {
        sqlx::query("DELETE FROM password_reset_tokens WHERE user_id = $1")
            .bind(user_id)
            .execute(pool)
            .await?;
    }
    Ok(user_id)
}
