use sqlx::AnyExecutor;

use crate::db::{DatabaseKind, Flag};
use crate::db::query_builder::QueryBuilder;
use crate::models::node::{ENCRYPTED_NAME_SUFFIX, Node, Owner};

pub const NODE_COLUMNS: &str = "n.id, n.owner_user_id, n.owner_group_id, n.parent_id, n.name, n.kind, \
     n.category, n.current_version_id, n.size_bytes, n.mime, n.created_by, n.created_at, \
     n.updated_at, n.trashed_at, n.color, \
     EXISTS (SELECT 1 FROM node_locks lock WHERE lock.node_id = n.id) AS is_locked, \
     EXISTS (SELECT 1 FROM encrypted_folders encrypted WHERE encrypted.node_id = n.id) AS is_encrypted_folder, \
     COALESCE( \
         (SELECT owner.display_name FROM users owner WHERE owner.id = n.owner_user_id), \
         (SELECT owner_group.name FROM user_groups owner_group WHERE owner_group.id = n.owner_group_id) \
     ) AS owner_name, \
     (SELECT owner.avatar_blob_id FROM users owner WHERE owner.id = n.owner_user_id) AS owner_avatar_blob_id, \
     (SELECT editor.display_name FROM users editor WHERE editor.id = COALESCE( \
         (SELECT version.created_by FROM file_versions version WHERE version.id = n.current_version_id), \
         n.created_by \
     )) AS modified_by_name";

const MAX_TREE_DEPTH: i64 = 1000;

pub struct NewNode<'a> {
    pub id: &'a str,
    pub owner: &'a Owner,
    pub parent_id: Option<&'a str>,
    pub name: &'a str,
    pub kind: &'a str,
    pub category: &'a str,
    pub current_version_id: Option<&'a str>,
    pub size_bytes: i64,
    pub mime: Option<&'a str>,
    pub created_by: &'a str,
    pub created_at: i64,
}

pub struct CurrentVersionUpdate<'a> {
    pub version_id: &'a str,
    pub size_bytes: i64,
    pub mime: &'a str,
    pub category: &'a str,
}

pub struct ChildPosition {
    pub kind: String,
    pub name: String,
    pub id: String,
}

pub async fn find_by_id<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Option<Node>> {
    let sql = format!("SELECT {NODE_COLUMNS} FROM nodes n WHERE n.id = $1");
    sqlx::query_as::<_, Node>(&sql)
        .bind(node_id)
        .fetch_optional(executor)
        .await
}

pub async fn find_live_child<'e, E: AnyExecutor<'e>>(
    executor: E,
    owner: &Owner,
    parent_id: Option<&str>,
    name: &str,
) -> sqlx::Result<Option<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.trashed_at IS NULL AND n.name = $1 \
         AND COALESCE(n.owner_user_id, n.owner_group_id) = $2 AND COALESCE(n.parent_id, '') = $3"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(name)
        .bind(owner.id())
        .bind(parent_id.unwrap_or_default())
        .fetch_optional(executor)
        .await
}

pub async fn ancestor_chain<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "WITH RECURSIVE chain(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT parent.parent_id, chain.depth + 1 FROM nodes parent \
             JOIN chain ON parent.id = chain.id \
             WHERE parent.parent_id IS NOT NULL AND chain.depth < $2 \
         ) \
         SELECT {NODE_COLUMNS} FROM nodes n JOIN chain ON n.id = chain.id ORDER BY chain.depth DESC"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(node_id)
        .bind(MAX_TREE_DEPTH)
        .fetch_all(executor)
        .await
}

pub async fn subtree<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "WITH RECURSIVE subtree(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT child.id, subtree.depth + 1 FROM nodes child \
             JOIN subtree ON child.parent_id = subtree.id \
             WHERE subtree.depth < $2 \
         ) \
         SELECT {NODE_COLUMNS} FROM nodes n JOIN subtree ON n.id = subtree.id ORDER BY subtree.depth"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(node_id)
        .bind(MAX_TREE_DEPTH)
        .fetch_all(executor)
        .await
}

