#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PID_FILE="$SCRIPT_DIR/server.pid"

if [[ ! -f "$PID_FILE" ]]; then
    echo "No PID file found — server may not be running."
    exit 0
fi

PID=$(cat "$PID_FILE")

if kill -0 "$PID" 2>/dev/null; then
    echo ">>> Stopping fegod-discord-bot (PID $PID)..."
    kill "$PID"
    rm -f "$PID_FILE"
    echo ">>> Stopped."
else
    echo ">>> Process $PID not found — removing stale PID file."
    rm -f "$PID_FILE"
fi
