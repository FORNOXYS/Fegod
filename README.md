# Fegod Discord Bot

A Rust-based Discord bot and webhook gateway for FORNOXYS. Bridges status page events (Claude, GitHub) to formatted Discord embeds, and provides slash commands for reports, playback, and diagnostics.

## How it works

```
status provider  →  POST /webhook/<provider>  →  Discord channel webhook
```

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

| Command          | Description                                                         |
| ---------------- | ------------------------------------------------------------------- |
| `/help`          | Show all available commands                                         |
| `/ping`          | Check the bot is online                                             |
| `/api-docs`      | Show the API documentation URL (ephemeral)                          |
| `/report bug`    | Submit a bug report via modal — filed as a GitHub issue             |
| `/report feature`| Submit a feature request via modal — filed as a GitHub issue        |
| `/test-status`   | Send a test investigating embed to the Claude webhook channel       |
| `/test-resolved` | Send a test resolved embed to the Claude webhook channel            |
| `/play <query>`  | Play a song in your voice channel (song name or YouTube URL)        |
| `/stop`          | Stop playback and disconnect from the voice channel                 |

## HTTP endpoints

| Method | Path                    | Description                                        |
| ------ | ----------------------- | -------------------------------------------------- |
| `GET`  | `/`                     | Home page                                          |
| `GET`  | `/redoc`                | Interactive API documentation (ReDoc UI)           |
| `GET`  | `/health`               | Health check (JSON — status, version, timestamp)   |
| `GET`  | `/favicon.ico`          | FORNOXYS icon                                      |
| `GET`  | `/assets/logo.png`      | FORNOXYS horizontal logo                           |
| `GET`  | `/assets/logo-icon.png` | FORNOXYS round icon                                |
| `GET`  | `/tos`                  | Terms of service page                              |
| `GET`  | `/privacy`              | Privacy policy page                                |
| `POST` | `/webhook/claude`       | Atlassian Statuspage webhook receiver              |
| `POST` | `/webhook/github`       | GitHub webhook receiver (pull requests and issues) |

## Requirements

- Rust 1.75+
- A Discord bot token
- A Discord channel webhook URL (for Claude status alerts)
- A public HTTPS endpoint (for the status provider to reach)

## Setup

**1. Clone and configure**

```bash
git clone https://github.com/FORNOXYS/Fegod-Discord-bot.git
cd Fegod-Discord-bot
git config core.hooksPath .githooks   # activate pre-commit hooks
cp .env.example .env
```

Edit `.env` with at minimum:

```env
DISCORD_CLAUDE_STATUS_WEBHOOK_URL=https://discord.com/api/webhooks/YOUR_ID/YOUR_TOKEN
DISCORD_BOT_TOKEN=YOUR_BOT_TOKEN
PUBLIC_URL=https://fegod-dc-bot.fornoxys.com
PORT=8080
```

**2. Get a Discord webhook URL**

Discord channel → **Edit Channel** → **Integrations** → **Webhooks** → **New Webhook** → copy URL.

**3. Get a Discord bot token**

[discord.com/developers/applications](https://discord.com/developers/applications) → **New Application** → **Bot** → **Reset Token**. Enable the **applications.commands** scope when generating the invite URL.

**4. Deploy**

First-time (installs the systemd service):

```bash
chmod +x scripts/deploy.sh
./scripts/deploy.sh --install
```

Subsequent deploys (pull → build → restart):

```bash
./scripts/deploy.sh
```

**5. Register the webhook on Statuspage**

Go to [status.claude.ai](https://status.claude.ai) → **Subscribe to updates** → **Webhook** and enter:

```
https://YOUR_PUBLIC_HOST/webhook/claude
```

Or use the `/api-docs` Discord command to get the full base URL.

## Environment variables

| Variable                            | Required | Default                                   | Description                                                   |
| ----------------------------------- | -------- | ----------------------------------------- | ------------------------------------------------------------- |
| `DISCORD_BOT_TOKEN`                 | Yes      | —                                         | Bot token from Discord Developer Portal                       |
| `DISCORD_CLAUDE_STATUS_WEBHOOK_URL` | Yes      | —                                         | Discord channel webhook URL for Claude status alerts          |
| `PUBLIC_URL`                        | No       | `http://localhost:<PORT>`                 | Public base URL, shown by `/api-docs`                         |
| `PORT`                              | No       | `8080`                                    | HTTP listen port                                              |
| `DISCORD_CHANNEL_ID`                | No       | —                                         | Restrict all slash commands to one channel                    |
| `DISCORD_GITHUB_WEBHOOK_URL`        | No       | —                                         | Discord channel webhook URL for GitHub PR/issue alerts        |
| `GITHUB_APP_ID`                     | No       | —                                         | GitHub App ID (numeric or client ID like `Iv1.xxx`)           |
| `GITHUB_APP_PRIVATE_KEY`            | No       | —                                         | GitHub App private key PEM (supports `\n` escape sequences)   |
| `GITHUB_REPO`                       | No       | —                                         | GitHub repo in `owner/repo` format for issue creation         |
| `GITHUB_WEBHOOK_SECRET`             | No       | —                                         | Secret for verifying `X-Hub-Signature-256` from GitHub        |
| `RUST_LOG`                          | No       | `fegod_discord_bot=info,tower_http=debug` | Log filter                                                    |

## Supported providers

| Provider                                | Route                  | Env vars needed                      |
| --------------------------------------- | ---------------------- | ------------------------------------ |
| Atlassian Statuspage (status.claude.ai) | `POST /webhook/claude` | `DISCORD_CLAUDE_STATUS_WEBHOOK_URL`  |
| GitHub (pull requests and issues)       | `POST /webhook/github` | `DISCORD_GITHUB_WEBHOOK_URL`         |

## Development

```bash
cargo check                                    # fast type-check
cargo fmt --all                                # format
cargo clippy --all-targets -- -D warnings      # lint
cargo build --release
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

MIT
