# How settings work

ZuluDrive reads its settings in this order. Later ones win:

1. Built-in defaults
2. `zuludrive.toml`, or the file named by `--config` or `ZULUDRIVE_CONFIG`
3. Environment variables starting with `ZULUDRIVE_`, also read from a `.env` file

Most day-to-day settings, such as quotas, sharing rules, previews, retention, branding and sign-in providers, are changed in the admin panel and saved in the database. The settings on these pages are the ones the server needs before it starts.

## Config file

`server/zuludrive.example.toml` is a starting point:

```toml
bind_address = "127.0.0.1:8080"
data_dir = "data"
log_level = "info"

public_url = "https://drive.example.com"
trusted_proxies = ["127.0.0.1", "10.0.0.0/8"]
```

ZuluDrive uses SQLite unless a PostgreSQL address is set. See [Database](database.md).

## Environment variables

Nested settings use a double underscore. `ZULUDRIVE_MAIL__HOST` sets `host` under `[mail]`:

```sh
ZULUDRIVE_PUBLIC_URL=https://drive.example.com
ZULUDRIVE_MAIL__HOST=smtp.example.com
```

`.env.example` lists the common ones. See [Environment variables](environment.md) for all of them.

## The most important settings

| Setting | Why it matters |
| --- | --- |
| `ZULUDRIVE_PUBLIC_URL` | Needed for OIDC, passkeys, emails, share links and office editing |
| `ZULUDRIVE_BIND_ADDRESS` | Use `0.0.0.0:8080` to listen on every network |
| `ZULUDRIVE_DATA_DIR` | Where the database, stored files and keys are kept |
| `ZULUDRIVE_TRUSTED_PROXIES` | Needed behind a reverse proxy so client addresses are right |
| `ZULUDRIVE_DATABASE__URL` | Use PostgreSQL instead of SQLite |
