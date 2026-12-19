use anyhow::{anyhow, bail};

use crate::auth::password;
use crate::cli::AdminCommand;
use crate::config::Config;
use crate::db::audit::AuditEntry;
use crate::clock::now_unix;
use crate::db::{Database, two_factor, users};
use crate::server::open_database;
use crate::services::accounts::{self, NewAccount, normalize_email};
use crate::services::audit::{self, actions, target_kinds};

pub async fn run(config: Config, command: AdminCommand) -> anyhow::Result<()> {
    let database = open_database(&config).await?;

    let result = match command {
        AdminCommand::CreateAdmin { email, display_name } => {
            create_admin(&database, email, display_name.unwrap_or_default()).await
        }
        AdminCommand::ResetPassword { email } => reset_password(&database, &email).await,
        AdminCommand::ListUsers => list_users(&database).await,
        AdminCommand::DisableTwoFactor { email } => disable_two_factor(&database, &email).await,
    };

    database.close().await;
    result
}

async fn create_admin(database: &Database, email: String, display_name: String) -> anyhow::Result<()> {
    let password = prompt_new_password()?;
    let account = NewAccount {
        email,
        display_name,
        password,
        is_admin: true,
        quota_bytes: None,
    };
    let admin = accounts::create_account(database, account).await?;

    audit::record(
        database,
        AuditEntry {
            action: actions::CLI_ADMIN_CREATED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&admin.id),
            ..Default::default()
        },
    )
    .await?;

    println!("Created admin {}", admin.email);
    Ok(())
}

async fn reset_password(database: &Database, email: &str) -> anyhow::Result<()> {
    let user = users::find_by_email(&database.reader, &normalize_email(email))
        .await?
        .ok_or_else(|| anyhow!("No user found with email {email}"))?;

    let password = prompt_new_password()?;
    accounts::change_password(database, &user.id, password).await?;

    audit::record(
        database,
        AuditEntry {
            action: actions::CLI_PASSWORD_RESET,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user.id),
            ..Default::default()
        },
    )
    .await?;

    println!("Password reset for {}. All of their sessions were signed out.", user.email);
    Ok(())
}

async fn disable_two_factor(database: &Database, email: &str) -> anyhow::Result<()> {
    let user = users::find_by_email(&database.reader, &normalize_email(email))
        .await?
        .ok_or_else(|| anyhow!("No user found with email {email}"))?;

    two_factor::disable_all(&database.writer, &user.id, now_unix()).await?;

    audit::record(
        database,
        AuditEntry {
            action: actions::CLI_TWO_FACTOR_DISABLED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user.id),
            ..Default::default()
        },
    )
    .await?;

    println!(
        "Two-step sign-in turned off and passkeys removed for {}. If it is required on this server, they will set it up again at their next sign-in.",
        user.email
    );
    Ok(())
}

async fn list_users(database: &Database) -> anyhow::Result<()> {
    let all_users = users::list(&database.reader).await?;

    if all_users.is_empty() {
        println!("No users yet.");
        return Ok(());
    }

    println!("{:<36}  {:<32}  {:<5}  {:<8}", "ID", "EMAIL", "ADMIN", "STATUS");
    for user in all_users {
        let role = if user.is_admin { "yes" } else { "no" };
        let status = if user.is_disabled() { "disabled" } else { "active" };
        println!("{:<36}  {:<32}  {:<5}  {:<8}", user.id, user.email, role, status);
    }

    Ok(())
}

fn prompt_new_password() -> anyhow::Result<String> {
    let password = rpassword::prompt_password("New password: ")?;
    let confirmation = rpassword::prompt_password("Confirm password: ")?;

    if password != confirmation {
        bail!("Passwords do not match");
    }

    password::validate_new_password(&password)?;
    Ok(password)
}
