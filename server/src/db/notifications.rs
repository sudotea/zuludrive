use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub actor_user_id: Option<String>,
    pub actor_name: Option<String>,
    pub actor_avatar_blob_id: Option<String>,
    pub read_at: Option<i64>,
    pub created_at: i64,
}

pub struct NewNotification<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub kind: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub link: Option<&'a str>,
    pub actor_user_id: Option<&'a str>,
    pub created_at: i64,
}

pub async fn insert(pool: &AnyPool, notification: &NewNotification<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO notifications (id, user_id, kind, title, body, link, actor_user_id, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(notification.id)
    .bind(notification.user_id)
    .bind(notification.kind)
    .bind(notification.title)
    .bind(notification.body)
    .bind(notification.link)
    .bind(notification.actor_user_id)
    .bind(notification.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list(pool: &AnyPool, user_id: &str, limit: i64) -> sqlx::Result<Vec<NotificationRow>> {
    sqlx::query_as::<_, NotificationRow>(
        "SELECT n.id, n.kind, n.title, n.body, n.link, n.actor_user_id, u.display_name AS actor_name, \
         u.avatar_blob_id AS actor_avatar_blob_id, n.read_at, n.created_at \
         FROM notifications n LEFT JOIN users u ON u.id = n.actor_user_id \
         WHERE n.user_id = $1 ORDER BY n.created_at DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn unread_count(pool: &AnyPool, user_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND read_at IS NULL")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn mark_read(pool: &AnyPool, user_id: &str, notification_id: Option<&str>, now: i64) -> sqlx::Result<()> {
    match notification_id {
        Some(notification_id) => {
            sqlx::query("UPDATE notifications SET read_at = $1 WHERE user_id = $2 AND id = $3 AND read_at IS NULL")
                .bind(now)
                .bind(user_id)
                .bind(notification_id)
                .execute(pool)
                .await?
        }
        None => {
            sqlx::query("UPDATE notifications SET read_at = $1 WHERE user_id = $2 AND read_at IS NULL")
                .bind(now)
                .bind(user_id)
                .execute(pool)
                .await?
        }
    };
    Ok(())
}

pub async fn delete_older_than(pool: &AnyPool, cutoff: i64) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM notifications WHERE created_at < $1")
        .bind(cutoff)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
