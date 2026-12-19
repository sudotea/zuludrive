use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, utoipa::ToSchema)]
pub struct SshKeyRow {
    pub id: String,
    pub name: String,
    pub fingerprint: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, utoipa::ToSchema)]
pub struct AppPasswordRow {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AppPasswordHash {
    pub id: String,
    pub password_hash: String,
}

pub struct NewSshKey<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub name: &'a str,
    pub public_key: &'a str,
    pub fingerprint: &'a str,
    pub created_at: i64,
}

pub async fn insert_key(pool: &AnyPool, key: &NewSshKey<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO ssh_keys (id, user_id, name, public_key, fingerprint, created_at) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(key.id)
    .bind(key.user_id)
    .bind(key.name)
    .bind(key.public_key)
    .bind(key.fingerprint)
    .bind(key.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_keys(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<SshKeyRow>> {
    sqlx::query_as::<_, SshKeyRow>(
        "SELECT id, name, fingerprint, created_at, last_used_at FROM ssh_keys WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn delete_key(pool: &AnyPool, user_id: &str, key_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM ssh_keys WHERE id = $1 AND user_id = $2")
        .bind(key_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

pub async fn key_owner(pool: &AnyPool, fingerprint: &str) -> sqlx::Result<Option<(String, String)>> {
    sqlx::query_as::<_, (String, String)>("SELECT id, user_id FROM ssh_keys WHERE fingerprint = $1")
        .bind(fingerprint)
        .fetch_optional(pool)
        .await
}

pub async fn touch_key(pool: &AnyPool, key_id: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE ssh_keys SET last_used_at = $1 WHERE id = $2")
        .bind(now)
        .bind(key_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_app_password(
    pool: &AnyPool,
    id: &str,
    user_id: &str,
    name: &str,
    password_hash: &str,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO app_passwords (id, user_id, name, password_hash, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(user_id)
        .bind(name)
        .bind(password_hash)
        .bind(created_at)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_app_passwords(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<AppPasswordRow>> {
    sqlx::query_as::<_, AppPasswordRow>(
        "SELECT id, name, created_at, last_used_at FROM app_passwords WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn app_password_hashes(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<AppPasswordHash>> {
    sqlx::query_as::<_, AppPasswordHash>("SELECT id, password_hash FROM app_passwords WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn delete_app_password(pool: &AnyPool, user_id: &str, password_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM app_passwords WHERE id = $1 AND user_id = $2")
        .bind(password_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

pub async fn touch_app_password(pool: &AnyPool, password_id: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE app_passwords SET last_used_at = $1 WHERE id = $2")
        .bind(now)
        .bind(password_id)
        .execute(pool)
        .await?;
    Ok(())
}
