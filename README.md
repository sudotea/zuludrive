<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo.svg" alt="ZuluDrive" width="234">
  </picture>
</p>

<h1 align="center">ZuluDrive</h1>

<p align="center">Your own private cloud drive, on your own server. ZuluDrive is a single program with the web app built in. It works with SQLite or PostgreSQL, and keeps your files on local disk or any S3-compatible storage.</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-4f46e5" alt="Version 0.1.0">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-4f46e5" alt="License AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/self--hosted-yes-4f46e5" alt="Self-hosted">
  <img src="https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/axum-Tokio-000000" alt="axum and Tokio">
  <img src="https://img.shields.io/badge/SQLite-WAL-003B57?logo=sqlite&logoColor=white" alt="SQLite">
  <img src="https://img.shields.io/badge/PostgreSQL-13+-4169E1?logo=postgresql&logoColor=white" alt="PostgreSQL">
  <img src="https://img.shields.io/badge/SvelteKit-5-FF3E00?logo=svelte&logoColor=white" alt="SvelteKit">
  <img src="https://img.shields.io/badge/Bun-1-000000?logo=bun&logoColor=white" alt="Bun">
  <img src="https://img.shields.io/badge/Tailwind_CSS-4-06B6D4?logo=tailwindcss&logoColor=white" alt="Tailwind CSS">
  <img src="https://img.shields.io/badge/Docker-ready-2496ED?logo=docker&logoColor=white" alt="Docker">
  <img src="https://img.shields.io/badge/storage-local_%7C_S3-6b7280" alt="Local or S3 storage">
</p>

