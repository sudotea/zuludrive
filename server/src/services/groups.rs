use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::groups::{self, GroupAppearance, GroupMemberRow, GroupSummary, ROLE_MANAGER, ROLE_MEMBER};
use crate::db::{Database, users};
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::color::COLOR_NAMES;
use crate::models::settings::{GroupCreation, ServerSettings};
use crate::models::user::{User, avatar_url};
use crate::services::accounts::normalize_email;

const MAX_GROUP_NAME_CHARACTERS: usize = 80;
const MAX_DESCRIPTION_CHARACTERS: usize = 300;
pub const GROUP_ICONS: &[&str] = &[
    "users-three",
    "briefcase",
    "house",
    "graduation-cap",
    "flask",
    "code",
    "palette",
    "camera",
    "music-notes",
    "heart",
    "star",
    "rocket",
    "book-open",
    "globe",
    "leaf",
    "game-controller",
];

#[derive(Debug, Default, Deserialize, utoipa::ToSchema)]
pub struct GroupChanges {
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Member,
    Manager,
}

impl MemberRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Member => ROLE_MEMBER,
            Self::Manager => ROLE_MANAGER,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct GroupView {
    pub id: String,
    pub name: String,
    #[schema(value_type = MemberRole)]
    pub role: String,
    pub member_count: i64,
    pub created_at: i64,
    pub icon: String,
    pub color: String,
    pub description: String,
    pub trash_retention_days: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MemberView {
    pub user_id: String,
    pub display_name: String,
    pub email: String,
    #[schema(value_type = MemberRole)]
    pub role: String,
    pub added_at: i64,
    pub avatar_url: Option<String>,
}

impl From<GroupSummary> for GroupView {
    fn from(summary: GroupSummary) -> Self {
        Self {
            id: summary.id,
            name: summary.name,
            role: summary.role,
            member_count: summary.member_count,
            created_at: summary.created_at,
            icon: summary.icon,
            color: summary.color,
            description: summary.description,
            trash_retention_days: summary.trash_retention_days,
        }
    }
}

impl From<GroupMemberRow> for MemberView {
    fn from(row: GroupMemberRow) -> Self {
        Self {
            avatar_url: avatar_url(&row.user_id, row.avatar_blob_id.as_deref()),
            user_id: row.user_id,
            display_name: row.display_name,
            email: row.email,
            role: row.role,
            added_at: row.added_at,
        }
    }
}

fn validate_group_name(name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Group name cannot be empty".to_string()));
    }
    if trimmed.chars().count() > MAX_GROUP_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Group name must be at most {MAX_GROUP_NAME_CHARACTERS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

pub async fn require_role(database: &Database, user: &User, group_id: &str, needs_manager: bool) -> AppResult<String> {
    if !is_valid_id(group_id) {
        return Err(AppError::NotFound);
    }
    let role = groups::member_role(&database.reader, group_id, &user.id)
        .await?
        .ok_or(AppError::NotFound)?;
    if needs_manager && role != ROLE_MANAGER {
        return Err(AppError::Forbidden("Only group managers can do this".to_string()));
    }
    Ok(role)
}

pub async fn find_group_view(database: &Database, user: &User, group_id: &str) -> AppResult<GroupView> {
    groups::list_for_user(&database.writer, &user.id)
        .await?
        .into_iter()
        .find(|group| group.id == group_id)
        .map(GroupView::from)
        .ok_or(AppError::NotFound)
}

pub async fn list_mine(database: &Database, user: &User) -> AppResult<Vec<GroupView>> {
    let summaries = groups::list_for_user(&database.reader, &user.id).await?;
    Ok(summaries.into_iter().map(GroupView::from).collect())
}

pub async fn create(database: &Database, settings: &ServerSettings, user: &User, name: &str) -> AppResult<GroupView> {
    if settings.group_creation == GroupCreation::AdminsOnly && !user.is_admin {
        return Err(AppError::Forbidden("Only admins can create groups on this server".to_string()));
    }
    let name = validate_group_name(name)?;
    let group_id = new_id();
    let now = now_unix();

    let mut transaction = database.writer.begin().await?;
    groups::insert(&mut *transaction, &group_id, &name, settings.default_group_quota_bytes, &user.id, now).await?;
    groups::upsert_member(&mut *transaction, &group_id, &user.id, ROLE_MANAGER, now).await?;
    transaction.commit().await?;

    find_group_view(database, user, &group_id).await
}

fn validate_choice(value: Option<String>, current: String, allowed: &[&str], label: &str) -> AppResult<String> {
    match value {
        Some(choice) if allowed.contains(&choice.as_str()) => Ok(choice),
        Some(_) => Err(AppError::Validation(format!("Choose one of the available {label}"))),
        None => Ok(current),
    }
}

pub async fn update(database: &Database, user: &User, group_id: &str, changes: GroupChanges) -> AppResult<GroupView> {
    require_role(database, user, group_id, true).await?;
    let current = find_group_view(database, user, group_id).await?;

    let name = match changes.name {
        Some(name) => validate_group_name(&name)?,
        None => current.name,
    };
    let description = changes.description.map(|text| text.trim().to_string()).unwrap_or(current.description);
    if description.chars().count() > MAX_DESCRIPTION_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Description must be at most {MAX_DESCRIPTION_CHARACTERS} characters"
        )));
    }
    let icon = validate_choice(changes.icon, current.icon, GROUP_ICONS, "icons")?;
    let color = validate_choice(changes.color, current.color, COLOR_NAMES, "colors")?;

    let appearance = GroupAppearance {
        name: &name,
        description: &description,
        icon: &icon,
        color: &color,
    };
    groups::update(&database.writer, group_id, &appearance, now_unix()).await?;
    find_group_view(database, user, group_id).await
}

