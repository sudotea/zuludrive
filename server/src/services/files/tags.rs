use serde::Deserialize;

use crate::clock::now_unix;
use crate::db::tags::{self, TagSummary};
use crate::db::{Database, nodes};
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::color::is_known_color;
use crate::models::node::{NodeView, TagView};
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::services::files::collections::{keep_visible, to_views};

const MAX_TAG_NAME_CHARACTERS: usize = 40;
const MAX_TAGS_PER_ITEM: usize = 20;
const DEFAULT_TAG_COLOR: &str = "indigo";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewTag {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Default, Deserialize, utoipa::ToSchema)]
pub struct TagChanges {
    pub name: Option<String>,
    pub color: Option<String>,
}

fn validate_name(name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_TAG_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Tag names must be between 1 and {MAX_TAG_NAME_CHARACTERS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_color(color: &str) -> AppResult<()> {
    if is_known_color(color) {
        Ok(())
    } else {
        Err(AppError::Validation("Choose one of the available colors".to_string()))
    }
}

fn map_duplicate(error: sqlx::Error) -> AppError {
    if error.as_database_error().is_some_and(|database_error| database_error.is_unique_violation()) {
        AppError::Conflict("You already have a tag with this name".to_string())
    } else {
        error.into()
    }
}

async fn owned_tag(database: &Database, user: &User, tag_id: &str) -> AppResult<TagView> {
    if !is_valid_id(tag_id) {
        return Err(AppError::NotFound);
    }
    tags::find_owned(&database.reader, &user.id, tag_id)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn list(database: &Database, user: &User) -> AppResult<Vec<TagSummary>> {
    Ok(tags::list_for_owner(&database.reader, &user.id).await?)
}

pub async fn create(database: &Database, user: &User, new_tag: NewTag) -> AppResult<TagView> {
    let name = validate_name(&new_tag.name)?;
    let color = new_tag.color.unwrap_or_else(|| DEFAULT_TAG_COLOR.to_string());
    validate_color(&color)?;
    let tag_id = new_id();
    tags::insert(&database.writer, &tag_id, &user.id, &name, &color, now_unix())
        .await
        .map_err(map_duplicate)?;
    Ok(TagView { id: tag_id, name, color })
}

pub async fn update(database: &Database, user: &User, tag_id: &str, changes: TagChanges) -> AppResult<TagView> {
    let current = owned_tag(database, user, tag_id).await?;
    let name = match changes.name {
        Some(name) => validate_name(&name)?,
        None => current.name,
    };
    let color = changes.color.unwrap_or(current.color);
    validate_color(&color)?;
    tags::update(&database.writer, tag_id, &name, &color)
        .await
        .map_err(map_duplicate)?;
    Ok(TagView { id: current.id, name, color })
}

pub async fn delete(database: &Database, user: &User, tag_id: &str) -> AppResult<()> {
    owned_tag(database, user, tag_id).await?;
    tags::delete(&database.writer, tag_id).await?;
    Ok(())
}

pub async fn items_with_tag(database: &Database, user: &User, tag_id: &str) -> AppResult<Vec<NodeView>> {
    owned_tag(database, user, tag_id).await?;
    let node_ids = tags::node_ids_with_tag(&database.reader, tag_id).await?;
    let mut candidates = Vec::new();
    for node_id in node_ids {
        if let Some(node) = nodes::find_by_id(&database.reader, &node_id).await? {
            candidates.push(node);
        }
    }
    let visible = keep_visible(database, user, candidates, usize::MAX).await?;
    to_views(database, user, &visible).await
}

pub async fn set_item_tags(database: &Database, user: &User, node_id: &str, tag_ids: Vec<String>) -> AppResult<()> {
    access::load_node(database, user, node_id, Access::View).await?;
    if tag_ids.len() > MAX_TAGS_PER_ITEM {
        return Err(AppError::Validation(format!("An item can have at most {MAX_TAGS_PER_ITEM} tags")));
    }
    for tag_id in &tag_ids {
        owned_tag(database, user, tag_id).await?;
    }
    let mut transaction = database.writer.begin().await?;
    tags::replace_node_tags(&mut *transaction, &user.id, node_id, &tag_ids).await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn set_folder_color(database: &Database, user: &User, node_id: &str, color: Option<String>) -> AppResult<()> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    if !node.is_folder() {
        return Err(AppError::Validation("Only folders can have a color".to_string()));
    }
    if let Some(color) = &color {
        validate_color(color)?;
    }
    nodes::set_color(&database.writer, &node.id, color.as_deref()).await?;
    Ok(())
}
