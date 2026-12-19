use serde::Serialize;
use sqlx::AnyPool;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OwnedItem {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub kind: String,
    pub size_bytes: i64,
    pub mime: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub trashed_at: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct GroupMembership {
    pub group_id: String,
    pub group_name: String,
    pub role: String,
    pub added_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SharedItem {
    pub node_id: String,
    pub node_name: String,
    pub shared_with: Option<String>,
    pub role: String,
    pub created_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ShareLink {
    pub node_id: String,
    pub node_name: Option<String>,
    pub link_type: String,
    pub link_role: String,
    pub expires_at: Option<i64>,
    pub download_count: i64,
    pub created_at: i64,
    pub revoked_at: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AuthoredComment {
    pub id: String,
    pub node_id: String,
    pub node_name: Option<String>,
    pub body: String,
    pub quote: Option<String>,
    pub created_at: i64,
    pub edited_at: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RecordedAction {
    pub action: String,
    pub target_kind: Option<String>,
    pub target_id: Option<String>,
    pub client_ip: Option<String>,
    pub details: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ReceivedNotification {
    pub kind: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub read_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SignInSession {
    pub client_ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: i64,
    pub last_seen_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LinkedIdentity {
    pub provider: String,
    pub email: Option<String>,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PasskeySummary {
    pub name: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StoredPreference {
    pub key: String,
    pub value: String,
    pub updated_at: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StarredItem {
    pub node_id: String,
    pub node_name: Option<String>,
    pub created_at: i64,
}

pub async fn owned_items(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<OwnedItem>> {
    sqlx::query_as::<_, OwnedItem>(
        "SELECT id, parent_id, name, kind, size_bytes, mime, created_at, updated_at, trashed_at \
         FROM nodes WHERE owner_user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn group_memberships(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<GroupMembership>> {
    sqlx::query_as::<_, GroupMembership>(
        "SELECT g.id AS group_id, g.name AS group_name, m.role, m.added_at \
         FROM group_members m JOIN user_groups g ON g.id = m.group_id WHERE m.user_id = $1 ORDER BY m.added_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn shared_items(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<SharedItem>> {
    sqlx::query_as::<_, SharedItem>(
        "SELECT g.node_id, n.name AS node_name, COALESCE(u.email, grp.name) AS shared_with, g.role, g.created_at \
         FROM node_grants g JOIN nodes n ON n.id = g.node_id \
         LEFT JOIN users u ON u.id = g.user_id LEFT JOIN user_groups grp ON grp.id = g.group_id \
         WHERE g.created_by = $1 ORDER BY g.created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn share_links(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<ShareLink>> {
    sqlx::query_as::<_, ShareLink>(
        "SELECT s.node_id, n.name AS node_name, s.link_type, s.link_role, s.expires_at, s.download_count, \
         s.created_at, s.revoked_at FROM shares s LEFT JOIN nodes n ON n.id = s.node_id \
         WHERE s.created_by = $1 ORDER BY s.created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn authored_comments(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<AuthoredComment>> {
    sqlx::query_as::<_, AuthoredComment>(
        "SELECT c.id, c.node_id, n.name AS node_name, c.body, c.quote, c.created_at, c.edited_at \
         FROM node_comments c LEFT JOIN nodes n ON n.id = c.node_id \
         WHERE c.author_user_id = $1 ORDER BY c.created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn recorded_actions(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<RecordedAction>> {
    sqlx::query_as::<_, RecordedAction>(
        "SELECT action, target_kind, target_id, client_ip, details, created_at \
         FROM audit_log WHERE actor_user_id = $1 ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn notifications(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<ReceivedNotification>> {
    sqlx::query_as::<_, ReceivedNotification>(
        "SELECT kind, title, body, link, read_at, created_at FROM notifications \
         WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn sessions(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<SignInSession>> {
    sqlx::query_as::<_, SignInSession>(
        "SELECT client_ip, user_agent, created_at, last_seen_at, expires_at FROM sessions \
         WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn identities(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<LinkedIdentity>> {
    sqlx::query_as::<_, LinkedIdentity>(
        "SELECT provider, email, created_at, last_used_at FROM user_identities WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn passkeys(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<PasskeySummary>> {
    sqlx::query_as::<_, PasskeySummary>(
        "SELECT name, created_at, last_used_at FROM user_passkeys WHERE user_id = $1 ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn preferences(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<StoredPreference>> {
    sqlx::query_as::<_, StoredPreference>(
        "SELECT key, value, updated_at FROM user_preferences WHERE user_id = $1 ORDER BY key",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn starred_items(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<StarredItem>> {
    sqlx::query_as::<_, StarredItem>(
        "SELECT s.node_id, n.name AS node_name, s.created_at FROM stars s LEFT JOIN nodes n ON n.id = s.node_id \
         WHERE s.user_id = $1 ORDER BY s.created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
