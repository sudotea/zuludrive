use serde::{Deserialize, Serialize};

use crate::db::admin::{self, AuditFilter};
use crate::db::Database;
use crate::error::AppResult;
use crate::services::files::collections::escape_like;

const DEFAULT_PAGE_SIZE: i64 = 50;
const MAX_PAGE_SIZE: i64 = 200;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AuditQuery {
    pub action: Option<String>,
    pub actor: Option<String>,
    pub before: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuditEntryView {
    pub id: i64,
    pub action: String,
    pub target_kind: Option<String>,
    pub target_id: Option<String>,
    pub client_ip: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: i64,
    pub actor_name: Option<String>,
    pub actor_email: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuditPage {
    pub entries: Vec<AuditEntryView>,
    pub next_before: Option<i64>,
}

fn non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|text| !text.is_empty())
}

pub async fn list(database: &Database, query: &AuditQuery) -> AppResult<AuditPage> {
    let page_size = query.limit.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
    let actor_pattern = non_empty(&query.actor).map(|actor| format!("%{}%", escape_like(actor)));

    let filter = AuditFilter {
        action_prefix: non_empty(&query.action),
        actor_pattern: actor_pattern.as_deref(),
        before_id: query.before,
        limit: page_size + 1,
    };

    let mut rows = admin::list_audit(&database.reader, &filter).await?;
    let has_more = rows.len() as i64 > page_size;
    rows.truncate(page_size as usize);
    let next_before = if has_more { rows.last().map(|row| row.id) } else { None };

    let entries = rows
        .into_iter()
        .map(|row| AuditEntryView {
            id: row.id,
            action: row.action,
            target_kind: row.target_kind,
            target_id: row.target_id,
            client_ip: row.client_ip,
            details: row.details.and_then(|details| serde_json::from_str(&details).ok()),
            created_at: row.created_at,
            actor_name: row.actor_name,
            actor_email: row.actor_email,
        })
        .collect();

    Ok(AuditPage { entries, next_before })
}
