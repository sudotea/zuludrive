use sqlx::AnyPool;

use crate::db::query_builder::QueryBuilder;

#[allow(dead_code)]
#[derive(utoipa::ToSchema)]
#[schema(rename_all = "snake_case")]
pub enum MailDeliveryStatus {
    Sent,
    Failed,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, utoipa::ToSchema)]
pub struct MailLogEntry {
    pub id: String,
    pub recipient: String,
    pub subject: String,
    pub kind: String,
    #[schema(value_type = MailDeliveryStatus)]
    pub status: String,
    pub error: Option<String>,
    pub created_at: i64,
}

pub struct NewMailLogEntry<'a> {
    pub id: &'a str,
    pub recipient: &'a str,
    pub subject: &'a str,
    pub kind: &'a str,
    pub status: &'a str,
    pub error: Option<&'a str>,
    pub created_at: i64,
}

pub async fn insert(pool: &AnyPool, entry: &NewMailLogEntry<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO mail_log (id, recipient, subject, kind, status, error, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(entry.id)
    .bind(entry.recipient)
    .bind(entry.subject)
    .bind(entry.kind)
    .bind(entry.status)
    .bind(entry.error)
    .bind(entry.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list(
    pool: &AnyPool,
    status: Option<&str>,
    before: Option<i64>,
    limit: i64,
) -> sqlx::Result<Vec<MailLogEntry>> {
    let mut query = QueryBuilder::new(
        "SELECT id, recipient, subject, kind, status, error, created_at FROM mail_log WHERE 1 = 1",
    );
    if let Some(status) = status {
        query.push(" AND status = ").push_bind(status.to_string());
    }
    if let Some(before) = before {
        query.push(" AND created_at < ").push_bind(before);
    }
    query.push(" ORDER BY created_at DESC LIMIT ").push_bind(limit);
    query.build_query_as::<MailLogEntry>().fetch_all(pool).await
}
