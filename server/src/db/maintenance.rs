use std::collections::HashSet;

use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MissingBlobVersion {
    pub version_id: String,
    pub node_id: String,
    pub node_name: String,
}

pub async fn referenced_blob_ids(pool: &AnyPool) -> sqlx::Result<HashSet<String>> {
    let blob_ids: Vec<String> = sqlx::query_scalar(
        "SELECT blob_id FROM file_versions \
         UNION SELECT avatar_blob_id FROM users WHERE avatar_blob_id IS NOT NULL \
         UNION SELECT blob_id FROM previews WHERE blob_id IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    Ok(blob_ids.into_iter().collect())
}

pub async fn versions_with_blob(pool: &AnyPool, blob_id: &str) -> sqlx::Result<Vec<MissingBlobVersion>> {
    sqlx::query_as::<_, MissingBlobVersion>(
        "SELECT v.id AS version_id, v.node_id, n.name AS node_name \
         FROM file_versions v JOIN nodes n ON n.id = v.node_id WHERE v.blob_id = $1",
    )
    .bind(blob_id)
    .fetch_all(pool)
    .await
}

pub async fn backup_into(pool: &AnyPool, destination: &str) -> sqlx::Result<()> {
    sqlx::query("VACUUM INTO $1").bind(destination).execute(pool).await?;
    Ok(())
}

pub async fn postgres_database_bytes(pool: &AnyPool) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT CAST(pg_database_size(current_database()) AS BIGINT)")
        .fetch_one(pool)
        .await
}
