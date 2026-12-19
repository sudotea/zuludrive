# Sign-in

## Passwords and two-step sign-in

People sign in with an email and password, and can add an authenticator app, passkeys and recovery codes. By default admins must set up two-step sign-in; the admin panel can require it for nobody, admins or everyone.

## Registration

Sign-up is by invite only by default. The admin panel can open sign-up to anyone.

## Sessions

| Setting | Default | Description |
| --- | --- | --- |
| `ZULUDRIVE_SESSION_IDLE_TIMEOUT_MINUTES` | `10080` | Minutes without activity before someone is signed out |
| `ZULUDRIVE_SESSION_ABSOLUTE_TIMEOUT_DAYS` | `30` | Days before a sign-in expires, even when used |
| `ZULUDRIVE_SECURE_COOKIES` | on with https | Send cookies only over https |

## OIDC providers

Sign-in providers such as Authentik, Keycloak, Google or Microsoft are added in the admin panel under Sign-in. They can also be set in `zuludrive.toml`:

```toml
[[oidc_providers]]
id = "authentik"
display_name = "Authentik"
issuer_url = "https://auth.example.com/application/o/zuludrive/"
client_id = "zuludrive"
client_secret = "change-me"
auto_create_accounts = true
```

Set the redirect address at the provider to `https://drive.example.com/api/v1/auth/oidc/<id>/callback`, using your public address and the provider `id`.

`ZULUDRIVE_PUBLIC_URL` must be set for OIDC and passkeys to work.

## Locked out

From the server's command line:

```sh
zuludrive admin reset-password person@example.com
zuludrive admin disable-2fa person@example.com
```
