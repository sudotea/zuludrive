use std::sync::{Arc, RwLock};
use std::time::Instant;

use crate::auth::client_ip::TrustedProxies;
use crate::auth::login_challenge::LoginChallenges;
use crate::auth::passkey_ceremonies::PasskeyCeremonies;
use crate::auth::rate_limit::{LoginLimits, ShareLimits};
use crate::auth::secret_key::SecretKey;
use crate::config::Config;
use crate::db::Database;
use crate::events::EventHub;
use crate::metrics::Metrics;
use crate::models::settings::ServerSettings;
use crate::services::content_index::ContentIndexer;
use crate::services::live_rooms::LiveRooms;
use crate::services::media_encoding::MediaTools;
use crate::services::oidc::OidcRuntime;
use crate::services::previews::PreviewGenerator;
use crate::services::storage_encryption::job::EncryptionJob;
use crate::storage::BlobStore;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub database: Database,
    pub blob_store: BlobStore,
    pub trusted_proxies: Arc<TrustedProxies>,
    pub login_limits: Arc<LoginLimits>,
    pub share_limits: Arc<ShareLimits>,
    pub settings: Arc<RwLock<ServerSettings>>,
    pub secret_key: Arc<SecretKey>,
    pub login_challenges: Arc<LoginChallenges>,
    pub passkey_ceremonies: Arc<PasskeyCeremonies>,
    pub oidc: Arc<OidcRuntime>,
    pub previews: Arc<PreviewGenerator>,
    pub media_tools: Arc<MediaTools>,
    pub content_indexer: Arc<ContentIndexer>,
    pub live_rooms: Arc<LiveRooms>,
    pub metrics: Arc<Metrics>,
    pub events: Arc<EventHub>,
    pub encryption_job: Arc<EncryptionJob>,
    pub sftp_fingerprint: Option<String>,
    pub started_at: Instant,
}

impl AppState {
    pub fn new(
        config: Config,
        database: Database,
        blob_store: BlobStore,
        trusted_proxies: TrustedProxies,
        settings: Arc<RwLock<ServerSettings>>,
        secret_key: SecretKey,
        oidc: OidcRuntime,
    ) -> Self {
        Self {
            config: Arc::new(config),
            database,
            blob_store,
            trusted_proxies: Arc::new(trusted_proxies),
            login_limits: Arc::new(LoginLimits::default()),
            share_limits: Arc::new(ShareLimits::default()),
            settings,
            secret_key: Arc::new(secret_key),
            login_challenges: Arc::new(LoginChallenges::default()),
            passkey_ceremonies: Arc::new(PasskeyCeremonies::default()),
            oidc: Arc::new(oidc),
            previews: Arc::new(PreviewGenerator::default()),
            media_tools: Arc::new(MediaTools::default()),
            content_indexer: Arc::new(ContentIndexer::default()),
            live_rooms: Arc::new(LiveRooms::default()),
            metrics: Arc::new(Metrics::default()),
            events: Arc::new(EventHub::default()),
            encryption_job: Arc::new(EncryptionJob::default()),
            sftp_fingerprint: None,
            started_at: Instant::now(),
        }
    }

    pub fn settings(&self) -> ServerSettings {
        self.settings.read().expect("settings lock poisoned").clone()
    }

    pub fn replace_settings(&self, updated: ServerSettings) {
        *self.settings.write().expect("settings lock poisoned") = updated;
    }
}
