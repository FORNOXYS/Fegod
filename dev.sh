#!/usr/bin/env bash
# Local dev launcher — run from project root.
# Usage:
#   ./dev.sh                  — backend (cargo run) + frontend (next dev) in parallel
#   ./dev.sh --frontend-only  — frontend only on :3000 (browser calls backend at NEXT_PUBLIC_BACKEND_URL)
#   ./dev.sh --backend-only   — backend only on :8080 (cargo run)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

die() { echo "ERROR: $*" >&2; exit 1; }

# Idempotent — ensures pre-commit hook is wired up for any contributor.
[[ -x ./scripts/setup.sh ]] && ./scripts/setup.sh >/dev/null

# ── parse args ──────────────────────────────────────────────────────────────────
SCOPE="full"   # full | frontend | backend
for arg in "$@"; do
    case "$arg" in
        --frontend-only) SCOPE="frontend" ;;
        --backend-only)  SCOPE="backend" ;;
        *)               die "Unknown arg: $arg" ;;
    esac
done

case "$SCOPE" in
    full)     DO_FRONTEND=true;  DO_BACKEND=true  ;;
    frontend) DO_FRONTEND=true;  DO_BACKEND=false ;;
    backend)  DO_FRONTEND=false; DO_BACKEND=true  ;;
esac

# ── pre-flight ──────────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    [[ -f .env ]] || die "Backend .env not found — copy .env.example and fill in your values."
    command -v cargo >/dev/null || die "cargo not found."
fi
if [[ "$DO_FRONTEND" == true ]]; then
    [[ -f frontend/.env ]] || die "frontend/.env not found — copy frontend/.env.example."
    command -v bun >/dev/null || die "bun not found."
    [[ -d frontend/node_modules ]] || (cd frontend && bun install)
fi

# ── single-scope: exec directly so Ctrl-C is clean ──────────────────────────────
if [[ "$DO_FRONTEND" == true && "$DO_BACKEND" == false ]]; then
    cd frontend && exec bun run dev
fi
if [[ "$DO_BACKEND" == true && "$DO_FRONTEND" == false ]]; then
    exec cargo run
fi

# ── both: run in parallel, kill children on exit ────────────────────────────────
trap 'trap - INT TERM EXIT; kill 0 2>/dev/null || true' INT TERM EXIT

cargo run &
BACKEND_PID=$!

(cd frontend && bun run dev) &
FRONTEND_PID=$!

echo
echo "==> Backend  PID $BACKEND_PID  → http://localhost:8080"
echo "==> Frontend PID $FRONTEND_PID  → http://localhost:3000"
echo "    Ctrl-C to stop both."
echo

wait
