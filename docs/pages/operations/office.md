# Office editing

Word, Excel and PowerPoint files can be edited in the browser through Collabora Online or ONLYOFFICE.

## Collabora with Docker Compose

`compose.yaml` already starts Collabora on port 9980. Set the address people's browsers use to reach it:

```sh
ZULUDRIVE_OFFICE__SERVER_URL=https://office.example.com
COLLABORA_EXTRA_PARAMS=--o:ssl.enable=false --o:ssl.termination=true
COLLABORA_DICTIONARIES=en_US
```

Put Collabora behind the reverse proxy at that address.

## Requirements

- `ZULUDRIVE_PUBLIC_URL` must be set, because the office server calls ZuluDrive back
- The office server must be able to reach ZuluDrive at that address
- WOPI must be turned on in the office server

The office server address can also be set in the admin panel, where office editing can be turned on and off.

## Previews without an office server

Thumbnails and previews of Office files work without an office server. Thumbnails use LibreOffice when it is installed, which the `runtime-full` Docker image includes.
