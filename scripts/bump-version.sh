#!/usr/bin/env bash
# Bump the release version in Cargo.toml, frontend/package.json AND
# frontend/openapi.json in lockstep.
#
# The backend ([workspace.package].version), the frontend
# (frontend/package.json .version), and the committed OpenAPI spec
# (frontend/openapi.json .info.version — generated from CARGO_PKG_VERSION)
# move together on every release (see CONTRIBUTING.md). Editing them by hand
# is easy to get half-right; this script rewrites all three in the exact spots
# check-version-lockstep.sh reads, refreshes Cargo.lock, and optionally makes
# the release commit + tag.
#
# Usage (run from anywhere):
#   ./scripts/bump-version.sh 5.2.0          — set an explicit version
#   ./scripts/bump-version.sh patch          — 5.1.2 -> 5.1.3
#   ./scripts/bump-version.sh minor          — 5.1.2 -> 5.2.0
#   ./scripts/bump-version.sh major          — 5.1.2 -> 6.0.0
#   ./scripts/bump-version.sh minor --commit — also: git commit the bump
#   ./scripts/bump-version.sh minor --commit --tag  — also: git tag vX.Y.Z
#   ./scripts/bump-version.sh minor --tag --push    — commit, tag, push both
#   ./scripts/bump-version.sh minor --pr            — full release via a GitHub PR (branch, bump, PR, squash-merge, tag, push)
#
# Flags:
#   --commit   stage Cargo.toml Cargo.lock frontend/package.json
#              frontend/openapi.json and commit "chore: bump version to X.Y.Z"
#   --tag      create annotated tag vX.Y.Z (implies --commit)
#   --push     push the commit (current branch) and, if tagged, the tag
#              (implies --commit)
#   --pr       run the whole release through GitHub (needs `gh`): create a
#              chore/release-vX.Y.Z branch, commit the bump, push it, open a PR
#              against the current branch, squash-merge it (--admin), then tag
#              vX.Y.Z on the merged base branch and push the tag. Run from a
#              clean `main`. Standalone — ignores --commit/--tag/--push.
#   --no-check skip `cargo check` (leaves Cargo.lock stale — not for releases)
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo_toml="$repo_root/Cargo.toml"
pkg_json="$repo_root/frontend/package.json"
openapi_json="$repo_root/frontend/openapi.json"

do_commit=false
do_tag=false
do_push=false
do_pr=false
run_check=true
bump_arg=""

for arg in "$@"; do
  case "$arg" in
    --commit)   do_commit=true ;;
    --tag)      do_tag=true; do_commit=true ;;
    --push)     do_push=true; do_commit=true ;;
    --pr)       do_pr=true ;;
    --no-check) run_check=false ;;
    -h|--help)
      sed -n '2,34p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    -*)
      echo "error: unknown flag: $arg" >&2
      exit 1
      ;;
    *)
      if [[ -n "$bump_arg" ]]; then
        echo "error: unexpected extra argument: $arg" >&2
        exit 1
      fi
      bump_arg="$arg"
      ;;
  esac
done

if [[ -z "$bump_arg" ]]; then
  echo "error: missing version argument (X.Y.Z | major | minor | patch)" >&2
  echo "run '${BASH_SOURCE[0]} --help' for usage." >&2
  exit 1
fi

# Current version from the [workspace.package] table (same scan as the
# lockstep guard, so we read exactly what it validates).
current="$(
  awk '
    /^\[workspace\.package\]/ { in_section = 1; next }
    /^\[/                     { in_section = 0 }
    in_section && /^version[[:space:]]*=/ {
      gsub(/.*=[[:space:]]*"|".*/, ""); print; exit
    }
  ' "$cargo_toml"
)"

if [[ ! "$current" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "error: could not read a valid X.Y.Z version from [workspace.package] in Cargo.toml (got '${current:-<empty>}')" >&2
  exit 1
fi

# Resolve the target version: explicit X.Y.Z, or a semver bump keyword.
case "$bump_arg" in
  major|minor|patch)
    IFS='.' read -r cur_major cur_minor cur_patch <<<"$current"
    case "$bump_arg" in
      major) new_version="$((cur_major + 1)).0.0" ;;
      minor) new_version="${cur_major}.$((cur_minor + 1)).0" ;;
      patch) new_version="${cur_major}.${cur_minor}.$((cur_patch + 1))" ;;
    esac
    ;;
  *)
    new_version="$bump_arg"
    ;;
esac

