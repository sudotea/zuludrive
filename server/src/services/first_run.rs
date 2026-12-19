use anyhow::Context;

use crate::config::Config;
use crate::db::audit::AuditEntry;
use crate::db::{Database, users};
use crate::services::accounts::{self, NewAccount};
use crate::services::audit::{self, actions, target_kinds};

pub async fn prepare(config: &Config, database: &Database) -> anyhow::Result<()> {
    if users::count(&database.reader).await? > 0 {
        return Ok(());
    }

    if let (Some(email), Some(password)) = (&config.initial_admin_email, &config.initial_admin_password) {
        return create_admin_from_config(database, email, password).await;
    }

    tracing::warn!("No users exist yet. The first person to sign up in the web app becomes the admin.");
    Ok(())
}

async fn create_admin_from_config(database: &Database, email: &str, password: &str) -> anyhow::Result<()> {
    let account = NewAccount {
        email: email.to_string(),
        display_name: String::new(),
        password: password.to_string(),
        is_admin: true,
        quota_bytes: None,
    };

    let Some(admin) = accounts::create_first_admin(database, account)
        .await
        .context("failed to create the initial admin from configuration")?
    else {
        return Ok(());
    };

    audit::record(
        database,
        AuditEntry {
            action: actions::CONFIG_ADMIN_CREATED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&admin.id),
            ..Default::default()
        },
    )
    .await?;

    tracing::info!(email = %admin.email, "created the initial admin from configuration");
    Ok(())
}
