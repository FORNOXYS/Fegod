#!/usr/bin/env bash
# Usage:
#   ./start_server.sh          — build (if needed) and start in background
#   ./start_server.sh --build  — force rebuild before starting
#   ./start_server.sh --fg     — run in foreground (useful for debugging)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN="$SCRIPT_DIR/target/release/fegod-discord-bot"
PID_FILE="$SCRIPT_DIR/server.pid"
LOG_FILE="$SCRIPT_DIR/server.log"
ENV_FILE="$SCRIPT_DIR/.env"

# ── helpers ────────────────────────────────────────────────────────────────────

die() { echo "ERROR: $*" >&2; exit 1; }

load_env() {
    [[ -f "$ENV_FILE" ]] || die ".env not found — copy .env.example and fill in your values."
    set -a
    # shellcheck disable=SC1090
    source "$ENV_FILE"
    set +a
}

# Cloudflare HTTP proxy requires a non-privileged port (8080, 8880, 2052 …).
# Override PORT in .env if you choose a different one.
ensure_port() {
    export PORT="${PORT:-8080}"
    if [[ "$PORT" -lt 1024 && "$EUID" -ne 0 ]]; then
        die "PORT=$PORT requires root. Use a port >= 1024 (e.g. 8080) for Cloudflare HTTP origin."
    fi
}

already_running() {
    [[ -f "$PID_FILE" ]] && kill -0 "$(cat "$PID_FILE")" 2>/dev/null
}

# ── main ───────────────────────────────────────────────────────────────────────

cd "$SCRIPT_DIR"

FORCE_BUILD=false
FOREGROUND=false
for arg in "$@"; do
    case "$arg" in
        --build) FORCE_BUILD=true ;;
        --fg)    FOREGROUND=true ;;
        *) die "Unknown argument: $arg" ;;
    esac
done

# Build
if [[ "$FORCE_BUILD" == true || ! -x "$BIN" ]]; then
    echo ">>> Building release binary..."
    cargo build --release
fi

load_env
ensure_port

echo ">>> Starting fegod-discord-bot on port $PORT"
echo "    Webhook endpoint : http://0.0.0.0:$PORT/webhook/claude"
echo "    Public URL       : https://fegod-dc-bot.fornoxys.com/webhook/claude"
echo "    Log file         : $LOG_FILE"

if already_running; then
    echo ">>> Server is already running (PID $(cat "$PID_FILE")). Use stop_server.sh to stop it first."
    exit 0
fi

if [[ "$FOREGROUND" == true ]]; then
    exec "$BIN"
fi

# Background — append to log, save PID
nohup "$BIN" >> "$LOG_FILE" 2>&1 &
echo $! > "$PID_FILE"
echo ">>> Started (PID $!). Logs: tail -f $LOG_FILE"
