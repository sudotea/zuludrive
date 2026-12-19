use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

use anyhow::Context;
use tokio::net::TcpListener;

use crate::auth::client_ip::TrustedProxies;
use crate::auth::secret_key::SecretKey;
use crate::auth::session;
use crate::config::Config;
use crate::data_dir;
use crate::db::Database;
use crate::metrics::sampler;
use crate::routes;
use crate::services::files::{resumable, retention, trash_purge};
use crate::services::first_run;
use crate::services::notifications;
use crate::services::maintenance::scheduled;
use crate::sftp;
use crate::services::previews::sweeper;
use crate::services::oidc::{self, OidcRuntime};
use crate::services::{content_index, media_encoding, settings, storage_encryption, storage_settings};
use crate::state::AppState;
use crate::storage;

pub async fn open_database(config: &Config) -> anyhow::Result<Database> {
    data_dir::prepare(config).await?;

    let database = Database::connect(config)
        .await
        .context("failed to open database")?;
    scheduled::backup_before_upgrade(config, &database)
        .await
        .context("failed to back up the database before upgrading it")?;
    database
        .run_migrations()
        .await
        .context("failed to run database migrations")?;

    Ok(database)
}

pub async fn run(mut config: Config) -> anyhow::Result<()> {
    let database = open_database(&config).await?;
    storage_settings::apply_saved(&mut config, &database).await?;
    let trusted_proxies =
        TrustedProxies::parse(&config.trusted_proxies).context("invalid trusted_proxies setting")?;
    first_run::prepare(&config, &database).await?;

    session::spawn_cleanup_task(database.clone(), config.session_idle_timeout_seconds());

    let blob_store = storage::configured_store(&config)?;
    blob_store
        .check_writable()
        .await
        .with_context(|| format!("the configured storage ({}) is not usable", blob_store.label()))?;
    storage_encryption::log_startup(blob_store.keys(), &config.data_dir);

    let server_settings = Arc::new(RwLock::new(settings::load(&database, &config).await?));
    retention::spawn_version_pruning(server_settings.clone(), database.clone(), blob_store.clone());
    trash_purge::spawn_trash_purge(server_settings.clone(), database.clone(), blob_store.clone());
    sweeper::spawn_orphan_sweeper(database.clone(), blob_store.clone());

    let secret_key = SecretKey::load_or_create(&config.secret_key_path()).await?;
    oidc::validate_config(&config)?;
    let oidc_runtime = OidcRuntime::new()?;

    let bind_address = config.bind_address;
    let mut state = AppState::new(
        config,
        database.clone(),
        blob_store,
        trusted_proxies,
        server_settings,
        secret_key,
        oidc_runtime,
    );
    oidc::managed::reload(&state)
        .await
        .context("failed to load the sign-in providers saved in the admin panel")?;
    crate::services::preview_links::configure(&state.config, state.secret_key.clone())?;
    media_encoding::detect(&state).await;
    if state.config.sftp.enabled {
        let host_key = sftp::keys::load_or_create_host_key(&state.config.ssh_host_key_path()).await?;
        state.sftp_fingerprint = Some(sftp::keys::host_fingerprint(&host_key));
        sftp::server::spawn(state.clone(), host_key).await;
    }
    content_index::spawn(state.clone());
    crate::services::previews::worker::spawn(state.clone());
    sampler::spawn_sampler(state.metrics.clone());
    notifications::spawn_cleanup(state.database.clone());
    resumable::spawn_sweeper(state.database.clone(), state.config.clone());
    scheduled::spawn_scheduled_backups(
        state.config.clone(),
        state.settings.clone(),
        state.database.clone(),
    );
    let app = routes::router(state);

    let listener = TcpListener::bind(bind_address)
        .await
        .with_context(|| format!("failed to bind to {bind_address}"))?;
    tracing::info!(%bind_address, "zuludrive is listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    database.close().await;
    tracing::info!("zuludrive stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl-c");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutting down");
}
