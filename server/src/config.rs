use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use serde::{Deserialize, Serialize};

const DEFAULT_CONFIG_FILE: &str = "zuludrive.toml";
const ENV_PREFIX: &str = "ZULUDRIVE_";
const DATABASE_FILE: &str = "zuludrive.db";
const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StorageKind {
    #[default]
    Local,
    S3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct S3Config {
    pub bucket: String,
    pub region: String,
    pub endpoint: Option<String>,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub path_style: bool,
    pub allow_http: bool,
    pub prefix: String,
}

impl Default for S3Config {
    fn default() -> Self {
        Self {
            bucket: String::new(),
            region: "us-east-1".to_string(),
            endpoint: None,
            access_key_id: String::new(),
            secret_access_key: String::new(),
            path_style: false,
            allow_http: false,
            prefix: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StorageConfig {
    pub kind: StorageKind,
    pub s3: S3Config,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EncryptionConfig {
    pub key: Option<String>,
    pub key_file: Option<PathBuf>,
    pub previous_keys: Vec<String>,
    pub previous_key_files: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MailSecurity {
    #[default]
    StartTls,
    Tls,
    None,
}

impl MailSecurity {
    pub fn default_port(self) -> u16 {
        match self {
            Self::StartTls => 587,
            Self::Tls => 465,
            Self::None => 25,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MailConfig {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub security: MailSecurity,
    pub username: String,
    pub password: String,
    pub from_address: Option<String>,
    pub from_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WebDavConfig {
    pub enabled: bool,
    pub allow_passwords: bool,
}

impl Default for WebDavConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_passwords: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OfficeConfig {
    pub server_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SftpConfig {
    pub enabled: bool,
    pub bind_address: SocketAddr,
    pub allow_passwords: bool,
}

impl Default for SftpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bind_address: SocketAddr::from(([0, 0, 0, 0], 2222)),
            allow_passwords: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ClamavConfig {
    pub address: Option<String>,
    pub fail_open: bool,
    pub max_scan_bytes: u64,
    pub timeout_seconds: u64,
}

impl Default for ClamavConfig {
    fn default() -> Self {
        Self {
            address: None,
            fail_open: false,
            max_scan_bytes: 25 * 1024 * 1024,
            timeout_seconds: 60,
        }
    }
}

impl ClamavConfig {
    pub fn is_enabled(&self) -> bool {
        self.address.as_deref().is_some_and(|address| !address.trim().is_empty())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseConfig {
    pub url: Option<String>,
    pub max_connections: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: None,
            max_connections: 10,
        }
    }
}

impl DatabaseConfig {
    pub fn postgres_url(&self) -> Option<&str> {
        self.url.as_deref().map(str::trim).filter(|url| !url.is_empty())
    }

    pub fn postgres_address_without_password(&self) -> Option<String> {
        let parsed = url::Url::parse(self.postgres_url()?).ok()?;
        let host = parsed.host_str().unwrap_or_default();
        let port = parsed.port().map(|port| format!(":{port}")).unwrap_or_default();
        Some(format!("{}://{host}{port}{}", parsed.scheme(), parsed.path()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcProviderConfig {
    pub id: String,
    pub display_name: String,
    pub issuer_url: String,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub auto_create_accounts: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub bind_address: SocketAddr,
    pub data_dir: PathBuf,
    pub log_level: String,
    pub public_url: Option<String>,
    pub secure_cookies: Option<bool>,
    pub trusted_proxies: Vec<String>,
    pub session_idle_timeout_minutes: i64,
    pub session_absolute_timeout_days: i64,
    pub initial_admin_email: Option<String>,
    pub initial_admin_password: Option<String>,
    pub max_upload_bytes: Option<u64>,
    pub version_retention_days: Option<i64>,
    pub version_retention_count: Option<i64>,
    pub oidc_providers: Vec<OidcProviderConfig>,
    pub backup_dir: Option<PathBuf>,
    pub database: DatabaseConfig,
    pub storage: StorageConfig,
    pub encryption: EncryptionConfig,
    pub mail: MailConfig,
    pub sftp: SftpConfig,
    pub webdav: WebDavConfig,
    pub office: OfficeConfig,
    pub clamav: ClamavConfig,
    pub ffmpeg_path: String,
    pub libreoffice_path: String,
    pub preview_origin: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_address: SocketAddr::from(([127, 0, 0, 1], 8080)),
            data_dir: PathBuf::from("data"),
            log_level: "info".to_string(),
            public_url: None,
            secure_cookies: None,
            trusted_proxies: Vec::new(),
            session_idle_timeout_minutes: 7 * 24 * 60,
            session_absolute_timeout_days: 30,
            initial_admin_email: None,
            initial_admin_password: None,
            max_upload_bytes: None,
            version_retention_days: Some(30),
            version_retention_count: Some(100),
            oidc_providers: Vec::new(),
            backup_dir: None,
            database: DatabaseConfig::default(),
            storage: StorageConfig::default(),
            encryption: EncryptionConfig::default(),
            mail: MailConfig::default(),
            sftp: SftpConfig::default(),
            webdav: WebDavConfig::default(),
            office: OfficeConfig::default(),
            clamav: ClamavConfig::default(),
            ffmpeg_path: "ffmpeg".to_string(),
            libreoffice_path: "soffice".to_string(),
            preview_origin: None,
        }
    }
}

impl Config {
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILE)
    }

    pub fn database_location(&self) -> String {
        match self.database.postgres_url() {
            Some(_) => self
                .database
                .postgres_address_without_password()
                .unwrap_or_else(|| "PostgreSQL".to_string()),
            None => self.database_path().display().to_string(),
        }
    }

    pub fn blobs_dir(&self) -> PathBuf {
        self.data_dir.join("blobs")
    }

    pub fn secret_key_path(&self) -> PathBuf {
        self.data_dir.join("secret.key")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.backup_dir.clone().unwrap_or_else(|| self.data_dir.join("backups"))
    }

    pub fn ssh_host_key_path(&self) -> PathBuf {
        self.data_dir.join("ssh_host_ed25519_key")
    }

    pub fn temp_dir(&self) -> PathBuf {
        self.data_dir.join("tmp")
    }

    pub fn session_idle_timeout_seconds(&self) -> i64 {
        self.session_idle_timeout_minutes * SECONDS_PER_MINUTE
    }

    pub fn session_absolute_timeout_seconds(&self) -> i64 {
        self.session_absolute_timeout_days * SECONDS_PER_DAY
    }

    pub fn uses_secure_cookies(&self) -> bool {
        self.secure_cookies.unwrap_or_else(|| {
            self.public_url
                .as_deref()
                .is_some_and(|url| url.starts_with("https://"))
        })
    }
}

pub fn load(config_path: Option<&Path>) -> Result<Config, figment::Error> {
    let config_file = config_path.unwrap_or(Path::new(DEFAULT_CONFIG_FILE));

    Figment::from(Serialized::defaults(Config::default()))
        .merge(Toml::file(config_file))
        .merge(Env::prefixed(ENV_PREFIX).split("__"))
        .extract()
}