pub async fn list_children<'e, E: AnyExecutor<'e>>(
    executor: E,
    owner: &Owner,
    parent_id: Option<&str>,
    after: Option<&ChildPosition>,
    limit: i64,
) -> sqlx::Result<Vec<Node>> {
    let mut query = QueryBuilder::new(format!(
        "SELECT {NODE_COLUMNS} FROM nodes n WHERE n.trashed_at IS NULL AND "
    ));

    match parent_id {
        Some(parent_id) => {
            query.push("n.parent_id = ").push_bind(parent_id.to_string());
        }
        None => {
            query
                .push("n.parent_id IS NULL AND COALESCE(n.owner_user_id, n.owner_group_id) = ")
                .push_bind(owner.id().to_string());
        }
    }

    if let Some(position) = after {
        query
            .push(" AND (n.kind < ")
            .push_bind(position.kind.clone())
            .push(" OR (n.kind = ")
            .push_bind(position.kind.clone())
            .push(" AND (LOWER(n.name) > LOWER(")
            .push_bind(position.name.clone())
            .push(") OR (LOWER(n.name) = LOWER(")
            .push_bind(position.name.clone())
            .push(") AND n.id > ")
            .push_bind(position.id.clone())
            .push("))))");
    }

    query
        .push(" ORDER BY n.kind DESC, LOWER(n.name), n.id LIMIT ")
        .push_bind(limit);

    query.build_query_as::<Node>().fetch_all(executor).await
}

pub async fn list_trashed<'e, E: AnyExecutor<'e>>(executor: E, owner_user_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.owner_user_id = $1 AND n.trashed_at IS NOT NULL \
         ORDER BY n.trashed_at DESC"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(owner_user_id)
        .fetch_all(executor)
        .await
}

pub async fn list_group_trashed<'e, E: AnyExecutor<'e>>(executor: E, group_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.owner_group_id = $1 AND n.trashed_at IS NOT NULL \
         ORDER BY n.trashed_at DESC"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(group_id)
        .fetch_all(executor)
        .await
}

pub struct TrashExpiry<'a> {
    pub now: i64,
    pub server_days: Option<i64>,
    pub preferences_key: &'a str,
    pub limit: i64,
}

pub async fn list_expired_trash<'e, E: AnyExecutor<'e>>(
    executor: E,
    kind: DatabaseKind,
    expiry: &TrashExpiry<'_>,
) -> sqlx::Result<Vec<String>> {
    let user_days = kind.json_integer("p.value", "trash_retention_days");
    let chosen_days = format!("COALESCE({user_days}, g.trash_retention_days)");
    let sql = format!(
        "SELECT id FROM ( \
             SELECT n.id, n.trashed_at, \
                 CASE \
                     WHEN {chosen_days} IS NULL THEN $1 \
                     WHEN $1 IS NULL OR {chosen_days} < $1 THEN {chosen_days} \
                     ELSE $1 \
                 END AS retention_days \
             FROM nodes n \
             LEFT JOIN user_preferences p ON p.user_id = n.owner_user_id AND p.key = $2 \
             LEFT JOIN user_groups g ON g.id = n.owner_group_id \
             WHERE n.trashed_at IS NOT NULL \
         ) trashed WHERE retention_days IS NOT NULL AND trashed_at < $3 - retention_days * 86400 LIMIT $4"
    );
    sqlx::query_scalar(&sql)
        .bind(expiry.server_days)
        .bind(expiry.preferences_key)
        .bind(expiry.now)
        .bind(expiry.limit)
        .fetch_all(executor)
        .await
}

pub async fn set_color<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str, color: Option<&str>) -> sqlx::Result<()> {
    sqlx::query("UPDATE nodes SET color = $1 WHERE id = $2")
        .bind(color)
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn list_recent_files<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    limit: i64,
) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         LEFT JOIN node_opens o ON o.node_id = n.id AND o.user_id = $1 \
         WHERE n.trashed_at IS NULL AND n.kind = 'file' AND (n.owner_user_id = $1 OR o.opened_at IS NOT NULL) \
         AND n.name NOT LIKE '%{ENCRYPTED_NAME_SUFFIX}' \
         ORDER BY CASE WHEN n.updated_at > COALESCE(o.opened_at, 0) THEN n.updated_at ELSE o.opened_at END DESC LIMIT $2"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(user_id)
        .bind(limit)
        .fetch_all(executor)
        .await
}

pub struct PhotoFilter<'a> {
    pub category: Option<&'a str>,
    pub starred_only: bool,
}

