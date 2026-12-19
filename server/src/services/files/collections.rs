use std::collections::{HashMap, HashSet};

use crate::clock::now_unix;
use crate::db::{Database, comments, node_opens, nodes, stars, tags};
use crate::error::AppResult;
use crate::models::node::{Node, NodeView, TagView};
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::services::preview_links;

const RECENT_LIMIT: usize = 50;

pub async fn to_views(database: &Database, user: &User, items: &[Node]) -> AppResult<Vec<NodeView>> {
    let starred_ids: HashSet<String> = stars::starred_node_ids(&database.reader, &user.id)
        .await?
        .into_iter()
        .collect();

    let node_ids: Vec<String> = items.iter().map(|node| node.id.clone()).collect();
    let mut tags_by_node: HashMap<String, Vec<TagView>> = HashMap::new();
    for row in tags::tags_for_nodes(&database.reader, &user.id, &node_ids).await? {
        tags_by_node.entry(row.node_id).or_default().push(TagView {
            id: row.id,
            name: row.name,
            color: row.color,
        });
    }

    let comment_counts: HashMap<String, i64> = comments::open_thread_counts(&database.reader, &node_ids)
        .await?
        .into_iter()
        .collect();

    Ok(items
        .iter()
        .map(|node| {
            NodeView::from(node)
                .with_comment_count(comment_counts.get(&node.id).copied().unwrap_or(0))
                .starred(starred_ids.contains(&node.id))
                .tagged(tags_by_node.remove(&node.id).unwrap_or_default())
                .with_preview_url(preview_links::url_for(node))
        })
        .collect())
}

pub async fn keep_visible(database: &Database, user: &User, candidates: Vec<Node>, limit: usize) -> AppResult<Vec<Node>> {
    let mut visible = Vec::new();

    for node in candidates {
        if visible.len() >= limit {
            break;
        }
        let chain = nodes::ancestor_chain(&database.reader, &node.id).await?;
        let inside_trash = chain.iter().any(Node::is_trashed);
        if !inside_trash && access::has_access(database, user, &node, Access::View).await? {
            visible.push(node);
        }
    }

    Ok(visible)
}

pub async fn recent(database: &Database, user: &User) -> AppResult<Vec<NodeView>> {
    let candidates = nodes::list_recent_files(&database.reader, &user.id, (RECENT_LIMIT * 2) as i64).await?;
    let visible = keep_visible(database, user, candidates, RECENT_LIMIT).await?;
    to_views(database, user, &visible).await
}

pub async fn starred(database: &Database, user: &User) -> AppResult<Vec<NodeView>> {
    let candidates = nodes::list_starred(&database.reader, &user.id).await?;
    let visible = keep_visible(database, user, candidates, usize::MAX).await?;
    to_views(database, user, &visible).await
}

pub async fn shared_with_me(database: &Database, user: &User) -> AppResult<Vec<NodeView>> {
    let candidates = nodes::list_shared_with(&database.reader, &user.id).await?;
    let visible = keep_visible(database, user, candidates, usize::MAX).await?;
    to_views(database, user, &visible).await
}

pub async fn shared_by_me(database: &Database, user: &User) -> AppResult<Vec<NodeView>> {
    let candidates = nodes::list_shared_by(&database.reader, &user.id).await?;
    let visible = keep_visible(database, user, candidates, usize::MAX).await?;
    to_views(database, user, &visible).await
}

pub async fn record_opened(database: &Database, user: &User, node_id: &str) -> AppResult<()> {
    let node = access::load_node(database, user, node_id, Access::View).await?;
    node_opens::record(&database.writer, &user.id, &node.id, now_unix()).await?;
    Ok(())
}

pub async fn set_starred(database: &Database, user: &User, node_id: &str, is_starred: bool) -> AppResult<()> {
    let node = access::load_node(database, user, node_id, Access::View).await?;
    if is_starred {
        stars::add(&database.writer, &user.id, &node.id, now_unix()).await?;
    } else {
        stars::remove(&database.writer, &user.id, &node.id).await?;
    }
    Ok(())
}

pub fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(escape_like("50%_off\\"), "50\\%\\_off\\\\");
        assert_eq!(escape_like("report"), "report");
    }
}
