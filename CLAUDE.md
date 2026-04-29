# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> For contribution workflow, branch naming, commit conventions, and the release process, see [CONTRIBUTING.md](CONTRIBUTING.md).

## First-time setup

After cloning, run `./scripts/setup.sh` — it points git at `.githooks/` so
the pre-commit hook activates (Rust `fmt` + `clippy`, plus frontend ESLint +
`tsc --noEmit` when frontend files are staged). `dev.sh` invokes it
idempotently, so anyone who starts via `./dev.sh` gets it for free.

```bash
./scripts/setup.sh            # one-time: wire up pre-commit hooks
cd frontend && bun install    # install frontend deps if you'll touch the UI
```

## Commands

```bash
# ── Backend (Rust) ─────────────────────────────────────────────
cargo build
cargo build --release
cargo run                                     # requires .env, listens on :8080
cargo check                                   # fast type-check
cargo clippy --all-targets -- -D warnings     # pre-commit runs this
cargo fmt --all -- --check
cargo fmt --all

# ── Frontend (Next.js) ─────────────────────────────────────────
cd frontend
bun install
bun run dev          # :3000, hot reload, /api & /webhook proxied to :8080
bun run build        # static export → frontend/out/
bun run typecheck
bun run lint

# ── Deploy (on server) ─────────────────────────────────────────
./scripts/deploy.sh --install          # first time — installs systemd service (full deploy)
./scripts/deploy.sh                    # full: pull, build frontend + backend, restart
./scripts/deploy.sh --frontend-only    # frontend only — no service restart
./scripts/deploy.sh --backend-only     # backend only — skip frontend build
./scripts/deploy.sh v1.2.0             # checkout tag, full deploy
```

**Local dev workflow:** from the project root, run `./dev.sh` (both in parallel), `./dev.sh --frontend-only`, or `./dev.sh --backend-only`. The VS Code `dev (backend + frontend)` task does the same thing inside the editor. Open `http://localhost:3000` — Next.js hot-reloads frontend changes, and `/api/*` + `/webhook/*` are proxied to the Rust binary on `:8080`. Override the proxy target with `BACKEND_URL=http://...` in `frontend/.env`.

To test the webhook locally, send a POST to `http://localhost:8080/webhook/claude` (direct) or `http://localhost:3000/webhook/claude` (via Next.js proxy) with an Atlassian Statuspage JSON body.

## Environment

The repo has two env files: backend at `.env` (required) and frontend at `frontend/.env` (required for builds, contents may be near-empty). Copy each `.env.example` to `.env` before running.

### Backend (`.env`)


| Variable                            | Required | Default                                   | Description                                                   |
| ----------------------------------- | -------- | ----------------------------------------- | ------------------------------------------------------------- |
| `DISCORD_BOT_TOKEN`                 | Yes      | —                                         | Bot token from Discord Developer Portal                       |
| `DISCORD_CLAUDE_STATUS_WEBHOOK_URL` | Yes      | —                                         | Discord channel webhook URL for Claude status alerts          |
| `PUBLIC_URL`                        | No       | `http://localhost:<PORT>`                 | Public base URL (used by `/api-docs` command)                 |
| `PORT`                              | No       | `8080`                                    | HTTP listen port                                              |
| `DISCORD_CHANNEL_ID`                | No       | —                                         | Restrict all slash commands to one channel                    |
| `DISCORD_GITHUB_WEBHOOK_URL`        | No       | —                                         | Discord channel webhook URL for GitHub PR/issue alerts        |
| `GITHUB_APP_ID`                     | No       | —                                         | GitHub App ID (numeric or client ID like `Iv1.xxx`)           |
| `GITHUB_APP_PRIVATE_KEY`            | No       | —                                         | GitHub App private key PEM (supports `\n` escape sequences)   |
| `GITHUB_REPO`                       | No       | —                                         | GitHub repo in `owner/repo` format for issue creation         |
| `GITHUB_WEBHOOK_SECRET`             | No       | —                                         | Secret for verifying `X-Hub-Signature-256` from GitHub        |
| `LAVALINK_HOST`                     | No       | —                                         | Lavalink server URL (e.g. `http://localhost:2333`)            |
| `LAVALINK_PASSWORD`                 | No       | —                                         | Lavalink server password                                      |
| `ANTHROPIC_API_KEY`                 | No       | —                                         | Anthropic API key for AI-generated titles in `/report`        |
| `RUST_LOG`                          | No       | `fegod_discord_bot=info,tower_http=debug` | Log filter                                                    |

### Frontend (`frontend/.env`)

| Variable           | Required | Default                  | Description                                                              |
| ------------------ | -------- | ------------------------ | ------------------------------------------------------------------------ |
| `BACKEND_URL`      | No       | `http://localhost:8080`  | Where `next dev` proxies `/api/*` and `/webhook/*`. Dev-only.            |
| `NEXT_PUBLIC_*`    | No       | —                        | Any browser-exposed vars (analytics keys, etc.). Baked in at build time. |

