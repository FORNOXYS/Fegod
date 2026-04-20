# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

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
```

To test the webhook locally, send a POST to `http://localhost:3000/webhook/claude` with an Atlassian Statuspage JSON body.

## Environment

Copy `.env.example` to `.env` before running:

| Variable | Required | Default | Description |
|---|---|---|---|
| `DISCORD_WEBHOOK_URL` | Yes | — | Discord channel webhook URL |
| `DISCORD_BOT_TOKEN` | Yes | — | Bot token from Discord Developer Portal |
| `PORT` | No | `3000` | HTTP listen port |
| `RUST_LOG` | No | `fegod_discord_bot=info,tower_http=debug` | Log filter |

## Architecture

The binary runs two concurrent tasks via `tokio::select!`:

1. **HTTP server** (axum) — receives status-provider webhook POSTs
2. **Discord bot** (poise/serenity) — handles slash commands

```
POST /webhook/claude  →  providers::claude_handler::handle_webhook
/ping                    →  commands::ping
/test-status             →  commands::test_status
/test-resolved           →  commands::test_resolved
```

**Modules:**

- `providers/claude.rs` — deserialization types for the Atlassian Statuspage webhook schema
- `providers/claude_handler.rs` — dispatches on payload type (incident vs. component), builds a `WebhookMessage`
- `discord.rs` — Discord webhook API types, color/emoji/label helpers, `send_webhook`
- `commands.rs` — poise slash commands; `Data` struct carries `http_client` + `discord_webhook_url`; `build_framework` registers commands globally and starts the gateway
- `main.rs` — reads env, spawns both tasks, holds `AppState` for the HTTP side

**Adding a new status provider:**

1. Add `providers/<name>.rs` — deserialization types for that provider's webhook schema
2. Add `providers/<name>_handler.rs` — `handle_webhook` that builds a `WebhookMessage`
3. Register the module in `providers/mod.rs`
4. Add a route in `main.rs`: `.route("/webhook/<name>", post(providers::<name>_handler::handle_webhook))`

**Two Atlassian event types handled:**

- **Incident** (`payload.incident` is `Some`) — renders title, status, impact, timestamps, and the most-recent update body
- **Component** (`payload.component` is `Some`) — renders old→new status transition via `ComponentUpdate`

Embed colors: incident `status` takes priority (investigating/identified/monitoring/resolved), then `impact` (critical/major/minor/maintenance). Component colors use only the new `status`.
