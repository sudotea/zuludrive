FROM oven/bun:1 AS web-build
WORKDIR /app
COPY package.json bun.lock* ./
RUN bun install
COPY svelte.config.js vite.config.ts tsconfig.json ./
COPY static/ ./static/
COPY src/ ./src/
RUN bun run build

FROM rust:1-slim-trixie AS server-build
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app/server
COPY server/ ./
COPY --from=web-build /app/build /app/build
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/server/target \
    cargo build --release \
    && cp target/release/zuludrive /usr/local/bin/zuludrive

FROM debian:trixie-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl libssl3t64 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /data --shell /usr/sbin/nologin zuludrive \
    && mkdir -p /data \
    && chown zuludrive:zuludrive /data \
    && chmod 0700 /data
COPY --from=server-build /usr/local/bin/zuludrive /usr/local/bin/zuludrive
ENV ZULUDRIVE_DATA_DIR=/data \
    ZULUDRIVE_BIND_ADDRESS=0.0.0.0:8080 \
    ZULUDRIVE_LOG_LEVEL=info
USER zuludrive
WORKDIR /data
VOLUME ["/data"]
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/healthz || exit 1
ENTRYPOINT ["/usr/local/bin/zuludrive"]
CMD ["serve"]

FROM runtime AS runtime-full
USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       ffmpeg \
       libreoffice-core \
       libreoffice-writer \
       libreoffice-calc \
       libreoffice-impress \
       fonts-liberation \
       fonts-crosextra-carlito \
       fonts-crosextra-caladea \
    && rm -rf /var/lib/apt/lists/*
USER zuludrive

FROM runtime-full
