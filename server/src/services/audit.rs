use crate::clock::now_unix;
use crate::db::Database;
use crate::db::audit::{self, AuditEntry};

pub mod actions {
    pub const LOGIN_SUCCEEDED: &str = "login.succeeded";
    pub const LOGIN_FAILED: &str = "login.failed";
    pub const LOGOUT: &str = "logout";
    pub const SETUP_ADMIN_CREATED: &str = "setup.admin_created";
    pub const CONFIG_ADMIN_CREATED: &str = "config.admin_created";
    pub const CLI_ADMIN_CREATED: &str = "cli.admin_created";
    pub const CLI_PASSWORD_RESET: &str = "cli.password_reset";
    pub const NODE_DELETED: &str = "node.deleted";
    pub const SHARE_CREATED: &str = "share.created";
    pub const SHARE_REVOKED: &str = "share.revoked";
    pub const GRANT_ADDED: &str = "grant.added";
    pub const GRANT_CHANGED: &str = "grant.changed";
    pub const GRANT_REMOVED: &str = "grant.removed";
    pub const GROUP_CREATED: &str = "group.created";
    pub const GROUP_DELETED: &str = "group.deleted";
    pub const GROUP_TRASH_EMPTIED: &str = "group.trash_emptied";
    pub const GROUP_MEMBERS_CHANGED: &str = "group.members_changed";
    pub const TWO_FACTOR_ENABLED: &str = "two_factor.enabled";
    pub const TWO_FACTOR_DISABLED: &str = "two_factor.disabled";
    pub const RECOVERY_CODES_REGENERATED: &str = "two_factor.recovery_codes_regenerated";
    pub const RECOVERY_CODE_USED: &str = "two_factor.recovery_code_used";
    pub const CLI_TWO_FACTOR_DISABLED: &str = "cli.two_factor_disabled";
    pub const PASSKEY_ADDED: &str = "passkey.added";
    pub const PASSKEY_RENAMED: &str = "passkey.renamed";
    pub const PASSKEY_REMOVED: &str = "passkey.removed";
    pub const PASSKEY_USED: &str = "passkey.used";
    pub const IDENTITY_LINKED: &str = "identity.linked";
    pub const IDENTITY_UNLINKED: &str = "identity.unlinked";
    pub const OIDC_ACCOUNT_CREATED: &str = "oidc.account_created";
    pub const PASSWORD_RESET_REQUESTED: &str = "password_reset.requested";
    pub const PASSWORD_RESET_COMPLETED: &str = "password_reset.completed";
    pub const INVITE_CREATED: &str = "invite.created";
    pub const INVITE_REVOKED: &str = "invite.revoked";
    pub const INVITE_ACCEPTED: &str = "invite.accepted";
    pub const SIGNUP_COMPLETED: &str = "signup.completed";
    pub const SFTP_LOGIN_SUCCEEDED: &str = "sftp.login_succeeded";
    pub const SFTP_LOGIN_FAILED: &str = "sftp.login_failed";
    pub const WEBDAV_LOGIN_SUCCEEDED: &str = "webdav.login_succeeded";
    pub const WEBDAV_LOGIN_FAILED: &str = "webdav.login_failed";
    pub const SSH_KEY_ADDED: &str = "ssh_key.added";
    pub const SSH_KEY_REMOVED: &str = "ssh_key.removed";
    pub const APP_PASSWORD_CREATED: &str = "app_password.created";
    pub const APP_PASSWORD_REVOKED: &str = "app_password.revoked";
    pub const PERSONAL_DATA_EXPORTED: &str = "personal_data.exported";
}

pub mod target_kinds {
    pub const USER: &str = "user";
    pub const NODE: &str = "node";
    pub const GROUP: &str = "group";
}

pub async fn record(database: &Database, entry: AuditEntry<'_>) -> sqlx::Result<()> {
    audit::insert(&database.writer, &entry, now_unix()).await
}

pub struct ActionRecord<'a> {
    pub actor_user_id: &'a str,
    pub action: &'a str,
    pub target_kind: &'a str,
    pub target_id: &'a str,
    pub client_ip: std::net::IpAddr,
    pub details: serde_json::Value,
}

pub async fn record_action(database: &Database, record: ActionRecord<'_>) -> sqlx::Result<()> {
    audit::insert(
        &database.writer,
        &AuditEntry {
            actor_user_id: Some(record.actor_user_id),
            action: record.action,
            target_kind: Some(record.target_kind),
            target_id: Some(record.target_id),
            client_ip: Some(record.client_ip.to_string()),
            details: Some(record.details),
        },
        now_unix(),
    )
    .await
}
