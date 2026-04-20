# Fegod Discord Bot

A Rust webhook bridge that receives status page events (starting with [status.claude.ai](https://status.claude.ai)) and forwards them as formatted embeds to a Discord channel. Designed to support multiple status providers.

## How it works

```
status provider  →  POST /webhook/<provider>  →  Discord channel webhook
```

Incidents and component status changes are rendered as color-coded Discord embeds:

| Status | Color |
|---|---|
| Investigating | 🔵 Blue |
| Identified | ⚠️ Amber |
| Monitoring | 🟣 Purple |
| Partial Outage | 🟠 Orange |
| Major Outage | 🔴 Red |
| Resolved / Operational | ✅ Green |

## Slash commands

| Command | Description |
|---|---|
| `/ping` | Check the bot is online |
| `/test-status` | Send a test investigating embed to the webhook channel |
| `/test-resolved` | Send a test resolved embed to the webhook channel |

## Requirements

- Rust 1.75+
- A Discord channel webhook URL
- A Discord bot token
- A public HTTPS endpoint (for the status provider to reach)

## Setup

**1. Clone and configure**

```bash
git clone https://github.com/FORNOXYS/Fegod-Discord-bot.git
cd Fegod-Discord-bot
git config core.hooksPath .githooks   # activate pre-commit hooks
cp .env.example .env
```

Edit `.env`:

```env
DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/YOUR_ID/YOUR_TOKEN
DISCORD_BOT_TOKEN=YOUR_BOT_TOKEN
PORT=3000
```

**2. Get a Discord webhook URL**

Discord channel → **Edit Channel** → **Integrations** → **Webhooks** → **New Webhook** → copy URL.

**3. Get a Discord bot token**

[discord.com/developers/applications](https://discord.com/developers/applications) → **New Application** → **Bot** → **Reset Token**. Enable the **applications.commands** scope when generating the invite URL.

**4. Run**

```bash
cargo run --release
```

**5. Register the webhook on Statuspage**

Go to [status.claude.ai](https://status.claude.ai) → **Subscribe to updates** → **Webhook** and enter:

```
https://YOUR_PUBLIC_HOST/webhook/claude
```

## Supported providers

| Provider | Route |
|---|---|
| Atlassian Statuspage (status.claude.ai) | `POST /webhook/claude` |

## Development

```bash
cargo check                                    # fast type-check
cargo fmt --all                                # format
cargo clippy --all-targets -- -D warnings      # lint
cargo build --release
```

Test locally with a sample Atlassian Statuspage payload:

```bash
curl -X POST http://localhost:3000/webhook/claude \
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
