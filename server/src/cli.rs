use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "zuludrive", version, about = "Self-hosted file drive")]
pub struct Cli {
    #[arg(short, long, env = "ZULUDRIVE_CONFIG")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Serve,

    #[command(subcommand)]
    Admin(AdminCommand),

    Fsck {
        #[arg(long)]
        repair: bool,
    },

    Backup {
        destination: PathBuf,

        #[arg(long)]
        database_only: bool,
    },

    Restore {
        backup: PathBuf,

        #[arg(long)]
        replace: bool,
    },

    RebuildSearchIndex,

    MigrateStorage {
        #[arg(long, value_enum)]
        to: StorageTarget,
    },

    GenerateEncryptionKey,

    EncryptExistingFiles,

    Openapi {
        output: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum StorageTarget {
    Local,
    S3,
}

#[derive(Debug, Subcommand)]
pub enum AdminCommand {
    CreateAdmin {
        #[arg(long)]
        email: String,

        #[arg(long)]
        display_name: Option<String>,
    },

    ResetPassword {
        email: String,
    },

    ListUsers,

    #[command(name = "disable-2fa")]
    DisableTwoFactor {
        email: String,
    },
}
