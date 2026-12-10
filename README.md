# Fegod

A Rust + Next.js application for FORNOXYS. The Rust binary runs a Discord bot and a webhook gateway (Atlassian Statuspage / GitHub → Discord), plus a REST API for music control. The Next.js frontend is a static site (home, `/music` controller, `/tos`, `/privacy`) served by nginx in production and `next dev` locally.

## How it works

```mermaid
flowchart LR
    provider["Status provider<br/>(Statuspage / GitHub)"] -->|POST /webhook/&lt;provider&gt;| binary
    browser([Browser]) -->|/api/* — REST + OpenAPI| binary["Rust binary (axum)"]
    browser -->|/| nginx["Next.js static export<br/>(nginx)"]
    binary -->|forwards embed| discord[["Discord channel webhook"]]
```

- **Webhooks** — a status provider POSTs to `/webhook/<provider>`; the Rust binary
  turns it into a color-coded embed and forwards it to a Discord channel webhook.
- **API** — the browser (and the `/music` page) calls `/api/*` on the Rust binary.
- **Site** — everything else is the Next.js static export, served by nginx.

Incidents and component status changes are rendered as color-coded Discord embeds:

| Status                 | Color    |
| ---------------------- | -------- |
| Investigating          | 🔵 Blue   |
| Identified             | ⚠️ Amber  |
| Monitoring             | 🟣 Purple |
| Partial Outage         | 🟠 Orange |
| Major Outage           | 🔴 Red    |
| Resolved / Operational | ✅ Green  |

## Slash commands

| Command             | Description                                                       |
| ------------------- | ----------------------------------------------------------------- |
| `/help`             | Show all available commands                                       |
| `/ping`             | Check the bot is online                                           |
| `/api-docs`         | Show the API documentation URL (ephemeral)                        |
| `/version`          | Show the running bot version                                      |
| `/report bug`       | Submit a bug report via modal — filed as a GitHub issue           |
| `/report feature`   | Submit a feature request via modal — filed as a GitHub issue      |
| `/music play`       | Play a song (name or URL) in your voice channel                   |
| `/music stop`       | Stop playback and disconnect from the voice channel               |
| `/music pause`      | Pause the current track                                           |
| `/music resume`     | Resume the paused track                                           |
| `/music skip`       | Skip to the next track                                            |
| `/music loop`       | Cycle loop mode (off → track → queue)                             |
| `/music shuffle`    | Shuffle the current queue                                         |
| `/music now`        | Show the currently playing track                                  |
| `/music volume`     | Get or set the player volume                                      |
| `/music seek`       | Seek to a position in the current track                           |
| `/music queue`      | Show the current queue                                            |
| `/music queue-remove` | Remove an entry from the queue                                  |
| `/music queue-clear`  | Clear the queue                                                 |
| `/music queue-move`   | Move an entry within the queue                                  |
| `/music web`        | Show the link to the web music controller                         |

## HTTP endpoints

The Rust binary serves only `/api/*` and `/webhook/*`. Everything else (home page, `/music`, `/tos`, `/privacy`, static assets) is served by the Next.js static export through nginx.

| Method | Path                                  | Description                                        |
| ------ | ------------------------------------- | -------------------------------------------------- |
| `GET`  | `/api/docs`                           | Interactive API documentation (ReDoc UI)           |
| `GET`  | `/api/health`                         | Health check (JSON — status, version, timestamp)   |
| `GET`  | `/api/music/{guild_id}/now-playing`   | Currently playing track + queue                    |
| `POST` | `/api/music/{guild_id}/pause`         | Toggle pause/resume                                |
| `POST` | `/api/music/{guild_id}/skip`          | Skip the current track                             |
| `POST` | `/api/music/{guild_id}/stop`          | Stop playback and disconnect                       |
| `POST` | `/api/music/{guild_id}/loop`          | Cycle loop mode                                    |
| `POST` | `/webhook/claude`                     | Atlassian Statuspage webhook receiver              |
| `POST` | `/webhook/github`                     | GitHub webhook receiver (PRs, issues, releases…)   |

