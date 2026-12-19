use sqlx::AnyPool;

use crate::db::{DatabaseKind, Flag};

pub const STATUS_INDEXED: &str = "indexed";
pub const STATUS_SKIPPED: &str = "skipped";
pub const STATUS_FAILED: &str = "failed";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PendingFile {
    pub node_id: String,
    pub name: String,
    pub version_id: String,
    pub blob_id: String,
    pub size_bytes: i64,
}

struct TextTableQueries {
    delete: &'static str,
    insert: &'static str,
    clear: &'static str,
}

fn text_table_queries(kind: DatabaseKind) -> TextTableQueries {
    match kind {
        DatabaseKind::Sqlite => TextTableQueries {
            delete: "DELETE FROM content_fts WHERE rowid = (SELECT rowid FROM nodes WHERE id = $1)",
            insert: "INSERT INTO content_fts (rowid, body) SELECT rowid, $2 FROM nodes WHERE id = $1",
            clear: "DELETE FROM content_fts",
        },
        DatabaseKind::Postgres => TextTableQueries {
            delete: "DELETE FROM content_text WHERE node_id = $1",
            insert: "INSERT INTO content_text (node_id, body) VALUES ($1, $2)",
            clear: "DELETE FROM content_text",
        },
    }
}

pub async fn pending_files(pool: &AnyPool, limit: i64) -> sqlx::Result<Vec<PendingFile>> {
    sqlx::query_as::<_, PendingFile>(
        "SELECT n.id AS node_id, n.name, v.id AS version_id, v.blob_id, v.size_bytes \
         FROM nodes n \
         JOIN file_versions v ON v.id = n.current_version_id \
         LEFT JOIN content_index ci ON ci.node_id = n.id \
         WHERE n.kind = 'file' AND n.trashed_at IS NULL \
         AND (ci.node_id IS NULL OR ci.version_id <> n.current_version_id) \
         ORDER BY n.updated_at DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

async fn version_is_current(connection: &mut sqlx::AnyConnection, file: &PendingFile) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS(SELECT 1 FROM nodes WHERE id = $1 AND current_version_id = $2)")
        .bind(&file.node_id)
        .bind(&file.version_id)
        .fetch_one(connection)
        .await
        .map(bool::from)
}

pub async fn save(
    pool: &AnyPool,
    kind: DatabaseKind,
    file: &PendingFile,
    text: Option<&str>,
    status: &str,
    now: i64,
) -> sqlx::Result<()> {
    let queries = text_table_queries(kind);
    let mut transaction = pool.begin().await?;
    if !version_is_current(&mut transaction, file).await? {
        return Ok(());
    }
    sqlx::query(queries.delete)
        .bind(&file.node_id)
        .execute(&mut *transaction)
        .await?;
    if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
        sqlx::query(queries.insert)
            .bind(&file.node_id)
            .bind(text.replace('\0', ""))
            .execute(&mut *transaction)
            .await?;
    }
    sqlx::query(
        "INSERT INTO content_index (node_id, version_id, status, indexed_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT(node_id) DO UPDATE SET version_id = excluded.version_id, status = excluded.status, \
         indexed_at = excluded.indexed_at",
    )
    .bind(&file.node_id)
    .bind(&file.version_id)
    .bind(status)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

pub async fn clear(pool: &AnyPool, kind: DatabaseKind) -> sqlx::Result<()> {
    let queries = text_table_queries(kind);
    let mut transaction = pool.begin().await?;
    sqlx::query(queries.clear).execute(&mut *transaction).await?;
    sqlx::query("DELETE FROM content_index").execute(&mut *transaction).await?;
    transaction.commit().await
}
