use serde::{Deserialize, Serialize};

use crate::config::Config;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GroupCreation {
    #[default]
    Everyone,
    AdminsOnly,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RegistrationMode {
    #[default]
    InviteOnly,
    Open,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MediaQuality {
    High,
    #[default]
    Balanced,
    Small,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VirusScanScope {
    #[default]
    AllUploads,
    PublicLinksOnly,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnnouncementLevel {
    #[default]
    Info,
    Warning,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TwoFactorRequirement {
    Nobody,
    #[default]
    Admins,
    Everyone,
}

impl TwoFactorRequirement {
    pub fn applies_to(self, is_admin: bool) -> bool {
        match self {
            Self::Nobody => false,
            Self::Admins => is_admin,
            Self::Everyone => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct PreviewTypes {
    pub photos: bool,
    pub heif: bool,
    pub raw: bool,
    pub pdf: bool,
    pub video: bool,
    pub audio_covers: bool,
    pub office: bool,
}

impl Default for PreviewTypes {
    fn default() -> Self {
        Self {
            photos: true,
            heif: true,
            raw: true,
            pdf: true,
            video: true,
            audio_covers: true,
            office: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ServerSettings {
    pub site_name: String,
    pub time_zone: String,
    pub default_user_quota_bytes: Option<i64>,
    pub max_upload_bytes: Option<u64>,
    pub group_creation: GroupCreation,
    pub default_group_quota_bytes: Option<i64>,
    pub version_retention_days: Option<i64>,
    pub version_retention_count: Option<i64>,
    pub allow_public_links: bool,
    pub require_link_password: bool,
    pub max_link_expiry_days: Option<i64>,
    pub share_downloads_per_hour_per_ip: Option<u32>,
    pub two_factor_requirement: TwoFactorRequirement,
    pub previews_enabled: bool,
    pub preview_types: PreviewTypes,
    pub max_preview_source_megabytes: i64,
    pub trash_retention_days: Option<i64>,
    pub backup_interval_hours: Option<i64>,
    pub backups_to_keep: i64,
    pub backup_includes_files: bool,
    pub registration_mode: RegistrationMode,
    pub password_login_enabled: bool,
    pub sign_in_message: String,
    pub brand_color: String,
    pub brand_color_for_everyone: bool,
    pub compress_uploaded_images: bool,
    pub image_quality_percent: u8,
    pub compress_uploaded_media: bool,
    pub media_quality: MediaQuality,
    pub max_media_compress_megabytes: i64,
    pub virus_scan_scope: VirusScanScope,
    pub content_search_enabled: bool,
    pub allow_drive_download: bool,
    pub people_directory_enabled: bool,
    pub office_editing_enabled: bool,
    pub office_server_url: Option<String>,
    pub announcement_message: String,
    pub announcement_level: AnnouncementLevel,
    pub blocked_file_extensions: Vec<String>,
    pub password_max_age_days: Option<i64>,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            site_name: "ZuluDrive".to_string(),
            time_zone: String::new(),
            default_user_quota_bytes: None,
            max_upload_bytes: None,
            group_creation: GroupCreation::Everyone,
            default_group_quota_bytes: None,
            version_retention_days: Some(30),
            version_retention_count: Some(100),
            allow_public_links: true,
            require_link_password: false,
            max_link_expiry_days: None,
            share_downloads_per_hour_per_ip: Some(300),
            two_factor_requirement: TwoFactorRequirement::Admins,
            previews_enabled: true,
            preview_types: PreviewTypes::default(),
            max_preview_source_megabytes: 64,
            trash_retention_days: Some(30),
            backup_interval_hours: None,
            backups_to_keep: 7,
            backup_includes_files: false,
            registration_mode: RegistrationMode::InviteOnly,
            password_login_enabled: true,
            sign_in_message: String::new(),
            brand_color: "indigo".to_string(),
            brand_color_for_everyone: false,
            compress_uploaded_images: false,
            image_quality_percent: 80,
            compress_uploaded_media: false,
            media_quality: MediaQuality::Balanced,
            max_media_compress_megabytes: 4096,
            virus_scan_scope: VirusScanScope::AllUploads,
            content_search_enabled: true,
            allow_drive_download: true,
            people_directory_enabled: true,
            office_editing_enabled: true,
            office_server_url: None,
            announcement_message: String::new(),
            announcement_level: AnnouncementLevel::Info,
            blocked_file_extensions: Vec::new(),
            password_max_age_days: None,
        }
    }
}

impl ServerSettings {
    pub fn from_config(config: &Config) -> Self {
        Self {
            max_upload_bytes: config.max_upload_bytes,
            version_retention_days: config.version_retention_days,
            version_retention_count: config.version_retention_count,
            ..Self::default()
        }
    }
}
