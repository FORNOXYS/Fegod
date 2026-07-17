#!/usr/bin/env bash
# One-command deploy: pull → build → (install service) → restart
# Usage (run from repo root):
#   ./scripts/deploy.sh                          — full deploy (pull, frontend + backend, restart)
#   ./scripts/deploy.sh --frontend-only          — pull, rebuild frontend only (no service restart)
#   ./scripts/deploy.sh --backend-only           — pull, rebuild Rust binary, restart service
#   ./scripts/deploy.sh --install                — full deploy + (re)install systemd service
#   ./scripts/deploy.sh --rollback               — repoint the frontend to the previous release (instant)
#   ./scripts/deploy.sh v1.2.0                   — checkout tag, full deploy
#   ./scripts/deploy.sh v1.2.0 --frontend-only   — checkout tag, frontend-only deploy
#   ./scripts/deploy.sh v1.2.0 --install         — checkout tag, full deploy + service install
#
# Atomic frontend releases
# ------------------------
# The frontend is published atomically: each build is rsynced into
# `frontend/releases/<ref>/` and a `frontend/current` symlink is flipped to it
# in one atomic step. nginx serves `frontend/current`, so a mid-build failure
# can never leave a half-written directory being served — the last good release
# stays live until the flip succeeds. `frontend/previous` tracks the prior
# release so `--rollback` can repoint instantly.
#
# nginx must point at the symlink: `root /home/ubuntu/Fegod/frontend/current;`
# (see nginx.conf). Migration is graceful — Next still writes `frontend/out`, so
# an un-migrated nginx that still serves `frontend/out` keeps working; only the
# atomicity/rollback guarantees require the symlink root.
#
# Database migrations
# -------------------
# When the DB lands (fegod-migration crate + DATABASE_URL in .env), a full/backend
# deploy takes a pg_dump backup and runs `migration up` between the build and the
# service restart. Until then this is a no-op. Policy + restore runbook:
# docs/migrations.md.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SERVICE_NAME="fegod"
SERVICE_FILE="$REPO_ROOT/$SERVICE_NAME.service"
BINARY_NAME="fegod"

FRONTEND_DIR="$REPO_ROOT/frontend"
RELEASES_DIR="$FRONTEND_DIR/releases"
CURRENT_LINK="$FRONTEND_DIR/current"
PREVIOUS_LINK="$FRONTEND_DIR/previous"
KEEP_RELEASES=5   # how many release dirs to retain (current + previous are always kept)
BACKUP_DIR="$REPO_ROOT/backups"   # pre-migration pg_dump backups live here
KEEP_BACKUPS=10   # how many pre-migration backups to retain

die()  { echo "ERROR: $*" >&2; exit 1; }
step() { echo; echo "==> $*"; }

# ── parse args ──────────────────────────────────────────────────────────────────
INSTALL_SERVICE=false
ROLLBACK=false
SCOPE="full"   # full | frontend | backend
TAG=""
for arg in "$@"; do
    case "$arg" in
        --install)        INSTALL_SERVICE=true ;;
        --rollback)       ROLLBACK=true ;;
        --frontend-only)  SCOPE="frontend" ;;
        --backend-only)   SCOPE="backend" ;;
        --*)              die "Unknown flag: $arg" ;;
        *)                [[ -z "$TAG" ]] && TAG="$arg" || die "Unexpected argument: $arg" ;;
    esac
done

# ── rollback: repoint frontend to the previous release, then exit ───────────────
if [[ "$ROLLBACK" == true ]]; then
    [[ "$SCOPE" == "full" ]] || die "--rollback cannot be combined with --frontend-only/--backend-only."
    [[ "$INSTALL_SERVICE" == false ]] || die "--rollback cannot be combined with --install."
    [[ -z "$TAG" ]] || die "--rollback does not take a tag argument."
    [[ -L "$PREVIOUS_LINK" ]] || die "No previous release recorded — nothing to roll back to."

    cur_target="$(readlink "$CURRENT_LINK" 2>/dev/null || true)"
    prev_target="$(readlink "$PREVIOUS_LINK")"
    [[ -d "$FRONTEND_DIR/$prev_target" ]] || die "Previous release dir is missing: $prev_target"

    step "Rolling back frontend to $prev_target"
    # Swap current <-> previous so a second --rollback returns to where you were.
    [[ -n "$cur_target" ]] && ln -sfn "$cur_target" "$PREVIOUS_LINK"
    ln -sfn "$prev_target" "$CURRENT_LINK"
    echo "    Serving: current -> $prev_target"
    echo "    nginx serves the symlink directly; no reload needed."
    exit 0
fi

# Derive flags from scope so each step reads naturally (`if frontend:` not `if scope != backend:`)
case "$SCOPE" in
    full)     DO_FRONTEND=true;  DO_BACKEND=true  ;;
    frontend) DO_FRONTEND=true;  DO_BACKEND=false ;;
    backend)  DO_FRONTEND=false; DO_BACKEND=true  ;;
esac

if [[ "$INSTALL_SERVICE" == true && "$DO_BACKEND" == false ]]; then
    die "--install cannot be combined with --frontend-only (service is backend-only)."
fi

cd "$REPO_ROOT"

# ── pre-flight ──────────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    [[ -f .env ]] || die "Backend .env not found — copy .env.example and fill in your values."
    command -v cargo >/dev/null || die "cargo not found — install Rust first."
