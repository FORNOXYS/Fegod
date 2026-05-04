# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> For contribution workflow, branch naming, commit conventions, and the release process, see [CONTRIBUTING.md](CONTRIBUTING.md).

## First-time setup

After cloning, run `./scripts/setup.sh` — it points git at `.githooks/` so
the pre-commit hook activates (Rust `fmt` + `clippy`, plus frontend ESLint +
`tsc --noEmit` when frontend files are staged). `dev.sh` invokes it
idempotently, so anyone who starts via `./dev.sh` gets it for free.

```bash
./scripts/setup.sh                      # one-time: wire up pre-commit hooks
cd frontend && bun install              # install frontend deps if you'll touch the UI
docker compose up -d postgres           # start a local Postgres for dev
```

The backend reads `DATABASE_URL` from `.env` and runs SeaORM migrations on
boot — no manual migration step is required for local dev. To wipe the
local database, `docker compose down -v && docker compose up -d postgres`.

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

**Local dev workflow:** from the project root, run `./dev.sh` (both in parallel), `./dev.sh --frontend-only`, or `./dev.sh --backend-only`. The VS Code `dev (backend + frontend)` task does the same thing inside the editor. Open `http://localhost:3000` — Next.js hot-reloads frontend changes. The browser calls the Rust binary on `:8080` directly (the backend has a permissive `CorsLayer`). Set `NEXT_PUBLIC_BACKEND_URL` in `frontend/.env` to point at a non-default backend.

To test the webhook locally, send a POST to `http://localhost:8080/webhook/claude` (direct) or `http://localhost:3000/webhook/claude` (via Next.js proxy) with an Atlassian Statuspage JSON body.

## Environment

The repo has two env files: backend at `.env` (required) and frontend at `frontend/.env` (required for builds, contents may be near-empty). Copy each `.env.example` to `.env` before running.

### Backend (`.env`)


| Variable                            | Required | Default                                   | Description                                                   |
| ----------------------------------- | -------- | ----------------------------------------- | ------------------------------------------------------------- |
| `DISCORD_BOT_TOKEN`                 | Yes      | —                                         | Bot token from Discord Developer Portal                       |
| `DISCORD_CLAUDE_STATUS_WEBHOOK_URL` | Yes      | —                                         | Discord channel webhook URL for Claude status alerts          |
| `DATABASE_URL`                      | Yes      | —                                         | Postgres connection string (e.g. `postgresql://fegod:fegod@localhost:5432/fegod`) |
| `PUBLIC_URL`                        | No       | `http://localhost:<PORT>`                 | Public base URL (used by `/api-docs` command and OAuth redirects) |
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
| `SESSION_SECRET`                    | No       | random per-restart                        | 64+ hex chars; if unset, sessions invalidate on restart       |
| `CORS_ALLOWED_ORIGINS`              | No       | `http://localhost:3000`                   | Comma-separated origins allowed for credentialed CORS         |
| `DISCORD_OAUTH_CLIENT_ID`           | No       | —                                         | Discord OAuth2 application client ID                          |
| `DISCORD_OAUTH_CLIENT_SECRET`       | No       | —                                         | Discord OAuth2 application client secret                      |
| `GITHUB_OAUTH_CLIENT_ID`            | No       | —                                         | GitHub OAuth App client ID                                    |
| `GITHUB_OAUTH_CLIENT_SECRET`        | No       | —                                         | GitHub OAuth App client secret                                |
| `BOOTSTRAP_ADMIN_DISCORD_IDS`       | No       | —                                         | Comma-separated Discord user IDs auto-promoted to superuser   |
| `BOOTSTRAP_ADMIN_USERNAMES`         | No       | —                                         | Comma-separated local usernames auto-promoted on register     |
| `ALLOWED_DISCORD_USER_IDS`          | No       | —                                         | If set, only these Discord IDs may sign in via Discord OAuth  |
| `ALLOWED_DISCORD_GUILD_IDS`         | No       | —                                         | If set, the Discord user must be in one of these guilds       |
| `ALLOWED_DISCORD_ROLE_IDS`          | No       | —                                         | If set, the user must hold a role here (in the first allowed guild) |
| `ALLOW_LOCAL_SIGNUP`                | No       | `false`                                   | If `true`, anyone can register; otherwise only bootstrap admins can |
| `RUST_LOG`                          | No       | `fegod=info,fegod_discord=info,fegod_http=info,fegod_db=info,fegod_core=info,tower_http=debug` | Log filter |

