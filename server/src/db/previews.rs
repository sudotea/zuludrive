use sqlx::AnyPool;

use crate::db::query_builder::QueryBuilder;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PreviewRecord {
    pub status: String,
    pub blob_id: Option<String>,
    pub mime: Option<String>,
}

pub struct ReadyPreview<'a> {
    pub version_id: &'a str,
    pub size: &'a str,
    pub blob_id: &'a str,
    pub mime: &'a str,
    pub width: u32,
    pub height: u32,
    pub created_at: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OrphanedPreview {
    pub version_id: String,
    pub size: String,
    pub blob_id: Option<String>,
}

pub const STATUS_READY: &str = "ready";
pub const STATUS_FAILED: &str = "failed";

pub async fn find(pool: &AnyPool, version_id: &str, size: &str) -> sqlx::Result<Option<PreviewRecord>> {
    sqlx::query_as::<_, PreviewRecord>("SELECT status, blob_id, mime FROM previews WHERE version_id = $1 AND size = $2")
        .bind(version_id)
        .bind(size)
        .fetch_optional(pool)
        .await
}

pub async fn insert_ready(pool: &AnyPool, preview: &ReadyPreview<'_>) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "INSERT INTO previews (version_id, size, status, blob_id, mime, width, height, created_at) \
         VALUES ($1, $2, 'ready', $3, $4, $5, $6, $7) ON CONFLICT(version_id, size) DO NOTHING",
    )
    .bind(preview.version_id)
    .bind(preview.size)
    .bind(preview.blob_id)
    .bind(preview.mime)
    .bind(preview.width as i64)
    .bind(preview.height as i64)
    .bind(preview.created_at)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn insert_failed(pool: &AnyPool, version_id: &str, size: &str, error: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO previews (version_id, size, status, error, created_at) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT(version_id, size) DO NOTHING",
    )
    .bind(version_id)
    .bind(size)
    .bind(STATUS_FAILED)
    .bind(error)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_orphaned(pool: &AnyPool, limit: i64) -> sqlx::Result<Vec<OrphanedPreview>> {
    sqlx::query_as::<_, OrphanedPreview>(
        "SELECT version_id, size, blob_id FROM previews \
         WHERE version_id NOT IN (SELECT id FROM file_versions) LIMIT $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn list_any(pool: &AnyPool, limit: i64) -> sqlx::Result<Vec<OrphanedPreview>> {
    sqlx::query_as::<_, OrphanedPreview>("SELECT version_id, size, blob_id FROM previews LIMIT $1")
        .bind(limit)
        .fetch_all(pool)
        .await
}

pub async fn delete(pool: &AnyPool, version_id: &str, size: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM previews WHERE version_id = $1 AND size = $2")
        .bind(version_id)
        .bind(size)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MissingPreview {
    pub node_id: String,
    pub version_id: String,
}

pub async fn list_missing(
    pool: &AnyPool,
    mimes: &[&str],
    mime_prefixes: &[&str],
    max_source_bytes: i64,
    limit: i64,
) -> sqlx::Result<Vec<MissingPreview>> {
    if mimes.is_empty() && mime_prefixes.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder = QueryBuilder::new(
        "SELECT n.id AS node_id, v.id AS version_id FROM nodes n \
         JOIN file_versions v ON v.id = n.current_version_id \
         LEFT JOIN previews p ON p.version_id = v.id AND p.size = 'small' \
         WHERE n.kind = 'file' AND n.trashed_at IS NULL AND p.version_id IS NULL AND v.size_bytes <= ",
    );
    builder.push_bind(max_source_bytes).push(" AND (1 = 0");
    for mime in mimes {
        builder.push(" OR v.mime = ").push_bind(mime.to_string());
    }
    for prefix in mime_prefixes {
        builder.push(" OR v.mime LIKE ").push_bind(format!("{prefix}%"));
    }
    builder.push(") ORDER BY v.created_at DESC LIMIT ").push_bind(limit);
    builder.build_query_as::<MissingPreview>().fetch_all(pool).await
}
