# First steps

## Create the admin

Open ZuluDrive in a browser. The first person to sign up on `/setup` becomes the admin.

To create the admin without the setup page, set `ZULUDRIVE_INITIAL_ADMIN_EMAIL` and `ZULUDRIVE_INITIAL_ADMIN_PASSWORD` before the first start, then remove the password afterwards. You can also use the command line:

```sh
zuludrive admin create-admin --email admin@example.com
```

## Turn on two-step sign-in

Admins must set up two-step sign-in by default. Add an authenticator app or a passkey under Settings, Security when asked.

## Invite people

Sign-up is by invite only by default. Create invites in the admin panel under Users. To let anyone sign up, change the registration mode in the admin panel.

Invites are sent by email when [email](../configuration/email.md) is set up. Otherwise copy the invite link and send it yourself.

## Check the admin panel

The admin panel has tabs for:

- Users, groups and quotas
- Storage, previews and media compression
- Sharing rules, such as public links and link passwords
- Branding: site name, logo and colors
- Maintenance: backups, search index and checks
- Audit log, mail log and performance charts
- About: versions, addresses and which environment variables are set
