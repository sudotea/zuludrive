# Install with Docker

You need Docker with Compose.

## Start ZuluDrive

From the project folder:

```sh
cp .env.example .env
docker compose up -d
```

Open `http://localhost:8080`. The first person to sign up on `/setup` becomes the admin.

`compose.yaml` builds the image from the project folder and also starts a Collabora office server for editing Office files in the browser.

## Image targets

The Dockerfile has two targets:

| Target | Contents |
| --- | --- |
| `runtime` | ZuluDrive only |
| `runtime-full` (default) | Also `ffmpeg` and LibreOffice for video and Office previews |

To build the smaller image, change `target` under `build` in `compose.yaml`.

## Published image

Images are published to the GitHub container registry for `linux/amd64` and `linux/arm64`:

```sh
docker pull ghcr.io/sudotea/zuludrive:latest
```

## With PostgreSQL

ZuluDrive uses SQLite by default. To use PostgreSQL instead, set these in `.env`:

```sh
ZULUDRIVE_DATABASE__URL=postgres://zuludrive:change-me@postgres:5432/zuludrive
POSTGRES_PASSWORD=change-me
```

Then start the PostgreSQL container with the `postgres` profile:

```sh
docker compose --profile postgres up -d
```

See [Database](../configuration/database.md) for more.

## Data

Everything ZuluDrive keeps lives in the `zuludrive-data` volume, mounted at `/data`. Back it up, or see [Backups and restore](../operations/backups.md).
