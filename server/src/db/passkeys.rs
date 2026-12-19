use sqlx::AnyPool;

use crate::db::two_factor::{self, NewRecoveryCode};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StoredPasskey {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub passkey_json: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

pub struct NewPasskey<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub name: &'a str,
    pub credential_id: &'a str,
    pub passkey_json: &'a str,
}

const COLUMNS: &str = "id, user_id, name, passkey_json, created_at, last_used_at";

pub async fn list_for_user(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<StoredPasskey>> {
    sqlx::query_as::<_, StoredPasskey>(&format!(
        "SELECT {COLUMNS} FROM user_passkeys WHERE user_id = $1 ORDER BY created_at"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn count_for_user(pool: &AnyPool, user_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM user_passkeys WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn find_by_credential(pool: &AnyPool, credential_id: &str) -> sqlx::Result<Option<StoredPasskey>> {
    sqlx::query_as::<_, StoredPasskey>(&format!(
        "SELECT {COLUMNS} FROM user_passkeys WHERE credential_id = $1"
    ))
    .bind(credential_id)
    .fetch_optional(pool)
    .await
}

pub async fn insert(
    pool: &AnyPool,
    passkey: &NewPasskey<'_>,
    recovery_codes: Option<&[NewRecoveryCode]>,
    now: i64,
) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query(
        "INSERT INTO user_passkeys (id, user_id, name, credential_id, passkey_json, created_at, last_used_at) \
         VALUES ($1, $2, $3, $4, $5, $6, NULL)",
    )
    .bind(passkey.id)
    .bind(passkey.user_id)
    .bind(passkey.name)
    .bind(passkey.credential_id)
    .bind(passkey.passkey_json)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    two_factor::mark_enabled(&mut transaction, passkey.user_id, now).await?;
    if let Some(codes) = recovery_codes {
        two_factor::insert_codes(&mut transaction, passkey.user_id, codes, now).await?;
    }
    transaction.commit().await
}

pub async fn record_use(pool: &AnyPool, passkey_id: &str, passkey_json: Option<&str>, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE user_passkeys SET last_used_at = $1, passkey_json = COALESCE($2, passkey_json) WHERE id = $3")
        .bind(now)
        .bind(passkey_json)
        .bind(passkey_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn rename(pool: &AnyPool, user_id: &str, passkey_id: &str, name: &str) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE user_passkeys SET name = $1 WHERE id = $2 AND user_id = $3")
        .bind(name)
        .bind(passkey_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete(pool: &AnyPool, user_id: &str, passkey_id: &str, now: i64) -> sqlx::Result<bool> {
    let mut transaction = pool.begin().await?;
    let result = sqlx::query("DELETE FROM user_passkeys WHERE id = $1 AND user_id = $2")
        .bind(passkey_id)
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    if result.rows_affected() == 0 {
        return Ok(false);
    }
    two_factor::clear_if_no_factors_left(&mut transaction, user_id, now).await?;
    transaction.commit().await?;
    Ok(true)
}
