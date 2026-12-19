use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::auth::secret_key::SecretKey;
use crate::clock::now_unix;
use crate::config::{Config, S3Config, StorageConfig, StorageKind};
use crate::db::{Database, settings};
use crate::error::{AppError, AppResult};
use crate::storage;

const SETTINGS_KEY: &str = "storage_backend";
const SECRET_CONTEXT: &str = "storage.s3.secret_access_key";
const MAX_FIELD_CHARACTERS: usize = 512;

#[derive(Serialize, Deserialize)]
struct StoredStorageSettings {
    kind: StorageKind,
    bucket: String,
    region: String,
    endpoint: Option<String>,
    access_key_id: String,
    encrypted_secret: String,
    path_style: bool,
    allow_http: bool,
    prefix: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct S3SettingsView {
    pub bucket: String,
    pub region: String,
    pub endpoint: Option<String>,
    pub access_key_id: String,
    pub has_secret: bool,
    pub path_style: bool,
    pub allow_http: bool,
    pub prefix: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct StorageSettingsView {
    pub source: &'static str,
    pub running_kind: StorageKind,
    pub running_label: &'static str,
    pub kind: StorageKind,
    pub s3: S3SettingsView,
    pub restart_required: bool,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct S3SettingsInput {
    pub bucket: String,
    pub region: String,
    #[serde(default)]
    pub endpoint: Option<String>,
    pub access_key_id: String,
    #[serde(default)]
    pub secret_access_key: Option<String>,
    #[serde(default)]
    pub path_style: bool,
    #[serde(default)]
    pub allow_http: bool,
    #[serde(default)]
    pub prefix: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct StorageSettingsInput {
    pub kind: StorageKind,
    pub s3: S3SettingsInput,
}

async fn load_stored(database: &Database) -> anyhow::Result<Option<StoredStorageSettings>> {
    let Some(value) = settings::get(&database.reader, SETTINGS_KEY).await? else {
        return Ok(None);
    };
    let stored = serde_json::from_str(&value).context("saved storage settings are not valid")?;
    Ok(Some(stored))
}

fn decode(stored: StoredStorageSettings, secret_key: &SecretKey) -> anyhow::Result<StorageConfig> {
    let secret_access_key = if stored.encrypted_secret.is_empty() {
        String::new()
    } else {
        let bytes = secret_key.decrypt(&stored.encrypted_secret, SECRET_CONTEXT)?;
        String::from_utf8(bytes).context("saved storage secret is not valid text")?
    };
    Ok(StorageConfig {
        kind: stored.kind,
        s3: S3Config {
            bucket: stored.bucket,
            region: stored.region,
            endpoint: stored.endpoint,
            access_key_id: stored.access_key_id,
            secret_access_key,
            path_style: stored.path_style,
            allow_http: stored.allow_http,
            prefix: stored.prefix,
        },
    })
}

pub async fn load_saved(database: &Database, secret_key: &SecretKey) -> anyhow::Result<Option<StorageConfig>> {
    match load_stored(database).await? {
        Some(stored) => Ok(Some(decode(stored, secret_key)?)),
        None => Ok(None),
    }
}

pub async fn apply_saved(config: &mut Config, database: &Database) -> anyhow::Result<()> {
    let secret_key = SecretKey::load_or_create(&config.secret_key_path()).await?;
    if let Some(saved) = load_saved(database, &secret_key)
        .await
        .context("failed to read the storage settings saved in the admin panel")?
    {
        tracing::info!(kind = ?saved.kind, "using the storage settings saved in the admin panel");
        config.storage = saved;
    }
    Ok(())
}

fn clean_text(value: &str) -> String {
    value.trim().to_string()
}

pub fn candidate_from_input(input: StorageSettingsInput, current: &StorageConfig) -> AppResult<StorageConfig> {
    let submitted_secret = input.s3.secret_access_key.as_deref().map(str::trim).unwrap_or_default();
    let secret_access_key = if submitted_secret.is_empty() {
        current.s3.secret_access_key.clone()
    } else {
        submitted_secret.to_string()
    };
    let endpoint = input.s3.endpoint.as_deref().map(str::trim).filter(|value| !value.is_empty());

    let candidate = StorageConfig {
        kind: input.kind,
        s3: S3Config {
            bucket: clean_text(&input.s3.bucket),
            region: clean_text(&input.s3.region),
            endpoint: endpoint.map(str::to_string),
            access_key_id: clean_text(&input.s3.access_key_id),
            secret_access_key,
            path_style: input.s3.path_style,
            allow_http: input.s3.allow_http,
            prefix: clean_text(&input.s3.prefix),
        },
    };
    validate(&candidate)?;
    Ok(candidate)
}

fn validate(candidate: &StorageConfig) -> AppResult<()> {
    let s3 = &candidate.s3;
    let fields = [
        &s3.bucket,
        &s3.region,
        &s3.access_key_id,
        &s3.secret_access_key,
        &s3.prefix,
    ];
    let endpoint_length = s3.endpoint.as_deref().map_or(0, |endpoint| endpoint.chars().count());
    if fields.iter().any(|field| field.chars().count() > MAX_FIELD_CHARACTERS) || endpoint_length > MAX_FIELD_CHARACTERS {
        return Err(AppError::Validation("One of the storage values is too long".to_string()));
    }
    if candidate.kind == StorageKind::Local {
        return Ok(());
    }
    let required = [
        ("Bucket", &s3.bucket),
        ("Region", &s3.region),
        ("Access key ID", &s3.access_key_id),
        ("Secret access key", &s3.secret_access_key),
    ];
    if let Some((label, _)) = required.iter().find(|(_, value)| value.is_empty()) {
        return Err(AppError::Validation(format!("{label} is required for S3 storage")));
    }
    if let Some(endpoint) = &s3.endpoint {
        let is_web_address = endpoint.starts_with("https://") || endpoint.starts_with("http://");
        if !is_web_address {
            return Err(AppError::Validation("Endpoint must start with https:// or http://".to_string()));
        }
        if endpoint.starts_with("http://") && !s3.allow_http {
            return Err(AppError::Validation(
                "Turn on \"Allow plain HTTP\" to use an http:// endpoint".to_string(),
            ));
        }
    }
    Ok(())
}

pub async fn test(config: &Config, candidate: &StorageConfig) -> AppResult<()> {
    let mut test_config = config.clone();
    test_config.storage = candidate.clone();
    let store = storage::configured_store(&test_config)
        .map_err(|error| AppError::Validation(format!("Storage could not be set up: {error}")))?;
    store
        .check_writable()
        .await
        .map_err(|error| AppError::Validation(format!("Storage test failed: {error:#}")))
}

pub async fn save(
    database: &Database,
    secret_key: &SecretKey,
    candidate: &StorageConfig,
    updated_by: &str,
) -> AppResult<()> {
    let encrypted_secret = if candidate.s3.secret_access_key.is_empty() {
        String::new()
    } else {
        secret_key.encrypt(candidate.s3.secret_access_key.as_bytes(), SECRET_CONTEXT)?
    };
    let stored = StoredStorageSettings {
        kind: candidate.kind,
        bucket: candidate.s3.bucket.clone(),
        region: candidate.s3.region.clone(),
        endpoint: candidate.s3.endpoint.clone(),
        access_key_id: candidate.s3.access_key_id.clone(),
        encrypted_secret,
        path_style: candidate.s3.path_style,
        allow_http: candidate.s3.allow_http,
        prefix: candidate.s3.prefix.clone(),
    };
    let serialized = serde_json::to_string(&stored).map_err(anyhow::Error::from)?;
    settings::put(&database.writer, SETTINGS_KEY, &serialized, updated_by, now_unix()).await?;
    Ok(())
}

pub async fn clear(database: &Database) -> AppResult<()> {
    settings::delete(&database.writer, SETTINGS_KEY).await?;
    Ok(())
}

fn s3_view(s3: &S3Config) -> S3SettingsView {
    S3SettingsView {
        bucket: s3.bucket.clone(),
        region: s3.region.clone(),
        endpoint: s3.endpoint.clone(),
        access_key_id: s3.access_key_id.clone(),
        has_secret: !s3.secret_access_key.is_empty(),
        path_style: s3.path_style,
        allow_http: s3.allow_http,
        prefix: s3.prefix.clone(),
    }
}

pub fn view(running: &StorageConfig, running_label: &'static str, saved: Option<&StorageConfig>) -> StorageSettingsView {
    let shown = saved.unwrap_or(running);
    StorageSettingsView {
        source: if saved.is_some() { "admin" } else { "config" },
        running_kind: running.kind,
        running_label,
        kind: shown.kind,
        s3: s3_view(&shown.s3),
        restart_required: saved.is_some_and(|saved| saved != running),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s3_input(secret: Option<&str>) -> StorageSettingsInput {
        StorageSettingsInput {
            kind: StorageKind::S3,
            s3: S3SettingsInput {
                bucket: " drive ".to_string(),
                region: "eu-west-1".to_string(),
                endpoint: Some("https://s3.example.com".to_string()),
                access_key_id: "AKIA".to_string(),
                secret_access_key: secret.map(str::to_string),
                path_style: true,
                allow_http: false,
                prefix: String::new(),
            },
        }
    }

    #[test]
    fn blank_secret_keeps_the_current_one() {
        let mut current = StorageConfig::default();
        current.s3.secret_access_key = "kept".to_string();
        let candidate = candidate_from_input(s3_input(None), &current).unwrap();
        assert_eq!(candidate.s3.secret_access_key, "kept");
        assert_eq!(candidate.s3.bucket, "drive");
    }

    #[test]
    fn s3_needs_credentials() {
        assert!(candidate_from_input(s3_input(None), &StorageConfig::default()).is_err());
        assert!(candidate_from_input(s3_input(Some("secret")), &StorageConfig::default()).is_ok());
    }

    #[test]
    fn plain_http_endpoints_need_the_switch() {
        let mut input = s3_input(Some("secret"));
        input.s3.endpoint = Some("http://minio:9000".to_string());
        assert!(candidate_from_input(input, &StorageConfig::default()).is_err());

        let mut input = s3_input(Some("secret"));
        input.s3.endpoint = Some("http://minio:9000".to_string());
        input.s3.allow_http = true;
        assert!(candidate_from_input(input, &StorageConfig::default()).is_ok());
    }

    #[test]
    fn restart_is_needed_only_when_saved_differs() {
        let running = StorageConfig::default();
        assert!(!view(&running, "Local disk", None).restart_required);
        assert!(!view(&running, "Local disk", Some(&running)).restart_required);
        let mut saved = running.clone();
        saved.kind = StorageKind::S3;
        assert!(view(&running, "Local disk", Some(&saved)).restart_required);
    }
}
