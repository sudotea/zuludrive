use serde::Deserialize;

use crate::db::comments;
use crate::error::{AppError, AppResult};
use crate::ids::is_valid_id;
use crate::services::comments::annotation::CommentAnchor;
use crate::services::comments::{self as comment_service, Author, CommentList, CommentView, NewCommentInput, ResolveInput, Viewer};
use crate::services::sharing::public::SharedAccess;
use crate::services::sharing::uploader_name::{self, UploaderNameMode};
use crate::state::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct GuestCommentInput {
    pub guest_name: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub anchor: Option<CommentAnchor>,
    #[serde(default)]
    pub suggestion: Option<String>,
}

pub fn clean_guest_name(name: &str) -> AppResult<String> {
    uploader_name::clean(UploaderNameMode::Optional, Some(name))?
        .ok_or_else(|| AppError::Validation("Enter your name first".to_string()))
}

fn ensure_file_link(access: &SharedAccess) -> AppResult<()> {
    if access.root.is_file() && access.link_type.allows_browsing() {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}

fn ensure_can_comment(access: &SharedAccess) -> AppResult<()> {
    ensure_file_link(access)?;
    if access.link_role.can_comment() {
        Ok(())
    } else {
        Err(AppError::Forbidden("This link does not allow comments".to_string()))
    }
}

fn guest_viewer(access: &SharedAccess) -> Viewer<'static> {
    Viewer {
        user_id: None,
        can_moderate: access.link_role.can_edit(),
    }
}

pub async fn list(state: &AppState, access: &SharedAccess) -> AppResult<CommentList> {
    ensure_can_comment(access)?;
    Ok(CommentList {
        threads: comment_service::threads_for(state, &access.root, &guest_viewer(access)).await?,
        can_comment: true,
    })
}

pub async fn add(state: &AppState, access: &SharedAccess, guest_name: &str, input: GuestCommentInput) -> AppResult<CommentView> {
    ensure_can_comment(access)?;
    let comment = NewCommentInput {
        body: input.body,
        thread_id: input.thread_id,
        anchor: input.anchor,
        suggestion: input.suggestion,
    };
    comment_service::insert(state, &access.root, &Author::Guest(guest_name), comment, &guest_viewer(access)).await
}

pub async fn resolve(state: &AppState, access: &SharedAccess, comment_id: &str, input: ResolveInput) -> AppResult<()> {
    ensure_file_link(access)?;
    if !access.link_role.can_edit() {
        return Err(AppError::Forbidden("Only people who can edit can resolve comments".to_string()));
    }
    if !is_valid_id(comment_id) {
        return Err(AppError::NotFound);
    }
    let row = comments::find(&state.database.reader, comment_id)
        .await?
        .filter(|row| row.node_id == access.root.id)
        .ok_or(AppError::NotFound)?;
    comment_service::set_thread_resolved(state, &access.root, &row, None, input.resolved).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guest_names_are_required_and_tidied() {
        assert_eq!(clean_guest_name("  Ada   Lovelace ").unwrap(), "Ada Lovelace");
        assert!(clean_guest_name("   ").is_err());
    }
}
