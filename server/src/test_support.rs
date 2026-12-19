use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use crate::auth::client_ip::TrustedProxies;
use crate::auth::password;
use crate::auth::secret_key::SecretKey;
use crate::clock::now_unix;
use crate::config::Config;
use crate::db::users::{self, NewUser};
use crate::ids::{new_blob_id, new_id};
use crate::server::open_database;
use crate::services::oidc::OidcRuntime;
use crate::services::settings;
use crate::state::AppState;
use crate::storage;

pub const TEST_PASSWORD: &str = "correct horse battery";

pub struct TestFolder {
    pub root: PathBuf,
}

impl TestFolder {
    pub fn new(label: &str) -> Self {
        Self {
            root: std::env::temp_dir().join(format!("zuludrive-{label}-test-{}", new_blob_id())),
        }
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub async fn start_state(folder: &TestFolder) -> AppState {
    start_state_with(folder, |_| {}).await
}

pub async fn start_state_with(folder: &TestFolder, configure: impl FnOnce(&mut Config)) -> AppState {
    let mut config = Config {
        data_dir: folder.root.join("data"),
        ..Config::default()
    };
    configure(&mut config);
    let database = open_database(&config).await.unwrap();
    let server_settings = Arc::new(RwLock::new(settings::load(&database, &config).await.unwrap()));
    let secret_key = SecretKey::load_or_create(&config.secret_key_path()).await.unwrap();
    let blob_store = storage::configured_store(&config).unwrap();
    AppState::new(
        config,
        database,
        blob_store,
        TrustedProxies::parse(&[]).unwrap(),
        server_settings,
        secret_key,
        OidcRuntime::new().unwrap(),
    )
}

pub async fn add_user(state: &AppState, email: &str) -> String {
    insert_user(state, email, false).await
}

pub async fn add_admin(state: &AppState, email: &str) -> String {
    insert_user(state, email, true).await
}

async fn insert_user(state: &AppState, email: &str, is_admin: bool) -> String {
    let user_id = new_id();
    let password_hash = password::hash_password(TEST_PASSWORD.to_string()).await.unwrap();
    let new_user = NewUser {
        id: &user_id,
        email,
        display_name: email,
        password_hash: Some(&password_hash),
        is_admin,
        quota_bytes: None,
        created_at: now_unix(),
    };
    users::insert(&state.database.writer, &new_user).await.unwrap();
    user_id
}
