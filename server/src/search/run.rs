use std::collections::HashMap;

use serde::Serialize;

use crate::db::Database;
use crate::db::nodes::{self, NODE_COLUMNS};
use crate::db::query_builder::QueryBuilder;
use crate::error::AppResult;
use crate::ids::is_valid_id;
use crate::models::node::{ENCRYPTED_NAME_SUFFIX, KIND_FILE, KIND_FOLDER, Node, NodeView};
use crate::models::user::User;
use crate::search::query::{OwnerScope, Range, SearchQuery, SortField};
use crate::search::snippets;
use crate::search::text_match::{
    MIN_INDEXED_WORD_CHARACTERS, indexed_words, push_content_match, push_name_relevance, push_word_match,
};
use crate::services::files::collections::{escape_like, keep_visible, to_views};
use crate::services::files::locks;

pub const DEFAULT_PAGE_SIZE: i64 = 50;
const MAX_PAGE_SIZE: i64 = 200;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SearchResults {
    pub items: Vec<NodeView>,
    pub has_more: bool,
    pub snippets: HashMap<String, String>,
}

impl SearchResults {
    fn empty() -> Self {
        Self {
            items: Vec::new(),
            has_more: false,
            snippets: HashMap::new(),
        }
    }
}

pub struct SearchScope {
    pub include_content: bool,
    pub page_size: i64,
    pub offset: i64,
}

fn push_range(builder: &mut QueryBuilder<'_>, column: &str, range: &Range) {
    if let Some(min) = range.min {
        builder.push(format!(" AND {column} >= ")).push_bind(min);
    }
    if let Some(max) = range.max {
        builder.push(format!(" AND {column} < ")).push_bind(max);
    }
}

fn push_visibility(builder: &mut QueryBuilder<'_>, user: &User, query: &SearchQuery) {
    if query.owner == OwnerScope::Me || query.trashed {
        builder.push(" AND n.owner_user_id = ").push_bind(user.id.clone());
        return;
    }
    builder
        .push(" AND (n.owner_user_id = ")
        .push_bind(user.id.clone())
        .push(" OR n.owner_group_id IN (SELECT group_id FROM group_members WHERE user_id = ")
        .push_bind(user.id.clone())
        .push(") OR n.id IN (WITH RECURSIVE granted(id) AS (SELECT node_id FROM node_grants WHERE user_id = ")
        .push_bind(user.id.clone())
        .push(" OR group_id IN (SELECT group_id FROM group_members WHERE user_id = ")
        .push_bind(user.id.clone())
        .push(") UNION SELECT child.id FROM nodes child JOIN granted ON child.parent_id = granted.id) SELECT id FROM granted))");
}

fn push_order(builder: &mut QueryBuilder<'_>, database: &Database, query: &SearchQuery) {
    let direction = if query.is_descending() { "DESC" } else { "ASC" };
    if query.sort == SortField::Relevance && !indexed_words(&query.words).is_empty() {
        builder.push(" ORDER BY n.kind DESC, ");
        push_name_relevance(builder, database.kind, &query.words);
        builder.push(" DESC, n.updated_at DESC");
        return;
    }
    let order = match query.sort {
        SortField::Relevance => "n.kind DESC, n.updated_at DESC".to_string(),
        SortField::Name => format!("LOWER(n.name) {direction}"),
        SortField::Modified => format!("n.updated_at {direction}"),
        SortField::Created => format!("n.created_at {direction}"),
        SortField::Size => format!("n.size_bytes {direction}"),
        SortField::Type => format!("n.kind DESC, n.category {direction}, LOWER(n.name)"),
    };
    builder.push(format!(" ORDER BY {order}"));
}

