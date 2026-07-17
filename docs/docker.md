# Running Fegod with Docker

The production deploy is still the hand-provisioned systemd setup (see
[`scripts/deploy.sh`](../scripts/deploy.sh)). This Docker stack is for **local
development and disaster recovery** — one command brings up the backend, the
frontend, Lavalink, and Postgres with no host packages beyond Docker itself.

## The stack

```mermaid
flowchart TD
    browser[Browser<br/>:3000 and :8080]

    subgraph compose[docker compose]
        frontend["frontend<br/>nginx + static export<br/>:80 → host :3000"]
        backend["backend<br/>fegod binary — API + bot<br/>:8080 → host :8080"]
        lavalink["lavalink<br/>ghcr.io/lavalink-devs/lavalink:4<br/>:2333"]
        postgres["postgres<br/>postgres:17-alpine<br/>:5432"]
    end

    browser -->|static HTML| frontend
    browser -->|/api, /webhook| backend
    backend -->|music| lavalink
    backend -.->|DATABASE_URL, when DB lands| postgres
```

Two build targets in a single [`Dockerfile`](../Dockerfile) mirror the decoupled
runtime (a pure Rust API+bot, a static Next.js site):

| Target     | Base                | Contents                                  |
| ---------- | ------------------- | ----------------------------------------- |
| `backend`  | `debian:bookworm-slim` | the `fegod` release binary (API + bot) |
| `frontend` | `nginx:1.27-alpine` | the Next.js static export, nginx-served   |

## Prerequisites

- Docker with the Compose plugin (`docker compose version`).
- A backend `.env` — `cp .env.example .env` and fill in at least
  `DISCORD_BOT_TOKEN` and `DISCORD_CLAUDE_STATUS_WEBHOOK_URL`. Compose passes it
  to the backend via `env_file` and overrides `LAVALINK_HOST` / `DATABASE_URL`
  to point at the sibling containers.

## Quick start

```bash
cp .env.example .env         # then edit in your Discord token + webhook
docker compose up -d --build # backend, frontend, lavalink, postgres
```

- Frontend: <http://localhost:3000>
- Backend API/docs: <http://localhost:8080/api/docs>
- The browser calls the backend directly on `:8080` (the frontend image bakes
  `NEXT_PUBLIC_BACKEND_URL=http://localhost:8080` at build time).

Bring up a subset when you only need the infra deps for a bare-metal `cargo run`:

```bash
docker compose up -d lavalink postgres
```

Build one image standalone:

```bash
docker build --target backend  -t fegod-backend  .
docker build --target frontend -t fegod-frontend .
```

## Notes & gotchas

- **`NEXT_PUBLIC_BACKEND_URL` is baked at build time.** To serve the app
  same-origin (browser → nginx → backend), rebuild the frontend with
  `--build-arg NEXT_PUBLIC_BACKEND_URL=http://localhost:3000`; the nginx config
  already proxies `/api/` and `/webhook/` to the backend service.
- **Lavalink config** lives in [`docker/lavalink/application.yml`](../docker/lavalink/application.yml)
  (the same known-good file documented in [docs/lavalink.md](lavalink.md)). Its
  `password` must match `LAVALINK_PASSWORD` — both default to `youshallnotpass`.
- **Postgres** ships with dev credentials (`fegod:fegod`) and a named volume
  `fegod-pgdata`. It is present for the incoming DB/OAuth work; the backend only
  reads `DATABASE_URL` once that lands, so it is a harmless idle service today.
- **First build is slow** — it compiles the whole Rust workspace (including the
  vendored libopus). BuildKit cache mounts make subsequent builds fast; keep
  BuildKit enabled (default on modern Docker).

## Teardown

```bash
docker compose down          # stop & remove containers
docker compose down -v       # …and drop the Postgres volume
```
