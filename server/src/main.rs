mod auth;
mod cli;
mod clock;
mod commands;
mod config;
mod data_dir;
mod db;
mod error;
mod events;
mod hex;
mod http;
mod ids;
mod logging;
mod metrics;
mod models;
mod remote_access;
mod routes;
mod search;
mod server;
mod sftp;
mod services;
mod state;
mod storage;
mod webdav;
mod wopi;
#[cfg(test)]
mod test_support;

use clap::Parser;

use crate::cli::{Cli, Command};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    load_env_file();
    let cli = Cli::parse();
    let config = config::load(cli.config.as_deref())?;
    logging::init(&config.log_level);

    match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => server::run(config).await,
        Command::Admin(admin_command) => commands::admin::run(config, admin_command).await,
        Command::Fsck { repair } => commands::maintenance::fsck(config, repair).await,
        Command::Backup { destination, database_only } => {
            commands::maintenance::backup(config, &destination, !database_only).await
        }
        Command::Restore { backup, replace } => commands::maintenance::restore(config, &backup, replace).await,
        Command::MigrateStorage { to } => commands::storage::migrate(config, to).await,
        Command::RebuildSearchIndex => commands::maintenance::rebuild_search_index(config).await,
        Command::GenerateEncryptionKey => {
            commands::encryption::generate_key();
            Ok(())
        }
        Command::EncryptExistingFiles => commands::encryption::encrypt_existing(config).await,
        Command::Openapi { output } => commands::openapi::write(&output).await,
    }
}

fn load_env_file() {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(error) if error.not_found() => {}
        Err(error) => eprintln!("could not read the .env file: {error}"),
    }
}
