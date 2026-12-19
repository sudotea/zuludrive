# Command line

The `zuludrive` program runs the server and has maintenance commands. Every command reads the same [settings](../configuration/index.md) as the server.

```sh
zuludrive [--config zuludrive.toml] <command>
```

## Server

| Command | Description |
| --- | --- |
| `serve` | Start the server. Also the default with no command |
| `openapi <file>` | Write the API description to a file |

## Accounts

| Command | Description |
| --- | --- |
| `admin create-admin --email <email> [--display-name <name>]` | Create an admin account |
| `admin reset-password <email>` | Set a new password for someone |
| `admin list-users` | List every account |
| `admin disable-2fa <email>` | Turn off two-step sign-in for someone |

## Maintenance

| Command | Description |
| --- | --- |
| `backup <folder> [--database-only]` | Write a backup into a folder |
| `restore <backup> [--replace]` | Restore a backup; stop the server first |
| `fsck [--repair]` | Check stored files against the database |
| `rebuild-search-index` | Rebuild the search index |

## Storage

| Command | Description |
| --- | --- |
| `migrate-storage --to <local\|s3>` | Move stored files between local disk and S3 |
| `generate-encryption-key` | Print a new key for encrypting stored files |
| `encrypt-existing-files` | Encrypt files stored before a key was set, or decrypt them when the key is removed |

With Docker, run commands in the container:

```sh
docker compose exec zuludrive zuludrive admin list-users
```
