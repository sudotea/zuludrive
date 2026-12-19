# Run from source

You need Rust (stable) and [Bun](https://bun.sh).

## Build and run

```sh
bun install
bun run build

cd server
cargo run --release -- serve
```

The web app in `build/` is built into the server program, so build it before the server.

The server listens on `127.0.0.1:8080` and keeps its data in `data/` next to where it runs. Change both with [settings](../configuration/index.md).

## Optional programs

Some features use programs that ZuluDrive looks for on the system:

| Program | Used for | Setting |
| --- | --- | --- |
| `ffmpeg` | Video thumbnails and compressing uploaded video and audio | `ZULUDRIVE_FFMPEG_PATH` |
| LibreOffice (`soffice`) | Thumbnails of Word, Excel and PowerPoint files | `ZULUDRIVE_LIBREOFFICE_PATH` |
| ClamAV (`clamd`) | Virus scanning of uploads | `ZULUDRIVE_CLAMAV__ADDRESS` |

Each feature turns itself off when its program cannot be found.

## Release packages

Every release on GitHub has packages for Linux on x86_64 and aarch64. Each holds the `zuludrive` program, `zuludrive.example.toml`, `.env.example` and the README.
