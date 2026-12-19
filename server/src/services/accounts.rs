use crate::auth::password;
use crate::clock::now_unix;
use crate::db::users::{self, NewUser};
use crate::db::{Database, sessions};
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::user::User;

const MAX_EMAIL_LENGTH: usize = 254;
const MAX_DISPLAY_NAME_CHARACTERS: usize = 100;

pub struct NewAccount {
    pub email: String,
    pub display_name: String,
    pub password: String,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
}

struct PreparedAccount {
    id: String,
    email: String,
    display_name: String,
    password_hash: Option<String>,
    is_admin: bool,
    quota_bytes: Option<i64>,
    created_at: i64,
}

impl PreparedAccount {
    async fn from_input(account: NewAccount) -> AppResult<Self> {
        let email = normalize_email(&account.email);
        validate_email(&email)?;
        password::validate_new_password(&account.password)?;
        let display_name = normalize_display_name(&account.display_name, &email)?;
        let password_hash = password::hash_password(account.password).await?;

        Ok(Self {
            id: new_id(),
            email,
            display_name,
            password_hash: Some(password_hash),
            is_admin: account.is_admin,
            quota_bytes: account.quota_bytes,
            created_at: now_unix(),
        })
    }

    fn as_new_user(&self) -> NewUser<'_> {
        NewUser {
            id: &self.id,
            email: &self.email,
            display_name: &self.display_name,
            password_hash: self.password_hash.as_deref(),
            is_admin: self.is_admin,
            quota_bytes: self.quota_bytes,
            created_at: self.created_at,
        }
    }
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn validate_email(email: &str) -> AppResult<()> {
    let is_valid = email.len() <= MAX_EMAIL_LENGTH
        && !email.chars().any(char::is_whitespace)
        && email
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && !domain.is_empty() && !domain.contains('@'));

    if is_valid {
        Ok(())
    } else {
        Err(AppError::Validation("Enter a valid email address".to_string()))
    }
}

fn normalize_display_name(display_name: &str, email: &str) -> AppResult<String> {
    let trimmed = display_name.trim();

    if trimmed.chars().count() > MAX_DISPLAY_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Display name must be at most {MAX_DISPLAY_NAME_CHARACTERS} characters"
        )));
    }

    if trimmed.is_empty() {
        let local_part = email.split('@').next().unwrap_or(email);
        return Ok(local_part.to_string());
    }

    Ok(trimmed.to_string())
}

fn map_insert_error(error: sqlx::Error) -> AppError {
    let is_duplicate_email = error
        .as_database_error()
        .is_some_and(|database_error| database_error.is_unique_violation());

    if is_duplicate_email {
        AppError::Conflict("A user with this email already exists".to_string())
    } else {
        error.into()
    }
}

async fn load_created_user(database: &Database, user_id: &str) -> AppResult<User> {
    users::find_by_id(&database.writer, user_id)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("created user {user_id} was not found")))
}

pub async fn create_account(database: &Database, account: NewAccount) -> AppResult<User> {
    let prepared = PreparedAccount::from_input(account).await?;
    users::insert(&database.writer, &prepared.as_new_user())
        .await
        .map_err(map_insert_error)?;
    load_created_user(database, &prepared.id).await
}

pub struct NewPasswordlessAccount {
    pub email: String,
    pub display_name: String,
    pub quota_bytes: Option<i64>,
}

pub async fn create_passwordless_account(database: &Database, account: NewPasswordlessAccount) -> AppResult<User> {
    let email = normalize_email(&account.email);
    validate_email(&email)?;
    let prepared = PreparedAccount {
        id: new_id(),
        display_name: normalize_display_name(&account.display_name, &email)?,
        email,
        password_hash: None,
        is_admin: false,
        quota_bytes: account.quota_bytes,
        created_at: now_unix(),
    };
    users::insert(&database.writer, &prepared.as_new_user())
        .await
        .map_err(map_insert_error)?;
    load_created_user(database, &prepared.id).await
}

pub async fn create_first_admin(database: &Database, account: NewAccount) -> AppResult<Option<User>> {
    let prepared = PreparedAccount::from_input(NewAccount {
        is_admin: true,
        ..account
    })
    .await?;

    let was_created = users::insert_if_no_users(&database.writer, &prepared.as_new_user())
        .await
        .map_err(map_insert_error)?;

    if !was_created {
        return Ok(None);
    }

    load_created_user(database, &prepared.id).await.map(Some)
}

pub async fn change_password(database: &Database, user_id: &str, new_password: String) -> AppResult<()> {
    password::validate_new_password(&new_password)?;
    let password_hash = password::hash_password(new_password).await?;
    users::update_password(&database.writer, user_id, &password_hash, now_unix()).await?;
    sessions::delete_for_user(&database.writer, user_id).await?;
    Ok(())
}

const MAX_PEOPLE_RESULTS: i64 = 8;
const MAX_LISTED_PEOPLE: i64 = 50;

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct PersonView {
    pub id: String,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

pub async fn search_people(database: &Database, current_user: &User, query: &str) -> AppResult<Vec<PersonView>> {
    let query = query.trim();
    let limit = if query.is_empty() { MAX_LISTED_PEOPLE } else { MAX_PEOPLE_RESULTS };
    let pattern = format!("%{}%", crate::services::files::collections::escape_like(query));
    let matches = users::search(&database.reader, &pattern, limit + 1).await?;
    Ok(matches
        .into_iter()
        .filter(|person| person.id != current_user.id)
        .take(limit as usize)
        .map(|person| PersonView {
            avatar_url: crate::models::user::avatar_url(&person.id, person.avatar_blob_id.as_deref()),
            id: person.id,
            name: person.display_name,
            email: person.email,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_trimmed_and_lowercased() {
        assert_eq!(normalize_email("  Admin@Example.COM "), "admin@example.com");
    }

    #[test]
    fn invalid_emails_are_rejected() {
        assert!(validate_email("admin@example.com").is_ok());
        assert!(validate_email("no-at-sign").is_err());
        assert!(validate_email("@example.com").is_err());
        assert!(validate_email("admin@").is_err());
        assert!(validate_email("ad min@example.com").is_err());
        assert!(validate_email("a@b@c").is_err());
    }

    #[test]
    fn empty_display_name_falls_back_to_email() {
        assert_eq!(normalize_display_name("  ", "jane@example.com").unwrap(), "jane");
        assert_eq!(normalize_display_name(" Jane ", "jane@example.com").unwrap(), "Jane");
    }
}