async fn resolve_folder(database: &Database, user: &User, folder: &str) -> AppResult<Option<String>> {
    if is_valid_id(folder) {
        if let Some(node) = nodes::find_by_id(&database.reader, folder).await? {
            if node.is_folder() {
                return Ok(Some(node.id));
            }
        }
    }
    let found: Option<String> = sqlx::query_scalar(
        "SELECT id FROM nodes WHERE kind = 'folder' AND trashed_at IS NULL AND owner_user_id = $1 \
         AND LOWER(name) = LOWER($2) ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(&user.id)
    .bind(folder)
    .fetch_optional(&database.reader)
    .await?;
    Ok(found)
}

async fn find_candidates(
    database: &Database,
    user: &User,
    query: &SearchQuery,
    folder_id: Option<&str>,
    scope: &SearchScope,
) -> AppResult<Vec<Node>> {
    let mut builder = QueryBuilder::new(format!("SELECT {NODE_COLUMNS} FROM nodes n"));
    builder.push(format!(" WHERE n.name NOT LIKE '%{ENCRYPTED_NAME_SUFFIX}'"));
    push_word_match(&mut builder, database.kind, &query.words, scope.include_content);
    if !query.content_words.is_empty() {
        if scope.include_content {
            push_content_match(&mut builder, database.kind, &query.content_words);
        } else {
            builder.push(" AND 1 = 0");
        }
    }
    push_visibility(&mut builder, user, query);

    builder.push(if query.trashed { " AND n.trashed_at IS NOT NULL" } else { " AND n.trashed_at IS NULL" });

    for word in query.words.iter().filter(|word| word.chars().count() < MIN_INDEXED_WORD_CHARACTERS) {
        builder
            .push(" AND LOWER(n.name) LIKE LOWER(")
            .push_bind(format!("%{}%", escape_like(word)))
            .push(") ESCAPE '\\'");
    }
    for word in &query.excluded_words {
        builder
            .push(" AND LOWER(n.name) NOT LIKE LOWER(")
            .push_bind(format!("%{}%", escape_like(word)))
            .push(") ESCAPE '\\'");
    }

    if query.folders_only && !query.files_only {
        builder.push(" AND n.kind = ").push_bind(KIND_FOLDER);
    }
    if query.files_only && !query.folders_only || query.size.is_set() || query.has_versions {
        builder.push(" AND n.kind = ").push_bind(KIND_FILE);
    }
    if !query.categories.is_empty() {
        builder
            .push(" AND n.category IN (")
            .push_bind_list(query.categories.iter().cloned())
            .push(")");
    }
    if !query.extensions.is_empty() {
        builder.push(" AND (1 = 0");
        for extension in &query.extensions {
            builder
                .push(" OR LOWER(n.name) LIKE LOWER(")
                .push_bind(format!("%.{}", escape_like(extension)))
                .push(") ESCAPE '\\'");
        }
        builder.push(")");
    }

    push_range(&mut builder, "n.size_bytes", &query.size);
    push_range(&mut builder, "n.updated_at", &query.modified);
    push_range(&mut builder, "n.created_at", &query.created);
    if query.opened.is_set() {
        builder
            .push(" AND n.id IN (SELECT node_id FROM node_opens WHERE user_id = ")
            .push_bind(user.id.clone());
        push_range(&mut builder, "opened_at", &query.opened);
        builder.push(")");
    }

    if query.starred {
        builder
            .push(" AND n.id IN (SELECT node_id FROM stars WHERE user_id = ")
            .push_bind(user.id.clone())
            .push(")");
    }
    if query.shared {
        builder.push(
            " AND (EXISTS (SELECT 1 FROM node_grants g WHERE g.node_id = n.id) \
             OR EXISTS (SELECT 1 FROM shares s WHERE s.node_id = n.id AND s.revoked_at IS NULL))",
        );
    }
    if query.has_versions {
        builder.push(" AND (SELECT COUNT(*) FROM file_versions v WHERE v.node_id = n.id) > 1");
    }
    for tag in &query.tags {
        builder
            .push(" AND n.id IN (SELECT nt.node_id FROM node_tags nt JOIN tags t ON t.id = nt.tag_id WHERE t.owner_user_id = ")
            .push_bind(user.id.clone())
            .push(" AND LOWER(t.name) = LOWER(")
            .push_bind(tag.clone())
            .push("))");
    }
    if let Some(folder_id) = folder_id {
        builder
            .push(" AND n.id IN (WITH RECURSIVE inside(id) AS (SELECT id FROM nodes WHERE parent_id = ")
            .push_bind(folder_id.to_string())
            .push(" UNION SELECT child.id FROM nodes child JOIN inside ON child.parent_id = inside.id) SELECT id FROM inside)");
    }

    push_order(&mut builder, database, query);
    builder
        .push(" LIMIT ")
        .push_bind(scope.page_size + 1)
        .push(" OFFSET ")
        .push_bind(scope.offset);

    Ok(builder.build_query_as::<Node>().fetch_all(&database.reader).await?)
}

async fn find_snippets(database: &Database, query: &SearchQuery, items: &[NodeView]) -> AppResult<HashMap<String, String>> {
    let words: Vec<String> = query.words.iter().chain(&query.content_words).cloned().collect();
    let file_ids: Vec<String> = items.iter().filter(|item| item.kind == KIND_FILE).map(|item| item.id.clone()).collect();
    Ok(snippets::find(&database.reader, database.kind, &words, &file_ids)
        .await?
        .into_iter()
        .collect())
}

pub async fn run(database: &Database, user: &User, query: &SearchQuery, scope: SearchScope) -> AppResult<SearchResults> {
    if query.is_empty() {
        return Ok(SearchResults::empty());
    }

    let folder_id = match &query.folder {
        Some(folder) => match resolve_folder(database, user, folder).await? {
            Some(folder_id) => Some(folder_id),
            None => return Ok(SearchResults::empty()),
        },
        None => None,
    };

    let scope = SearchScope {
        page_size: scope.page_size.clamp(1, MAX_PAGE_SIZE),
        offset: scope.offset.max(0),
        ..scope
    };
    let candidates = find_candidates(database, user, query, folder_id.as_deref(), &scope).await?;
    let has_more = candidates.len() as i64 > scope.page_size;
    let page: Vec<Node> = candidates.into_iter().take(scope.page_size as usize).collect();

    let visible = if query.trashed {
        page
    } else {
        keep_visible(database, user, page, usize::MAX).await?
    };
    let items = to_views(database, user, &visible).await?;
    let mut snippets = if scope.include_content {
        find_snippets(database, query, &items).await?
    } else {
        HashMap::new()
    };
    let snippet_ids: Vec<String> = snippets.keys().cloned().collect();
    for node_id in snippet_ids {
        if locks::ensure_unlocked(database, user, &node_id).await.is_err() {
            snippets.remove(&node_id);
        }
    }
    Ok(SearchResults {
        items,
        has_more,
        snippets,
    })
}
