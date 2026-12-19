# Virus scanning

ZuluDrive can scan uploads with ClamAV. Point it at a running `clamd`:

```sh
ZULUDRIVE_CLAMAV__ADDRESS=clamav:3310
```

Use `unix:/run/clamav/clamd.ctl` for a local socket.

| Setting | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_CLAMAV__ADDRESS` | | clamd address, as `host:port` or `unix:/path` |
| `ZULUDRIVE_CLAMAV__FAIL_OPEN` | `false` | Accept signed-in uploads when clamd cannot be reached |
| `ZULUDRIVE_CLAMAV__MAX_SCAN_BYTES` | `26214400` | Largest file to scan; keep it at or below `StreamMaxLength` in `clamd.conf` |
| `ZULUDRIVE_CLAMAV__TIMEOUT_SECONDS` | `60` | How long to wait for one file |

The admin panel chooses whether every upload is scanned or only uploads through share links. Uploads through share links are always refused when clamd cannot be reached, and larger ones than the scan limit are refused.

Files with a virus are refused and the upload fails with a message.