### Frontend (`frontend/.env`)

| Variable           | Required | Default                  | Description                                                              |
| ------------------ | -------- | ------------------------ | ------------------------------------------------------------------------ |
| `NEXT_PUBLIC_BACKEND_URL` | No | `http://localhost:8080` | Backend base URL the browser hits for `/api/*` and `/api/docs`. Baked in at build time. Set to `""` for same-origin (nginx) deploys. |
| `NEXT_PUBLIC_*`    | No       | —                        | Any other browser-exposed vars (analytics keys, etc.). Baked in at build time. |

## Architecture

The Rust binary is a **pure API + webhook server** (no HTML). The frontend is an independent Next.js app, served by nginx in production and by `next dev` locally. The two are fully decoupled — neither needs the other to build or run.

The binary runs two concurrent tasks via `tokio::select!`:

1. **HTTP server** (axum) — `/api/*` (REST + OpenAPI docs + `/api/auth/*`), and `/webhook/*`
2. **Discord bot** (poise/serenity) — handles slash commands

**Auth gating:** `/api/*` and `/api/docs` require a valid session with the
`admin.access` permission (enforced by `auth::require_auth`). `/api/auth/*` is
public so users can sign in. `/webhook/*` is public; signature verification
on those endpoints (`X-Hub-Signature-256` for GitHub) is unchanged.

```
GET  /api/docs                           →  utoipa_redoc (OpenAPI UI, auth required)
POST /webhook/claude                    →  http::webhook::claude::handler::handle_claude_status_webhook
POST /webhook/github                    →  http::webhook::github::handler::handle_github_webhook
GET  /api/health                        →  http::api::health::handler::health
GET  /api/music/{guild_id}/now-playing  →  http::api::music::handler::now_playing
POST /api/music/{guild_id}/pause        →  http::api::music::handler::toggle_pause
POST /api/music/{guild_id}/skip         →  http::api::music::handler::skip
POST /api/music/{guild_id}/stop         →  http::api::music::handler::stop
POST /api/music/{guild_id}/loop         →  http::api::music::handler::cycle_loop

GET  /api/auth/login/{provider}         →  redirect to Discord/GitHub authorize URL
GET  /api/auth/callback/{provider}      →  exchange code, find/create user, set session
POST /api/auth/login                    →  local username+password (Argon2id) login
POST /api/auth/register                 →  local registration (gated by ALLOW_LOCAL_SIGNUP / bootstrap)
POST /api/auth/logout                   →  flush session
GET  /api/auth/me                       →  current authenticated user (or 401)

/help             →  bot::commands::help
/ping             →  bot::commands::ping
/api-docs         →  bot::commands::api_docs
/version          →  bot::commands::version
/report bug       →  bot::commands::report (subcommand)
/report feature   →  bot::commands::report (subcommand)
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
/music web        →  bot::commands::music::web
```

**Workspace layout:**

The repo is a Cargo workspace with one binary (`fegod`) and five library crates:

- **`fegod-core`** — foundation: env helpers + tracing init. Two tiny modules; no app-specific deps.
- **`fegod-db`** — Postgres layer: SeaORM entities (`user`, `oauth_account`, `role`, `permission`, `role_permission`, `user_role`, `feature_flag`, `setting`, `audit_log`) and `connect()`. No migration code — no dependency on `fegod-migration`.
- **`fegod-migration`** — sea-orm migration crate, conventional layout. `src/lib.rs` exposes `Migrator` + `run_migrations(&db)`; `src/main.rs` is the `migration` binary that backs `sea-orm-cli migrate` (set `MIGRATION_DIR=crates/fegod-migration` in `.env` so the CLI finds it without `-d`). Dated migration files live directly under `src/`, so `sea-orm-cli migrate generate <name>` scaffolds new files in the right place. The current single migration (`m20260101_000001_init_schema`) is derived from `fegod-db` entities via `Schema::create_table_from_entity` + `create_index_from_entity`. Depends on `fegod-db` for entity introspection.
- **`fegod-http`** — every HTTP route the binary serves: REST API under `/api/*` (health + music + `/api/auth/*` for OAuth + local login + session), and webhook receivers under `/webhook/*` (claude + github). Owns the `AppState` (reqwest client, webhook URLs, secret, dedup map, Lavalink handle, `DatabaseConnection`, `AuthConfig`, OAuth clients). Depends on `fegod-db` for entities and on `fegod-discord` for music helper types and the `discord` webhook helper.
- **`fegod-discord`** — Discord bot framework, slash commands, Lavalink integration, and the `discord` module (Discord-channel `WebhookMessage`/`Embed` types, color/status constants, `send_webhook`). Exposes `start()` (runs the bot), `new_lavalink_handle()`, and re-exports the music helper types so `fegod-http` can read them.
- **`fegod`** (root binary) — loads env, connects DB and runs migrations, builds OAuth clients, creates the Lavalink handle, builds `AppState`, sets up the Postgres-backed session layer, runs `tokio::select! { http_router, bot }`.

