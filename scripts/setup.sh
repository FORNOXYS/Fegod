#!/usr/bin/env bash
# One-time repo setup — run after cloning.
# Currently: points git at .githooks/ so the pre-commit hook activates for
# both backend and frontend contributors (no node toolchain required).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

git rev-parse --git-dir >/dev/null 2>&1 || {
    echo "ERROR: not inside a git repository." >&2
    exit 1
}

current=$(git config --local --get core.hooksPath || true)
if [[ "$current" != ".githooks" ]]; then
    git config --local core.hooksPath .githooks
    echo "==> core.hooksPath set to .githooks"
else
    echo "==> core.hooksPath already set to .githooks"
fi