if [[ ! "$new_version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "error: target version must be X.Y.Z (got '$new_version')" >&2
  exit 1
fi

if [[ "$new_version" == "$current" ]]; then
  echo "error: version is already $current — nothing to bump" >&2
  exit 1
fi

# --pr drives the entire release through GitHub, so check the tooling and repo
# state up front — before touching any files — and fail fast if unmet.
if $do_pr; then
  command -v gh >/dev/null 2>&1 || {
    echo "error: --pr requires the GitHub CLI (gh) on PATH" >&2
    exit 1
  }
  if ! gh auth status >/dev/null 2>&1; then
    echo "error: --pr needs an authenticated gh (run 'gh auth login')" >&2
    exit 1
  fi
  if [[ -n "$(cd "$repo_root" && git status --porcelain)" ]]; then
    echo "error: --pr needs a clean working tree — commit or stash first" >&2
    exit 1
  fi
  if git -C "$repo_root" show-ref --tags --verify --quiet "refs/tags/v$new_version" \
     || git -C "$repo_root" ls-remote --exit-code --tags origin "refs/tags/v$new_version" >/dev/null 2>&1; then
    echo "error: tag v$new_version already exists — is this version already released?" >&2
    exit 1
  fi
fi

# --- Rewrite Cargo.toml: only the version line inside [workspace.package]. ---
awk -v new="$new_version" '
  /^\[workspace\.package\]/ { in_section = 1; print; next }
  /^\[/                     { in_section = 0 }
  in_section && /^version[[:space:]]*=/ {
    print "version = \"" new "\""; next
  }
  { print }
' "$cargo_toml" >"$cargo_toml.tmp"
mv "$cargo_toml.tmp" "$cargo_toml"

# --- Rewrite frontend/package.json: only the first top-level "version". ---
awk -v new="$new_version" '
  !done && /"version"[[:space:]]*:/ {
    sub(/"version"[[:space:]]*:[[:space:]]*"[^"]*"/, "\"version\": \"" new "\"")
    done = 1
  }
  { print }
' "$pkg_json" >"$pkg_json.tmp"
mv "$pkg_json.tmp" "$pkg_json"

# --- Rewrite frontend/openapi.json: only info.version (the first string-valued
# "version" key — HealthResponse's "version" maps to an object, so it can't
# match). The spec is generated from CARGO_PKG_VERSION, so this textual edit
# produces exactly what `cargo run -p fegod-http --example openapi` would;
# CI regenerates and diffs the spec, catching any real drift. ---
awk -v new="$new_version" '
  !done && /"version"[[:space:]]*:[[:space:]]*"/ {
    sub(/"version"[[:space:]]*:[[:space:]]*"[^"]*"/, "\"version\": \"" new "\"")
    done = 1
  }
  { print }
' "$openapi_json" >"$openapi_json.tmp"
mv "$openapi_json.tmp" "$openapi_json"

echo "bumped $current -> $new_version"
echo "  Cargo.toml   [workspace.package].version"
echo "  frontend/package.json .version"
echo "  frontend/openapi.json .info.version"

# Refresh Cargo.lock so the bump lands in the same commit (matches the
# documented release flow: cargo check updates the lockfile).
if $run_check; then
  echo "running cargo check to update Cargo.lock ..."
  (cd "$repo_root" && cargo check --quiet)
fi

# Sanity: the two files must now agree.
"$repo_root/scripts/check-version-lockstep.sh"

if $do_pr; then
  # Full release through GitHub. The version files are already rewritten in the
  # working tree above; carry them onto a release branch, open + squash-merge a
  # PR, then tag the merged base branch.
  cd "$repo_root"
  base_branch="$(git rev-parse --abbrev-ref HEAD)"
  release_branch="chore/release-v$new_version"

  # Idempotent re-runs: clear any leftover release branch (and its PR) from a
  # previous aborted attempt. Safe — the branch is ephemeral and, per the tag
  # guard above, v$new_version is not released yet.
  git fetch origin --quiet
  if git ls-remote --exit-code --heads origin "$release_branch" >/dev/null 2>&1; then
    echo "cleaning up leftover $release_branch from a previous run"
    gh pr close "$release_branch" --delete-branch >/dev/null 2>&1 \
      || git push origin --delete "$release_branch" >/dev/null 2>&1 || true
  fi
  if git show-ref --verify --quiet "refs/heads/$release_branch"; then
    git branch -D "$release_branch" >/dev/null
  fi

  echo "opening release PR: $release_branch -> $base_branch"
  git switch -c "$release_branch"
  git add Cargo.toml Cargo.lock frontend/package.json frontend/openapi.json
  git commit -m "chore: bump version to $new_version"
  git push -u origin "$release_branch"

  pr_body="$(cat <<EOF
Automated release bump to \`$new_version\`, opened by \`scripts/bump-version.sh --pr\`.

Bumps \`Cargo.toml\` + \`Cargo.lock\`, \`frontend/package.json\`, and \`frontend/openapi.json\` in lockstep. Squash-merged, then tagged \`v$new_version\`.
EOF
)"
  gh pr create \
    --base "$base_branch" \
    --head "$release_branch" \
    --title "chore: bump version to $new_version" \
    --body "$pr_body"

  # Move off the release branch so --delete-branch can remove it, then merge.
  git switch "$base_branch"
  gh pr merge "$release_branch" --squash --delete-branch --admin
  echo "merged PR into $base_branch"

  # Fast-forward local base to the merged commit and tag it there.
  git fetch origin "$base_branch"
  git merge --ff-only "origin/$base_branch"
  git tag -a "v$new_version" -m "v$new_version"
  git push origin "v$new_version"
  echo "released: v$new_version tagged on $base_branch and pushed"

elif $do_commit; then
  cd "$repo_root"
  git add Cargo.toml Cargo.lock frontend/package.json frontend/openapi.json
  git commit -m "chore: bump version to $new_version"
  echo "committed: chore: bump version to $new_version"
  if $do_tag; then
    git tag -a "v$new_version" -m "v$new_version"
    echo "tagged: v$new_version"
  fi
  if $do_push; then
    branch="$(git rev-parse --abbrev-ref HEAD)"
    git push origin "$branch"
    echo "pushed: $branch"
    if $do_tag; then
      git push origin "v$new_version"
      echo "pushed: v$new_version"
    fi
  elif $do_tag; then
    echo "push with: git push origin HEAD && git push origin v$new_version"
  fi
else
  echo
  echo "next: review the diff, then commit (or re-run with --commit [--tag] [--push]):"
  echo "  git add Cargo.toml Cargo.lock frontend/package.json frontend/openapi.json"
  echo "  git commit -m \"chore: bump version to $new_version\""
fi
