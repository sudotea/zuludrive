use sqlx::AnyPool;

use crate::db::query_builder::numbered_placeholders;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CommentRow {
    pub id: String,
    pub node_id: String,
    pub thread_id: Option<String>,
    pub author_user_id: Option<String>,
    pub author_name: Option<String>,
    pub author_email: Option<String>,
    pub author_avatar_blob_id: Option<String>,
    pub body: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
    pub resolved_at: Option<i64>,
    pub guest_name: Option<String>,
    pub anchor_from: Option<i64>,
    pub anchor_to: Option<i64>,
    pub quote: Option<String>,
    pub suggestion: Option<String>,
}

pub struct NewComment<'a> {
    pub id: &'a str,
    pub node_id: &'a str,
    pub thread_id: Option<&'a str>,
    pub author_user_id: Option<&'a str>,
    pub guest_name: Option<&'a str>,
    pub body: &'a str,
    pub anchor_from: Option<i64>,
    pub anchor_to: Option<i64>,
    pub quote: Option<&'a str>,
    pub suggestion: Option<&'a str>,
}

const COLUMNS: &str = "c.id, c.node_id, c.thread_id, c.author_user_id, u.display_name AS author_name, \
     u.email AS author_email, u.avatar_blob_id AS author_avatar_blob_id, c.body, c.created_at, c.edited_at, c.resolved_at, \
     c.guest_name, c.anchor_from, c.anchor_to, c.quote, c.suggestion";

pub async fn list_for_node(pool: &AnyPool, node_id: &str) -> sqlx::Result<Vec<CommentRow>> {
    sqlx::query_as::<_, CommentRow>(&format!(
        "SELECT {COLUMNS} FROM node_comments c LEFT JOIN users u ON u.id = c.author_user_id \
         WHERE c.node_id = $1 ORDER BY c.created_at, c.id"
    ))
    .bind(node_id)
    .fetch_all(pool)
    .await
}

pub async fn find(pool: &AnyPool, comment_id: &str) -> sqlx::Result<Option<CommentRow>> {
    sqlx::query_as::<_, CommentRow>(&format!(
        "SELECT {COLUMNS} FROM node_comments c LEFT JOIN users u ON u.id = c.author_user_id WHERE c.id = $1"
    ))
    .bind(comment_id)
    .fetch_optional(pool)
    .await
}

pub async fn insert(pool: &AnyPool, comment: &NewComment<'_>, now: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_comments (id, node_id, thread_id, author_user_id, guest_name, body, \
         anchor_from, anchor_to, quote, suggestion, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(comment.id)
    .bind(comment.node_id)
    .bind(comment.thread_id)
    .bind(comment.author_user_id)
    .bind(comment.guest_name)
    .bind(comment.body)
    .bind(comment.anchor_from)
    .bind(comment.anchor_to)
    .bind(comment.quote)
    .bind(comment.suggestion)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_body(pool: &AnyPool, comment_id: &str, body: &str, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE node_comments SET body = $1, edited_at = $2 WHERE id = $3")
        .bind(body)
        .bind(now)
        .bind(comment_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_resolved(pool: &AnyPool, thread_id: &str, resolved_by: Option<&str>, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE node_comments SET resolved_at = $1, resolved_by = $2 WHERE id = $3")
        .bind(resolved_by.map(|_| now))
        .bind(resolved_by)
        .bind(thread_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn mark_resolved(pool: &AnyPool, thread_id: &str, resolved_by: Option<&str>, now: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE node_comments SET resolved_at = $1, resolved_by = $2 WHERE id = $3")
        .bind(now)
        .bind(resolved_by)
        .bind(thread_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete(pool: &AnyPool, comment_id: &str) -> sqlx::Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM node_comments WHERE thread_id = $1")
        .bind(comment_id)
        .execute(&mut *transaction)
        .await?;
    sqlx::query("DELETE FROM node_comments WHERE id = $1")
        .bind(comment_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await
}

pub async fn thread_participants(pool: &AnyPool, thread_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT DISTINCT author_user_id FROM node_comments \
         WHERE (id = $1 OR thread_id = $1) AND author_user_id IS NOT NULL",
    )
    .bind(thread_id)
    .fetch_all(pool)
    .await
}

pub async fn open_thread_counts(pool: &AnyPool, node_ids: &[String]) -> sqlx::Result<Vec<(String, i64)>> {
    if node_ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = numbered_placeholders(1, node_ids.len());
    let sql = format!(
        "SELECT node_id, COUNT(*) FROM node_comments \
         WHERE thread_id IS NULL AND resolved_at IS NULL AND node_id IN ({placeholders}) GROUP BY node_id"
    );
    let mut query = sqlx::query_as::<_, (String, i64)>(&sql);
    for node_id in node_ids {
        query = query.bind(node_id);
    }
    query.fetch_all(pool).await
}