fi
if [[ "$DO_FRONTEND" == true ]]; then
    [[ -f frontend/.env ]] || die "frontend/.env not found — copy frontend/.env.example to frontend/.env."
    command -v bun >/dev/null || die "bun not found — install Bun first (https://bun.sh)."
    command -v rsync >/dev/null || die "rsync not found — needed to publish frontend releases atomically."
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

# ── build & publish frontend ─────────────────────────────────────────────────────
if [[ "$DO_FRONTEND" == true ]]; then
    step "Building frontend (Next.js)"
    (cd "$FRONTEND_DIR" && bun install && bun run build)
    echo "    Static output: $FRONTEND_DIR/out"

    # Release id: tag (if any) plus the short SHA so repeated deploys are distinct.
    ref="$(git rev-parse --short HEAD)"
    [[ -n "$TAG" ]] && ref="${TAG}-${ref}"
    release_dir="$RELEASES_DIR/$ref"

    step "Publishing release $ref"
    mkdir -p "$release_dir"
    # rsync the freshly-built output into the release dir; --delete keeps it a
    # faithful copy when re-deploying the same ref.
    rsync -a --delete "$FRONTEND_DIR/out/" "$release_dir/"

    # Record the outgoing release as `previous` before flipping (skip if unchanged).
    old_target="$(readlink "$CURRENT_LINK" 2>/dev/null || true)"
    if [[ -n "$old_target" && "$old_target" != "releases/$ref" ]]; then
        ln -sfn "$old_target" "$PREVIOUS_LINK"
    fi

    # Atomic flip: nginx starts serving the new release the instant this succeeds.
    ln -sfn "releases/$ref" "$CURRENT_LINK"
    echo "    Serving: current -> releases/$ref"

    # Prune old releases, always keeping the current and previous targets.
    keep_cur="$(basename "$(readlink "$CURRENT_LINK" 2>/dev/null || echo __none__)")"
    keep_prev="$(basename "$(readlink "$PREVIOUS_LINK" 2>/dev/null || echo __none__)")"
    kept=0
    # Newest-first so we retain the most recent KEEP_RELEASES.
    while IFS= read -r d; do
        [[ -z "$d" ]] && continue
        name="$(basename "$d")"
        if [[ "$name" == "$keep_cur" || "$name" == "$keep_prev" ]]; then
            continue
        fi
        kept=$((kept + 1))
        if (( kept > KEEP_RELEASES )); then
            rm -rf "$d"
            echo "    Pruned old release: $name"
        fi
    done < <(ls -1dt "$RELEASES_DIR"/*/ 2>/dev/null || true)
fi

# ── build backend ───────────────────────────────────────────────────────────────
if [[ "$DO_BACKEND" == true ]]; then
    step "Building release binary"
    cargo build --release --workspace
    echo "    Binary: $REPO_ROOT/target/release/$BINARY_NAME"
fi

# ── database migrations ──────────────────────────────────────────────────────────
# Apply pending migrations AFTER the binary builds and BEFORE the service
# restarts, taking a pg_dump backup first so a bad migration is recoverable
# (issue #101). A failing migration aborts here (set -e) — the service is NOT
# restarted onto a half-migrated schema; restore the backup and investigate.
#
# This is a no-op until the DB lands: skipped unless the fegod-migration crate
# exists *and* DATABASE_URL is set in .env. Migration policy (backward-compat,
# two-release destructive changes, restore steps): docs/migrations.md.
if [[ "$DO_BACKEND" == true && -f "$REPO_ROOT/crates/fegod-migration/Cargo.toml" ]]; then
    # Read DATABASE_URL from .env without sourcing it (the file has multiline
    # secrets that are unsafe to `source`). Commented lines start with '#' and
    # are ignored by the anchored match; strip optional surrounding quotes.
    db_url="$(sed -n 's/^[[:space:]]*DATABASE_URL=//p' .env 2>/dev/null | tail -n1)"
    db_url="${db_url%\"}"; db_url="${db_url#\"}"
    db_url="${db_url%\'}"; db_url="${db_url#\'}"

    if [[ -z "$db_url" ]]; then
        step "Skipping migrations — DATABASE_URL not set in .env"
    else
        step "Backing up database before migrating"
        if command -v pg_dump >/dev/null; then
            mkdir -p "$BACKUP_DIR"
            backup_file="$BACKUP_DIR/pre-migrate-$(date +%Y%m%d-%H%M%S).dump"
            if pg_dump --no-owner --format=custom "$db_url" -f "$backup_file" 2>/dev/null; then
                echo "    Backup: $backup_file"
                # Prune old backups, keeping the newest KEEP_BACKUPS.
                kept=0
                while IFS= read -r f; do
                    [[ -z "$f" ]] && continue
                    kept=$((kept + 1))
                    if (( kept > KEEP_BACKUPS )); then
                        rm -f "$f"
                        echo "    Pruned old backup: $(basename "$f")"
                    fi
                done < <(ls -1t "$BACKUP_DIR"/pre-migrate-*.dump 2>/dev/null || true)
            else
                echo "    WARNING: pg_dump failed (first deploy / empty database?) — continuing WITHOUT a backup."
                rm -f "$backup_file"
            fi
        else
            echo "    WARNING: pg_dump not found — install postgresql-client for pre-migration backups. Continuing WITHOUT a backup."
        fi

        step "Applying database migrations (migration up)"
        DATABASE_URL="$db_url" cargo run --release -q -p fegod-migration --bin migration -- up
        echo "    Migrations applied."
    fi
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
    echo "    Roll back with: ./scripts/deploy.sh --rollback"
    echo "    Reload nginx if cache headers changed: sudo systemctl reload nginx"
fi
