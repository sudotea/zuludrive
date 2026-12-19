# Database

ZuluDrive keeps its data in SQLite by default. It can use PostgreSQL instead.

## SQLite

Nothing to set up. The database is `zuludrive.db` in the data directory. It runs in WAL mode, so you also see `zuludrive.db-wal` and `zuludrive.db-shm` next to it while the server runs.

SQLite suits most homes and small teams.

## PostgreSQL

Set the address of the database:

```sh
ZULUDRIVE_DATABASE__URL=postgres://zuludrive:change-me@localhost:5432/zuludrive
```

Or in `zuludrive.toml`:

```toml
[database]
url = "postgres://zuludrive:change-me@localhost:5432/zuludrive"
max_connections = 10
```

Requirements:

- PostgreSQL 13 or newer
- An empty database owned by the ZuluDrive user
- The user must be able to create the `pg_trgm` extension, which search uses. It is a trusted extension, so the database owner can create it

ZuluDrive creates its tables on the first start and updates them on later starts.

| Setting | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_DATABASE__URL` | | PostgreSQL address. Leave empty to use SQLite |
| `ZULUDRIVE_DATABASE__MAX_CONNECTIONS` | `10` | Most connections kept open |

Add `?sslmode=require` to the address to require an encrypted connection.

### With Docker Compose

`compose.yaml` has a PostgreSQL service under the `postgres` profile. Set these in `.env`:

```sh
ZULUDRIVE_DATABASE__URL=postgres://zuludrive:change-me@postgres:5432/zuludrive
POSTGRES_PASSWORD=change-me
```

Then start it:

```sh
docker compose --profile postgres up -d
```

## Differences

| | SQLite | PostgreSQL |
| --- | --- | --- |
| Setup | None | A database server |
| Backups from ZuluDrive | Include the database | Do not include the database, use `pg_dump` |
| Search | Ignores case and accents | Ignores case |

## Moving between them

ZuluDrive does not copy data from SQLite to PostgreSQL. A new PostgreSQL database starts empty.
