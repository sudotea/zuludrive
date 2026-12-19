use sqlx::AnyExecutor;

use crate::db::Flag;

const SHARE_COLUMNS: &str = "id, node_id, token_hash, link_type, password_hash, expires_at, created_by, revoked_at, \
     uploader_name, max_file_bytes, link_role";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ShareRecord {
    pub id: String,
    pub node_id: String,
    pub token_hash: String,
    pub link_type: String,
    pub password_hash: Option<String>,
    pub expires_at: Option<i64>,
    pub created_by: String,
    pub revoked_at: Option<i64>,
    pub uploader_name: String,
    pub max_file_bytes: Option<i64>,
    pub link_role: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ShareListRow {
    pub id: String,
    pub link_type: String,
    #[sqlx(try_from = "Flag")]
    pub has_password: bool,
    pub expires_at: Option<i64>,
    pub download_limit: Option<i64>,
    pub download_count: i64,
    pub created_at: i64,
    pub created_by_name: Option<String>,
    pub uploader_name: String,
    pub max_file_bytes: Option<i64>,
    pub link_role: String,
}

pub struct NewShare<'a> {
    pub id: &'a str,
    pub node_id: &'a str,
    pub token_hash: &'a str,
    pub link_type: &'a str,
    pub password_hash: Option<&'a str>,
    pub expires_at: Option<i64>,
    pub download_limit: Option<i64>,
    pub created_by: &'a str,
    pub created_at: i64,
    pub uploader_name: &'a str,
    pub max_file_bytes: Option<i64>,
    pub link_role: &'a str,
}

pub struct AccessLogEntry<'a> {
    pub share_id: &'a str,
    pub action: &'a str,
    pub node_id: Option<&'a str>,
    pub client_ip: &'a str,
    pub user_agent: Option<&'a str>,
    pub uploader_name: Option<&'a str>,
    pub created_at: i64,
}

pub async fn insert<'e, E: AnyExecutor<'e>>(executor: E, share: &NewShare<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO shares (id, node_id, token_hash, link_type, password_hash, expires_at, \
         download_limit, created_by, created_at, uploader_name, max_file_bytes, link_role) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(share.id)
    .bind(share.node_id)
    .bind(share.token_hash)
    .bind(share.link_type)
    .bind(share.password_hash)
    .bind(share.expires_at)
    .bind(share.download_limit)
    .bind(share.created_by)
    .bind(share.created_at)
    .bind(share.uploader_name)
    .bind(share.max_file_bytes)
    .bind(share.link_role)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn find_active_by_token_hash<'e, E: AnyExecutor<'e>>(
    executor: E,
    token_hash: &str,
) -> sqlx::Result<Option<ShareRecord>> {
    let sql = format!("SELECT {SHARE_COLUMNS} FROM shares WHERE token_hash = $1 AND revoked_at IS NULL");
    sqlx::query_as::<_, ShareRecord>(&sql)
        .bind(token_hash)
        .fetch_optional(executor)
        .await
}

pub async fn find_by_id<'e, E: AnyExecutor<'e>>(executor: E, share_id: &str) -> sqlx::Result<Option<ShareRecord>> {
    let sql = format!("SELECT {SHARE_COLUMNS} FROM shares WHERE id = $1");
    sqlx::query_as::<_, ShareRecord>(&sql)
        .bind(share_id)
        .fetch_optional(executor)
        .await
}

pub async fn list_for_node<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<ShareListRow>> {
    sqlx::query_as::<_, ShareListRow>(
        "SELECT s.id, s.link_type, (s.password_hash IS NOT NULL) AS has_password, s.expires_at, \
         s.download_limit, s.download_count, s.created_at, u.display_name AS created_by_name, \
         s.uploader_name, s.max_file_bytes, s.link_role \
         FROM shares s LEFT JOIN users u ON u.id = s.created_by \
         WHERE s.node_id = $1 AND s.revoked_at IS NULL ORDER BY s.created_at DESC",
    )
    .bind(node_id)
    .fetch_all(executor)
    .await
}

pub async fn revoke<'e, E: AnyExecutor<'e>>(executor: E, share_id: &str, revoked_at: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE shares SET revoked_at = $1 WHERE id = $2")
        .bind(revoked_at)
        .bind(share_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn try_count_download<'e, E: AnyExecutor<'e>>(executor: E, share_id: &str) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE shares SET download_count = download_count + 1 \
         WHERE id = $1 AND (download_limit IS NULL OR download_count < download_limit)",
    )
    .bind(share_id)
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn log_access<'e, E: AnyExecutor<'e>>(executor: E, entry: &AccessLogEntry<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO share_access_log (share_id, action, node_id, client_ip, user_agent, uploader_name, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(entry.share_id)
    .bind(entry.action)
    .bind(entry.node_id)
    .bind(entry.client_ip)
    .bind(entry.user_agent)
    .bind(entry.uploader_name)
    .bind(entry.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AccessLogRow {
    pub action: String,
    pub node_name: Option<String>,
    pub client_ip: Option<String>,
    pub user_agent: Option<String>,
    pub uploader_name: Option<String>,
    pub created_at: i64,
}

pub async fn list_access_log<'e, E: AnyExecutor<'e>>(
    executor: E,
    share_id: &str,
    limit: i64,
) -> sqlx::Result<Vec<AccessLogRow>> {
    sqlx::query_as::<_, AccessLogRow>(
        "SELECT l.action, n.name AS node_name, l.client_ip, l.user_agent, l.uploader_name, l.created_at \
         FROM share_access_log l LEFT JOIN nodes n ON n.id = l.node_id \
         WHERE l.share_id = $1 ORDER BY l.id DESC LIMIT $2",
    )
    .bind(share_id)
    .bind(limit)
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MyShareRow {
    pub id: String,
    pub node_id: String,
    pub node_name: String,
    pub node_kind: String,
    pub link_type: String,
    #[sqlx(try_from = "Flag")]
    pub has_password: bool,
    pub expires_at: Option<i64>,
    pub download_limit: Option<i64>,
    pub download_count: i64,
    pub created_at: i64,
}

pub async fn list_created_by<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<MyShareRow>> {
    sqlx::query_as::<_, MyShareRow>(
        "SELECT s.id, s.node_id, n.name AS node_name, n.kind AS node_kind, s.link_type, \
         (s.password_hash IS NOT NULL) AS has_password, s.expires_at, s.download_limit, s.download_count, s.created_at \
         FROM shares s JOIN nodes n ON n.id = s.node_id \
         WHERE s.created_by = $1 AND s.revoked_at IS NULL ORDER BY s.created_at DESC",
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}
