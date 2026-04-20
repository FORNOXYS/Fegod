# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> For contribution workflow, branch naming, commit conventions, and the release process, see [CONTRIBUTE.md](CONTRIBUTE.md).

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

| Variable                             | Required | Default                                   | Description                                                   |
| ------------------------------------ | -------- | ----------------------------------------- | ------------------------------------------------------------- |
| `DISCORD_WEBHOOK_URL`                | Yes      | —                                         | Discord channel webhook URL                                   |
| `DISCORD_BOT_TOKEN`                  | Yes      | —                                         | Bot token from Discord Developer Portal                       |
| `PUBLIC_URL`                         | No       | `http://localhost:<PORT>`                 | Public base URL (used by `/api-docs` command)                 |
| `PORT`                               | No       | `8080`                                    | HTTP listen port                                              |
| `DISCORD_COMMAND_CHANNEL_ID`         | No       | —                                         | Restrict slash commands to one channel                        |
| `DISCORD_FEATURE_REQUEST_CHANNEL_ID` | No       | —                                         | Channel for `/feature-request` and `/bug-report`              |
| `GITHUB_TOKEN`                       | No       | —                                         | GitHub PAT (repo issues write scope) for auto-creating issues |
| `GITHUB_REPO`                        | No       | —                                         | GitHub repo in `owner/repo` format                            |
| `RUST_LOG`                           | No       | `fegod_discord_bot=info,tower_http=debug` | Log filter                                                    |

## Architecture

The binary runs two concurrent tasks via `tokio::select!`:

1. **HTTP server** (axum) — serves the home page, API docs, assets, and webhook routes
2. **Discord bot** (poise/serenity) — handles slash commands

```
GET  /                    →  http::home::home
GET  /redoc               →  utoipa_redoc (OpenAPI UI)
GET  /health              →  http::health::health
GET  /assets/logo.png     →  http::logo::logo_hv
GET  /assets/logo-icon.png→  http::logo::logo_icon
POST /webhook/claude      →  providers::claude_handler::claude_status_webhook

/ping             →  bot::commands::ping
/api-docs         →  bot::commands::api_docs
/feature-request  →  bot::commands::feature_request
/bug-report       →  bot::commands::bug_report
/test-status      →  bot::commands::test_status
/test-resolved    →  bot::commands::test_resolved
```

**Module layout:**

```
src/
  main.rs                   — env, AppState, HTTP router, tokio::select!
  discord.rs                — Discord webhook API types + send_webhook
  bot/
    mod.rs                  — Data, Error, Context, check_command_channel, check_issue_channel, build_framework
    commands/
      mod.rs                — all() vec
      ping.rs
      api_docs.rs
      feature_request.rs
      bug_report.rs
      test_status.rs
      test_resolved.rs
  http/
    mod.rs
    health.rs               — GET /health
    home.rs                 — GET /
    logo.rs                 — GET /assets/logo*.png (embedded via include_bytes!)
  providers/
    mod.rs
    claude.rs               — Atlassian Statuspage deserialization types
    claude_handler.rs       — dispatches incident/component, builds WebhookMessage
  assets/
    home.html               — home page template (embedded via include_str!)
    logos/                  — PNG logo files (embedded at compile time)
```

**Adding a new slash command** (see [CONTRIBUTE.md §New slash command](CONTRIBUTE.md#new-slash-command)):

1. Create `src/bot/commands/<name>.rs` with the `#[poise::command]` function
2. Import `use crate::bot::{check_command_channel, Context, Error};`
3. Add `mod <name>;` and `pub use <name>::<name>;` in `src/bot/commands/mod.rs`
4. Add `<name>()` to the `vec!` in `all()`

**Adding a new status provider** (see [CONTRIBUTE.md §New status provider](CONTRIBUTE.md#new-status-provider)):

1. Add `providers/<name>.rs` — deserialization types
2. Add `providers/<name>_handler.rs` — `handle_webhook` that builds a `WebhookMessage`
3. Register the module in `providers/mod.rs`
4. Add a route in `main.rs`: `.route("/webhook/<name>", post(providers::<name>_handler::handle_webhook))`

**Two Atlassian event types handled:**

- **Incident** (`payload.incident` is `Some`) — renders title, status, impact, timestamps, and the most-recent update body
- **Component** (`payload.component` is `Some`) — renders old→new status transition via `ComponentUpdate`

Embed colors: incident `status` takes priority (investigating/identified/monitoring/resolved), then `impact` (critical/major/minor/maintenance). Component colors use only the new `status`.

## Contribution & Version Control

See [CONTRIBUTE.md](CONTRIBUTE.md) for:

- Branch naming conventions (`feat/`, `fix/`, `docs/`, `refactor/`)
- Conventional commit format and types
- PR workflow (open against `main`; squash-merge preferred)
- Release process (bump `Cargo.toml` → fast-forward `release` → tag `vX.Y.Z`)
- Semantic versioning policy
- Code standards enforced by the pre-commit hook
