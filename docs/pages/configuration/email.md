# Email

ZuluDrive sends email for invites, password resets and notifications. Email is on when the mail server and the sender address are set.

```sh
ZULUDRIVE_MAIL__HOST=smtp.example.com
ZULUDRIVE_MAIL__PORT=587
ZULUDRIVE_MAIL__SECURITY=start_tls
ZULUDRIVE_MAIL__USERNAME=drive@example.com
ZULUDRIVE_MAIL__PASSWORD=change-me
ZULUDRIVE_MAIL__FROM_ADDRESS=drive@example.com
ZULUDRIVE_MAIL__FROM_NAME=ZuluDrive
```

| Security | Default port |
| --- | --- |
| `start_tls` | 587 |
| `tls` | 465 |
| `none` | 25 |

Set `ZULUDRIVE_PUBLIC_URL` so links in emails point to the right address.

The admin panel can send a test email and shows every sent and failed email in the mail log.