pub async fn delete(database: &Database, user: &User, group_id: &str) -> AppResult<()> {
    require_role(database, user, group_id, true).await?;
    if groups::owns_nodes(&database.reader, group_id).await? {
        return Err(AppError::Conflict(
            "This group still owns files. Move or delete them and empty the group's trash first.".to_string(),
        ));
    }
    groups::delete(&database.writer, group_id).await?;
    Ok(())
}

pub async fn members(database: &Database, user: &User, group_id: &str) -> AppResult<Vec<MemberView>> {
    require_role(database, user, group_id, false).await?;
    let rows = groups::list_members(&database.reader, group_id).await?;
    Ok(rows.into_iter().map(MemberView::from).collect())
}

pub async fn add_member(
    database: &Database,
    user: &User,
    group_id: &str,
    email: &str,
    role: MemberRole,
) -> AppResult<Vec<MemberView>> {
    require_role(database, user, group_id, true).await?;
    let new_member = users::find_by_email(&database.reader, &normalize_email(email))
        .await?
        .filter(|candidate| !candidate.is_disabled())
        .ok_or_else(|| AppError::Validation("No user with that email address".to_string()))?;

    groups::upsert_member(&database.writer, group_id, &new_member.id, role.as_str(), now_unix()).await?;
    members(database, user, group_id).await
}

pub async fn set_member_role(
    database: &Database,
    user: &User,
    group_id: &str,
    member_id: &str,
    role: MemberRole,
) -> AppResult<Vec<MemberView>> {
    require_role(database, user, group_id, true).await?;
    let current_role = groups::member_role(&database.reader, group_id, member_id)
        .await?
        .ok_or(AppError::NotFound)?;

    if current_role == ROLE_MANAGER && role == MemberRole::Member {
        ensure_another_manager(database, group_id).await?;
    }

    groups::upsert_member(&database.writer, group_id, member_id, role.as_str(), now_unix()).await?;
    members(database, user, group_id).await
}

pub async fn remove_member(database: &Database, user: &User, group_id: &str, member_id: &str) -> AppResult<()> {
    let is_leaving = member_id == user.id;
    require_role(database, user, group_id, !is_leaving).await?;

    let member_role = groups::member_role(&database.reader, group_id, member_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if member_role == ROLE_MANAGER {
        ensure_another_manager(database, group_id).await?;
    }

    groups::remove_member(&database.writer, group_id, member_id).await?;
    Ok(())
}

async fn ensure_another_manager(database: &Database, group_id: &str) -> AppResult<()> {
    if groups::count_managers(&database.reader, group_id).await? <= 1 {
        return Err(AppError::Conflict(
            "A group needs at least one manager. Make someone else a manager first.".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_names_are_trimmed_and_checked() {
        assert_eq!(validate_group_name("  Design team ").unwrap(), "Design team");
        assert!(validate_group_name("   ").is_err());
        assert!(validate_group_name(&"x".repeat(81)).is_err());
    }
}
