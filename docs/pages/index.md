<p align="center">
  <img src="assets/logo.svg#only-light" alt="ZuluDrive" width="234">
  <img src="assets/logo-dark.svg#only-dark" alt="ZuluDrive" width="234">
</p>

# ZuluDrive

ZuluDrive is a self-hosted file drive. One Rust program serves the API and the web app, keeps its data in SQLite or PostgreSQL and stores files on local disk or any S3-compatible service.

## What you get

- A web drive for files and folders with previews of photos, videos, PDFs, Office files and more
- A text and Markdown editor with comments, suggestions and version history
- Sharing with people, groups and links that can have a password, an expiry date or a download limit
- Search inside files with filters such as `type:pdf` and `size:>10mb`
- Passkeys, authenticator apps, OIDC sign-in and invites
- Access from desktop apps through SFTP and WebDAV
- An admin panel for users, groups, quotas, storage, branding, backups and logs

## Where to start

<div class="grid cards" markdown>

- **[Install with Docker](getting-started/docker.md)**

    The quickest way to run ZuluDrive on a server.

- **[Run from source](getting-started/from-source.md)**

    Build the web app and the server yourself.

- **[Configuration](configuration/index.md)**

    Every setting, and how to set it.

- **[Deployment](operations/deployment.md)**

    Put ZuluDrive on the internet safely.

</div>
