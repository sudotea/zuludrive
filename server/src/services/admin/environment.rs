use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VariableStatus {
    Set,
    Default,
    NotSet,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EnvironmentVariable {
    pub name: &'static str,
    pub group: &'static str,
    pub description: &'static str,
    pub default_value: Option<&'static str>,
    pub status: VariableStatus,
}

struct KnownVariable {
    name: &'static str,
    group: &'static str,
    description: &'static str,
    default_value: Option<&'static str>,
}

const KNOWN_VARIABLES: &[KnownVariable] = &[
    KnownVariable {
        name: "ZULUDRIVE_CONFIG",
        group: "Server",
        description: "Path to the config file. Settings in the file are used when the matching variable is not set.",
        default_value: Some("zuludrive.toml"),
    },
    KnownVariable {
        name: "ZULUDRIVE_BIND_ADDRESS",
        group: "Server",
        description: "Address and port the web server listens on.",
        default_value: Some("127.0.0.1:8080"),
    },
    KnownVariable {
        name: "ZULUDRIVE_PUBLIC_URL",
        group: "Server",
        description: "Address people use to reach the server. Needed for sign-in providers and passkeys, and checked on every change request.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_TRUSTED_PROXIES",
        group: "Server",
        description: "Reverse proxies whose forwarded client address is believed, as IPs or ranges.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_LOG_LEVEL",
        group: "Server",
        description: "How much the server writes to its log.",
        default_value: Some("info"),
    },
    KnownVariable {
        name: "RUST_LOG",
        group: "Server",
        description: "Detailed log filter. Overrides the log level when set.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_DATA_DIR",
        group: "Storage",
        description: "Folder for the database, stored files and the server secret key.",
        default_value: Some("data"),
    },
    KnownVariable {
        name: "ZULUDRIVE_DATABASE__URL",
        group: "Database",
        description: "PostgreSQL address, such as postgres://user:password@host/zuludrive. Leave unset to use SQLite in the data folder.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_DATABASE__MAX_CONNECTIONS",
        group: "Database",
        description: "Most connections kept open to PostgreSQL.",
        default_value: Some("10"),
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__KIND",
        group: "Storage",
        description: "Where stored files live: local or s3.",
        default_value: Some("local"),
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__BUCKET",
        group: "Storage",
        description: "S3 bucket name.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__REGION",
        group: "Storage",
        description: "S3 region.",
        default_value: Some("us-east-1"),
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__ENDPOINT",
        group: "Storage",
        description: "Endpoint for S3-compatible services such as MinIO, R2 or Backblaze.",
        default_value: Some("Amazon S3"),
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__ACCESS_KEY_ID",
        group: "Storage",
        description: "S3 access key.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__SECRET_ACCESS_KEY",
        group: "Storage",
        description: "S3 secret key.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__PATH_STYLE",
        group: "Storage",
        description: "Use path-style addresses (needed by MinIO and some others).",
        default_value: Some("false"),
    },
    KnownVariable {
        name: "ZULUDRIVE_STORAGE__S3__PREFIX",
        group: "Storage",
        description: "Folder inside the bucket for ZuluDrive's files.",
        default_value: Some("bucket root"),
    },
    KnownVariable {
        name: "ZULUDRIVE_BACKUP_DIR",
        group: "Storage",
        description: "Folder for scheduled and pre-upgrade backups. Put it on another disk to survive a disk failure.",
        default_value: Some("backups inside the data folder"),
    },
    KnownVariable {
        name: "ZULUDRIVE_MAX_UPLOAD_BYTES",
        group: "Storage",
        description: "Largest file people can upload, in bytes. The admin setting is used once it is saved.",
        default_value: Some("no limit"),
    },
    KnownVariable {
        name: "ZULUDRIVE_VERSION_RETENTION_DAYS",
        group: "Storage",
        description: "Days old file versions are kept, before the admin setting is saved.",
        default_value: Some("30"),
    },
    KnownVariable {
        name: "ZULUDRIVE_VERSION_RETENTION_COUNT",
        group: "Storage",
        description: "Versions kept per file, before the admin setting is saved.",
        default_value: Some("100"),
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__HOST",
        group: "Email",
        description: "Mail server (SMTP) address. Email is turned on when this and the sender address are set.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__PORT",
        group: "Email",
        description: "Mail server port.",
        default_value: Some("587 for STARTTLS, 465 for TLS, 25 for none"),
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__SECURITY",
        group: "Email",
        description: "Encryption: start_tls, tls or none.",
        default_value: Some("start_tls"),
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__USERNAME",
        group: "Email",
        description: "Mail server username.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__PASSWORD",
        group: "Email",
        description: "Mail server password.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__FROM_ADDRESS",
        group: "Email",
        description: "Address emails are sent from.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_MAIL__FROM_NAME",
        group: "Email",
        description: "Name shown as the sender.",
        default_value: Some("no name"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SFTP__ENABLED",
        group: "SFTP",
        description: "Turn on the SFTP server so people can use FileZilla, WinSCP or sftp.",
        default_value: Some("false"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SFTP__BIND_ADDRESS",
        group: "SFTP",
        description: "Address and port the SFTP server listens on.",
        default_value: Some("0.0.0.0:2222"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SFTP__ALLOW_PASSWORDS",
        group: "SFTP",
        description: "Allow signing in with the account password. App passwords and SSH keys always work.",
        default_value: Some("true"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SECURE_COOKIES",
        group: "Sign-in",
        description: "Send cookies only over https.",
        default_value: Some("on when the public address uses https"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SESSION_IDLE_TIMEOUT_MINUTES",
        group: "Sign-in",
        description: "Minutes without activity before someone is signed out.",
        default_value: Some("10080"),
    },
    KnownVariable {
        name: "ZULUDRIVE_SESSION_ABSOLUTE_TIMEOUT_DAYS",
        group: "Sign-in",
        description: "Days before a sign-in expires, even when used.",
        default_value: Some("30"),
    },
    KnownVariable {
        name: "ZULUDRIVE_INITIAL_ADMIN_EMAIL",
        group: "Sign-in",
        description: "Creates this admin on first start instead of the setup page.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_INITIAL_ADMIN_PASSWORD",
        group: "Sign-in",
        description: "Password for the first admin. Remove it after the first start.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_FFMPEG_PATH",
        group: "Media",
        description: "ffmpeg program used to compress uploaded video and audio and to make video thumbnails. Both are off when it cannot be found.",
        default_value: Some("ffmpeg"),
    },
    KnownVariable {
        name: "ZULUDRIVE_WEBDAV__ENABLED",
        group: "WebDAV",
        description: "Turn on WebDAV at /dav so people can open their drive in Finder, Windows Explorer and file managers.",
        default_value: Some("false"),
    },
    KnownVariable {
        name: "ZULUDRIVE_WEBDAV__ALLOW_PASSWORDS",
        group: "WebDAV",
        description: "Allow signing in to WebDAV with the account password. App passwords always work, and accounts with two-step sign-in must use one.",
        default_value: Some("true"),
    },
    KnownVariable {
        name: "ZULUDRIVE_OFFICE__SERVER_URL",
        group: "Office editing",
        description: "Address of a Collabora Online or ONLYOFFICE server with WOPI turned on. Office files can be edited in the browser when set. Needs public_url.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_LIBREOFFICE_PATH",
        group: "Media",
        description: "LibreOffice program used to make thumbnails of Word, Excel and PowerPoint files. Office thumbnails are off when it cannot be found.",
        default_value: Some("soffice"),
    },
    KnownVariable {
        name: "ZULUDRIVE_PREVIEW_ORIGIN",
        group: "Server",
        description: "Separate address that serves thumbnails and previews, for example https://preview.drive.example.com. It must reach this server. Previews come from the main address when unset.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_CLAMAV__ADDRESS",
        group: "Virus scanning",
        description: "clamd address, as host:port or unix:/path/to/clamd.ctl. Uploads are scanned when this is set.",
        default_value: None,
    },
    KnownVariable {
        name: "ZULUDRIVE_CLAMAV__FAIL_OPEN",
        group: "Virus scanning",
        description: "Accept signed-in uploads when clamd cannot be reached. Uploads through share links are always refused then.",
        default_value: Some("false"),
    },
    KnownVariable {
        name: "ZULUDRIVE_CLAMAV__MAX_SCAN_BYTES",
        group: "Virus scanning",
        description: "Largest file to scan. Keep it at or below StreamMaxLength in clamd.conf. Larger share link uploads are refused.",
        default_value: Some("26214400"),
    },
    KnownVariable {
        name: "ZULUDRIVE_CLAMAV__TIMEOUT_SECONDS",
        group: "Virus scanning",
        description: "How long to wait for clamd to scan one file.",
        default_value: Some("60"),
    },
];

fn status_of(variable: &KnownVariable) -> VariableStatus {
    let is_set = std::env::var_os(variable.name).is_some_and(|value| !value.is_empty());
    match (is_set, variable.default_value) {
        (true, _) => VariableStatus::Set,
        (false, Some(_)) => VariableStatus::Default,
        (false, None) => VariableStatus::NotSet,
    }
}

pub fn list() -> Vec<EnvironmentVariable> {
    KNOWN_VARIABLES
        .iter()
        .map(|variable| EnvironmentVariable {
            name: variable.name,
            group: variable.group,
            description: variable.description,
            default_value: variable.default_value,
            status: status_of(variable),
        })
        .collect()
}
