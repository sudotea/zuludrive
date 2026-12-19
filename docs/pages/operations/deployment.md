# Deployment

## Checklist

- Put ZuluDrive behind a reverse proxy with HTTPS
- Set `ZULUDRIVE_PUBLIC_URL` to the address people use
- Add the proxy to `ZULUDRIVE_TRUSTED_PROXIES`
- Keep the data directory and the backups folder on reliable disks
- Set up [email](../configuration/email.md) so invites and password resets work
- Turn on [scheduled backups](backups.md)

## Reverse proxy

=== "Caddy"

    ```
    drive.example.com {
        reverse_proxy 127.0.0.1:8080
    }
    ```

=== "nginx"

    ```nginx
    server {
        listen 443 ssl;
        server_name drive.example.com;

        client_max_body_size 0;
        proxy_request_buffering off;

        location / {
            proxy_pass http://127.0.0.1:8080;
            proxy_http_version 1.1;
            proxy_set_header Host $host;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
            proxy_set_header Upgrade $http_upgrade;
            proxy_set_header Connection "upgrade";
            proxy_read_timeout 1h;
        }
    }
    ```

WebSockets are used for live drawing collaboration, so the proxy must pass them through. Large uploads need no body size limit.

## Health check

`GET /healthz` answers when the server and its database are working. Use it for container or load balancer health checks.

## Separate preview address

Set `ZULUDRIVE_PREVIEW_ORIGIN` to a second address, such as `https://preview.drive.example.com`, that reaches the same server. Previews of uploaded files are then served from it, which keeps them apart from the main site.

## Updating

Stop the server, replace the program or pull the new image, and start it again. Database changes run on start. With SQLite, a copy of the database is saved in `backups/pre-upgrade` first.
