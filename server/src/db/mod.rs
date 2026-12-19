pub mod activity;
pub mod admin;
pub mod audit;
pub mod branding;
pub mod comments;
pub mod content_index;
pub mod encrypted_folders;
pub mod flag;
pub mod grants;
pub mod groups;
pub mod identities;
pub mod invites;
pub mod kind;
pub mod locks;
pub mod mail_log;
pub mod maintenance;
pub mod media_compression;
pub mod node_opens;
pub mod nodes;
pub mod notifications;
pub mod oidc_providers;
pub mod passkeys;
pub mod personal_data;
pub mod password_resets;
pub mod preferences;
pub mod previews;
pub mod query_builder;
pub mod saved_searches;
pub mod sessions;
pub mod settings;
pub mod sftp_access;
pub mod shares;
pub mod stars;
pub mod tags;
pub mod two_factor;
pub mod uploads;
pub mod users;
pub mod versions;

use std::path::Path;

use sqlx::any::{AnyPoolOptions, install_default_drivers};
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{AnyPool, ConnectOptions};

use crate::config::Config;

pub use flag::Flag;
pub use kind::DatabaseKind;

static SQLITE_MIGRATIONS: Migrator = sqlx::migrate!("./migrations/sqlite");
static POSTGRES_MIGRATIONS: Migrator = sqlx::migrate!("./migrations/postgres");

const SQLITE_READER_CONNECTIONS: u32 = 8;

#[derive(Clone)]
pub struct Database {
    pub reader: AnyPool,
    pub writer: AnyPool,
    pub kind: DatabaseKind,
}

impl Database {
    pub async fn connect(config: &Config) -> Result<Self, sqlx::Error> {
        install_default_drivers();
        match config.database.postgres_url() {
            Some(url) => Self::connect_postgres(url, config.database.max_connections).await,
            None => Self::connect_sqlite(&config.database_path()).await,
        }
    }

    async fn connect_postgres(url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        let pool = AnyPoolOptions::new()
            .max_connections(max_connections.max(1))
            .connect(url)
            .await?;
        Ok(Self {
            reader: pool.clone(),
            writer: pool,
            kind: DatabaseKind::Postgres,
        })
    }

    async fn connect_sqlite(database_path: &Path) -> Result<Self, sqlx::Error> {
        let database_path = std::path::absolute(database_path)?;
        let writer_url = SqliteConnectOptions::new()
            .filename(&database_path)
            .create_if_missing(true)
            .to_url_lossy();
        let reader_url = SqliteConnectOptions::new()
            .filename(&database_path)
            .read_only(true)
            .to_url_lossy();

        let writer = AnyPoolOptions::new()
            .max_connections(1)
            .after_connect(|connection, _| {
                Box::pin(async move {
                    sqlx::query("PRAGMA journal_mode = WAL").execute(&mut *connection).await?;
                    sqlx::query("PRAGMA synchronous = NORMAL").execute(&mut *connection).await?;
                    Ok(())
                })
            })
            .connect(writer_url.as_str())
            .await?;

        let reader = AnyPoolOptions::new()
            .max_connections(SQLITE_READER_CONNECTIONS)
            .connect(reader_url.as_str())
            .await?;

        Ok(Self {
            reader,
            writer,
            kind: DatabaseKind::Sqlite,
        })
    }

    fn migrator(&self) -> &'static Migrator {
        match self.kind {
            DatabaseKind::Sqlite => &SQLITE_MIGRATIONS,
            DatabaseKind::Postgres => &POSTGRES_MIGRATIONS,
        }
    }

    pub async fn run_migrations(&self) -> Result<(), MigrateError> {
        self.migrator().run(&self.writer).await
    }

    pub async fn pending_migration_count(&self) -> sqlx::Result<Option<usize>> {
        let history_query = match self.kind {
            DatabaseKind::Sqlite => {
                "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations')"
            }
            DatabaseKind::Postgres => {
                "SELECT EXISTS (SELECT 1 FROM information_schema.tables \
                 WHERE table_schema = current_schema() AND table_name = '_sqlx_migrations')"
            }
        };
        let has_history: Flag = sqlx::query_scalar(history_query).fetch_one(&self.writer).await?;
        if !has_history.is_set() {
            return Ok(None);
        }
        let applied: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success = TRUE")
            .fetch_all(&self.writer)
            .await?;
        let pending = self
            .migrator()
            .iter()
            .filter(|migration| !migration.migration_type.is_down_migration() && !applied.contains(&migration.version))
            .count();
        Ok(Some(pending))
    }

    pub async fn is_healthy(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.reader).await.is_ok()
    }

    pub async fn close(&self) {
        self.reader.close().await;
        self.writer.close().await;
    }
}
