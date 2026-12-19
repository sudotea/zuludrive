use sqlx::AnyPool;

use crate::db::Flag;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TotpRecord {
    pub secret_encrypted: String,
    pub confirmed_at: Option<i64>,
    pub last_used_step: i64,
}

pub struct NewRecoveryCode {
    pub id: String,
    pub code_hash: String,
}

pub async fn find_totp(pool: &AnyPool, user_id: &str) -> sqlx::Result<Option<TotpRecord>> {
    sqlx::query_as::<_, TotpRecord>(
        "SELECT secret_encrypted, confirmed_at, last_used_step FROM user_totp WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn save_pending_totp(pool: &AnyPool, user_id: &str, secret_encrypted: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO user_totp (user_id, secret_encrypted, confirmed_at, last_used_step, created_at) \
         VALUES ($1, $2, NULL, 0, $3) \
         ON CONFLICT(user_id) DO UPDATE SET secret_encrypted = excluded.secret_encrypted, \
         confirmed_at = NULL, last_used_step = 0, created_at = excluded.created_at",
    )
    .bind(user_id)
    .bind(secret_encrypted)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn claim_step(pool: &AnyPool, user_id: &str, step: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE user_totp SET last_used_step = $1 WHERE user_id = $2 AND last_used_step < $3")
        .bind(step)
        .bind(user_id)
        .bind(step)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn insert_codes(
    transaction: &mut sqlx::AnyConnection,
    user_id: &str,
    codes: &[NewRecoveryCode],
    now: i64,
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM recovery_codes WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    for code in codes {
        sqlx::query("INSERT INTO recovery_codes (id, user_id, code_hash, used_at, created_at) VALUES ($1, $2, $3, NULL, $4)")
            .bind(&code.id)
            .bind(user_id)
            .bind(&code.code_hash)
            .bind(now)
            .execute(&mut *transaction)
            .await?;
    }
    Ok(())
}

pub async fn enable(
    pool: &AnyPool,
    user_id: &str,
    used_step: i64,
    codes: &[NewRecoveryCode],
    now: i64,
) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query("UPDATE user_totp SET confirmed_at = $1, last_used_step = $2 WHERE user_id = $3")
        .bind(now)
        .bind(used_step)
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    mark_enabled(&mut transaction, user_id, now).await?;
    insert_codes(&mut transaction, user_id, codes, now).await?;
    transaction.commit().await
}

pub async fn replace_recovery_codes(
    pool: &AnyPool,
    user_id: &str,
    codes: &[NewRecoveryCode],
    now: i64,
) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    insert_codes(&mut transaction, user_id, codes, now).await?;
    transaction.commit().await
}

pub async fn use_recovery_code(pool: &AnyPool, user_id: &str, code_hash: &str, now: i64) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE recovery_codes SET used_at = $1 WHERE user_id = $2 AND code_hash = $3 AND used_at IS NULL",
    )
    .bind(now)
    .bind(user_id)
    .bind(code_hash)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn count_unused_recovery_codes(pool: &AnyPool, user_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM recovery_codes WHERE user_id = $1 AND used_at IS NULL")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn mark_enabled(connection: &mut sqlx::AnyConnection, user_id: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET two_factor_enabled_at = COALESCE(two_factor_enabled_at, $1), updated_at = $2 WHERE id = $3")
        .bind(now)
        .bind(now)
        .bind(user_id)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn has_authenticator(pool: &AnyPool, user_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS(SELECT 1 FROM user_totp WHERE user_id = $1 AND confirmed_at IS NOT NULL)")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map(bool::from)
}

pub async fn clear_if_no_factors_left(connection: &mut sqlx::AnyConnection, user_id: &str, now: i64) -> sqlx::Result<()> {
    let factors_left: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM user_passkeys WHERE user_id = $1) \
         + (SELECT COUNT(*) FROM user_totp WHERE user_id = $1 AND confirmed_at IS NOT NULL)",
    )
    .bind(user_id)
    .fetch_one(&mut *connection)
    .await?;
    if factors_left > 0 {
        return Ok(());
    }
    sqlx::query("DELETE FROM recovery_codes WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    sqlx::query("UPDATE users SET two_factor_enabled_at = NULL, updated_at = $1 WHERE id = $2")
        .bind(now)
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn disable_authenticator(pool: &AnyPool, user_id: &str, now: i64) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM user_totp WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    clear_if_no_factors_left(&mut transaction, user_id, now).await?;
    transaction.commit().await
}

pub async fn disable_all(pool: &AnyPool, user_id: &str, now: i64) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM user_totp WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    sqlx::query("DELETE FROM user_passkeys WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    clear_if_no_factors_left(&mut transaction, user_id, now).await?;
    transaction.commit().await
}
