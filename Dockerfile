# syntax=docker/dockerfile:1
#
# Multi-stage build for Fegod. Two independently-buildable targets mirror the
# decoupled runtime architecture (a pure Rust API+bot, a static Next.js site):
#
#   --target backend   → slim Debian image running the `fegod` binary on :8080
#   --target frontend  → nginx image serving the static export + proxying the API
#
# docker-compose.yml builds both. Build just one with:
#   docker build --target backend  -t fegod-backend  .
#   docker build --target frontend -t fegod-frontend .

# ── Frontend builder (Bun → static export in frontend/out) ──────────────────────
FROM oven/bun:1.3.14 AS frontend-builder
WORKDIR /app/frontend
# Install deps first so the layer caches unless the lockfile changes.
COPY frontend/package.json frontend/bun.lock* ./
RUN bun install --frozen-lockfile
COPY frontend/ ./
# NEXT_PUBLIC_BACKEND_URL is baked in at build time. Default targets the backend
# published on the host at :8080; override with --build-arg for other topologies.
ARG NEXT_PUBLIC_BACKEND_URL=http://localhost:8080
ENV NEXT_PUBLIC_BACKEND_URL=${NEXT_PUBLIC_BACKEND_URL}
RUN bun run build   # → frontend/out

# ── Backend builder (Rust → release binary) ─────────────────────────────────────
# Pinned to the toolchain in rust-toolchain.toml. The music stack links libopus
# (vendored + built from source via vendor/audiopus_sys), so the builder needs
# cmake + a C toolchain; libopus-dev supplies headers for anything not vendored.
FROM rust:1.95.0-bookworm AS backend-builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends cmake libopus-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# Copy the whole workspace. (A cargo-chef dependency-cache layer would speed
# rebuilds, but the vendored [patch.crates-io] audiopus_sys makes the manifest
# copy fragile — keep it simple and lean on BuildKit's cache mounts instead.)
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --bin fegod \
    && cp target/release/fegod /usr/local/bin/fegod

# ── Backend runtime (slim, binary only) ─────────────────────────────────────────
FROM debian:bookworm-slim AS backend
RUN apt-get update \
    && apt-get install -y --no-install-recommends libopus0 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
# Run unprivileged.
RUN useradd --system --create-home --uid 10001 fegod
COPY --from=backend-builder /usr/local/bin/fegod /usr/local/bin/fegod
USER fegod
WORKDIR /home/fegod
EXPOSE 8080
# PORT/PUBLIC_URL/tokens come from the environment (see .env.example).
CMD ["fegod"]

# ── Frontend runtime (nginx serving the static export) ──────────────────────────
FROM nginx:1.27-alpine AS frontend
COPY docker/nginx/default.conf /etc/nginx/conf.d/default.conf
COPY --from=frontend-builder /app/frontend/out /usr/share/nginx/html
EXPOSE 80