Full documentation: [sudotea.github.io/zuludrive](https://sudotea.github.io/zuludrive/).

## Contents

- [Features](#features)
- [Performance](#performance)
- [Work in progress](#work-in-progress)
- [Quick start](#quick-start)
- [Run from source](#run-from-source)
- [Configuration](#configuration)
- [Database](#database)
- [Data and backups](#data-and-backups)
- [Deployment](#deployment)
- [License](#license)

## Features

### Files

- Upload single files, folders and pasted images; large files resume after a dropped connection
- Move, copy, rename, star, tag and color folders; undo for moves and trash
- Trash that empties itself after a time each person chooses, within the server limit
- Version history with a page that shows what changed, named versions and restore
- Password protect files and folders; they ask for the password before opening and stay unlocked for an hour
- End-to-end encrypted folders: files and names are encrypted in the browser with a folder password
- Photos view of all your photos and videos by month
- Recent files at the top of My Drive in grid view, which can be turned off
- Download any selection, folder or the whole drive as a zip file

### Previews

- Images, HEIC, AVIF and RAW camera photos (CR2, CR3, NEF, ARW, DNG, RAF and more), SVG and Live Photos
- PDF, Word, Excel, PowerPoint, EPUB books, text and code, Markdown, archives and fonts
- Video and audio players with thumbnails and cover art

### Editing

- Text and Markdown editor with File, Edit, Insert and View menus, a right-click menu and a live preview
- Live co-editing: several people edit the same text file at once and see each other's cursors
- Insert images from your drive into Markdown
- Suggesting mode that shows edits inline as tracked changes, plus comments on selected text
- Drawings with live collaboration
- Office documents through Collabora or OnlyOffice

### Sharing

- Links with a password, expiry date, download limit, view-only mode or upload-only file requests
- Share with people and groups as viewer, commenter or editor; the owner is always listed
- Group folders with their own storage quota and trash

### Search

- Search inside files, with filters and search syntax such as `type:pdf`, `size:>10mb` and `in:"Folder"`
- Saved searches and recent searches

### Accounts and security

- Passwords, OIDC sign-in, authenticator apps, passkeys and recovery codes
- Invites, open sign-up if enabled, and password reset by email
- Optional ClamAV virus scanning and encryption of stored files
- Password expiry, blocked file types and a download of your personal data

### Administration

- Users, groups, quotas, storage, branding, settings, audit log and mail log
- An announcement banner shown to everyone
- Maintenance, scheduled backups and performance charts

### Access from other apps

- SFTP and WebDAV
- Works with browser page translation; file names, paths, dates and sizes are left as they are

## Performance

One run over WebDAV on 2026-12-19, on a laptop with an Intel Core i5-1335U and 16 GB of memory. Every system had the same two processor cores and was tested alone. Figures are medians.

| | ZuluDrive | Nextcloud | ownCloud | Seafile |
| --- | ---: | ---: | ---: | ---: |
| Memory when idle | 15 MB | 119 MB | 279 MB | 549 MB |
| Time to start | 0.3 s | 0.9 s | 1.1 s | 4.2 s |
| Upload, one 256 MiB file | 855 MB/s | 383 MB/s | 319 MB/s | 299 MB/s |
| Download, one 256 MiB file | 567 MB/s | 828 MB/s | 826 MB/s | 943 MB/s |
| Upload, 200 small files | 657 files/s | 23 files/s | 35 files/s | 29 files/s |
| List a folder of 200 files | 3.1 ms | 27 ms | 43 ms | 20 ms |
| Docker images, total | 1.55 GB | 2.63 GB | 0.32 GB | 2.79 GB |

ZuluDrive was slowest at downloading one large file. Seafile and Nextcloud are mostly used through their own apps, which this does not test. Method, versions and limits: [Performance](https://sudotea.github.io/zuludrive/operations/performance/).

## Work in progress

ZuluDrive is still being built. These parts are new or unfinished and may change:

- End-to-end encrypted folders, protected by a folder password (new, private only)
- PostgreSQL support (new, still being tested)
- Live co-editing of text and Markdown files (new)
- File type blocking, announcement banner, password expiry and personal data export (new)
- EPUB reader, Live Photo playback and SVG previews (new)
- Mobile layouts of some older screens

## Quick start

Requirements: Docker with Compose.

```sh
cp .env.example .env
docker compose up -d
```

Open `http://localhost:8080`. The first person to sign up on `/setup` becomes the admin.

`compose.yaml` builds the image from this folder and also starts a Collabora office server. The Dockerfile has two targets:

| Target | Contents |
| --- | --- |
| `runtime` | ZuluDrive only |
| `runtime-full` (default) | Also `ffmpeg` and LibreOffice for video and Office previews |

## Run from source

Requirements: Rust (stable) and Bun.

```sh
bun install
bun run build

cd server
cargo run --release -- serve
```

The web app in `build/` is built into the server binary, so build it before the server.

## Configuration

Settings are read in this order, later ones win:

1. Built-in defaults
2. `zuludrive.toml` (path set with `--config` or `ZULUDRIVE_CONFIG`), see `server/zuludrive.example.toml`
3. Environment variables starting with `ZULUDRIVE_`, also read from a `.env` file, see `.env.example`

Nested values use a double underscore, for example `ZULUDRIVE_MAIL__HOST`.

| Setting | Purpose |
| --- | --- |
| `ZULUDRIVE_PUBLIC_URL` | Public address; needed for OIDC, passkeys, emails and share links |
| `ZULUDRIVE_BIND_ADDRESS` | Address and port to listen on |
| `ZULUDRIVE_DATA_DIR` | Database, stored files, keys and temporary files |
| `ZULUDRIVE_DATABASE__URL` | PostgreSQL address; leave empty to use SQLite |
| `ZULUDRIVE_TRUSTED_PROXIES` | Proxies allowed to set `X-Forwarded-For` |
| `ZULUDRIVE_MAIL__*` | SMTP server for invites, password reset and notifications |
| `ZULUDRIVE_STORAGE__*` | `local` or `s3` storage and S3 credentials |
| `ZULUDRIVE_SFTP__*` | SFTP server (off by default, port 2222) |
| `ZULUDRIVE_WEBDAV__*` | WebDAV at `/dav` (off by default) |
| `ZULUDRIVE_OFFICE__SERVER_URL` | Collabora or OnlyOffice server for Office editing |
| `ZULUDRIVE_CLAMAV__*` | ClamAV virus scanning |

Everything else, such as quotas, sharing rules, previews, retention, branding and sign-in providers, is set in the admin panel.

## Database

ZuluDrive uses SQLite in the data directory unless a PostgreSQL address is set:

```sh
ZULUDRIVE_DATABASE__URL=postgres://zuludrive:change-me@localhost:5432/zuludrive
```

- PostgreSQL 13 or newer; the database user must be able to create the `pg_trgm` extension, which search uses
- `ZULUDRIVE_DATABASE__MAX_CONNECTIONS` sets the connection pool size (default 10)
- `docker compose --profile postgres up -d` also starts a PostgreSQL container; set `ZULUDRIVE_DATABASE__URL=postgres://zuludrive:change-me@postgres:5432/zuludrive` and `POSTGRES_PASSWORD` in `.env`
- Existing SQLite data is not moved to PostgreSQL; a new PostgreSQL database starts empty

## Data and backups

Everything lives in the data directory:

| Path | Contents |
| --- | --- |
| `zuludrive.db` | The SQLite database, when not using PostgreSQL |
| `blobs/` | Stored files when using local storage |
| `secret.key` | Encrypts secrets such as authenticator keys and S3 credentials; keep it with your backups |
| `ssh_host_ed25519_key` | The SFTP host key |

Set up scheduled backups in the admin panel under Maintenance. With PostgreSQL, backups hold the secret key and stored files but not the database; back the database up with `pg_dump`.

## Deployment

- Put ZuluDrive behind a reverse proxy with HTTPS and add the proxy to `trusted_proxies`
- Set `ZULUDRIVE_PUBLIC_URL` to the address people use

## License

ZuluDrive is licensed under the [GNU Affero General Public License v3.0](LICENSE). You can use, change and share it, including commercially. If you run a changed version for other people over a network, you must offer them its source code under the same license.
