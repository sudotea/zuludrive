# SFTP and WebDAV

ZuluDrive can be opened from desktop apps. Both are off by default.

## SFTP

```sh
ZULUDRIVE_SFTP__ENABLED=true
ZULUDRIVE_SFTP__BIND_ADDRESS=0.0.0.0:2222
```

Connect with FileZilla, WinSCP or `sftp`:

```sh
sftp -P 2222 person@example.com@drive.example.com
```

People can sign in with:

- An SSH key added under Settings
- An app password created under Settings
- Their account password, unless `ZULUDRIVE_SFTP__ALLOW_PASSWORDS=false`

The server's SSH host key is `ssh_host_ed25519_key` in the data directory. Its fingerprint is shown in the admin panel under About.

## WebDAV

```sh
ZULUDRIVE_WEBDAV__ENABLED=true
```

Connect Finder, Windows Explorer or a file manager to `https://drive.example.com/dav`.

People with two-step sign-in must use an app password. Set `ZULUDRIVE_WEBDAV__ALLOW_PASSWORDS=false` to require app passwords for everyone.
