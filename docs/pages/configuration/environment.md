# Environment variables

Every setting can be set with an environment variable. The same names, in lower case and without the `ZULUDRIVE_` prefix, work in `zuludrive.toml`; a double underscore becomes a section, so `ZULUDRIVE_MAIL__HOST` is `host` under `[mail]`.

The admin panel shows which of these are set under About.

## Server

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_CONFIG` | `zuludrive.toml` | Path to the config file. Settings in the file are used when the matching variable is not set. |
| `ZULUDRIVE_BIND_ADDRESS` | `127.0.0.1:8080` | Address and port the web server listens on. |
| `ZULUDRIVE_PUBLIC_URL` |  | Address people use to reach the server. Needed for sign-in providers and passkeys, and checked on every change request. |
| `ZULUDRIVE_TRUSTED_PROXIES` |  | Reverse proxies whose forwarded client address is believed, as IPs or ranges. |
| `ZULUDRIVE_LOG_LEVEL` | `info` | How much the server writes to its log. |
| `RUST_LOG` |  | Detailed log filter. Overrides the log level when set. |
| `ZULUDRIVE_PREVIEW_ORIGIN` |  | Separate address that serves thumbnails and previews, for example https://preview.drive.example.com. It must reach this server. Previews come from the main address when unset. |

## Storage

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_DATA_DIR` | `data` | Folder for the database, stored files and the server secret key. |
| `ZULUDRIVE_STORAGE__KIND` | `local` | Where stored files live: local or s3. |
| `ZULUDRIVE_STORAGE__S3__BUCKET` |  | S3 bucket name. |
| `ZULUDRIVE_STORAGE__S3__REGION` | `us-east-1` | S3 region. |
| `ZULUDRIVE_STORAGE__S3__ENDPOINT` | Amazon S3 | Endpoint for S3-compatible services such as MinIO, R2 or Backblaze. |
| `ZULUDRIVE_STORAGE__S3__ACCESS_KEY_ID` |  | S3 access key. |
| `ZULUDRIVE_STORAGE__S3__SECRET_ACCESS_KEY` |  | S3 secret key. |
| `ZULUDRIVE_STORAGE__S3__PATH_STYLE` | `false` | Use path-style addresses (needed by MinIO and some others). |
| `ZULUDRIVE_STORAGE__S3__PREFIX` | bucket root | Folder inside the bucket for ZuluDrive's files. |
| `ZULUDRIVE_BACKUP_DIR` | backups inside the data folder | Folder for scheduled and pre-upgrade backups. Put it on another disk to survive a disk failure. |
| `ZULUDRIVE_MAX_UPLOAD_BYTES` | no limit | Largest file people can upload, in bytes. The admin setting is used once it is saved. |
| `ZULUDRIVE_VERSION_RETENTION_DAYS` | `30` | Days old file versions are kept, before the admin setting is saved. |
| `ZULUDRIVE_VERSION_RETENTION_COUNT` | `100` | Versions kept per file, before the admin setting is saved. |

## Database

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_DATABASE__URL` |  | PostgreSQL address, such as postgres://user:password@host/zuludrive. Leave unset to use SQLite in the data folder. |
| `ZULUDRIVE_DATABASE__MAX_CONNECTIONS` | `10` | Most connections kept open to PostgreSQL. |

## Email

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_MAIL__HOST` |  | Mail server (SMTP) address. Email is turned on when this and the sender address are set. |
| `ZULUDRIVE_MAIL__PORT` | 587 for STARTTLS, 465 for TLS, 25 for none | Mail server port. |
| `ZULUDRIVE_MAIL__SECURITY` | `start_tls` | Encryption: start_tls, tls or none. |
| `ZULUDRIVE_MAIL__USERNAME` |  | Mail server username. |
| `ZULUDRIVE_MAIL__PASSWORD` |  | Mail server password. |
| `ZULUDRIVE_MAIL__FROM_ADDRESS` |  | Address emails are sent from. |
| `ZULUDRIVE_MAIL__FROM_NAME` | no name | Name shown as the sender. |

## SFTP

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_SFTP__ENABLED` | `false` | Turn on the SFTP server so people can use FileZilla, WinSCP or sftp. |
| `ZULUDRIVE_SFTP__BIND_ADDRESS` | `0.0.0.0:2222` | Address and port the SFTP server listens on. |
| `ZULUDRIVE_SFTP__ALLOW_PASSWORDS` | `true` | Allow signing in with the account password. App passwords and SSH keys always work. |

## Sign-in

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_SECURE_COOKIES` | on when the public address uses https | Send cookies only over https. |
| `ZULUDRIVE_SESSION_IDLE_TIMEOUT_MINUTES` | `10080` | Minutes without activity before someone is signed out. |
| `ZULUDRIVE_SESSION_ABSOLUTE_TIMEOUT_DAYS` | `30` | Days before a sign-in expires, even when used. |
| `ZULUDRIVE_INITIAL_ADMIN_EMAIL` |  | Creates this admin on first start instead of the setup page. |
| `ZULUDRIVE_INITIAL_ADMIN_PASSWORD` |  | Password for the first admin. Remove it after the first start. |

## Media

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_FFMPEG_PATH` | `ffmpeg` | ffmpeg program used to compress uploaded video and audio and to make video thumbnails. Both are off when it cannot be found. |
| `ZULUDRIVE_LIBREOFFICE_PATH` | `soffice` | LibreOffice program used to make thumbnails of Word, Excel and PowerPoint files. Office thumbnails are off when it cannot be found. |

## WebDAV

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_WEBDAV__ENABLED` | `false` | Turn on WebDAV at /dav so people can open their drive in Finder, Windows Explorer and file managers. |
| `ZULUDRIVE_WEBDAV__ALLOW_PASSWORDS` | `true` | Allow signing in to WebDAV with the account password. App passwords always work, and accounts with two-step sign-in must use one. |

## Office editing

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_OFFICE__SERVER_URL` |  | Address of a Collabora Online or ONLYOFFICE server with WOPI turned on. Office files can be edited in the browser when set. Needs public_url. |

## Virus scanning

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_CLAMAV__ADDRESS` |  | clamd address, as host:port or unix:/path/to/clamd.ctl. Uploads are scanned when this is set. |
| `ZULUDRIVE_CLAMAV__FAIL_OPEN` | `false` | Accept signed-in uploads when clamd cannot be reached. Uploads through share links are always refused then. |
| `ZULUDRIVE_CLAMAV__MAX_SCAN_BYTES` | `26214400` | Largest file to scan. Keep it at or below StreamMaxLength in clamd.conf. Larger share link uploads are refused. |
| `ZULUDRIVE_CLAMAV__TIMEOUT_SECONDS` | `60` | How long to wait for clamd to scan one file. |
## Encryption

| Variable | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_ENCRYPTION__KEY` | | Key that encrypts stored files. Create one with `zuludrive generate-encryption-key`. |
| `ZULUDRIVE_ENCRYPTION__KEY_FILE` | | File that holds the key, instead of the variable. |
