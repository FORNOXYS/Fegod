#!/usr/bin/env bash
# Fail if the Cargo workspace version and frontend/package.json version disagree.
#
# The backend (Cargo.toml [workspace.package].version) and the frontend
# (frontend/package.json .version) are bumped in lockstep on every release
# (see CONTRIBUTING.md). This guard stops the two from silently drifting apart.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Version from the [workspace.package] table in the root Cargo.toml. The awk
# scans only inside that table so it can't pick up a dependency's version.
cargo_version="$(
  awk '
    /^\[workspace\.package\]/ { in_section = 1; next }
    /^\[/                     { in_section = 0 }
    in_section && /^version[[:space:]]*=/ {
      gsub(/.*=[[:space:]]*"|".*/, ""); print; exit
    }
  ' "$repo_root/Cargo.toml"
)"

# Top-level "version" field from frontend/package.json.
pkg_version="$(
  grep -m1 '"version"' "$repo_root/frontend/package.json" \
    | sed -E 's/.*"version"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/'
)"

if [[ -z "$cargo_version" ]]; then
  echo "error: could not read version from [workspace.package] in Cargo.toml" >&2
  exit 1
fi
if [[ -z "$pkg_version" ]]; then
  echo "error: could not read version from frontend/package.json" >&2
  exit 1
fi

if [[ "$cargo_version" != "$pkg_version" ]]; then
  echo "error: version mismatch" >&2
  echo "  Cargo.toml   [workspace.package].version = $cargo_version" >&2
  echo "  package.json .version                    = $pkg_version" >&2
  echo "Bump both in lockstep. See CONTRIBUTING.md (release process)." >&2
  exit 1
fi

echo "✓ version lockstep OK: $cargo_version"