pub async fn list_photos<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    filter: &PhotoFilter<'_>,
    before: Option<(i64, &str)>,
    limit: i64,
) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.owner_user_id = $1 AND n.kind = 'file' AND n.trashed_at IS NULL \
         AND n.category IN ('image', 'video') \
         AND ($5 IS NULL OR n.category = $5) \
         AND ($6 = 0 OR n.id IN (SELECT star.node_id FROM stars star WHERE star.user_id = $1)) \
         AND ($2 IS NULL OR n.created_at < $2 OR (n.created_at = $2 AND n.id < $3)) \
         ORDER BY n.created_at DESC, n.id DESC LIMIT $4"
    );
    let (before_time, before_id) = before.unzip();
    sqlx::query_as::<_, Node>(&sql)
        .bind(user_id)
        .bind(before_time)
        .bind(before_id)
        .bind(limit)
        .bind(filter.category)
        .bind(Flag(filter.starred_only))
        .fetch_all(executor)
        .await
}

pub async fn list_starred<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n JOIN stars s ON s.node_id = n.id \
         WHERE s.user_id = $1 AND n.trashed_at IS NULL \
         ORDER BY s.created_at DESC"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(user_id)
        .fetch_all(executor)
        .await
}

pub async fn list_shared_with<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.trashed_at IS NULL AND n.id IN (SELECT g.node_id FROM node_grants g WHERE g.user_id = $1 \
            OR g.group_id IN (SELECT group_id FROM group_members WHERE user_id = $2)) \
         ORDER BY LOWER(n.name)"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(user_id)
        .bind(user_id)
        .fetch_all(executor)
        .await
}

pub async fn list_shared_by<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str) -> sqlx::Result<Vec<Node>> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM nodes n \
         WHERE n.trashed_at IS NULL AND ( \
            EXISTS (SELECT 1 FROM node_grants g WHERE g.node_id = n.id AND g.created_by = $1) \
            OR EXISTS (SELECT 1 FROM shares s WHERE s.node_id = n.id AND s.created_by = $2 AND s.revoked_at IS NULL) \
         ) ORDER BY LOWER(n.name)"
    );
    sqlx::query_as::<_, Node>(&sql)
        .bind(user_id)
        .bind(user_id)
        .fetch_all(executor)
        .await
}

