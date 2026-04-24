#!/usr/bin/env bash
# One-command deploy: pull → build → (install service) → restart
# Usage:
#   ./deploy.sh                  — pull latest, build, restart service
#   ./deploy.sh --install        — also (re)install the systemd service file
#   ./deploy.sh v1.2.0           — checkout a specific tag, build, restart
#   ./deploy.sh v1.2.0 --install — tag + install service
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVICE_NAME="fegod-discord-bot"
SERVICE_FILE="$SCRIPT_DIR/$SERVICE_NAME.service"

die()  { echo "ERROR: $*" >&2; exit 1; }
step() { echo; echo "==> $*"; }

# ── parse args ──────────────────────────────────────────────────────────────────
INSTALL_SERVICE=false
TAG=""
for arg in "$@"; do
    case "$arg" in
        --install) INSTALL_SERVICE=true ;;
        --*)       die "Unknown flag: $arg" ;;
        *)         [[ -z "$TAG" ]] && TAG="$arg" || die "Unexpected argument: $arg" ;;
    esac
done

cd "$SCRIPT_DIR"

# ── pre-flight ──────────────────────────────────────────────────────────────────
[[ -f .env ]] || die ".env not found — copy .env.example and fill in your values."
command -v cargo >/dev/null || die "cargo not found — install Rust first."
command -v npm   >/dev/null || die "npm not found — install Node.js 20+ first."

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
step "Building frontend (Next.js)"
(cd "$SCRIPT_DIR/frontend" && npm install --prefer-offline && npm run build)
echo "    Static output: $SCRIPT_DIR/frontend/out"

# ── build ───────────────────────────────────────────────────────────────────────
step "Building release binary"
cargo build --release
echo "    Binary: $SCRIPT_DIR/target/release/$SERVICE_NAME"

# ── install service (first deploy or --install) ─────────────────────────────────
if [[ "$INSTALL_SERVICE" == true ]]; then
    step "Installing systemd service"
    [[ -f "$SERVICE_FILE" ]] || die "$SERVICE_FILE not found."
    sudo cp "$SERVICE_FILE" "/etc/systemd/system/$SERVICE_NAME.service"
    sudo systemctl daemon-reload
    sudo systemctl enable "$SERVICE_NAME"
    echo "    Service installed and enabled."
fi

# ── restart ──────────────────────────────────────────────────────────────────────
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