Dependency direction: `fegod-core` ← {`fegod-db`, `fegod-discord`, `fegod-http`}; `fegod-db` ← {`fegod-http`, `fegod-migration`}; `fegod-discord` ← `fegod-http`; `fegod` depends on all of them. No cycles.

```
.
├── Cargo.toml                       — [workspace] + the `fegod` binary
├── docker-compose.yml               — local Postgres (port 5432, fegod/fegod/fegod)
├── src/main.rs                      — env, DB connect+migrate, AppState, session layer, CORS, tokio::select!
└── crates/
    ├── fegod-core/src/
    │   ├── lib.rs
    │   ├── env.rs                   — load_dotenv, require, optional
    │   └── logging.rs               — tracing_subscriber init
    ├── fegod-db/src/
    │   ├── lib.rs                   — pub fn connect (re-exports DatabaseConnection)
    │   └── entities/                — user, oauth_account, role, permission, role_permission, user_role, feature_flag, setting, audit_log
    ├── fegod-migration/src/
    │   ├── lib.rs                   — pub struct Migrator + pub fn run_migrations + mod m20260101_… declarations
    │   ├── main.rs                  — `migration` binary: cli::run_cli(Migrator)
    │   └── m20260101_*.rs           — dated migration files (new ones land here via `sea-orm-cli migrate generate`)
    ├── fegod-http/src/
    │   ├── lib.rs                   — pub fn build_router, build_session_layer, api_doc
    │   ├── state.rs                 — AppState (client, webhook URLs, secret, seen_deliveries, lavalink, db, auth, oauth clients)
    │   ├── config.rs                — HttpConfig::from_env
    │   ├── api/
    │   │   ├── mod.rs               — nests health and music under /api
    │   │   ├── health/{dto,handler,router,mod}.rs
    │   │   └── music/{dto,handler,router,mod}.rs
    │   ├── auth/
    │   │   ├── mod.rs               — re-exports
    │   │   ├── config.rs            — AuthConfig + build_oauth_clients
    │   │   ├── error.rs             — AuthError → IntoResponse
    │   │   ├── handler.rs           — login, register, logout, me, oauth start/callback handlers
    │   │   ├── middleware.rs        — require_auth + CurrentUser request extension
    │   │   ├── oauth.rs             — Discord/GitHub auth URL builders, code exchange, profile fetch, allowlist
    │   │   ├── password.rs          — Argon2id hash/verify
    │   │   ├── router.rs            — /api/auth/* router and OpenAPI doc
    │   │   ├── service.rs           — DB ops: find_or_create_user_from_oauth, has_permission, promote_to_superuser
    │   │   └── session.rs           — session-key constants + helpers (current_user_id, oauth state)
    │   └── webhook/
    │       ├── claude/{dto,handler,router,mod}.rs
    │       └── github/{dto,handler,router,mod}.rs
    └── fegod-discord/src/
        ├── lib.rs                   — pub fn new_lavalink_handle, start; re-exports PlayerData/LoopMode/format_ms
        ├── config.rs                — BotConfig::from_env
        ├── discord.rs               — WebhookMessage/Embed types, colors, send_webhook
        ├── bot/
        │   ├── mod.rs               — Data, Error, Context, build_framework, check_channel
        │   └── commands/            — help, ping, api_docs, report, version, music/...
        └── util/
            ├── anthropic.rs         — AI-generated issue titles for /report
            ├── github.rs            — GitHub App JWT + issue creation
            └── lavalink_events.rs   — Lavalink lifecycle hooks
frontend/                   — Next.js 15 frontend (React + Tailwind + Redux Toolkit (RTK Query) + shadcn-style components + lucide-react)
  public/
    assets/
      logo.png              — served at /assets/logo.png
      logo-icon.png         — served at /assets/logo-icon.png
    favicon.ico
  src/
    app/
      layout.tsx            — HTML shell, Google Fonts (self-hosted via next/font), wraps StoreProvider
      page.tsx              — / — home page (fetches version from /api/health via RTK Query)
      music/page.tsx        — /music — music control UI (polls /api/music/{id}/now-playing)
      tos/page.tsx          — /tos — terms of service
      privacy/page.tsx      — /privacy — privacy policy
      globals.css           — Tailwind layers + custom CSS variables
    components/
      ui/                   — shadcn-style primitives (Button, Badge, Input, Card)
      site-footer.tsx       — shared footer component
      store-provider.tsx    — Redux <Provider> client wrapper
    services/
      api.ts                — RTK Query base API (uses NEXT_PUBLIC_BACKEND_URL)
      endpoints/
        health-endpoints.ts — useGetHealthQuery
        music-endpoints.ts  — music API hooks
    hooks/
      redux.ts              — typed useAppDispatch / useAppSelector
    lib/
      backend.ts            — backendUrl constant (NEXT_PUBLIC_BACKEND_URL fallback)
      store.ts              — configureStore + AppStore/RootState/AppDispatch types
      utils.ts              — cn() helper (clsx + tailwind-merge)
    types/
      global.d.ts           — CSS module + ambient declarations
      health.d.ts           — /api/health response shape
      music.d.ts            — /api/music/* response shapes
  next.config.ts            — prod: output 'export' → frontend/out/. (No dev proxy — browser calls backend directly via NEXT_PUBLIC_BACKEND_URL.)
  tailwind.config.ts        — custom color tokens matching the design system
```

