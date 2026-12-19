use serde::{Deserialize, Serialize};

use crate::auth::password;
use crate::clock::now_unix;
use crate::db::{Database, sessions, users};
use crate::error::{AppError, AppResult};
use crate::models::user::{User, UserProfile};
use crate::services::accounts::normalize_email;

const MAX_DISPLAY_NAME_CHARACTERS: usize = 100;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ProfileUpdate {
    pub display_name: String,
    pub email: String,
    #[serde(default)]
    pub current_password: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PasswordChange {
    #[serde(default)]
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SessionView {
    pub id: String,
    pub client_ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: i64,
    pub last_seen_at: i64,
    pub is_current: bool,
}

pub async fn verify_current_password(user: &User, current_password: Option<String>) -> AppResult<()> {
    if user.password_hash.is_none() {
        return Ok(());
    }
    let provided = current_password.unwrap_or_default();
    if provided.is_empty() || provided.len() > password::MAX_PASSWORD_BYTES {
        return Err(AppError::Validation("Enter your current password".to_string()));
    }
    if !password::verify_password(provided, user.password_hash.clone()).await? {
        return Err(AppError::Forbidden("Current password is wrong".to_string()));
    }
    Ok(())
}

pub async fn update_profile(database: &Database, user: &User, update: ProfileUpdate) -> AppResult<UserProfile> {
    let display_name = update.display_name.trim().to_string();
    if display_name.is_empty() || display_name.chars().count() > MAX_DISPLAY_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Display name must be between 1 and {MAX_DISPLAY_NAME_CHARACTERS} characters"
        )));
    }

    let email = normalize_email(&update.email);
    if !email.contains('@') || email.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("Enter a valid email address".to_string()));
    }
    if email != user.email {
        verify_current_password(user, update.current_password).await?;
    }

    users::update_profile(&database.writer, &user.id, &display_name, &email, now_unix())
        .await
        .map_err(|error| {
            if error.as_database_error().is_some_and(|database_error| database_error.is_unique_violation()) {
                AppError::Conflict("A user with this email already exists".to_string())
            } else {
                error.into()
            }
        })?;

    let saved = users::find_by_id(&database.writer, &user.id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(UserProfile::from(&saved))
}

pub async fn change_password(
    database: &Database,
    user: &User,
    current_session_id: &str,
    change: PasswordChange,
) -> AppResult<u64> {
    if change.new_password == change.current_password {
        return Err(AppError::Validation(
            "Choose a password that is different from your current one".to_string(),
        ));
    }
    verify_current_password(user, Some(change.current_password)).await?;
    password::validate_new_password(&change.new_password)?;
    let new_hash = password::hash_password(change.new_password).await?;
    users::update_password(&database.writer, &user.id, &new_hash, now_unix()).await?;
    Ok(sessions::delete_others(&database.writer, &user.id, current_session_id).await?)
}

pub async fn list_sessions(database: &Database, user: &User, current_session_id: &str) -> AppResult<Vec<SessionView>> {
    let rows = sessions::list_for_user(&database.reader, &user.id).await?;
    Ok(rows
        .into_iter()
        .map(|row| SessionView {
            is_current: row.id == current_session_id,
            id: row.id,
            client_ip: row.client_ip,
            user_agent: row.user_agent,
            created_at: row.created_at,
            last_seen_at: row.last_seen_at,
        })
        .collect())
}

pub async fn end_session(database: &Database, user: &User, session_id: &str) -> AppResult<()> {
    if sessions::delete_owned(&database.writer, &user.id, session_id).await? == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn end_other_sessions(database: &Database, user: &User, current_session_id: &str) -> AppResult<u64> {
    Ok(sessions::delete_others(&database.writer, &user.id, current_session_id).await?)
}