## Architecture

The Rust binary is a **pure API + webhook server** (no HTML). The frontend is an independent Next.js app, served by nginx in production and by `next dev` locally. The two are fully decoupled — neither needs the other to build or run.

The binary runs two concurrent tasks via `tokio::select!`:

1. **HTTP server** (axum) — `/api/*` (REST + OpenAPI docs) and `/webhook/*`
2. **Discord bot** (poise/serenity) — handles slash commands

```
GET  /api/redoc                          →  utoipa_redoc (OpenAPI UI)
POST /webhook/claude                    →  http::webhook::claude::handler::handle_claude_status_webhook
POST /webhook/github                    →  http::webhook::github::handler::handle_github_webhook
GET  /api/health                        →  http::api::health::handler::health
GET  /api/music/{guild_id}/now-playing  →  http::api::music::handler::now_playing
POST /api/music/{guild_id}/pause        →  http::api::music::handler::toggle_pause
POST /api/music/{guild_id}/skip         →  http::api::music::handler::skip
POST /api/music/{guild_id}/stop         →  http::api::music::handler::stop
POST /api/music/{guild_id}/loop         →  http::api::music::handler::cycle_loop

/help             →  bot::commands::help
/ping             →  bot::commands::ping
/api-docs         →  bot::commands::api_docs
/report bug       →  bot::commands::report (subcommand)
/report feature   →  bot::commands::report (subcommand)
/test-status      →  bot::commands::test_status
/test-resolved    →  bot::commands::test_resolved
/music play       →  bot::commands::music::play
/music stop       →  bot::commands::music::stop
/music pause      →  bot::commands::music::controls
/music resume     →  bot::commands::music::controls
/music skip       →  bot::commands::music::controls
/music loop       →  bot::commands::music::controls
/music shuffle    →  bot::commands::music::controls
/music now        →  bot::commands::music::player_info
/music volume     →  bot::commands::music::player_info
/music seek       →  bot::commands::music::player_info
/music queue      →  bot::commands::music::queue
/music queue-remove  →  bot::commands::music::queue
/music queue-clear   →  bot::commands::music::queue
/music queue-move    →  bot::commands::music::queue
```

**Module layout:**

```
src/
  main.rs                   — env, AppState, HTTP router, tokio::select!
  config.rs                 — Config struct loaded from environment variables
  util/
    discord.rs              — WebhookMessage/Embed types, color constants, send_webhook
    github.rs               — GitHub App JWT authentication and issue creation
    lavalink_events.rs      — Lavalink lifecycle hooks (ready, track_start, track_end, loop logic)
  (no http::site module — frontend is its own app)
  bot/
    mod.rs                  — Data, Error, Context, GithubConfig, LavalinkConfig, build_framework
    commands/
      mod.rs                — all() vec
      help.rs               — /help — command reference embed
      ping.rs               — /ping — liveness check
      api_docs.rs           — /api-docs — shows webhook server URL
      report.rs             — /report bug + /report feature (modal → GitHub issue)
      test_status.rs        — /test-status — sends a test investigating embed
      test_resolved.rs      — /test-resolved — sends a test resolved embed
      music/
        mod.rs              — /music parent command, subcommand registration
        play.rs             — /music play — search and queue a track
        stop.rs             — /music stop — stop playback and leave voice channel
        controls.rs         — /music pause, resume, skip, loop, shuffle
        player_info.rs      — /music now, volume, seek (interactive button panel)
        queue.rs            — /music queue, queue-remove, queue-clear, queue-move (paginated)
        helpers.rs          — LoopMode, PlayerData, format_ms, progress_bar, join_voice, macros
  http/
    mod.rs
    router.rs               — top-level assembler: merges api and webhook routers
    api/
      mod.rs
      router.rs             — nests health and music under /api
      health/
        mod.rs              — re-exports routes and ApiDoc
        dto.rs              — HealthResponse
        handler.rs          — GET /api/health
        router.rs           — route registration and OpenAPI fragment
      music/
        mod.rs              — re-exports routes and ApiDoc
        dto.rs              — NowPlayingResponse, TrackInfo, LoopModeDto, ActionResponse, ErrorResponse
        handler.rs          — now_playing, toggle_pause, skip, stop, cycle_loop
        router.rs           — route registration and OpenAPI fragment
    webhook/
      mod.rs
      router.rs             — merges webhook routes and OpenAPI fragments
      claude/
        mod.rs              — re-exports routes and ApiDoc
        dto.rs              — WebhookPayload, Incident, Component, ComponentUpdate, etc.
        handler.rs          — POST /webhook/claude — builds and forwards Discord embeds
        router.rs           — route registration and OpenAPI fragment
      github/
        mod.rs              — re-exports routes and ApiDoc
        dto.rs              — PrPayload, IssuePayload, GitHubUser, etc.
        handler.rs          — POST /webhook/github — sig verify, dedup, Discord notify
        router.rs           — route registration and OpenAPI fragment
frontend/                   — Next.js 15 frontend (React + Tailwind + shadcn-style components + lucide-react)
  public/
    assets/
      logo.png              — served at /assets/logo.png
      logo-icon.png         — served at /assets/logo-icon.png
    favicon.ico
  src/
    app/
      layout.tsx            — HTML shell, Google Fonts (self-hosted via next/font)
      page.tsx              — / — home page (fetches version from /api/health)
      music/page.tsx        — /music — music control UI (polls /api/music/{id}/now-playing)
      tos/page.tsx          — /tos — terms of service
      privacy/page.tsx      — /privacy — privacy policy
    components/
      ui/                   — shadcn-style primitives (Button, Badge, Input, Card)
      site-footer.tsx       — shared footer component
    lib/
      utils.ts              — cn() helper (clsx + tailwind-merge)
  next.config.ts            — dev: rewrites /api & /webhook to BACKEND_URL; prod: output 'export' → frontend/out/
  tailwind.config.ts        — custom color tokens matching the design system
```

