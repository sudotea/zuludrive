use sqlx::{Any, AnyExecutor, Transaction};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct VersionBlob {
    pub node_id: String,
    pub blob_id: String,
    pub size_bytes: i64,
}

pub struct CompressedVersion<'a> {
    pub version_id: &'a str,
    pub old_blob_id: &'a str,
    pub new_blob_id: &'a str,
    pub size_bytes: i64,
    pub sha256: &'a str,
}

pub async fn find_version_blob<'e, E: AnyExecutor<'e>>(executor: E, version_id: &str) -> sqlx::Result<Option<VersionBlob>> {
    sqlx::query_as::<_, VersionBlob>("SELECT node_id, blob_id, size_bytes FROM file_versions WHERE id = $1")
        .bind(version_id)
        .fetch_optional(executor)
        .await
}

pub async fn swap_version_blob(transaction: &mut Transaction<'_, Any>, version: &CompressedVersion<'_>) -> sqlx::Result<bool> {
    let updated = sqlx::query("UPDATE file_versions SET blob_id = $1, size_bytes = $2, sha256 = $3 WHERE id = $4 AND blob_id = $5")
        .bind(version.new_blob_id)
        .bind(version.size_bytes)
        .bind(version.sha256)
        .bind(version.version_id)
        .bind(version.old_blob_id)
        .execute(&mut **transaction)
        .await?;
    if updated.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query("UPDATE nodes SET size_bytes = $1 WHERE current_version_id = $2")
        .bind(version.size_bytes)
        .bind(version.version_id)
        .execute(&mut **transaction)
        .await?;
    Ok(true)
}
