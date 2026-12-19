use sqlx::AnyPool;

use crate::db::Flag;
use crate::models::user::User;

const USER_COLUMNS: &str = "id, email, display_name, password_hash, is_admin, quota_bytes, \
     disabled_at, last_login_at, created_at, updated_at, avatar_blob_id, two_factor_enabled_at, must_change_password, quota_warning_level, password_changed_at";

pub struct NewUser<'a> {
    pub id: &'a str,
    pub email: &'a str,
    pub display_name: &'a str,
    pub password_hash: Option<&'a str>,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub created_at: i64,
}

pub async fn count(pool: &AnyPool) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
}

pub async fn find_by_id(pool: &AnyPool, user_id: &str) -> sqlx::Result<Option<User>> {
    let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE id = $1");
    sqlx::query_as::<_, User>(&sql)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_email(pool: &AnyPool, email: &str) -> sqlx::Result<Option<User>> {
    let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE LOWER(email) = LOWER($1)");
    sqlx::query_as::<_, User>(&sql)
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn list(pool: &AnyPool) -> sqlx::Result<Vec<User>> {
    let sql = format!("SELECT {USER_COLUMNS} FROM users ORDER BY created_at");
    sqlx::query_as::<_, User>(&sql).fetch_all(pool).await
}

pub async fn insert(pool: &AnyPool, user: &NewUser<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO users (id, email, display_name, password_hash, is_admin, quota_bytes, created_at, updated_at, password_changed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(user.id)
    .bind(user.email)
    .bind(user.display_name)
    .bind(user.password_hash)
    .bind(Flag(user.is_admin))
    .bind(user.quota_bytes)
    .bind(user.created_at)
    .bind(user.created_at)
    .bind(user.password_hash.map(|_| user.created_at))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_if_no_users(pool: &AnyPool, user: &NewUser<'_>) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "INSERT INTO users (id, email, display_name, password_hash, is_admin, quota_bytes, created_at, updated_at, password_changed_at) \
         SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9 WHERE NOT EXISTS (SELECT 1 FROM users)",
    )
    .bind(user.id)
    .bind(user.email)
    .bind(user.display_name)
    .bind(user.password_hash)
    .bind(Flag(user.is_admin))
    .bind(user.quota_bytes)
    .bind(user.created_at)
    .bind(user.created_at)
    .bind(user.password_hash.map(|_| user.created_at))
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn mark_quota_custom(pool: &AnyPool, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET quota_is_custom = 1 WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_password(
    pool: &AnyPool,
    user_id: &str,
    password_hash: &str,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET password_hash = $1, must_change_password = 0, password_changed_at = $2, updated_at = $2 WHERE id = $3")
        .bind(password_hash)
        .bind(updated_at)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn require_password_change(pool: &AnyPool, user_id: &str, updated_at: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET must_change_password = 1, updated_at = $1 WHERE id = $2")
        .bind(updated_at)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_quota_warning_level(pool: &AnyPool, user_id: &str, level: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET quota_warning_level = $1 WHERE id = $2")
        .bind(level)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn record_login(pool: &AnyPool, user_id: &str, logged_in_at: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET last_login_at = $1 WHERE id = $2")
        .bind(logged_in_at)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserMatch {
    pub id: String,
    pub display_name: String,
    pub email: String,
    pub avatar_blob_id: Option<String>,
}

pub async fn search(pool: &AnyPool, like_pattern: &str, limit: i64) -> sqlx::Result<Vec<UserMatch>> {
    sqlx::query_as::<_, UserMatch>(
        "SELECT id, display_name, email, avatar_blob_id FROM users \
         WHERE disabled_at IS NULL \
         AND (LOWER(email) LIKE LOWER($1) ESCAPE '\\' OR LOWER(display_name) LIKE LOWER($2) ESCAPE '\\') \
         ORDER BY LOWER(display_name) LIMIT $3",
    )
    .bind(like_pattern)
    .bind(like_pattern)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn update_profile(
    pool: &AnyPool,
    user_id: &str,
    display_name: &str,
    email: &str,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET display_name = $1, email = $2, updated_at = $3 WHERE id = $4")
        .bind(display_name)
        .bind(email)
        .bind(updated_at)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_avatar(pool: &AnyPool, user_id: &str, avatar_blob_id: Option<&str>, updated_at: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET avatar_blob_id = $1, updated_at = $2 WHERE id = $3")
        .bind(avatar_blob_id)
        .bind(updated_at)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