## Requirements

- Rust 1.95 — pinned via `rust-toolchain.toml` (workspace uses edition 2021)
- [Bun](https://bun.sh) (for the Next.js frontend)
- A Discord bot token
- A Discord channel webhook URL (for Claude status alerts)
- A public HTTPS endpoint (for the status provider to reach)
- *(Optional)* A Lavalink v4.2+ server for music playback — see [docs/lavalink.md](docs/lavalink.md)

## Setup

**1. Clone and configure**

```bash
git clone https://github.com/FORNOXYS/Fegod.git
cd Fegod
./scripts/setup.sh                  # one-time: wires up pre-commit hooks
cp .env.example .env                # backend config
cp frontend/.env.example frontend/.env  # frontend config
cd frontend && bun install && cd ..  # frontend deps
```

Edit `.env` with at minimum:

```env
DISCORD_BOT_TOKEN=YOUR_BOT_TOKEN
DISCORD_CLAUDE_STATUS_WEBHOOK_URL=https://discord.com/api/webhooks/YOUR_ID/YOUR_TOKEN
PUBLIC_URL=https://fegod.fornoxys.com
PORT=8080
```

**2. Get a Discord webhook URL**

Discord channel → **Edit Channel** → **Integrations** → **Webhooks** → **New Webhook** → copy URL.

**3. Get a Discord bot token**

[discord.com/developers/applications](https://discord.com/developers/applications) → **New Application** → **Bot** → **Reset Token**. Enable the **applications.commands** scope when generating the invite URL.

**4. Run locally**

```bash
./dev.sh                     # backend (:8080) + frontend (:3000) in parallel
./dev.sh --backend-only      # backend only
./dev.sh --frontend-only     # frontend only
```

Open http://localhost:3000 — the browser hits the Rust binary on `:8080` directly via `NEXT_PUBLIC_BACKEND_URL`.

**5. Deploy**

First-time (installs the systemd service):

```bash
chmod +x scripts/deploy.sh
./scripts/deploy.sh --install
```

Subsequent deploys (pull → build frontend + backend → restart):

```bash
./scripts/deploy.sh                   # full
./scripts/deploy.sh --frontend-only   # frontend only (no service restart)
./scripts/deploy.sh --backend-only    # backend only (skip frontend build)
./scripts/deploy.sh --rollback        # repoint frontend to the previous release (instant)
./scripts/deploy.sh v1.2.0            # checkout tag, full deploy
```

The frontend deploys atomically: each build is published to
`frontend/releases/<ref>/` and a `frontend/current` symlink (which nginx serves)
is flipped to it in one step, so a failed build never corrupts the live site.
`--rollback` repoints that symlink to the previous release instantly.

**6. Register the webhook on Statuspage**

Go to [status.claude.ai](https://status.claude.ai) → **Subscribe to updates** → **Webhook** and enter:

```
https://YOUR_PUBLIC_HOST/webhook/claude
```

Or use the `/api-docs` Discord command to get the full base URL.

## Run with Docker

For local dev or disaster recovery, a multi-stage [`Dockerfile`](Dockerfile) and
[`docker-compose.yml`](docker-compose.yml) bring up the backend, frontend,
Lavalink, and Postgres with only Docker installed:

```bash
cp .env.example .env          # add your Discord token + webhook
docker compose up -d --build  # backend :8080, frontend :3000, lavalink, postgres
```

Full guide — build targets, subsets, and gotchas — in [docs/docker.md](docs/docker.md).
Production still uses the systemd deploy (`scripts/deploy.sh`).

## Environment variables

### Backend (`.env`)

| Variable                            | Required | Default                                                                  | Description                                                 |
| ----------------------------------- | -------- | ------------------------------------------------------------------------ | ----------------------------------------------------------- |
| `DISCORD_BOT_TOKEN`                 | Yes      | —                                                                        | Bot token from Discord Developer Portal                     |
| `DISCORD_CLAUDE_STATUS_WEBHOOK_URL` | Yes      | —                                                                        | Discord channel webhook URL for Claude status alerts        |
| `PUBLIC_URL`                        | No       | `http://localhost:<PORT>`                                                | Public base URL, shown by `/api-docs`                       |
| `PORT`                              | No       | `8080`                                                                   | HTTP listen port                                            |
| `DISCORD_CHANNEL_ID`                | No       | —                                                                        | Restrict all slash commands to one channel                  |
| `DISCORD_GITHUB_WEBHOOK_URL`        | No       | —                                                                        | Discord channel webhook URL for GitHub PR/issue alerts      |
| `GITHUB_APP_ID`                     | No       | —                                                                        | GitHub App ID (numeric or client ID like `Iv1.xxx`)         |
| `GITHUB_APP_PRIVATE_KEY`            | No       | —                                                                        | GitHub App private key PEM (supports `\n` escape sequences) |
| `GITHUB_REPO`                       | No       | —                                                                        | GitHub repo in `owner/repo` format for issue creation       |
| `GITHUB_ISSUE_ASSIGNEE`             | No       | —                                                                        | GitHub username auto-assigned to `/report` issues (unset ⇒ none) |
| `GITHUB_WEBHOOK_SECRET`             | No       | —                                                                        | Secret for verifying `X-Hub-Signature-256` from GitHub      |
| `LAVALINK_HOST`                     | No       | —                                                                        | Lavalink server URL (e.g. `localhost:2333`) — see [docs/lavalink.md](docs/lavalink.md) |
| `LAVALINK_PASSWORD`                 | No       | —                                                                        | Lavalink server password                                    |
| `ANTHROPIC_API_KEY`                 | No       | —                                                                        | Anthropic API key for AI-generated `/report` titles         |
| `ANTHROPIC_MODEL`                   | No       | `claude-haiku-4-5-20251001`                                              | Model for AI-generated `/report` titles                     |
| `DATABASE_URL`                      | Yes      | —                                                                        | Postgres connection string (e.g. `postgresql://fegod:fegod@localhost:5432/fegod`) |
| `MIGRATION_DIR`                     | No       | `crates/fegod-migration`                                                 | Where `sea-orm-cli migrate` finds the Migrator binary       |
| `SESSION_SECRET`                    | No       | random per-restart                                                       | 64+ hex chars for session cookies; if unset, sessions invalidate on restart |
| `CORS_ALLOWED_ORIGINS`              | No       | `http://localhost:3000`                                                  | Comma-separated origins allowed for credentialed CORS       |
| `DISCORD_OAUTH_CLIENT_ID`           | No       | —                                                                        | Discord OAuth2 application client ID (enables Discord sign-in) |
| `DISCORD_OAUTH_CLIENT_SECRET`       | No       | —                                                                        | Discord OAuth2 application client secret                    |
| `GITHUB_OAUTH_CLIENT_ID`            | No       | —                                                                        | GitHub OAuth App client ID (enables GitHub sign-in)         |
| `GITHUB_OAUTH_CLIENT_SECRET`        | No       | —                                                                        | GitHub OAuth App client secret                              |
| `BOOTSTRAP_ADMIN_DISCORD_IDS`       | No       | —                                                                        | Comma-separated Discord user IDs auto-promoted to superuser on first login |
| `BOOTSTRAP_ADMIN_USERNAMES`         | No       | —                                                                        | Comma-separated local usernames auto-promoted to superuser on register |
| `ALLOWED_DISCORD_USER_IDS`          | No       | —                                                                        | If set, only these Discord IDs may sign in via Discord OAuth |
| `ALLOWED_DISCORD_GUILD_IDS`         | No       | —                                                                        | If set, the Discord user must belong to one of these guilds |
| `ALLOWED_DISCORD_ROLE_IDS`          | No       | —                                                                        | If set, the user must hold one of these roles (in the first allowed guild) |
| `ALLOW_LOCAL_SIGNUP`                | No       | `false`                                                                  | Allow anyone to register a local account; otherwise only bootstrap admins |
| `RUST_LOG`                          | No       | `fegod=info,fegod_discord=info,fegod_http=info,fegod_db=info,fegod_migration=info,fegod_core=info,fegod_notify=info,fegod_player=info,tower_http=info` | Log filter |

### Frontend (`frontend/.env`)

| Variable                  | Required | Default                 | Description                                                                                          |
| ------------------------- | -------- | ----------------------- | ---------------------------------------------------------------------------------------------------- |
| `NEXT_PUBLIC_BACKEND_URL` | No       | `http://localhost:8080` | Backend base URL the browser hits for `/api/*`. Baked in at build time. Set to `""` for nginx deploys. |
| `NEXT_PUBLIC_*`           | No       | —                       | Any other browser-exposed vars (analytics keys, etc.). Baked in at build time.                       |

## Supported providers

| Provider                                | Route                  | Env vars needed                     |
| --------------------------------------- | ---------------------- | ----------------------------------- |
| Atlassian Statuspage (status.claude.ai) | `POST /webhook/claude` | `DISCORD_CLAUDE_STATUS_WEBHOOK_URL` |
| GitHub (PRs, issues, releases, …)       | `POST /webhook/github` | `DISCORD_GITHUB_WEBHOOK_URL`        |

## Project layout

A Cargo workspace with a single binary (`fegod`) and five library crates, plus an independent Next.js frontend. The crates split into dependency-light **leaf** crates (shared types, depend on nothing else in the workspace) and **adapter** crates that talk to the outside world — adapters depend on leaf crates but never on each other:

```
.
├── src/main.rs                       — env, AppState, tokio::select!(http, bot)
├── crates/
│   ├── fegod-core/       leaf        — env helpers + tracing init
│   ├── fegod-notify/     leaf        — Discord-webhook types + send_webhook (reqwest/serde/anyhow)
│   ├── fegod-player/     leaf        — music player state: PlayerData, LoopMode, get_loop_mode, format_ms
│   ├── fegod-http/       adapter     — /api/* (health, music) + /webhook/* (claude, github); deps: fegod-notify, fegod-player
│   └── fegod-discord/    adapter     — Discord bot, slash commands, Lavalink; deps: fegod-player
└── frontend/                         — Next.js 15 (React, Tailwind, Redux Toolkit, lucide-react)
```

See [docs/crates.md](docs/crates.md) for the per-crate responsibilities, the dependency-layering rules, and a step-by-step guide to **adding a new crate**. [CLAUDE.md](CLAUDE.md) has the deeper architecture walkthrough and [CONTRIBUTING.md](CONTRIBUTING.md) covers the contribution workflow.

## Development

```bash
# Backend
cargo check                                    # fast type-check
cargo fmt --all                                # format
cargo clippy --all-targets -- -D warnings      # lint (zero warnings)
cargo build --release

# Frontend
cd frontend
bun run dev          # :3000 with hot reload
bun run build        # static export → frontend/out/
bun run typecheck
bun run lint
```

Test locally with a sample Atlassian Statuspage payload:

```bash
curl -X POST http://localhost:8080/webhook/claude \
  -H "Content-Type: application/json" \
  -d '{
    "incident": {
      "id": "abc123",
      "name": "API Elevated Error Rates",
      "status": "investigating",
      "impact": "minor",
      "shortlink": "https://stspg.io/abc123",
      "created_at": "2024-01-01T00:00:00Z",
      "incident_updates": [
        { "id": "u1", "status": "investigating", "body": "We are investigating elevated error rates.", "created_at": "2024-01-01T00:00:00Z" }
      ]
    }
  }'
```

## License

[MIT](LICENSE)
