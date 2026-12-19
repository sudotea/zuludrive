use serde::Serialize;

use crate::db::Flag;

const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub password_hash: Option<String>,
    #[sqlx(try_from = "Flag")]
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub disabled_at: Option<i64>,
    pub avatar_blob_id: Option<String>,
    pub two_factor_enabled_at: Option<i64>,
    #[sqlx(try_from = "Flag")]
    pub must_change_password: bool,
    pub quota_warning_level: i64,
    pub password_changed_at: Option<i64>,
}

impl User {
    pub fn is_disabled(&self) -> bool {
        self.disabled_at.is_some()
    }

    pub fn has_two_factor(&self) -> bool {
        self.two_factor_enabled_at.is_some()
    }

    pub fn password_has_expired(&self, max_age_days: Option<i64>, now: i64) -> bool {
        let (Some(_), Some(days), Some(changed_at)) = (&self.password_hash, max_age_days, self.password_changed_at) else {
            return false;
        };
        now >= changed_at + days * SECONDS_PER_DAY
    }

    pub fn needs_new_password(&self, max_age_days: Option<i64>, now: i64) -> bool {
        self.must_change_password || self.password_has_expired(max_age_days, now)
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UserProfile {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub is_admin: bool,
    pub avatar_url: Option<String>,
    pub two_factor_enabled: bool,
    pub has_password: bool,
}

pub fn avatar_url(user_id: &str, avatar_blob_id: Option<&str>) -> Option<String> {
    avatar_blob_id.map(|blob_id| {
        let version: String = blob_id.chars().take(8).collect();
        format!("/api/v1/users/{user_id}/avatar?v={version}")
    })
}

impl From<&User> for UserProfile {
    fn from(user: &User) -> Self {
        Self {
            id: user.id.clone(),
            email: user.email.clone(),
            display_name: user.display_name.clone(),
            is_admin: user.is_admin,
            avatar_url: avatar_url(&user.id, user.avatar_blob_id.as_deref()),
            two_factor_enabled: user.has_two_factor(),
            has_password: user.password_hash.is_some(),
        }
    }
}
