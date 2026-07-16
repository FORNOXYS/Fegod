#!/usr/bin/env bash
# Fail if the Cargo workspace version, frontend/package.json version, and
# frontend/openapi.json info.version disagree.
#
# The backend (Cargo.toml [workspace.package].version), the frontend
# (frontend/package.json .version), and the committed OpenAPI spec
# (frontend/openapi.json .info.version — generated from CARGO_PKG_VERSION) are
# bumped in lockstep on every release (see CONTRIBUTING.md). This guard stops
# them from silently drifting apart.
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

# info.version from frontend/openapi.json — the first string-valued "version"
# key in the file (the only other "version" key, in HealthResponse, maps to an
# object and can't match the quoted-value pattern).
openapi_version="$(
  grep -m1 -E '"version"[[:space:]]*:[[:space:]]*"' "$repo_root/frontend/openapi.json" \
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
if [[ -z "$openapi_version" ]]; then
  echo "error: could not read info.version from frontend/openapi.json" >&2
  exit 1
fi

if [[ "$cargo_version" != "$pkg_version" || "$cargo_version" != "$openapi_version" ]]; then
  echo "error: version mismatch" >&2
  echo "  Cargo.toml   [workspace.package].version = $cargo_version" >&2
  echo "  package.json .version                    = $pkg_version" >&2
  echo "  openapi.json .info.version               = $openapi_version" >&2
  echo "Bump all three in lockstep. See CONTRIBUTING.md (release process)." >&2
  exit 1
fi

echo "✓ version lockstep OK: $cargo_version"
