# File storage

Stored files live on local disk by default, in `blobs/` inside the data directory. ZuluDrive can also keep them in any S3-compatible service.

## Local disk

Nothing to set up. Make sure the data directory is on a disk with room to grow and is backed up.

## S3

```sh
ZULUDRIVE_STORAGE__KIND=s3
ZULUDRIVE_STORAGE__S3__BUCKET=zuludrive
ZULUDRIVE_STORAGE__S3__REGION=us-east-1
ZULUDRIVE_STORAGE__S3__ENDPOINT=https://s3.example.com
ZULUDRIVE_STORAGE__S3__ACCESS_KEY_ID=change-me
ZULUDRIVE_STORAGE__S3__SECRET_ACCESS_KEY=change-me
ZULUDRIVE_STORAGE__S3__PATH_STYLE=true
```

- Leave out `ENDPOINT` for Amazon S3
- Set `PATH_STYLE=true` for MinIO and other services that need path-style addresses
- `PREFIX` puts ZuluDrive's files in a folder inside the bucket

Storage can also be set in the admin panel under Storage. The saved setting is used once it is saved.

## Moving files between local disk and S3

Stop the server, then run:

```sh
zuludrive migrate-storage --to s3
```

Use `--to local` to move them back.

## Encryption

ZuluDrive can encrypt stored files. Create a key:

```sh
zuludrive generate-encryption-key
```

Keep the key somewhere safe outside the data directory. Without it the encrypted files cannot be read. Set it with `ZULUDRIVE_ENCRYPTION__KEY`, or put it in a file and set `ZULUDRIVE_ENCRYPTION__KEY_FILE`.

New uploads are encrypted once a key is set. To encrypt the files you already have:

```sh
zuludrive encrypt-existing-files
```

## Upload size and versions

| Setting | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_MAX_UPLOAD_BYTES` | no limit | Largest file people can upload |
| `ZULUDRIVE_VERSION_RETENTION_DAYS` | `30` | Days old versions are kept |
| `ZULUDRIVE_VERSION_RETENTION_COUNT` | `100` | Versions kept per file |

These are starting values. Once the admin settings are saved, the admin panel values are used.
