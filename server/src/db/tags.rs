use sqlx::AnyExecutor;

use crate::db::query_builder::QueryBuilder;

use crate::models::node::TagView;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, utoipa::ToSchema)]
pub struct TagSummary {
    pub id: String,
    pub name: String,
    pub color: String,
    pub item_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct NodeTagRow {
    pub node_id: String,
    pub id: String,
    pub name: String,
    pub color: String,
}

pub async fn list_for_owner<'e, E: AnyExecutor<'e>>(executor: E, owner_user_id: &str) -> sqlx::Result<Vec<TagSummary>> {
    sqlx::query_as::<_, TagSummary>(
        "SELECT t.id, t.name, t.color, \
         (SELECT COUNT(*) FROM node_tags nt JOIN nodes n ON n.id = nt.node_id \
          WHERE nt.tag_id = t.id AND n.trashed_at IS NULL) AS item_count \
         FROM tags t WHERE t.owner_user_id = $1 ORDER BY LOWER(t.name)",
    )
    .bind(owner_user_id)
    .fetch_all(executor)
    .await
}

pub async fn find_owned<'e, E: AnyExecutor<'e>>(
    executor: E,
    owner_user_id: &str,
    tag_id: &str,
) -> sqlx::Result<Option<TagView>> {
    sqlx::query_as::<_, TagView>("SELECT id, name, color FROM tags WHERE id = $1 AND owner_user_id = $2")
        .bind(tag_id)
        .bind(owner_user_id)
        .fetch_optional(executor)
        .await
}

pub async fn insert<'e, E: AnyExecutor<'e>>(
    executor: E,
    tag_id: &str,
    owner_user_id: &str,
    name: &str,
    color: &str,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO tags (id, owner_user_id, name, color, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(tag_id)
        .bind(owner_user_id)
        .bind(name)
        .bind(color)
        .bind(created_at)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update<'e, E: AnyExecutor<'e>>(executor: E, tag_id: &str, name: &str, color: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE tags SET name = $1, color = $2 WHERE id = $3")
        .bind(name)
        .bind(color)
        .bind(tag_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, tag_id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM tags WHERE id = $1").bind(tag_id).execute(executor).await?;
    Ok(())
}

pub async fn tags_for_nodes<'e, E: AnyExecutor<'e>>(
    executor: E,
    owner_user_id: &str,
    node_ids: &[String],
) -> sqlx::Result<Vec<NodeTagRow>> {
    if node_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut query = QueryBuilder::new(
        "SELECT nt.node_id, t.id, t.name, t.color FROM node_tags nt JOIN tags t ON t.id = nt.tag_id \
         WHERE t.owner_user_id = ",
    );
    query
        .push_bind(owner_user_id.to_string())
        .push(" AND nt.node_id IN (")
        .push_bind_list(node_ids.iter().cloned())
        .push(") ORDER BY LOWER(t.name)");
    query.build_query_as::<NodeTagRow>().fetch_all(executor).await
}

pub async fn node_ids_with_tag<'e, E: AnyExecutor<'e>>(executor: E, tag_id: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT node_id FROM node_tags WHERE tag_id = $1")
        .bind(tag_id)
        .fetch_all(executor)
        .await
}

pub async fn replace_node_tags(
    connection: &mut sqlx::AnyConnection,
    owner_user_id: &str,
    node_id: &str,
    tag_ids: &[String],
) -> sqlx::Result<()> {
    sqlx::query(
        "DELETE FROM node_tags WHERE node_id = $1 \
         AND tag_id IN (SELECT id FROM tags WHERE owner_user_id = $2)",
    )
    .bind(node_id)
    .bind(owner_user_id)
    .execute(&mut *connection)
    .await?;
    for tag_id in tag_ids {
        sqlx::query("INSERT INTO node_tags (node_id, tag_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(node_id)
            .bind(tag_id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}
