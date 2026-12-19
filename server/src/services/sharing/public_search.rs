use std::collections::HashMap;

use serde::Serialize;

use crate::db::Database;
use crate::db::nodes::{self, NODE_COLUMNS};
use crate::db::query_builder::QueryBuilder;
use crate::error::{AppError, AppResult};
use crate::models::node::{KIND_FILE, Node, NodeView};
use crate::search::snippets;
use crate::search::text_match::{MIN_INDEXED_WORD_CHARACTERS, push_word_match};
use crate::services::files::collections::escape_like;
use crate::services::sharing::public::SharedAccess;

const MAX_RESULTS: i64 = 100;
const MAX_WORDS: usize = 8;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedSearchHit {
    pub item: NodeView,
    pub location: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedSearchResults {
    pub items: Vec<SharedSearchHit>,
    pub snippets: HashMap<String, String>,
}

async fn find_matches(database: &Database, access: &SharedAccess, words: &[String], include_content: bool) -> AppResult<Vec<Node>> {
    let mut builder = QueryBuilder::new(
        "WITH RECURSIVE inside(id) AS (SELECT id FROM nodes WHERE parent_id = ",
    );
    builder
        .push_bind(access.root.id.clone())
        .push(
            " AND trashed_at IS NULL UNION SELECT child.id FROM nodes child JOIN inside ON child.parent_id = inside.id \
             WHERE child.trashed_at IS NULL) ",
        )
        .push(format!("SELECT {NODE_COLUMNS} FROM nodes n WHERE n.id IN (SELECT id FROM inside)"));

    push_word_match(&mut builder, database.kind, words, include_content);
    for word in words.iter().filter(|word| word.chars().count() < MIN_INDEXED_WORD_CHARACTERS) {
        builder
            .push(" AND LOWER(n.name) LIKE LOWER(")
            .push_bind(format!("%{}%", escape_like(word)))
            .push(") ESCAPE '\\'");
    }
    builder
        .push(" ORDER BY n.kind DESC, LOWER(n.name) LIMIT ")
        .push_bind(MAX_RESULTS);
    Ok(builder.build_query_as::<Node>().fetch_all(&database.reader).await?)
}

async fn location_inside_share(database: &Database, access: &SharedAccess, node: &Node) -> AppResult<String> {
    let chain = nodes::ancestor_chain(&database.reader, &node.id).await?;
    Ok(chain
        .iter()
        .skip_while(|ancestor| ancestor.id != access.root.id)
        .skip(1)
        .filter(|ancestor| ancestor.id != node.id)
        .map(|ancestor| ancestor.name.as_str())
        .collect::<Vec<_>>()
        .join("/"))
}

pub async fn search(
    database: &Database,
    access: &SharedAccess,
    text: &str,
    include_content: bool,
) -> AppResult<SharedSearchResults> {
    if !access.link_type.allows_browsing() || !access.root.is_folder() {
        return Err(AppError::NotFound);
    }
    let words: Vec<String> = text.split_whitespace().take(MAX_WORDS).map(str::to_string).collect();
    if words.is_empty() {
        return Ok(SharedSearchResults {
            items: Vec::new(),
            snippets: HashMap::new(),
        });
    }

    let matches = find_matches(database, access, &words, include_content).await?;
    let mut items = Vec::with_capacity(matches.len());
    for node in &matches {
        items.push(SharedSearchHit {
            item: NodeView::from(node),
            location: location_inside_share(database, access, node).await?,
        });
    }

    let snippets = if include_content {
        let file_ids: Vec<String> = matches.iter().filter(|node| node.kind == KIND_FILE).map(|node| node.id.clone()).collect();
        snippets::find(&database.reader, database.kind, &words, &file_ids).await?.into_iter().collect()
    } else {
        HashMap::new()
    };
    Ok(SharedSearchResults { items, snippets })
}
