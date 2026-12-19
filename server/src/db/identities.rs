use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct IdentityRecord {
    pub id: String,
    pub user_id: String,
    pub provider: String,
    pub email: Option<String>,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

pub struct NewIdentity<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub provider: &'a str,
    pub subject: &'a str,
    pub email: Option<&'a str>,
    pub created_at: i64,
}

const IDENTITY_COLUMNS: &str = "id, user_id, provider, email, created_at, last_used_at";

pub async fn find_by_subject(pool: &AnyPool, provider: &str, subject: &str) -> sqlx::Result<Option<IdentityRecord>> {
    let sql = format!("SELECT {IDENTITY_COLUMNS} FROM user_identities WHERE provider = $1 AND subject = $2");
    sqlx::query_as::<_, IdentityRecord>(&sql)
        .bind(provider)
        .bind(subject)
        .fetch_optional(pool)
        .await
}

pub async fn list_for_user(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<IdentityRecord>> {
    let sql = format!("SELECT {IDENTITY_COLUMNS} FROM user_identities WHERE user_id = $1 ORDER BY created_at");
    sqlx::query_as::<_, IdentityRecord>(&sql)
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn insert(pool: &AnyPool, identity: &NewIdentity<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO user_identities (id, user_id, provider, subject, email, created_at) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(identity.id)
    .bind(identity.user_id)
    .bind(identity.provider)
    .bind(identity.subject)
    .bind(identity.email)
    .bind(identity.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn record_use(pool: &AnyPool, identity_id: &str, email: Option<&str>, used_at: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE user_identities SET last_used_at = $1, email = COALESCE($2, email) WHERE id = $3")
        .bind(used_at)
        .bind(email)
        .bind(identity_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_owned(pool: &AnyPool, user_id: &str, identity_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM user_identities WHERE id = $1 AND user_id = $2")
        .bind(identity_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