**Frontend build:** `cd frontend && bun install && bun run build` writes a static export to `frontend/out/`. In production, **nginx serves `frontend/out/` directly** — the Rust binary is no longer involved in serving HTML. In development, run `bun run dev` and Next.js proxies API/webhook calls to the Rust binary on `:8080` via `rewrites()`.


**Adding a new slash command** (see [CONTRIBUTING.md §New slash command](CONTRIBUTING.md#new-slash-command)):

1. Create `src/bot/commands/<name>.rs` with the `#[poise::command]` function
2. Import `use crate::bot::{check_channel, Context, Error};`
3. Add `mod <name>;` and `pub use <name>::<name>;` in `src/bot/commands/mod.rs`
4. Add `<name>()` to the `vec!` in `all()`

**Adding a new status provider** (see [CONTRIBUTING.md §New status provider](CONTRIBUTING.md#new-status-provider)):

1. Create `src/http/webhook/<name>/` with `dto.rs`, `handler.rs`, `mod.rs`, `router.rs` following the `claude/` or `github/` pattern
2. `dto.rs` — deserialization types; annotate with `#[derive(Deserialize)]` (add `ToSchema` for OpenAPI)
3. `handler.rs` — handler function that verifies the request, builds a `WebhookMessage`, and calls `discord::send_webhook`
4. `mod.rs` — `mod dto; mod handler; mod router; pub use router::{routes, ApiDoc};`
5. `router.rs` — `routes()` returning `Router<AppState>` and `ApiDoc` struct with `#[derive(OpenApi)]`
6. Register in `src/http/webhook/mod.rs` (`mod <name>;`) and add to `src/http/webhook/router.rs` (`routes()` and `api_doc()`)

**Two Atlassian event types handled:**

- **Incident** (`payload.incident` is `Some`) — renders title, status, impact, timestamps, and the most-recent update body
- **Component** (`payload.component` is `Some`) — renders old→new status transition via `ComponentUpdate`

Embed colors: incident `status` takes priority (investigating/identified/monitoring/resolved), then `impact` (critical/major/minor/maintenance). Component colors use only the new `status`.

**GitHub events handled:**

- **`pull_request`** — opened (including draft), ready_for_review, reopened, closed, merged
- **`issues`** — opened, reopened, closed (PR-backed issues are deduplicated and skipped)
- Webhook signature is verified via `X-Hub-Signature-256` when `GITHUB_WEBHOOK_SECRET` is set

**Music system:**

- Requires a running Lavalink v4 server (`LAVALINK_HOST` + `LAVALINK_PASSWORD`)
- `LavalinkClient` is stored in an `Arc<OnceLock<LavalinkClient>>` shared between the bot and the HTTP API layer
- Per-player state (loop mode) is stored in `PlayerData` (an `Arc`-wrapped struct with a `Mutex<LoopMode>`)
- Loop logic runs in `util/lavalink_events.rs`: `track_end` re-queues the track or appends it to the back depending on `LoopMode`
- The `/music` web page polls `/api/music/{guild_id}/now-playing` for live status

## Contribution & Version Control

See [CONTRIBUTING.md](CONTRIBUTING.md) for:

- Branch naming conventions (`feat/`, `fix/`, `docs/`, `refactor/`)
- Conventional commit format and types
- PR workflow (open against `main`; squash-merge preferred)
- Release process (bump `Cargo.toml` → fast-forward `release` → tag `vX.Y.Z`)
- Semantic versioning policy
- Code standards enforced by the pre-commit hook
