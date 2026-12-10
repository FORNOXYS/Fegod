# Contributing to Fegod

Thank you for your interest in contributing. This guide covers the development workflow, branch strategy, commit conventions, and code standards.

## Table of Contents

- [Contributing to Fegod](#contributing-to-fegod)
  - [Table of Contents](#table-of-contents)
  - [Getting Started](#getting-started)
  - [Development Workflow](#development-workflow)
  - [Version Control Flow](#version-control-flow)
    - [Branches](#branches)
    - [Release Process](#release-process)
    - [Versioning](#versioning)
  - [Branch Naming](#branch-naming)
  - [Commit Conventions](#commit-conventions)
  - [Pull Requests](#pull-requests)
  - [Issue Triage \& Priority](#issue-triage--priority)
  - [Code Standards](#code-standards)
  - [Adding Features](#adding-features)
    - [New slash command](#new-slash-command)
    - [New status provider](#new-status-provider)
    - [New workspace crate](#new-workspace-crate)
  - [Questions](#questions)

---

## Getting Started

**Prerequisites:** Rust (pinned via `rust-toolchain.toml`), [Bun](https://bun.sh) (pinned via `packageManager`), a Discord bot token, and a Discord webhook URL.

```bash
git clone https://github.com/FORNOXYS/Fegod.git
cd Fegod

# Activate pre-commit hooks (required) — points git at .githooks/
./scripts/setup.sh

# Frontend deps (required only if you'll touch the UI)
cd frontend && bun install && cd ..

# Configure environment (backend .env is required; frontend/.env is required for frontend builds)
cp .env.example .env
cp frontend/.env.example frontend/.env
# Edit .env with your tokens
```

**Verify your setup:**

```bash
cargo check                                            # fast type-check
cargo fmt --all                                        # format code
cargo clippy --workspace --all-targets -- -D warnings  # lint (what the hook and CI run)
cargo build                                            # full build
```

---

## Development Workflow

1. **Fork** the repository (external contributors) or create a branch (team members).
2. **Branch** off `main` using the naming convention below.
3. **Develop** — run `cargo check` frequently for fast feedback.
4. **Commit** using conventional commit messages.
5. **Push** and open a pull request against `main`. **Every change reaches `main` through a PR — never push (or tag) directly to `main`.** This includes release version bumps, which go through the `--pr` flow below.
6. **Pass CI** — GitHub Actions runs `cargo fmt --check`, `cargo clippy -D warnings`, and a workspace build for backend changes, plus ESLint, `tsc --noEmit`, and `next build` for frontend changes. The hooks run the same checks locally — `.githooks/pre-commit` does the fast ones (fmt/lint/typecheck), and `.githooks/pre-push` runs the slower `cargo clippy` gate — so a clean push usually means green CI.
7. **Merge** after at least one approval.

---

## Version Control Flow

This repo uses a **trunk-based flow** — all work lands in `main` **through a PR** (nothing is pushed to `main` directly), and production releases are cut with a version-bump PR that is tagged (`vX.Y.Z`) once merged.

```mermaid
gitGraph
    commit
    branch feat-name
    commit
    checkout main
    merge feat-name tag: "PR"
    commit tag: "vX.Y.Z"
    branch fix-name
    commit
    checkout main
    merge fix-name tag: "PR"
```

Short-lived `feat/`, `fix/`, `docs/`, … branches each open a PR into `main`; releases
ride a `chore/release-vX.Y.Z` PR (opened by `bump-version.sh --pr`) that is tagged
(`vX.Y.Z`) on its merged commit. Either way, `main` only ever moves via a merged PR.

### Branches

| Branch            | Purpose                                | Merges into |
| ----------------- | -------------------------------------- | ----------- |
| `main`            | Stable, deployable code                | —           |
| `feat/<name>`     | New features                           | `main`      |
| `fix/<name>`      | Bug fixes                              | `main`      |
| `docs/<name>`     | Documentation changes                  | `main`      |
| `refactor/<name>` | Code refactors with no behavior change | `main`      |
| `chore/<name>`    | Build, deps, CI, version bumps         | `main`      |

### Release Process

1. All changes land in `main` via PRs — **including the release version bump.** Never push or tag `main` by hand.
2. When ready to release, run the script from a clean `main`. It bumps the version in `Cargo.toml`, `frontend/package.json` **and** `frontend/openapi.json` (kept in lockstep), refreshes `Cargo.lock`, verifies lockstep, then drives the whole release through GitHub:
   ```bash
   ./scripts/bump-version.sh minor --pr    # branch → bump → open PR → squash-merge → tag vX.Y.Z → push tag (needs gh)
   ```
   Accepts an explicit `X.Y.Z` or a `major`/`minor`/`patch` keyword. `--pr` opens a
   `chore/release-vX.Y.Z` branch, commits the bump, opens a PR against `main`,
   squash-merges it with `--admin`, then tags the merged commit and pushes the tag
   — so the bump goes through review/CI and `main` only advances via the merged PR.
3. To stage the bump without releasing, run the script with **no release flags** —
   it edits the three files and prints the git commands, so you can review, commit
   on a branch, and open the PR yourself. What the script does under the hood:
   ```bash
   # Edit Cargo.toml:            [workspace.package] version = "X.Y.Z"
   # Edit frontend/package.json: "version": "X.Y.Z"
   cargo check  # updates Cargo.lock
   cargo run -p fegod-http --example openapi > frontend/openapi.json  # spec picks up the new version
   git switch -c chore/release-vX.Y.Z
   git add Cargo.toml Cargo.lock frontend/package.json frontend/openapi.json
   git commit -m "chore: bump version to X.Y.Z"
   git push -u origin chore/release-vX.Y.Z      # then open a PR — never push straight to main
   # after the PR merges, tag the merged commit:  git tag vX.Y.Z && git push origin vX.Y.Z
   ```
4. Deploy the tag using `./scripts/deploy.sh vX.Y.Z`.

### Versioning

This project follows [Semantic Versioning](https://semver.org/):

| Increment           | When                            |
| ------------------- | ------------------------------- |
| **MAJOR** (`X.0.0`) | Breaking API or behavior change |
| **MINOR** (`0.Y.0`) | New backward-compatible feature |
| **PATCH** (`0.0.Z`) | Bug fix, docs, dependency bump  |

The workspace version in `Cargo.toml` (`[workspace.package] version`) is the runtime source of truth: the backend serves it from `/api/health` (via `CARGO_PKG_VERSION`), and the home page displays that live value. `frontend/package.json` is private (never published to npm) and `frontend/openapi.json`'s `info.version` is generated from `CARGO_PKG_VERSION`, but both are bumped in lockstep with `Cargo.toml` in the same release commit — if you bump one, bump the others.

---

## Branch Naming

Use lowercase kebab-case with a category prefix:

```
feat/webhook-retry-logic
fix/embed-color-resolved
docs/contribute-guide
refactor/provider-module-split
chore/bump-poise-0-7
```

Keep names short and descriptive. Avoid generic names like `fix/bug` or `feat/update`.

---

## Commit Conventions

This repo uses [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>: <short imperative summary>
```

**Types:**

| Type       | Use for                                  |
| ---------- | ---------------------------------------- |
| `feat`     | New feature or slash command             |
| `fix`      | Bug fix                                  |
| `chore`    | Build, deps, version bump, CI            |
| `docs`     | Documentation only                       |
| `refactor` | Code change with no behavior change      |
| `style`    | Formatting, whitespace (no logic change) |
| `test`     | Adding or updating tests                 |

**Examples:**

```
feat: add /help slash command
fix: correct embed color for partial-outage status
chore: bump version to 2.1.0 for release
docs: add CONTRIBUTE.md with version control flow
refactor: extract embed builder into discord module
```

Rules:

- Use the **imperative mood** ("add", not "added" or "adds")
- Keep the subject line under **72 characters**
- No period at the end of the subject line
- Reference related issues in the body if applicable: `Closes #42`

---

## Pull Requests

- Open PRs against `main` — this is the **only** way changes reach `main`; direct pushes are not allowed.
- Title should follow the same conventional commit format.
- Keep PRs **focused** — one feature or fix per PR. Split unrelated changes.
- Fill in what changed and why; CI must pass before merge.
- Squash-merge is preferred for feature branches to keep `main` history clean.

**PR title examples:**

```
feat: add Statuspage component color theming
fix: handle missing incident_updates gracefully
chore: upgrade axum to 0.8
```

---

## Issue Triage & Priority

Triage uses GitHub's **native issue fields**, not labels: every open issue gets a
**Type** (`Bug` / `Feature` / `Task`) and a **Priority** (`Urgent` / `High` /
`Medium` / `Low`). Both fields surface automatically as columns in the
[Fegod project](https://github.com/orgs/FORNOXYS/projects/1) — do **not**
recreate them as labels or custom project fields.

### Type

| Type | Use for |
| --- | --- |
| `Bug` | Something that worked (or should work) is broken for users. |
| `Feature` | A request, idea, or new functionality. |
| `Task` | Process, tooling, tracking/umbrella issues, docs, housekeeping. |

### Priority

Priority answers a single question — *"if we could only work on one thing next,
does this move up or down?"* — and is judged on two axes:

- **Impact** — who is affected and how badly? A broken core feature for end users
  outranks an internal tooling gap; anything risking **data loss or a security
  hole** outranks everything.
- **Urgency** — does waiting make it worse? Bugs rot trust while they sit;
  a nice-to-have costs nothing to defer.

| Priority | Meaning | Rule of thumb |
| --- | --- | --- |
| `Urgent` | Drop everything | A core feature is broken for users, data is at risk, or there's a security hole. Fix lands before any planned work continues. |
| `High` | Current milestone / critical path | User-facing bugs on secondary surfaces, and work that **blocks** other planned work (e.g. a PR in review that several issues wait on). Target: this release cycle. |
| `Medium` | Should do soon | Clear value, but nothing breaks if it waits one or two cycles — observability, automation with real leverage, hardening follow-ups. |
| `Low` | Backlog | Nice-to-haves, optional polish, and **net-new feature verticals** that must queue behind bugs and hardening. Also housekeeping (e.g. tracking issues that are effectively done and just need closing). |

### How to judge a new issue

Walk down this list; the first match wins:

1. **Does it break a core user-facing feature, lose data, or open a security hole?** → `Urgent`.
   (For Fegod, "core" = the Discord bot's music playback and the webhook forwarders.)
2. **Is it a user-facing bug on a secondary surface** (web UI, docs page, a single command edge case) **or does it block other planned work?** → `High`.
3. **Does it make operating or developing the project meaningfully better** (error tracking, backups, CI leverage) **without users noticing its absence today?** → `Medium`.
4. **Everything else** — new feature ideas, optional process polish, deferred verticals → `Low`.

Tie-breakers and conventions:

- **Bugs outrank features** at the same impact level — platform/feature work must
  not bury user-reported breakage (see the ordering in roadmap issues).
- **Effort is not priority.** A five-minute fix for a `Low` stays `Low`; batch it
  opportunistically. Conversely a hard `Urgent` is still `Urgent`.
- **Tracking/umbrella issues** are `Task`s and inherit the priority of their most
  urgent unfinished child; once the children ship, drop them to `Low` until
  they're closed.
- **Re-triage is normal.** Priorities shift when circumstances do (e.g. Sentry
  jumps in value once real users can log in). Adjust the field, don't debate the
  history.
- **Pull requests can't carry these fields** — GitHub's Type/Priority fields are
  issue-only, so PR rows in the project show blank Priority. A PR's effective
  priority is that of the highest-priority issue it closes.
- Issues filed via `/report bug` / `/report feature` arrive untriaged — whoever
  triages them sets both fields using the rules above.

---

## Code Standards

The hooks enforce these automatically (fmt on commit, clippy on push), but you can run them locally any time:

```bash
cargo fmt --all                                        # format (required)
cargo clippy --workspace --all-targets -- -D warnings  # lint (zero warnings allowed)
cargo build --release                                  # confirm release build passes

# Frontend (only if you touched frontend/):
cd frontend && bun run lint && bun run typecheck
```

Additional guidelines:

- No `#[allow(clippy::...)]` suppressions without a comment explaining why.
- No `unwrap()` in production paths — use `?` or handle the error explicitly.
- Keep modules focused. New slash commands go in `crates/fegod-discord/src/bot/commands/`, new status providers in `crates/fegod-http/src/webhook/`.
- The Rust binary serves no HTML or static assets — it is a pure API + webhook server. All static assets live under `frontend/public/` and are served by Next.js (dev) / nginx (prod).
- **Frontend API requests MUST live in `frontend/src/services/`.** Add endpoints to `services/endpoints/<feature>-endpoints.ts` via `api.injectEndpoints({ ... })` on the shared RTK Query base in `services/api.ts`, then consume the generated hooks (e.g. `useGetHealthQuery`) from components/pages. Do not call `fetch` / `axios` directly inside a component, page, hook, or `lib/` helper — every backend call goes through the services layer so caching, tags, credentials, and `NEXT_PUBLIC_BACKEND_URL` stay centralized.

---

## Adding Features

### New slash command

See the [CLAUDE.md](CLAUDE.md#adding-a-new-slash-command) quick-reference. In short:

1. Create `crates/fegod-discord/src/bot/commands/<name>/` with `mod.rs` (the `#[poise::command]`) and `handler.rs` (the body).
2. Import `use crate::bot::{check_channel, Context, Error};`.
3. Register in `crates/fegod-discord/src/bot/commands/mod.rs`: `mod <name>;`, `pub use <name>::<name>;`, and add `<name>()` to the `vec!` in `all()`.

### New status provider

See the [CLAUDE.md](CLAUDE.md#adding-a-new-status-provider) quick-reference. In short:

1. Create `crates/fegod-http/src/webhook/<name>/` with four files: `dto.rs`, `handler.rs`, `mod.rs`, `router.rs` — following the `claude/` or `github/` module as a template.
2. `mod.rs` re-exports `routes` and `ApiDoc` from `router.rs`.
3. Register in `crates/fegod-http/src/webhook/mod.rs` (`mod <name>;`) and merge it in `crates/fegod-http/src/webhook/router.rs` (`routes()` + `api_doc()`).

### New workspace crate

Only add a crate when code is **shared by ≥2 crates** or **carries a heavy dependency**
you don't want everywhere — otherwise it belongs in an existing crate. See
[docs/crates.md → Adding a new crate](docs/crates.md#adding-a-new-crate) for the full
checklist (workspace registration, the leaf-vs-adapter layering rules, and the CI guard
that blocks a `fegod-http → fegod-discord` dependency).

---

## Questions

Open an issue, or use the `/report feature` (or `/report bug`) slash command in Discord — it files a GitHub issue for you.
