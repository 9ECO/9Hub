# syntax=docker/dockerfile:1
# 9Hub server image (ADR-010): the CLI with the web dashboard embedded, run in
# server mode as a non-root user. See docs/server-mode.md.
#
#   docker build -t 9hub .
#   docker run -d -v 9hub-data:/data \
#     -e NINEHUB_PUBLIC_URL=https://hub.example.com \
#     -e NINEHUB_SECRETS_KEY_FILE=/run/secrets/9hub_secrets_key ...

# ---- 1. Web dashboard ---------------------------------------------------------
FROM --platform=$BUILDPLATFORM node:22-bookworm-slim AS ui
WORKDIR /src/apps/desktop
RUN corepack enable && corepack prepare pnpm@10.28.0 --activate
COPY apps/desktop/package.json apps/desktop/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY apps/desktop/ ./
RUN pnpm build && test -f dist/index.html

# ---- 2. Rust binary -----------------------------------------------------------
FROM rust:1-bookworm AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends libdbus-1-dev pkg-config \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
# Version of the provider data in this build (ADR-013): the build context has no .git, so the
# release workflow passes the commit time of providers/. 0 = any signed catalog applies.
ARG NINEHUB_BUILTIN_CATALOG_SEQ=0
ENV NINEHUB_BUILTIN_CATALOG_SEQ=${NINEHUB_BUILTIN_CATALOG_SEQ}
COPY . .
COPY --from=ui /src/apps/desktop/dist apps/desktop/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p ninehub --features embed-ui \
 && cp target/release/9hub /usr/local/bin/9hub
# Fail the build if the dashboard did not make it into the binary.
RUN grep -q "Apply theme before first paint" /usr/local/bin/9hub

# ---- 3. Runtime ---------------------------------------------------------------
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates libdbus-1-3 \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --system --gid 10001 9hub \
 && useradd --system --uid 10001 --gid 9hub --home-dir /data --shell /usr/sbin/nologin 9hub \
 && mkdir -p /data && chown 9hub:9hub /data && chmod 700 /data
COPY --from=build /usr/local/bin/9hub /usr/local/bin/9hub
# The command's name before the rename, for existing compose files and scripts (ADR-021).
RUN ln -s 9hub /usr/local/bin/9aihub

# Server mode, all state under /data, provider keys encrypted with a key from
# NINEHUB_SECRETS_KEY_FILE (a Docker secret) or NINEHUB_SECRETS_KEY.
# NINEHUB_PUBLIC_URL must be set at run time (https://your-hub-host).
ENV NINEHUB_HOME=/data \
    NINEHUB_SERVER=1 \
    NINEHUB_HOST=0.0.0.0 \
    NINEHUB_PORT=31391 \
    NINEHUB_SECRETS=file \
    RUST_LOG=info

USER 9hub:9hub
WORKDIR /data
VOLUME ["/data"]
EXPOSE 31391
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["9hub", "healthcheck"]
# The hub handles SIGTERM itself and spawns no children in server mode, so it
# can run as PID 1 (compose adds `init: true` anyway).
ENTRYPOINT ["9hub"]
CMD ["serve"]

LABEL org.opencontainers.image.title="9Hub" \
      org.opencontainers.image.description="Company API hub for AI coding tools: one endpoint, per-user keys and limits" \
      org.opencontainers.image.source="https://github.com/9eco/9hub" \
      org.opencontainers.image.vendor="9ECO" \
      org.opencontainers.image.licenses="MIT"
