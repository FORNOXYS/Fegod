# Lavalink setup

Music playback (`/music play`, the `/api/music/*` endpoints, and the `/music`
web controller) requires an external **[Lavalink](https://lavalink.dev) v4.2+**
server. The bot connects to it using two env vars in `.env`:

```env
LAVALINK_HOST=localhost:2333
LAVALINK_PASSWORD=youshallnotpass
```

Leave both unset to run the bot without music — every other command and webhook
works fine.

> **Why v4.2+?** The `lavalink-rs` client this bot uses talks the v4 REST/WS
> protocol, and 4.2+ is the first line with DAVE/E2EE voice support. Older
> Lavalink (v3) will not connect.

## Quick start (Docker)

The fastest way to get a local server is the official image. This one-liner
mounts a config file from the current directory and exposes the default port:

```bash
docker run --rm --name lavalink \
  -p 2333:2333 \
  -v "$(pwd)/application.yml:/opt/Lavalink/application.yml:ro" \
  ghcr.io/lavalink-devs/lavalink:4
```

Or with Docker Compose:

```yaml
# docker-compose.yml
services:
  lavalink:
    image: ghcr.io/lavalink-devs/lavalink:4
    restart: unless-stopped
    ports:
      - "2333:2333"
    volumes:
      - ./application.yml:/opt/Lavalink/application.yml:ro
```

The `password` in `application.yml` must match `LAVALINK_PASSWORD`, and the
port must match `LAVALINK_HOST` (`host:port`, no scheme).

## Minimal known-good `application.yml`

Lavalink v4 dropped the built-in YouTube source, so YouTube playback needs the
[`youtube-source`](https://github.com/lavalink-devs/youtube-source) plugin. This
config enables it plus the common built-in sources:

```yaml
server:
  port: 2333
  address: 0.0.0.0

lavalink:
  server:
    password: "youshallnotpass"   # must match LAVALINK_PASSWORD
    sources:
      # YouTube is handled by the youtube-source plugin below, not the
      # (removed) built-in source — keep this false.
      youtube: false
      bandcamp: true
      soundcloud: true
      twitch: true
      vimeo: true
      http: true
      local: false
  plugins:
    - dependency: "dev.lavalink.youtube:youtube-plugin:1.13.5"
      repository: "https://maven.lavalink.dev/releases"

plugins:
  youtube:
    enabled: true
    # Client mix that is currently reliable; see the plugin README for updates.
    clients: ["MUSIC", "ANDROID_VR", "WEB", "WEBEMBEDDED"]

logging:
  level:
    root: INFO
    lavalink: INFO
```

> Plugin versions age quickly. If YouTube playback starts failing with
> signature/403 errors, bump the `youtube-plugin` version to the latest release
> from [its releases page](https://github.com/lavalink-devs/youtube-source/releases)
> and restart Lavalink.

## Verify it's up

```bash
curl -H "Authorization: youshallnotpass" http://localhost:2333/version
```

A version string in the response means Lavalink is healthy and the password is
correct. Then start the bot (`cargo run` or `./dev.sh --backend-only`) — the
logs should show a successful Lavalink connection, and `/music play` will work.

## Troubleshooting

| Symptom | Likely cause |
| --- | --- |
| Bot logs "failed to connect to Lavalink" | `LAVALINK_HOST`/`LAVALINK_PASSWORD` mismatch, or server not running. |
| Connects but `/music play` finds no tracks | `youtube-source` plugin missing/misconfigured, or an outdated plugin version. |
| `401 Unauthorized` on the `curl` check | `LAVALINK_PASSWORD` ≠ the `password` in `application.yml`. |
| Bot refuses to connect at all | Server is Lavalink v3 — upgrade to v4.2+. |

See the [official getting-started guide](https://lavalink.dev/getting-started/index.html)
for the full configuration reference.
