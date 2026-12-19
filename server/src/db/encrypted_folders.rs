use sqlx::AnyExecutor;

const MAX_TREE_DEPTH: i64 = 1000;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FolderKeyRecord {
    pub salt: String,
    pub iterations: i64,
    pub wrapped_key: String,
}

pub struct NewFolderKey<'a> {
    pub node_id: &'a str,
    pub salt: &'a str,
    pub iterations: i64,
    pub wrapped_key: &'a str,
    pub now: i64,
}

pub async fn insert<'e, E: AnyExecutor<'e>>(executor: E, key: &NewFolderKey<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO encrypted_folders (node_id, salt, iterations, wrapped_key, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $5)",
    )
    .bind(key.node_id)
    .bind(key.salt)
    .bind(key.iterations)
    .bind(key.wrapped_key)
    .bind(key.now)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn find<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Option<FolderKeyRecord>> {
    sqlx::query_as::<_, FolderKeyRecord>("SELECT salt, iterations, wrapped_key FROM encrypted_folders WHERE node_id = $1")
        .bind(node_id)
        .fetch_optional(executor)
        .await
}

pub async fn replace_key<'e, E: AnyExecutor<'e>>(
    executor: E,
    previous_wrapped_key: &str,
    key: &NewFolderKey<'_>,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "UPDATE encrypted_folders SET salt = $1, iterations = $2, wrapped_key = $3, updated_at = $4 \
         WHERE node_id = $5 AND wrapped_key = $6",
    )
    .bind(key.salt)
    .bind(key.iterations)
    .bind(key.wrapped_key)
    .bind(key.now)
    .bind(key.node_id)
    .bind(previous_wrapped_key)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn encrypted_root<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE chain(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT parent.parent_id, chain.depth + 1 FROM nodes parent \
             JOIN chain ON parent.id = chain.id \
             WHERE parent.parent_id IS NOT NULL AND chain.depth < $2 \
         ) \
         SELECT e.node_id FROM chain JOIN encrypted_folders e ON e.node_id = chain.id \
         ORDER BY chain.depth DESC LIMIT 1",
    )
    .bind(node_id)
    .bind(MAX_TREE_DEPTH)
    .fetch_optional(executor)
    .await
}

pub async fn encrypted_folders_inside<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE subtree(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT child.id, subtree.depth + 1 FROM nodes child \
             JOIN subtree ON child.parent_id = subtree.id \
             WHERE subtree.depth < $2 \
         ) \
         SELECT e.node_id FROM subtree JOIN encrypted_folders e ON e.node_id = subtree.id LIMIT 1",
    )
    .bind(node_id)
    .bind(MAX_TREE_DEPTH)
    .fetch_all(executor)
    .await
}
