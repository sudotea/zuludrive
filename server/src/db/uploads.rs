use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UploadRecord {
    pub id: String,
    pub name: String,
    pub target: String,
    pub on_conflict: String,
    pub total_bytes: Option<i64>,
    pub received_bytes: i64,
    pub expires_at: i64,
}

pub struct NewUpload<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub name: &'a str,
    pub target: &'a str,
    pub on_conflict: &'a str,
    pub total_bytes: i64,
    pub created_at: i64,
    pub expires_at: i64,
}

const UPLOAD_COLUMNS: &str = "id, name, target, on_conflict, total_bytes, received_bytes, expires_at";

pub async fn insert(pool: &AnyPool, upload: &NewUpload<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO uploads (id, user_id, name, target, on_conflict, total_bytes, received_bytes, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 0, $7, $8)",
    )
    .bind(upload.id)
    .bind(upload.user_id)
    .bind(upload.name)
    .bind(upload.target)
    .bind(upload.on_conflict)
    .bind(upload.total_bytes)
    .bind(upload.created_at)
    .bind(upload.expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_owned(pool: &AnyPool, upload_id: &str, user_id: &str) -> sqlx::Result<Option<UploadRecord>> {
    let sql = format!("SELECT {UPLOAD_COLUMNS} FROM uploads WHERE id = $1 AND user_id = $2");
    sqlx::query_as::<_, UploadRecord>(&sql)
        .bind(upload_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn advance(pool: &AnyPool, upload_id: &str, from_offset: i64, to_offset: i64, expires_at: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE uploads SET received_bytes = $1, expires_at = $2 WHERE id = $3 AND received_bytes = $4")
        .bind(to_offset)
        .bind(expires_at)
        .bind(upload_id)
        .bind(from_offset)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete(pool: &AnyPool, upload_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM uploads WHERE id = $1").bind(upload_id).execute(pool).await?;
    Ok(())
}

pub async fn list_expired(pool: &AnyPool, now: i64) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT id FROM uploads WHERE expires_at < $1")
        .bind(now)
        .fetch_all(pool)
        .await
}
