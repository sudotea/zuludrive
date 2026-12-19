pub mod annotation;
pub mod guest;

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::clock::now_unix;
use crate::db::comments::{self, CommentRow, NewComment};
use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::node::{Node, Owner};
use crate::models::user::{User, avatar_url};
use crate::services::accounts::normalize_email;
use crate::services::activity::{self, actions as activity_actions};
use crate::services::files::access::{self, Access};
use crate::services::notifications::{self, Notice, kinds_of};
use crate::state::AppState;

use annotation::CommentAnchor;

const MAX_BODY_CHARACTERS: usize = 5000;
const EXCERPT_CHARACTERS: usize = 140;
const MAX_MENTIONS: usize = 20;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CommentView {
    pub id: String,
    pub author_id: Option<String>,
    pub author_name: String,
    pub author_avatar_url: Option<String>,
    pub is_guest: bool,
    pub body: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
    pub can_edit: bool,
    pub can_delete: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CommentThread {
    pub id: String,
    pub comment: CommentView,
    pub replies: Vec<CommentView>,
    pub resolved_at: Option<i64>,
    pub can_resolve: bool,
    pub anchor: Option<CommentAnchor>,
    pub suggestion: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CommentList {
    pub threads: Vec<CommentThread>,
    pub can_comment: bool,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewCommentInput {
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub anchor: Option<CommentAnchor>,
    #[serde(default)]
    pub suggestion: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CommentEdit {
    pub body: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ResolveInput {
    pub resolved: bool,
}

pub struct Viewer<'a> {
    pub user_id: Option<&'a str>,
    pub can_moderate: bool,
}

pub enum Author<'a> {
    Member(&'a User),
    Guest(&'a str),
}

impl Author<'_> {
    fn user_id(&self) -> Option<&str> {
        match self {
            Self::Member(user) => Some(user.id.as_str()),
            Self::Guest(_) => None,
        }
    }

    fn display_name(&self) -> String {
        match self {
            Self::Member(user) if !user.display_name.trim().is_empty() => user.display_name.clone(),
            Self::Member(user) => user.email.clone(),
            Self::Guest(name) => format!("{name} (guest)"),
        }
    }

    fn actor(&self) -> Option<&User> {
        match self {
            Self::Member(user) => Some(user),
            Self::Guest(_) => None,
        }
    }
}

fn clean_body(body: &str, allow_empty: bool) -> AppResult<String> {
    let trimmed = body.trim();
    let too_long = trimmed.chars().count() > MAX_BODY_CHARACTERS;
    if too_long || (trimmed.is_empty() && !allow_empty) {
        return Err(AppError::Validation(format!(
            "Comments must be 1 to {MAX_BODY_CHARACTERS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn excerpt(body: &str) -> String {
    let mut short: String = body.chars().take(EXCERPT_CHARACTERS).collect();
    if body.chars().count() > EXCERPT_CHARACTERS {
        short.push_str("...");
    }
    short
}

pub fn mentioned_emails(body: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    for word in body.split_whitespace() {
        let Some(candidate) = word.strip_prefix('@') else {
            continue;
        };
        let candidate = candidate.trim_end_matches(|character: char| !character.is_alphanumeric());
        if candidate.contains('@') && candidate.contains('.') {
            found.insert(normalize_email(candidate));
        }
        if found.len() >= MAX_MENTIONS {
            break;
        }
    }
    found.into_iter().collect()
}

fn author_name(row: &CommentRow) -> String {
    match (&row.author_name, &row.author_email, &row.guest_name) {
        (Some(name), _, _) if !name.trim().is_empty() => name.clone(),
        (_, Some(email), _) => email.clone(),
        (_, _, Some(guest_name)) if row.author_user_id.is_none() => format!("{guest_name} (guest)"),
        _ => "Deleted user".to_string(),
    }
}

fn view_of(row: &CommentRow, viewer: &Viewer<'_>) -> CommentView {
    let is_author = viewer.user_id.is_some() && row.author_user_id.as_deref() == viewer.user_id;
    CommentView {
        id: row.id.clone(),
        author_id: row.author_user_id.clone(),
        author_name: author_name(row),
        author_avatar_url: row
            .author_user_id
            .as_deref()
            .and_then(|author_id| avatar_url(author_id, row.author_avatar_blob_id.as_deref())),
        is_guest: row.author_user_id.is_none() && row.guest_name.is_some(),
        body: row.body.clone(),
        created_at: row.created_at,
        edited_at: row.edited_at,
        can_edit: is_author,
        can_delete: is_author || (viewer.can_moderate && viewer.user_id.is_some()),
    }
}

fn build_threads(rows: &[CommentRow], viewer: &Viewer<'_>) -> Vec<CommentThread> {
    let mut replies_by_thread: HashMap<&str, Vec<CommentView>> = HashMap::new();
    for row in rows {
        if let Some(thread_id) = row.thread_id.as_deref() {
            replies_by_thread.entry(thread_id).or_default().push(view_of(row, viewer));
        }
    }
    rows.iter()
        .filter(|row| row.thread_id.is_none())
        .map(|root| {
            let is_author = viewer.user_id.is_some() && root.author_user_id.as_deref() == viewer.user_id;
            CommentThread {
                id: root.id.clone(),
                comment: view_of(root, viewer),
                replies: replies_by_thread.remove(root.id.as_str()).unwrap_or_default(),
                resolved_at: root.resolved_at,
                can_resolve: is_author || viewer.can_moderate,
                anchor: annotation::anchor_of(root),
                suggestion: root.suggestion.clone(),
            }
        })
        .collect()
}

pub async fn threads_for(state: &AppState, node: &Node, viewer: &Viewer<'_>) -> AppResult<Vec<CommentThread>> {
    let rows = comments::list_for_node(&state.database.reader, &node.id).await?;
    Ok(build_threads(&rows, viewer))
}

async fn load_for(state: &AppState, user: &User, node_id: &str) -> AppResult<(Node, bool)> {
    let node = access::load_node(&state.database, user, node_id, Access::View).await?;
    let can_moderate = access::has_access(&state.database, user, &node, Access::Edit).await?;
    Ok((node, can_moderate))
}

async fn load_comment(state: &AppState, user: &User, comment_id: &str) -> AppResult<(CommentRow, Node, bool)> {
    if !is_valid_id(comment_id) {
        return Err(AppError::NotFound);
    }
    let row = comments::find(&state.database.reader, comment_id).await?.ok_or(AppError::NotFound)?;
    let (node, can_moderate) = load_for(state, user, &row.node_id).await?;
    Ok((row, node, can_moderate))
}

async fn ensure_can_comment(state: &AppState, user: &User, node: &Node) -> AppResult<()> {
    if access::has_access(&state.database, user, node, Access::Comment).await? {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "You can only view this item. Ask the owner for commenter access to comment.".to_string(),
        ))
    }
}

pub async fn list(state: &AppState, user: &User, node_id: &str) -> AppResult<CommentList> {
    let (node, can_moderate) = load_for(state, user, node_id).await?;
    let viewer = Viewer {
        user_id: Some(&user.id),
        can_moderate,
    };
    Ok(CommentList {
        threads: threads_for(state, &node, &viewer).await?,
        can_comment: access::has_access(&state.database, user, &node, Access::Comment).await?,
    })
}

fn location_link(node: &Node) -> String {
    let folder = match (&node.parent_id, node.owner()) {
        (Some(parent_id), _) => format!("/folder/{parent_id}"),
        (None, Owner::Group(group_id)) => format!("/groups/{group_id}"),
        (None, Owner::User(_)) => "/".to_string(),
    };
    format!("{folder}?comments={}", node.id)
}

async fn recipients(
    state: &AppState,
    node: &Node,
    thread_id: Option<&str>,
    mention_text: Option<&str>,
) -> AppResult<BTreeSet<String>> {
    let mut recipients = BTreeSet::new();
    if let Owner::User(owner_id) = node.owner() {
        recipients.insert(owner_id);
    }
    if let Some(thread_id) = thread_id {
        recipients.extend(comments::thread_participants(&state.database.reader, thread_id).await?);
    }
    for email in mention_text.map(mentioned_emails).unwrap_or_default() {
        let Some(mentioned) = users::find_by_email(&state.database.reader, &email).await? else {
            continue;
        };
        if !mentioned.is_disabled() && access::has_access(&state.database, &mentioned, node, Access::View).await? {
            recipients.insert(mentioned.id);
        }
    }
    Ok(recipients)
}

async fn announce(state: &AppState, author: &Author<'_>, node: &Node, thread_id: Option<&str>, summary: &str) -> AppResult<()> {
    let author_name = author.display_name();
    let title = if thread_id.is_some() {
        format!("{author_name} replied to a comment on {}", node.name)
    } else {
        format!("{author_name} commented on {}", node.name)
    };
    let mention_text = author.user_id().map(|_| summary);
    for recipient_id in recipients(state, node, thread_id, mention_text).await? {
        let notice = Notice {
            kind: kinds_of::COMMENT,
            title: title.clone(),
            body: excerpt(summary),
            link: Some(location_link(node)),
            actor: author.actor(),
        };
        notifications::notify(state, &recipient_id, notice).await;
    }
    Ok(())
}

async fn thread_root(state: &AppState, node: &Node, thread_id: Option<&str>) -> AppResult<Option<String>> {
    let Some(thread_id) = thread_id else {
        return Ok(None);
    };
    let root = comments::find(&state.database.reader, thread_id)
        .await?
        .filter(|root| root.node_id == node.id && root.thread_id.is_none())
        .ok_or_else(|| AppError::Validation("This comment thread no longer exists".to_string()))?;
    Ok(Some(root.id))
}

pub async fn insert(
    state: &AppState,
    node: &Node,
    author: &Author<'_>,
    input: NewCommentInput,
    viewer: &Viewer<'_>,
) -> AppResult<CommentView> {
    let thread_id = thread_root(state, node, input.thread_id.as_deref()).await?;
    let annotation = annotation::clean(input.anchor, input.suggestion, thread_id.is_some())?;
    let body = clean_body(&input.body, annotation.suggestion.is_some())?;
    let summary = match (&annotation.suggestion, body.is_empty()) {
        (Some(suggestion), true) => format!("Suggested \"{}\"", excerpt(suggestion)),
        _ => body.clone(),
    };
    let guest_name = match author {
        Author::Guest(name) => Some(*name),
        Author::Member(_) => None,
    };

    let comment_id = new_id();
    comments::insert(
        &state.database.writer,
        &NewComment {
            id: &comment_id,
            node_id: &node.id,
            thread_id: thread_id.as_deref(),
            author_user_id: author.user_id(),
            guest_name,
            body: &body,
            anchor_from: annotation.anchor.as_ref().map(|anchor| anchor.from),
            anchor_to: annotation.anchor.as_ref().map(|anchor| anchor.to),
            quote: annotation.anchor.as_ref().map(|anchor| anchor.quote.as_str()),
            suggestion: annotation.suggestion.as_deref(),
        },
        now_unix(),
    )
    .await?;
    if let Some(thread_id) = thread_id.as_deref() {
        comments::set_resolved(&state.database.writer, thread_id, None, now_unix()).await?;
    }
    let details = json!({ "excerpt": excerpt(&summary), "guest_name": guest_name });
    activity::record(state, node, author.user_id(), activity_actions::COMMENTED, details).await;
    announce(state, author, node, thread_id.as_deref(), &summary).await?;

    let row = comments::find(&state.database.reader, &comment_id).await?.ok_or(AppError::NotFound)?;
    Ok(view_of(&row, viewer))
}

pub async fn add(state: &AppState, user: &User, node_id: &str, input: NewCommentInput) -> AppResult<CommentView> {
    let (node, can_moderate) = load_for(state, user, node_id).await?;
    ensure_can_comment(state, user, &node).await?;
    let viewer = Viewer {
        user_id: Some(&user.id),
        can_moderate,
    };
    insert(state, &node, &Author::Member(user), input, &viewer).await
}

pub async fn edit(state: &AppState, user: &User, comment_id: &str, input: CommentEdit) -> AppResult<()> {
    let (row, node, _) = load_comment(state, user, comment_id).await?;
    let body = clean_body(&input.body, row.suggestion.is_some())?;
    ensure_can_comment(state, user, &node).await?;
    if row.author_user_id.as_deref() != Some(user.id.as_str()) {
        return Err(AppError::Forbidden("Only the author can change a comment".to_string()));
    }
    comments::update_body(&state.database.writer, &row.id, &body, now_unix()).await?;
    activity::folder_changed(state, node.parent_id.as_deref(), node.owner_user_id.as_deref());
    Ok(())
}

pub async fn delete(state: &AppState, user: &User, comment_id: &str) -> AppResult<()> {
    let (row, node, can_moderate) = load_comment(state, user, comment_id).await?;
    if row.author_user_id.as_deref() != Some(user.id.as_str()) && !can_moderate {
        return Err(AppError::Forbidden("Only the author or an editor can delete a comment".to_string()));
    }
    comments::delete(&state.database.writer, &row.id).await?;
    activity::folder_changed(state, node.parent_id.as_deref(), node.owner_user_id.as_deref());
    Ok(())
}

pub async fn set_thread_resolved(state: &AppState, node: &Node, row: &CommentRow, resolved_by: Option<&str>, resolved: bool) -> AppResult<()> {
    if row.thread_id.is_some() {
        return Err(AppError::Validation("Only whole threads can be resolved".to_string()));
    }
    let now = now_unix();
    if resolved {
        comments::mark_resolved(&state.database.writer, &row.id, resolved_by, now).await?;
    } else {
        comments::set_resolved(&state.database.writer, &row.id, None, now).await?;
    }
    activity::folder_changed(state, node.parent_id.as_deref(), node.owner_user_id.as_deref());
    Ok(())
}

pub async fn resolve(state: &AppState, user: &User, thread_id: &str, input: ResolveInput) -> AppResult<()> {
    let (row, node, can_moderate) = load_comment(state, user, thread_id).await?;
    ensure_can_comment(state, user, &node).await?;
    if row.author_user_id.as_deref() != Some(user.id.as_str()) && !can_moderate {
        return Err(AppError::Forbidden("Only the author or an editor can resolve this thread".to_string()));
    }
    set_thread_resolved(state, &node, &row, Some(&user.id), input.resolved).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_are_found_by_email() {
        let mentions = mentioned_emails("Thanks @Bob@Example.com, and @ann@example.com. Not me@example.com or @nobody");
        assert_eq!(mentions, vec!["ann@example.com".to_string(), "bob@example.com".to_string()]);
    }

    #[test]
    fn bodies_are_trimmed_and_limited() {
        assert_eq!(clean_body("  hello  ", false).unwrap(), "hello");
        assert!(clean_body("   ", false).is_err());
        assert_eq!(clean_body("   ", true).unwrap(), "");
        assert!(clean_body(&"x".repeat(MAX_BODY_CHARACTERS + 1), true).is_err());
    }
}
