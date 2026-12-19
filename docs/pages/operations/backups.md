# Backups and restore

## What to keep

| Path in the data directory | Contents |
| --- | --- |
| `zuludrive.db` | The SQLite database, when not using PostgreSQL |
| `blobs/` | Stored files, when using local storage |
| `secret.key` | Encrypts secrets such as authenticator keys and S3 credentials |
| `ssh_host_ed25519_key` | The SFTP host key |

!!! warning
    Keep `secret.key` with your backups. Without it, saved secrets cannot be read. If stored files are encrypted, keep the [encryption key](../configuration/storage.md#encryption) too.

## Scheduled backups

Turn on scheduled backups in the admin panel under Maintenance. Choose how often they run, how many to keep and whether they include stored files.

Backups are written to `backups/` in the data directory. Set `ZULUDRIVE_BACKUP_DIR` to put them on another disk.

## Backups from the command line

```sh
zuludrive backup /mnt/backups
zuludrive backup /mnt/backups --database-only
```

Each backup is a folder named `zuludrive-backup-<date>` with the database, the secret key, the stored files when included, and a `backup.json` description.

## Restore

Stop the server, then run:

```sh
zuludrive restore /mnt/backups/zuludrive-backup-20250101-120000
```

Add `--replace` to overwrite an existing database.

## PostgreSQL

With PostgreSQL, ZuluDrive backups hold the secret key and stored files but not the database. Back the database up with PostgreSQL's own tools:

```sh
pg_dump --format=custom --file=zuludrive.dump zuludrive
pg_restore --clean --dbname=zuludrive zuludrive.dump
```

## S3 storage

With S3 storage, stored files are not copied into backups. Use the versioning or replication of your S3 service.

## Checking stored files

```sh
zuludrive fsck
zuludrive fsck --repair
```

`fsck` compares the database with stored files and reports missing or leftover files. `--repair` removes leftovers; missing files must be restored from a backup.
