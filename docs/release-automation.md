# Release automation (release-please) — team flow

> **Status:** proposal / simulation of a multi-contributor release flow. This
> layers on top of the trunk-based flow in [CONTRIBUTING.md](../CONTRIBUTING.md);
> it does not change how features are merged, only how releases are cut.

## Why

Today one person hand-runs `./scripts/bump-version.sh` and pushes the bump
commit + tag directly to `main`. That is fine for a solo maintainer. With more
than one contributor, the questions become: *who* cuts the release, *when*, and
*what changed since the last one?* release-please answers all three from the
commit history, so nobody hand-picks a version number or writes a changelog.

## The flow

```
 feature PRs (conventional commits)        ← devs, reviewed, squash-merged to main
              │
              ▼
   push to main  ──►  release-please  ──►  opens / updates a standing
                                           "chore: release X.Y.Z" PR
              │                            (bumps 3 files + CHANGELOG.md)
              ▼
   merge the release PR  ──►  tag vX.Y.Z  +  published GitHub Release
              │
              ▼
   deploy.yml  (on: release: [published], or manual workflow_dispatch)
```

1. **Contributors** open normal PRs with [Conventional Commit](https://www.conventionalcommits.org/)
   titles (`feat:`, `fix:`, `chore:`, …). The squash-merge subject is what
   release-please reads — the repo already uses this convention.
2. On each push to `main`, **release-please** recomputes the next version
   (`feat` → minor, `fix` → patch, `!`/`BREAKING CHANGE` → major) and keeps a
   single open **release PR** up to date. No release PR appears if nothing
   release-worthy landed.
3. That release PR bumps all three version files **in lockstep** — the same
   invariant `bump-version.sh` enforces — and regenerates `CHANGELOG.md`:
   | File | Field | Updater |
   | --- | --- | --- |
   | `Cargo.toml` | `[workspace.package] version` | `rust` |
   | `Cargo.lock` | workspace members | `rust` |
   | `frontend/package.json` | `$.version` | `json` extra-file |
   | `frontend/openapi.json` | `$.info.version` | `json` extra-file |
4. **Merging** the release PR is the single deliberate "ship it" action. It
   creates the `vX.Y.Z` tag and a published GitHub Release.
5. **Deploy** — the published Release is the exact trigger `deploy.yml` already
   declares. See the token note below for whether it fires automatically.

## Deploy trigger — one gotcha

A Release published with the default `GITHUB_TOKEN` does **not** trigger other
workflows (GitHub blocks recursive workflow runs), so `deploy.yml` won't fire on
its own. Two options:

- **Manual (default in this sketch):** after the release PR merges, run
  *Actions ▸ Deploy on Release ▸ Run workflow* and enter the new tag. Keeps a
  human gate — and `deploy.yml`'s `environment: production` can require an
  approver on top.
- **Fully automatic:** give release-please a PAT or GitHub App token
  (`contents: write` + `pull-requests: write`) as `RELEASE_PLEASE_TOKEN` and
  swap the `token:` line in `release-please.yml`. Its Release then triggers
  `deploy.yml` directly.

## What changes for `bump-version.sh`

It stays. release-please owns the *routine* release path, but the script is
still the right tool for a manual/emergency bump, or if you ever want to cut a
release without the bot. Both touch the same three files the same way, so they
can't drift.

## Files

- `.github/release-please-config.json` — release type + the two JSON extra-files
- `.github/.release-please-manifest.json` — current version anchor (`5.6.0`)
- `.github/workflows/release-please.yml` — runs on push to `main`

## First-run note

The manifest is anchored at `5.6.0` and `v5.6.0` is already tagged, so the first
release PR's changelog contains only commits landed *after* this is merged — no
retroactive backfill of past history.
