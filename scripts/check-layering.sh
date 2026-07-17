#!/usr/bin/env bash
# Enforce the workspace's layered dependency graph (Phase 8, issue #99).
#
# Every in-workspace crate has a ROLE, and dependencies may only point to a
# STRICTLY LOWER tier. This single rule encodes all of the documented layering
# invariants at once (see docs/crates.md):
#
#   BINARY (3)  fegod                       — may depend on anything below
#   ADAPTER(2)  fegod-http, fegod-discord   — may depend on DOMAIN + FOUNDATION,
#               fegod-migration               never on another ADAPTER or the BINARY
#   DOMAIN (1)  fegod-notify, fegod-player  — may depend on FOUNDATION only
#               fegod-db                      (light, shareable domain crates)
#   FOUNDATION(0) fegod-core                 — no in-workspace deps at all
#
# "strictly lower tier" gives us, for free:
#   • fegod-http must not depend on fegod-discord (ADAPTER→ADAPTER)  — issue #87
#   • no leaf crate may depend on an adapter (would be an upward edge)
#   • nothing may depend on the binary
#
# It also FAILS on any fegod-* crate missing from role_of() below — so a new
# crate cannot silently land outside the layering rules (issue #102). When you
# add a crate, classify it here (fegod-db / fegod-migration are pre-registered
# for the incoming feat/db-and-oauth branch and stay dormant until they exist).
#
# Data source is `cargo metadata` (authoritative JSON), not scraped `cargo tree`
# text. Run from anywhere; needs `cargo` + `jq`.
set -euo pipefail

command -v cargo >/dev/null || { echo "check-layering: cargo not found" >&2; exit 2; }
command -v jq    >/dev/null || { echo "check-layering: jq not found"    >&2; exit 2; }

# ── role → tier rank (higher = closer to the binary) ────────────────────────────
role_of() {
  case "$1" in
    fegod-core)                             echo FOUNDATION ;;
    fegod-notify|fegod-player|fegod-db)     echo DOMAIN ;;
    fegod-http|fegod-discord|fegod-migration) echo ADAPTER ;;
    fegod)                                  echo BINARY ;;
    *)                                      echo UNKNOWN ;;
  esac
}
rank_of() {
  case "$(role_of "$1")" in
    FOUNDATION) echo 0 ;;
    DOMAIN)     echo 1 ;;
    ADAPTER)    echo 2 ;;
    BINARY)     echo 3 ;;
    *)          echo -1 ;;
  esac
}

meta="$(cargo metadata --format-version 1 --no-deps)"

# All in-workspace crate names (with --no-deps, .packages is exactly the members).
crates="$(printf '%s' "$meta" | jq -r '.packages[].name | select(startswith("fegod"))')"

# In-workspace edges as "crate<TAB>dependency", one per line.
edges="$(printf '%s' "$meta" | jq -r '
  .packages[] as $p
  | $p.dependencies[]?
  | select(.name | startswith("fegod"))
  | "\($p.name)\t\(.name)"')"

errors=0

# 1) Every crate must be classified — an unclassified crate escapes the rules.
while IFS= read -r c; do
  [ -z "$c" ] && continue
  if [ "$(role_of "$c")" = "UNKNOWN" ]; then
    echo "::error::unclassified crate '$c' — add it to role_of() in scripts/check-layering.sh (see docs/crates.md 'Adding a new crate')"
    errors=$((errors + 1))
  fi
done <<EOF
$crates
EOF

# 2) Every in-workspace edge must point to a strictly lower tier.
while IFS="$(printf '\t')" read -r from to; do
  [ -z "${from:-}" ] && continue
  fr="$(rank_of "$from")"; tr="$(rank_of "$to")"
  # Skip pairs involving an unclassified crate — already reported in step 1.
  { [ "$fr" -lt 0 ] || [ "$tr" -lt 0 ]; } && continue
  if [ "$tr" -ge "$fr" ]; then
    echo "::error::illegal dependency $from ($(role_of "$from")) → $to ($(role_of "$to")): edges must point to a strictly lower tier (see docs/crates.md 'Layering rules')"
    errors=$((errors + 1))
  fi
done <<EOF
$edges
EOF

if [ "$errors" -ne 0 ]; then
  echo "check-layering: $errors layering violation(s) found." >&2
  exit 1
fi

echo "check-layering: OK — $(printf '%s' "$crates" | grep -c .) crates, dependency graph is properly layered."
