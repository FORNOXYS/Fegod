# Release via Actions button + auto-tag on merge

> **Status:** proposal / simulation of a team release flow. Alternative to the
> release-please sketch (PR #134) — pick one, not both. This one keeps the
> version bump a **deliberate, one-click** action instead of a bot that always
> has a PR open.

## The flow

```
 Actions ▸ "Prepare release" ▸ Run ▸ pick patch/minor/major
              │
              ▼
   prepare-release.yml  →  runs scripts/bump-version.sh on a
                           chore/release-vX.Y.Z branch  →  opens a PR
              │
              ▼
   review + merge the PR   (normal review — a human decides)
              │
              ▼
   tag-on-merge.yml  →  sees the new version on main  →  creates tag
                        vX.Y.Z + GitHub Release  (idempotent)
              │
              ▼
   deploy.yml  (on: release: [published], or manual workflow_dispatch)
```

- **You** click the button and choose the bump level. Everything else is wired.
- **The bump PR** is a normal PR — reviewable, revertible, and it merges like
  any other change. That's the deliberate gate.
- **The tag is automatic** — `tag-on-merge.yml` runs on every push to `main`,
  reads `[workspace.package] version`, and tags it *only if that tag doesn't
  already exist*. So it tags the release-PR merge, ignores every other push, and
  also covers a manual `bump-version.sh` bump if you ever skip the button.

## Why it reuses `bump-version.sh`

The button doesn't reimplement the bump — it calls your existing script, which
rewrites `Cargo.toml` + `Cargo.lock`, `frontend/package.json`, and
`frontend/openapi.json` in lockstep and is what `check-version-lockstep.sh`
validates. One source of truth; no drift between local and CI.

## Two token gotchas (both default to the safe/manual choice)

GitHub deliberately stops the default `GITHUB_TOKEN` from triggering more
workflows (prevents infinite loops). Two consequences, both documented inline in
the workflows:

1. **CI on the release PR** — a PR opened by the button (via `GITHUB_TOKEN`)
   won't run `ci.yml`. The bump diff is mechanical, so this is usually fine. For
   full CI on the release PR, use a PAT/App token (`RELEASE_BOT_TOKEN`).
2. **Auto-deploy** — the Release created by `tag-on-merge.yml` (via
   `GITHUB_TOKEN`) won't trigger `deploy.yml`. Default: deploy manually via
   *Actions ▸ Deploy on Release ▸ Run* with the new tag (the `production`
   environment can also require an approver). For auto-deploy, use the same
   `RELEASE_BOT_TOKEN`.

To enable either, create a fine-grained PAT or GitHub App token with
`contents: write` (+ `pull-requests: write` for #1), store it as the secret
`RELEASE_BOT_TOKEN`, and swap the marked `token:` / `GH_TOKEN:` lines.

## vs. release-please (PR #134)

| | Button + auto-tag (this) | release-please (#134) |
| --- | --- | --- |
| Trigger a release | Click a button, pick level | Nothing — bot keeps a PR open |
| Who picks the version | You (patch/minor/major) | Derived from commit types |
| Changelog | GitHub auto-generated release notes | Curated `CHANGELOG.md` in the PR |
| Bump logic | Your `bump-version.sh` | release-please's file updaters |
| Feel | Manual, explicit, one click | Fully automatic |

Both end at the same place: a `vX.Y.Z` tag + published Release that `deploy.yml`
consumes. Choose the button if you want a human to consciously say "release now
and this is the level"; choose release-please if you'd rather never think about
it.

## Files

- `.github/workflows/prepare-release.yml` — the button (`workflow_dispatch`)
- `.github/workflows/tag-on-merge.yml` — auto-tag on push to `main`
