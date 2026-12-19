use sqlx::AnyPool;

use crate::db::Flag;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct InviteRecord {
    pub id: String,
    pub email: Option<String>,
    #[sqlx(try_from = "Flag")]
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub created_by_name: Option<String>,
    pub created_at: i64,
    pub expires_at: i64,
}

pub struct NewInvite<'a> {
    pub id: &'a str,
    pub token_hash: &'a str,
    pub email: Option<&'a str>,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub created_by: &'a str,
    pub created_at: i64,
    pub expires_at: i64,
}

const INVITE_COLUMNS: &str = "i.id, i.email, i.is_admin, i.quota_bytes, \
     u.display_name AS created_by_name, i.created_at, i.expires_at";

pub async fn insert(pool: &AnyPool, invite: &NewInvite<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO invites (id, token_hash, email, is_admin, quota_bytes, created_by, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(invite.id)
    .bind(invite.token_hash)
    .bind(invite.email)
    .bind(Flag(invite.is_admin))
    .bind(invite.quota_bytes)
    .bind(invite.created_by)
    .bind(invite.created_at)
    .bind(invite.expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_pending(pool: &AnyPool, now: i64) -> sqlx::Result<Vec<InviteRecord>> {
    let sql = format!(
        "SELECT {INVITE_COLUMNS} FROM invites i LEFT JOIN users u ON u.id = i.created_by \
         WHERE i.used_at IS NULL AND i.expires_at > $1 ORDER BY i.created_at DESC"
    );
    sqlx::query_as::<_, InviteRecord>(&sql).bind(now).fetch_all(pool).await
}

pub async fn find_valid(pool: &AnyPool, token_hash: &str, now: i64) -> sqlx::Result<Option<InviteRecord>> {
    let sql = format!(
        "SELECT {INVITE_COLUMNS} FROM invites i LEFT JOIN users u ON u.id = i.created_by \
         WHERE i.token_hash = $1 AND i.used_at IS NULL AND i.expires_at > $2"
    );
    sqlx::query_as::<_, InviteRecord>(&sql)
        .bind(token_hash)
        .bind(now)
        .fetch_optional(pool)
        .await
}

pub async fn claim(pool: &AnyPool, invite_id: &str, now: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE invites SET used_at = $1 WHERE id = $2 AND used_at IS NULL AND expires_at > $3")
        .bind(now)
        .bind(invite_id)
        .bind(now)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn release(pool: &AnyPool, invite_id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE invites SET used_at = NULL WHERE id = $1")
        .bind(invite_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn record_user(pool: &AnyPool, invite_id: &str, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE invites SET used_by = $1 WHERE id = $2")
        .bind(user_id)
        .bind(invite_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_pending(pool: &AnyPool, invite_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM invites WHERE id = $1 AND used_at IS NULL")
        .bind(invite_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