**Frontend build:** `cd frontend && bun install && bun run build` writes a static export to `frontend/out/`. In production, **nginx serves `frontend/out/` directly** — the Rust binary is no longer involved in serving HTML. In development, run `bun run dev` and Next.js proxies API/webhook calls to the Rust binary on `:8080` via `rewrites()`.

**Frontend API convention (REQUIRED):** All backend API requests in the frontend MUST go through `frontend/src/services/`. Use the shared RTK Query base in `services/api.ts` and add new endpoints under `services/endpoints/<feature>-endpoints.ts` via `api.injectEndpoints({ ... })`. Components and pages must import the generated hooks (e.g. `useGetHealthQuery`) — never call `fetch`, `axios`, or hand-roll a request inline in a component, page, hook, or `lib/` helper. This keeps caching, tags, credentials, and `NEXT_PUBLIC_BACKEND_URL` resolution centralized.


**Adding a new slash command** (see [CONTRIBUTING.md §New slash command](CONTRIBUTING.md#new-slash-command)):

1. Create `crates/fegod-discord/src/bot/commands/<name>/` with `mod.rs` and `handler.rs`
2. Import `use crate::bot::{check_channel, Context, Error};`
3. Add `mod <name>;` and `pub use <name>::<name>;` in `crates/fegod-discord/src/bot/commands/mod.rs`
4. Add `<name>()` to the `vec!` in `all()`

**Adding a new status provider** (see [CONTRIBUTING.md §New status provider](CONTRIBUTING.md#new-status-provider)):

1. Create `crates/fegod-http/src/webhook/<name>/` with `dto.rs`, `handler.rs`, `mod.rs`, `router.rs` following the `claude/` or `github/` pattern
2. `dto.rs` — deserialization types; annotate with `#[derive(Deserialize)]` (add `ToSchema` for OpenAPI)
3. `handler.rs` — handler function that verifies the request, builds a `fegod_discord::discord::WebhookMessage`, and calls `fegod_discord::discord::send_webhook`
4. `mod.rs` — `mod dto; mod handler; mod router; pub use router::{routes, ApiDoc};`
5. `router.rs` — `routes()` returning `Router<AppState>` and `ApiDoc` struct with `#[derive(OpenApi)]`
6. Register in `crates/fegod-http/src/webhook/mod.rs` (`mod <name>;`) and merge `<name>::routes()` / `<name>::ApiDoc::openapi()` in `crates/fegod-http/src/webhook/router.rs`

**Two Atlassian event types handled:**

- **Incident** (`payload.incident` is `Some`) — renders title, status, impact, timestamps, and the most-recent update body
- **Component** (`payload.component` is `Some`) — renders old→new status transition via `ComponentUpdate`

Embed colors: incident `status` takes priority (investigating/identified/monitoring/resolved), then `impact` (critical/major/minor/maintenance). Component colors use only the new `status`.

**GitHub events handled:**

- **`pull_request`** — opened (including draft), ready_for_review, reopened, closed, merged
- **`pull_request_review`** — submitted (uses the reviewed PR's `html_url` for the embed link)
- **`issues`** — opened, reopened, closed, labeled (PR-backed issues are deduplicated and skipped)
- **`push`**, **`release`**, **`watch`**, **`fork`**, **`create`**, **`delete`** — repo activity events
- Webhook signature is verified via `X-Hub-Signature-256` when `GITHUB_WEBHOOK_SECRET` is set
- `X-GitHub-Delivery` IDs are deduplicated through `AppState::seen_deliveries` to absorb retry storms

**Music system:**

- Requires a running Lavalink v4.2+ server (`LAVALINK_HOST` + `LAVALINK_PASSWORD`)
- `LavalinkClient` is stored in an `Arc<OnceLock<LavalinkClient>>` shared between the bot and the HTTP API layer
- Per-player state (loop mode) is stored in `PlayerData` (an `Arc`-wrapped struct with a `Mutex<LoopMode>`)
- Loop logic runs in `util/lavalink_events.rs`: `track_end` re-queues the track or appends it to the back depending on `LoopMode`
- Idle players auto-disconnect after 5 minutes of inactivity
- The `/music` web page polls `/api/music/{guild_id}/now-playing` for live status (via RTK Query)
- `/music web` slash command surfaces the per-guild web controller URL to users

**Runtime config (feature flags + settings):**

- `feature_flags(key, enabled, payload jsonb, …)` and `settings(key, value jsonb, …)` are managed via the admin UI at `/admin/flags` and `/admin/settings`.
- Backend code reads them through `state.runtime_config`, an in-memory cache loaded at boot and refreshed on every admin write:
  - `state.runtime_config.flag_enabled("music.shuffle_v2")` — bool, false for unknown flags.
  - `state.runtime_config.flag("...")` — `Option<FlagState>` if you also need the JSON payload.
  - `state.runtime_config.setting::<usize>("music.max_queue_size")` — `Option<T>`, decoded from the stored JSON.
  - `state.runtime_config.setting_or("music.max_queue_size", 50_usize)` — same with default.
  - `state.runtime_config.setting_raw("...")` — raw `Option<serde_json::Value>` if you don't want to commit to a type.
- Reads are sync (`std::sync::RwLock`) so they're safe on hot paths. Writes happen only from `/api/admin/*` handlers, which call `refresh_flag` / `refresh_setting` after each mutation.

**Authentication & RBAC:**

- All `/api/*` endpoints (including `/api/docs`) sit behind `auth::require_auth`. A request with no session gets 401; a session whose user lacks the `admin.access` permission gets 403.
- Sessions are signed cookie sessions stored in Postgres via `tower-sessions-sqlx-store`. Cookie name: `session`. Lifetime: 7 days of inactivity. The `Secure` flag is set when `PUBLIC_URL` is `https`.
- Two ways in: **OAuth** (Discord, GitHub) at `/api/auth/login/{provider}`, or **local username/password** at `POST /api/auth/login`. OAuth accounts are linked to `users` via the `oauth_accounts` table.
- Authorization is permission-based: roles (default seeded: `admin`, `staff`) hold permissions (`admin.access`, `users.read/write`, `roles.read/write`, `flags.read/write`, `settings.read/write`); users get permissions through their roles. `is_superuser=true` shortcuts every check.
- **Discord allowlist:** if `ALLOWED_DISCORD_USER_IDS`, `ALLOWED_DISCORD_GUILD_IDS`, or `ALLOWED_DISCORD_ROLE_IDS` are set, the OAuth callback rejects users that don't match. Role checks fetch `/users/@me/guilds/{guild_id}/member` (requires the `guilds.members.read` scope, which is requested by default).
- **Bootstrapping the first admin** on a fresh deploy:
  1. Set `BOOTSTRAP_ADMIN_DISCORD_IDS=<your-id>` and sign in with Discord — first login auto-promotes to superuser. *Or:*
  2. Set `BOOTSTRAP_ADMIN_USERNAMES=<name>`, then `POST /api/auth/register` with that username (works even when `ALLOW_LOCAL_SIGNUP=false`). The new account is auto-promoted to superuser.

## Contribution & Version Control

See [CONTRIBUTING.md](CONTRIBUTING.md) for:

- Branch naming conventions (`feat/`, `fix/`, `docs/`, `refactor/`)
- Conventional commit format and types
- PR workflow (open against `main`; squash-merge preferred)
- Release process (bump `Cargo.toml` → fast-forward `release` → tag `vX.Y.Z`)
- Semantic versioning policy
- Code standards enforced by the pre-commit hook
