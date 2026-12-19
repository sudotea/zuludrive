use crate::db::{Database, DatabaseKind, content_index};

pub async fn rebuild(database: &Database) -> sqlx::Result<()> {
    if database.kind == DatabaseKind::Sqlite {
        sqlx::query("INSERT INTO nodes_fts (nodes_fts) VALUES ('rebuild')")
            .execute(&database.writer)
            .await?;
    }
    content_index::clear(&database.writer, database.kind).await
}
