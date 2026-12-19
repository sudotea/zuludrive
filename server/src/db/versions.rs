use sqlx::AnyExecutor;

use crate::db::Flag;
use crate::models::version::FileVersion;

const VERSION_COLUMNS: &str =
    "id, node_id, blob_id, size_bytes, sha256, mime, keep_forever, created_by, created_at";

pub struct NewVersion<'a> {
    pub id: &'a str,
    pub node_id: &'a str,
    pub blob_id: &'a str,
    pub size_bytes: i64,
    pub sha256: &'a str,
    pub mime: Option<&'a str>,
    pub created_by: &'a str,
    pub created_at: i64,
}

pub async fn insert<'e, E: AnyExecutor<'e>>(executor: E, version: &NewVersion<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO file_versions (id, node_id, blob_id, size_bytes, sha256, mime, created_by, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(version.id)
    .bind(version.node_id)
    .bind(version.blob_id)
    .bind(version.size_bytes)
    .bind(version.sha256)
    .bind(version.mime)
    .bind(version.created_by)
    .bind(version.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn find_for_node<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    version_id: &str,
) -> sqlx::Result<Option<FileVersion>> {
    let sql = format!("SELECT {VERSION_COLUMNS} FROM file_versions WHERE node_id = $1 AND id = $2");
    sqlx::query_as::<_, FileVersion>(&sql)
        .bind(node_id)
        .bind(version_id)
        .fetch_optional(executor)
        .await
}

pub async fn blob_ids_in_subtree<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE subtree(id) AS ( \
             SELECT $1 \
             UNION ALL \
             SELECT child.id FROM nodes child JOIN subtree ON child.parent_id = subtree.id \
         ) \
         SELECT DISTINCT v.blob_id FROM file_versions v JOIN subtree ON v.node_id = subtree.id",
    )
    .bind(node_id)
    .fetch_all(executor)
    .await
}

pub async fn blob_is_referenced<'e, E: AnyExecutor<'e>>(executor: E, blob_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS (SELECT 1 FROM file_versions WHERE blob_id = $1)")
        .bind(blob_id)
        .fetch_one(executor)
        .await
        .map(bool::from)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct VersionRow {
    pub id: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub mime: Option<String>,
    #[sqlx(try_from = "Flag")]
    pub keep_forever: bool,
    pub created_at: i64,
    pub created_by: Option<String>,
    pub created_by_name: Option<String>,
    pub created_by_avatar_blob_id: Option<String>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExpiredVersion {
    pub id: String,
    pub blob_id: String,
}

pub async fn list_for_node<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<VersionRow>> {
    sqlx::query_as::<_, VersionRow>(
        "SELECT v.id, v.size_bytes, v.sha256, v.mime, v.keep_forever, v.created_at, v.created_by, \
         u.display_name AS created_by_name, u.avatar_blob_id AS created_by_avatar_blob_id, v.label \
         FROM file_versions v LEFT JOIN users u ON u.id = v.created_by \
         WHERE v.node_id = $1 ORDER BY v.id DESC",
    )
    .bind(node_id)
    .fetch_all(executor)
    .await
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, version_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM file_versions WHERE id = $1")
        .bind(version_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_label<'e, E: AnyExecutor<'e>>(
    executor: E,
    version_id: &str,
    label: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE file_versions SET label = $1, keep_forever = CASE WHEN $2 IS NULL THEN keep_forever ELSE 1 END WHERE id = $3")
        .bind(label)
        .bind(label)
        .bind(version_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_keep_forever<'e, E: AnyExecutor<'e>>(
    executor: E,
    version_id: &str,
    keep_forever: bool,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE file_versions SET keep_forever = $1 WHERE id = $2")
        .bind(Flag(keep_forever))
        .bind(version_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn find_expired<'e, E: AnyExecutor<'e>>(
    executor: E,
    created_before: Option<i64>,
    keep_newest: Option<i64>,
    limit: i64,
) -> sqlx::Result<Vec<ExpiredVersion>> {
    sqlx::query_as::<_, ExpiredVersion>(
        "SELECT v.id, v.blob_id FROM file_versions v JOIN nodes n ON n.id = v.node_id \
         WHERE v.keep_forever = 0 AND v.id <> COALESCE(n.current_version_id, '') \
         AND ( ($1 IS NOT NULL AND v.created_at < $1) \
            OR ($2 IS NOT NULL AND (SELECT COUNT(*) FROM file_versions newer \
                 WHERE newer.node_id = v.node_id AND newer.id > v.id) >= $2) ) \
         LIMIT $3",
    )
    .bind(created_before)
    .bind(keep_newest)
    .bind(limit)
    .fetch_all(executor)
    .await
}

pub async fn created_at(pool: &sqlx::AnyPool, version_id: &str) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar("SELECT created_at FROM file_versions WHERE id = $1")
        .bind(version_id)
        .fetch_optional(pool)
        .await
}