pub async fn insert<'e, E: AnyExecutor<'e>>(executor: E, node: &NewNode<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO nodes (id, owner_user_id, owner_group_id, parent_id, name, kind, category, \
         current_version_id, size_bytes, mime, created_by, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(node.id)
    .bind(node.owner.user_id())
    .bind(node.owner.group_id())
    .bind(node.parent_id)
    .bind(node.name)
    .bind(node.kind)
    .bind(node.category)
    .bind(node.current_version_id)
    .bind(node.size_bytes)
    .bind(node.mime)
    .bind(node.created_by)
    .bind(node.created_at)
    .bind(node.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_location<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    name: &str,
    parent_id: Option<&str>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE nodes SET name = $1, parent_id = $2, updated_at = $3 WHERE id = $4")
        .bind(name)
        .bind(parent_id)
        .bind(updated_at)
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_current_version<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    update: &CurrentVersionUpdate<'_>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE nodes SET current_version_id = $1, size_bytes = $2, mime = $3, category = $4, updated_at = $5 \
         WHERE id = $6",
    )
    .bind(update.version_id)
    .bind(update.size_bytes)
    .bind(update.mime)
    .bind(update.category)
    .bind(updated_at)
    .bind(node_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn set_trashed<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    trashed_at: i64,
    trashed_by: &str,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE nodes SET trashed_at = $1, trashed_by = $2 WHERE id = $3")
        .bind(trashed_at)
        .bind(trashed_by)
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn restore<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    name: &str,
    parent_id: Option<&str>,
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE nodes SET trashed_at = NULL, trashed_by = NULL, name = $1, parent_id = $2, updated_at = $3 \
         WHERE id = $4",
    )
    .bind(name)
    .bind(parent_id)
    .bind(updated_at)
    .bind(node_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_subtree<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "DELETE FROM nodes WHERE id IN ( \
             WITH RECURSIVE subtree(id, depth) AS ( \
                 SELECT $1, 0 \
                 UNION ALL \
                 SELECT child.id, subtree.depth + 1 FROM nodes child \
                 JOIN subtree ON child.parent_id = subtree.id \
                 WHERE subtree.depth < $2 \
             ) \
             SELECT id FROM subtree \
         )",
    )
    .bind(node_id)
    .bind(MAX_TREE_DEPTH)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn grant_roles<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    user_id: &str,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE chain(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT parent.parent_id, chain.depth + 1 FROM nodes parent \
             JOIN chain ON parent.id = chain.id \
             WHERE parent.parent_id IS NOT NULL AND chain.depth < $2 \
         ) \
         SELECT g.role FROM node_grants g JOIN chain ON g.node_id = chain.id \
         WHERE g.user_id = $3 \
            OR g.group_id IN (SELECT group_id FROM group_members WHERE user_id = $4)",
    )
    .bind(node_id)
    .bind(MAX_TREE_DEPTH)
    .bind(user_id)
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn storage_used<'e, E: AnyExecutor<'e>>(executor: E, owner: &Owner) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT CAST(COALESCE(SUM(v.size_bytes), 0) AS BIGINT) FROM file_versions v \
         JOIN nodes n ON n.id = v.node_id \
         WHERE COALESCE(n.owner_user_id, n.owner_group_id) = $1",
    )
    .bind(owner.id())
    .fetch_one(executor)
    .await
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StorageBreakdown {
    pub current_bytes: i64,
    pub old_version_bytes: i64,
    pub trash_bytes: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CategoryTotal {
    pub category: String,
    pub file_count: i64,
    pub bytes: i64,
}

pub async fn storage_by_category<'e, E: AnyExecutor<'e>>(executor: E, owner_user_id: &str) -> sqlx::Result<Vec<CategoryTotal>> {
    sqlx::query_as::<_, CategoryTotal>(
        "SELECT n.category AS category, COUNT(*) AS file_count, CAST(COALESCE(SUM(v.size_bytes), 0) AS BIGINT) AS bytes \
         FROM nodes n JOIN file_versions v ON v.id = n.current_version_id \
         WHERE n.owner_user_id = $1 AND n.kind = 'file' AND n.trashed_at IS NULL \
         GROUP BY n.category ORDER BY bytes DESC",
    )
    .bind(owner_user_id)
    .fetch_all(executor)
    .await
}

pub async fn site_storage_by_category<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<Vec<CategoryTotal>> {
    sqlx::query_as::<_, CategoryTotal>(
        "SELECT n.category AS category, COUNT(*) AS file_count, CAST(COALESCE(SUM(v.size_bytes), 0) AS BIGINT) AS bytes \
         FROM nodes n JOIN file_versions v ON v.id = n.current_version_id \
         WHERE n.kind = 'file' AND n.trashed_at IS NULL \
         GROUP BY n.category ORDER BY bytes DESC",
    )
    .fetch_all(executor)
    .await
}

pub async fn site_storage_breakdown<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<StorageBreakdown> {
    sqlx::query_as::<_, StorageBreakdown>(
        "SELECT \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NULL AND v.id = n.current_version_id THEN v.size_bytes END), 0) AS BIGINT) AS current_bytes, \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NULL AND v.id <> COALESCE(n.current_version_id, '') THEN v.size_bytes END), 0) AS BIGINT) AS old_version_bytes, \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NOT NULL THEN v.size_bytes END), 0) AS BIGINT) AS trash_bytes \
         FROM file_versions v JOIN nodes n ON n.id = v.node_id",
    )
    .fetch_one(executor)
    .await
}

pub async fn storage_breakdown<'e, E: AnyExecutor<'e>>(executor: E, owner_user_id: &str) -> sqlx::Result<StorageBreakdown> {
    sqlx::query_as::<_, StorageBreakdown>(
        "SELECT \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NULL AND v.id = n.current_version_id THEN v.size_bytes END), 0) AS BIGINT) AS current_bytes, \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NULL AND v.id <> COALESCE(n.current_version_id, '') THEN v.size_bytes END), 0) AS BIGINT) AS old_version_bytes, \
         CAST(COALESCE(SUM(CASE WHEN n.trashed_at IS NOT NULL THEN v.size_bytes END), 0) AS BIGINT) AS trash_bytes \
         FROM file_versions v JOIN nodes n ON n.id = v.node_id WHERE n.owner_user_id = $1",
    )
    .bind(owner_user_id)
    .fetch_one(executor)
    .await
}
