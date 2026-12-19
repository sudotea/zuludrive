use serde_json::Value;
use sqlx::AnyPool;

#[derive(Debug, Default)]
pub struct AuditEntry<'a> {
    pub actor_user_id: Option<&'a str>,
    pub action: &'a str,
    pub target_kind: Option<&'a str>,
    pub target_id: Option<&'a str>,
    pub client_ip: Option<String>,
    pub details: Option<Value>,
}

pub async fn insert(pool: &AnyPool, entry: &AuditEntry<'_>, created_at: i64) -> sqlx::Result<()> {
    let details = entry.details.as_ref().map(Value::to_string);

    sqlx::query(
        "INSERT INTO audit_log (actor_user_id, action, target_kind, target_id, client_ip, details, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(entry.actor_user_id)
    .bind(entry.action)
    .bind(entry.target_kind)
    .bind(entry.target_id)
    .bind(entry.client_ip.as_deref())
    .bind(details)
    .bind(created_at)
    .execute(pool)
    .await?;
    Ok(())
}
