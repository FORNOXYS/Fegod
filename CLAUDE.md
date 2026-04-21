# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> For contribution workflow, branch naming, commit conventions, and the release process, see [CONTRIBUTING.md](CONTRIBUTING.md).

## First-time setup

After cloning, activate the committed git hooks:

```bash
git config core.hooksPath .githooks
```

## Commands

```bash
# Build
cargo build
cargo build --release

# Run (requires .env)
cargo run

# Check without producing a binary (fast)
cargo check

# Lint (pre-commit runs with -D warnings)
cargo clippy --all-targets -- -D warnings

# Format check / apply
cargo fmt --all -- --check
cargo fmt --all

# Deploy (on server)
./deploy.sh --install   # first time — installs systemd service
./deploy.sh             # subsequent — pull, build, restart
```

To test the webhook locally, send a POST to `http://localhost:8080/webhook/claude` with an Atlassian Statuspage JSON body.

## Environment

Copy `.env.example` to `.env` before running:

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
| `RUST_LOG`                          | No       | `fegod_discord_bot=info,tower_http=debug` | Log filter                                                    |

## Architecture

The binary runs two concurrent tasks via `tokio::select!`:

1. **HTTP server** (axum) — serves the home page, API docs, assets, and webhook routes
2. **Discord bot** (poise/serenity) — handles slash commands

```
GET  /                         →  http::site::home::home
GET  /redoc                    →  utoipa_redoc (OpenAPI UI)
GET  /music                    →  http::site::music::music_control
GET  /favicon.ico              →  http::site::logo::favicon
GET  /assets/logo.png          →  http::site::logo::logo_hv
GET  /assets/logo-icon.png     →  http::site::logo::logo_icon
GET  /tos                      →  http::site::legal::tos
GET  /privacy                  →  http::site::legal::privacy
POST /webhook/claude           →  http::webhook::claude_handler::handle_claude_status_webhook
POST /webhook/github           →  http::webhook::github_handler::handle_github_webhook
GET  /api/health               →  http::api::health::health
GET  /api/music/{guild_id}/now-playing  →  http::api::music::now_playing
POST /api/music/{guild_id}/pause        →  http::api::music::toggle_pause
POST /api/music/{guild_id}/skip         →  http::api::music::skip
POST /api/music/{guild_id}/stop         →  http::api::music::stop
POST /api/music/{guild_id}/loop         →  http::api::music::cycle_loop

/help             →  bot::commands::help
/ping             →  bot::commands::ping
/api-docs         →  bot::commands::api_docs
/report bug       →  bot::commands::report (subcommand)
/report feature   →  bot::commands::report (subcommand)
/test-status      →  bot::commands::test_status
/test-resolved    →  bot::commands::test_resolved
/play             →  bot::commands::play
/stop             →  bot::commands::play (stop subcommand)
```

**Module layout:**

```
src/
  main.rs                   — env, AppState, HTTP router, tokio::select!
  config.rs                 — Config struct loaded from environment variables
  util/
    discord.rs              — Discord embed types, color constants, send_webhook
    github.rs               — GitHub App authentication (JWT) and issue creation
  bot/
    mod.rs                  — Data, Error, Context, check_channel, build_framework
    commands/
      mod.rs                — all() vec
      help.rs               — /help — command reference embed
      ping.rs               — /ping — liveness check
      api_docs.rs           — /api-docs — shows webhook server URL
      report.rs             — /report bug + /report feature (modal, GitHub issue)
      test_status.rs        — /test-status — sends a test investigating embed
      test_resolved.rs      — /test-resolved — sends a test resolved embed
      play.rs               — /play + /stop — voice channel audio playback
  types/
    claude.rs               — Atlassian Statuspage deserialization types
    github.rs               — GitHub webhook payload types (PullRequest, Issue)
  http/
    mod.rs
    router.rs               — top-level assembler: merges api, site, and webhook routers
    api/
      mod.rs
      router.rs             — merges API routes and OpenAPI fragments
      health.rs             — GET /health (JSON)
    site/
      mod.rs
      router.rs             — merges static site routes
      home.rs               — GET /
      logo.rs               — GET /favicon.ico, /assets/logo*.png (embedded via include_bytes!)
      legal.rs              — GET /tos, /privacy (embedded HTML)
    webhook/
      mod.rs
      router.rs             — merges webhook routes and OpenAPI fragments
      claude_handler.rs     — dispatches incident/component, builds WebhookMessage
      github_handler.rs     — verifies signature, dispatches PR/issue, builds WebhookMessage
  assets/
    home.html               — home page template (embedded via include_str!)
    tos.html                — terms of service page (embedded via include_str!)
    privacy.html            — privacy policy page (embedded via include_str!)
    logos/                  — PNG logo files (embedded at compile time)
```

**Adding a new slash command** (see [CONTRIBUTING.md §New slash command](CONTRIBUTING.md#new-slash-command)):

1. Create `src/bot/commands/<name>.rs` with the `#[poise::command]` function
2. Import `use crate::bot::{check_channel, Context, Error};`
3. Add `mod <name>;` and `pub use <name>::<name>;` in `src/bot/commands/mod.rs`
4. Add `<name>()` to the `vec!` in `all()`

**Adding a new status provider** (see [CONTRIBUTING.md §New status provider](CONTRIBUTING.md#new-status-provider)):

1. Add `types/<name>.rs` — deserialization types; register in `types/mod.rs`
2. Add `http/webhook/<name>_handler.rs` — handler that builds a `WebhookMessage`; register in `http/webhook/mod.rs`
3. Add the handler's `routes()` and `ApiDoc` to `http/webhook/router.rs`

**Two Atlassian event types handled:**

- **Incident** (`payload.incident` is `Some`) — renders title, status, impact, timestamps, and the most-recent update body
- **Component** (`payload.component` is `Some`) — renders old→new status transition via `ComponentUpdate`

Embed colors: incident `status` takes priority (investigating/identified/monitoring/resolved), then `impact` (critical/major/minor/maintenance). Component colors use only the new `status`.

**GitHub events handled:**

- **`pull_request`** — opened (including draft), ready_for_review, reopened, closed, merged
- **`issues`** — opened, reopened, closed (PR-backed issues are deduplicated and skipped)
- Webhook signature is verified via `X-Hub-Signature-256` when `GITHUB_WEBHOOK_SECRET` is set

## Contribution & Version Control

See [CONTRIBUTING.md](CONTRIBUTING.md) for:

- Branch naming conventions (`feat/`, `fix/`, `docs/`, `refactor/`)
- Conventional commit format and types
- PR workflow (open against `main`; squash-merge preferred)
- Release process (bump `Cargo.toml` → fast-forward `release` → tag `vX.Y.Z`)
- Semantic versioning policy
- Code standards enforced by the pre-commit hook
