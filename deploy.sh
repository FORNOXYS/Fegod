#!/usr/bin/env bash
# One-command deploy: pull → build → (install service) → restart
# Usage:
#   ./deploy.sh                          — full deploy (pull, frontend + backend, restart)
#   ./deploy.sh --frontend-only          — pull, rebuild frontend only (no service restart)
#   ./deploy.sh --backend-only           — pull, rebuild Rust binary, restart service
#   ./deploy.sh --install                — full deploy + (re)install systemd service
#   ./deploy.sh v1.2.0                   — checkout tag, full deploy
#   ./deploy.sh v1.2.0 --frontend-only   — checkout tag, frontend-only deploy
#   ./deploy.sh v1.2.0 --install         — checkout tag, full deploy + service install
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVICE_NAME="fegod-discord-bot"
SERVICE_FILE="$SCRIPT_DIR/$SERVICE_NAME.service"

die()  { echo "ERROR: $*" >&2; exit 1; }
step() { echo; echo "==> $*"; }

# ── parse args ──────────────────────────────────────────────────────────────────
INSTALL_SERVICE=false
SCOPE="full"   # full | frontend | backend
TAG=""
for arg in "$@"; do
    case "$arg" in
        --install)        INSTALL_SERVICE=true ;;
        --frontend-only)  SCOPE="frontend" ;;
        --backend-only)   SCOPE="backend" ;;
        --*)              die "Unknown flag: $arg" ;;
        *)                [[ -z "$TAG" ]] && TAG="$arg" || die "Unexpected argument: $arg" ;;
    esac
done

# Derive flags from scope so each step reads naturally (`if frontend:` not `if scope != backend:`)
case "$SCOPE" in
    full)     DO_FRONTEND=true;  DO_BACKEND=true  ;;
    frontend) DO_FRONTEND=true;  DO_BACKEND=false ;;
    backend)  DO_FRONTEND=false; DO_BACKEND=true  ;;
esac

if [[ "$INSTALL_SERVICE" == true && "$DO_BACKEND" == false ]]; then
    die "--install cannot be combined with --frontend-only (service is backend-only)."
fi

cd "$SCRIPT_DIR"

# ── pre-flight ──────────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    [[ -f .env ]] || die "Backend .env not found — copy .env.example and fill in your values."
    command -v cargo >/dev/null || die "cargo not found — install Rust first."
fi
if [[ "$DO_FRONTEND" == true ]]; then
    [[ -f frontend/.env ]] || die "frontend/.env not found — copy frontend/.env.example to frontend/.env."
    command -v bun >/dev/null || die "bun not found — install Bun first (https://bun.sh)."
fi

# ── fetch & checkout ────────────────────────────────────────────────────────────
if [[ -n "$TAG" ]]; then
    step "Fetching tags and checking out $TAG"
    git fetch --tags
    git -c advice.detachedHead=false checkout "$TAG"
    echo "    HEAD is now at tag $TAG ($(git rev-parse --short HEAD))"
else
    step "Pulling latest code"
    git pull --ff-only
fi

# ── build frontend ──────────────────────────────────────────────────────────────
if [[ "$DO_FRONTEND" == true ]]; then
    step "Building frontend (Next.js)"
    (cd "$SCRIPT_DIR/frontend" && bun install && bun run build)
    echo "    Static output: $SCRIPT_DIR/frontend/out"
fi

# ── build backend ───────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    step "Building release binary"
    cargo build --release
    echo "    Binary: $SCRIPT_DIR/target/release/$SERVICE_NAME"
fi

# ── install service ─────────────────────────────────────────────────────────────
if [[ "$INSTALL_SERVICE" == true ]]; then
    step "Installing systemd service"
    [[ -f "$SERVICE_FILE" ]] || die "$SERVICE_FILE not found."
    sudo cp "$SERVICE_FILE" "/etc/systemd/system/$SERVICE_NAME.service"
    sudo systemctl daemon-reload
    sudo systemctl enable "$SERVICE_NAME"
    echo "    Service installed and enabled."
fi

# ── restart service ─────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    step "Restarting service"
    if systemctl is-active --quiet "$SERVICE_NAME"; then
        sudo systemctl restart "$SERVICE_NAME"
    else
        sudo systemctl start "$SERVICE_NAME"
    fi

    sleep 1
    if systemctl is-active --quiet "$SERVICE_NAME"; then
        echo "    $SERVICE_NAME is running."
        echo
        echo "    Logs: sudo journalctl -u $SERVICE_NAME -f"
    else
        echo "    WARNING: service did not start cleanly."
        sudo journalctl -u "$SERVICE_NAME" -n 30 --no-pager
        exit 1
    fi
else
    step "Frontend-only deploy complete"
    echo "    Reload nginx if cache headers changed: sudo systemctl reload nginx"
fi
