use sqlx::AnyExecutor;

use crate::db::Flag;

const MAX_TREE_DEPTH: i64 = 1000;

pub async fn password_hash<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT password_hash FROM node_locks WHERE node_id = $1")
        .bind(node_id)
        .fetch_optional(executor)
        .await
}

pub async fn set<'e, E: AnyExecutor<'e>>(
    executor: E,
    node_id: &str,
    password_hash: &str,
    created_by: &str,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_locks (node_id, password_hash, created_by, created_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (node_id) DO UPDATE SET password_hash = excluded.password_hash, \
         created_by = excluded.created_by, created_at = excluded.created_at",
    )
    .bind(node_id)
    .bind(password_hash)
    .bind(created_by)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn remove<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM node_locks WHERE node_id = $1")
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn forget_unlocks<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM node_unlocks WHERE node_id = $1")
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn locked_ancestors<'e, E: AnyExecutor<'e>>(executor: E, node_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE chain(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT parent.parent_id, chain.depth + 1 FROM nodes parent \
             JOIN chain ON parent.id = chain.id \
             WHERE parent.parent_id IS NOT NULL AND chain.depth < $2 \
         ) \
         SELECT l.node_id FROM chain JOIN node_locks l ON l.node_id = chain.id",
    )
    .bind(node_id)
    .bind(MAX_TREE_DEPTH)
    .fetch_all(executor)
    .await
}

pub async fn locked_in_subtree<'e, E: AnyExecutor<'e>>(executor: E, root_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "WITH RECURSIVE subtree(id, depth) AS ( \
             SELECT $1, 0 \
             UNION ALL \
             SELECT child.id, subtree.depth + 1 FROM nodes child \
             JOIN subtree ON child.parent_id = subtree.id \
             WHERE subtree.depth < $2 \
         ) \
         SELECT l.node_id FROM subtree JOIN node_locks l ON l.node_id = subtree.id",
    )
    .bind(root_id)
    .bind(MAX_TREE_DEPTH)
    .fetch_all(executor)
    .await
}

pub async fn is_unlocked<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    node_id: &str,
    now: i64,
) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, Flag>("SELECT EXISTS (SELECT 1 FROM node_unlocks WHERE user_id = $1 AND node_id = $2 AND expires_at > $3)")
        .bind(user_id)
        .bind(node_id)
        .bind(now)
        .fetch_one(executor)
        .await
        .map(bool::from)
}

pub async fn record_unlock<'e, E: AnyExecutor<'e>>(
    executor: E,
    user_id: &str,
    node_id: &str,
    expires_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO node_unlocks (user_id, node_id, expires_at) VALUES ($1, $2, $3) \
         ON CONFLICT (user_id, node_id) DO UPDATE SET expires_at = excluded.expires_at",
    )
    .bind(user_id)
    .bind(node_id)
    .bind(expires_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn forget_user_unlock<'e, E: AnyExecutor<'e>>(executor: E, user_id: &str, node_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM node_unlocks WHERE user_id = $1 AND node_id = $2")
        .bind(user_id)
        .bind(node_id)
        .execute(executor)
        .await?;
    Ok(())
}
