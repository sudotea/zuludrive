use crate::auth::password;
use crate::auth::rate_limit::RateLimiter;
use crate::clock::now_unix;
use crate::db::{Database, locks};
use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::files::access::{self, Access};

const UNLOCK_SECONDS: i64 = 60 * 60;
const MIN_PASSWORD_CHARACTERS: usize = 4;
const MAX_PASSWORD_CHARACTERS: usize = 200;

pub async fn ensure_unlocked(database: &Database, user: &User, node_id: &str) -> AppResult<()> {
    let locked = locks::locked_ancestors(&database.reader, node_id).await?;
    let now = now_unix();
    for locked_id in locked {
        if !locks::is_unlocked(&database.reader, &user.id, &locked_id, now).await? {
            return Err(AppError::Locked);
        }
    }
    Ok(())
}

pub async fn has_locked_content(database: &Database, user: &User, root_id: &str) -> AppResult<bool> {
    let now = now_unix();
    for locked_id in locks::locked_ancestors(&database.reader, root_id)
        .await?
        .into_iter()
        .chain(locks::locked_in_subtree(&database.reader, root_id).await?)
    {
        if !locks::is_unlocked(&database.reader, &user.id, &locked_id, now).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn load_owned(database: &Database, user: &User, node_id: &str) -> AppResult<Node> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    if node.owner_user_id.as_deref() != Some(user.id.as_str()) {
        return Err(AppError::Forbidden("Only the owner can change the password of this item".to_string()));
    }
    Ok(node)
}

fn check_new_password(new_password: &str) -> AppResult<()> {
    let length = new_password.chars().count();
    if !(MIN_PASSWORD_CHARACTERS..=MAX_PASSWORD_CHARACTERS).contains(&length) {
        return Err(AppError::Validation(format!(
            "Use a password between {MIN_PASSWORD_CHARACTERS} and {MAX_PASSWORD_CHARACTERS} characters"
        )));
    }
    Ok(())
}

async fn verify(limiter: &RateLimiter, user: &User, node_id: &str, attempt: &str, stored_hash: String) -> AppResult<()> {
    let key = format!("lock:{}:{node_id}", user.id);
    limiter.check(&key)?;
    if password::verify_password(attempt.to_string(), Some(stored_hash)).await? {
        limiter.clear(&key);
        Ok(())
    } else {
        limiter.record_failure(&key);
        Err(AppError::Validation("That password is not correct".to_string()))
    }
}

pub async fn set_password(
    database: &Database,
    limiter: &RateLimiter,
    user: &User,
    node_id: &str,
    current_password: Option<&str>,
    new_password: &str,
) -> AppResult<Node> {
    let node = load_owned(database, user, node_id).await?;
    check_new_password(new_password)?;
    if let Some(stored_hash) = locks::password_hash(&database.reader, &node.id).await? {
        verify(limiter, user, &node.id, current_password.unwrap_or_default(), stored_hash).await?;
    }
    let password_hash = password::hash_password(new_password.to_string()).await?;
    locks::set(&database.writer, &node.id, &password_hash, &user.id, now_unix()).await?;
    locks::forget_unlocks(&database.writer, &node.id).await?;
    access::reload_node(database, &node.id).await
}

pub async fn remove_password(
    database: &Database,
    limiter: &RateLimiter,
    user: &User,
    node_id: &str,
    current_password: &str,
) -> AppResult<Node> {
    let node = load_owned(database, user, node_id).await?;
    let Some(stored_hash) = locks::password_hash(&database.reader, &node.id).await? else {
        return Ok(node);
    };
    verify(limiter, user, &node.id, current_password, stored_hash).await?;
    locks::remove(&database.writer, &node.id).await?;
    locks::forget_unlocks(&database.writer, &node.id).await?;
    access::reload_node(database, &node.id).await
}

pub async fn unlock(database: &Database, limiter: &RateLimiter, user: &User, node_id: &str, attempt: &str) -> AppResult<()> {
    let node = access::load_node(database, user, node_id, Access::View).await?;
    let Some(stored_hash) = locks::password_hash(&database.reader, &node.id).await? else {
        return Ok(());
    };
    verify(limiter, user, &node.id, attempt, stored_hash).await?;
    locks::record_unlock(&database.writer, &user.id, &node.id, now_unix() + UNLOCK_SECONDS).await?;
    Ok(())
}

pub async fn lock_again(database: &Database, user: &User, node_id: &str) -> AppResult<()> {
    let node = access::load_node(database, user, node_id, Access::View).await?;
    locks::forget_user_unlock(&database.writer, &user.id, &node.id).await?;
    Ok(())
}
