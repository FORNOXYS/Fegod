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
  - [Code Standards](#code-standards)
  - [Adding Features](#adding-features)
    - [New slash command](#new-slash-command)
    - [New status provider](#new-status-provider)
  - [Questions](#questions)

---

## Getting Started

**Prerequisites:** Rust 1.75+, [Bun](https://bun.sh), a Discord bot token, and a Discord webhook URL.

```bash
git clone https://github.com/FORNOXYS/Fegod.git
cd Fegod

# Activate pre-commit hooks (required) — points git at .githooks/
./scripts/setup.sh

# Frontend deps (required only if you'll touch the UI)
cd frontend && bun install && cd ..

# Configure environment
cp .env.example .env
# Edit .env with your tokens
```

**Verify your setup:**

```bash
cargo check                                # fast type-check
cargo fmt --all                            # format code
cargo clippy --all-targets -- -D warnings  # lint
cargo build                                # full build
```

---

## Development Workflow

1. **Fork** the repository (external contributors) or create a branch (team members).
2. **Branch** off `main` using the naming convention below.
3. **Develop** — run `cargo check` frequently for fast feedback.
4. **Commit** using conventional commit messages.
5. **Push** and open a pull request against `main`.
6. **Pass CI** — the pre-commit hook (`cargo fmt --check` + `cargo clippy -D warnings`) must pass.
7. **Merge** after at least one approval.

---

## Version Control Flow

This repo uses a **trunk-based flow** with a separate `release` branch for production snapshots.

```
main ──────────────────────────────────────────────── (ongoing development)
  │
  ├── feat/<name>   ── PR ──► main
  ├── fix/<name>    ── PR ──► main
  ├── docs/<name>   ── PR ──► main
  │
  └── release ◄───── tagged snapshots from main (vX.Y.Z)
```

### Branches

| Branch            | Purpose                                | Merges into |
| ----------------- | -------------------------------------- | ----------- |
| `main`            | Stable, deployable code                | —           |
| `release`         | Tagged production releases             | —           |
| `feat/<name>`     | New features                           | `main`      |
| `fix/<name>`      | Bug fixes                              | `main`      |
| `docs/<name>`     | Documentation changes                  | `main`      |
| `refactor/<name>` | Code refactors with no behavior change | `main`      |

### Release Process

1. All changes land in `main` via PRs.
2. When ready to release, bump the version in `Cargo.toml`:
   ```bash
   # Edit Cargo.toml: version = "X.Y.Z"
   cargo check  # updates Cargo.lock
   git commit -m "chore: bump version to X.Y.Z for release"
   # If Cargo.lock changed, include it in the commit as well
   ```
3. Fast-forward `release` to the release commit:
   ```bash
   git checkout release
   git merge --ff-only main
   git tag vX.Y.Z
   git push origin release --tags
   ```
4. Deploy from `release` using `./scripts/deploy.sh`.

### Versioning

This project follows [Semantic Versioning](https://semver.org/):

| Increment           | When                            |
| ------------------- | ------------------------------- |
| **MAJOR** (`X.0.0`) | Breaking API or behavior change |
| **MINOR** (`0.Y.0`) | New backward-compatible feature |
| **PATCH** (`0.0.Z`) | Bug fix, docs, dependency bump  |

The version in `Cargo.toml` is the single source of truth for the whole release. The frontend (`frontend/package.json`) is private, not published to npm, and intentionally pinned at `0.0.0` — it ships as a static build artifact embedded into the same release as the Rust binary, and the home page reads the live version from `/api/health`.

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

- Open PRs against `main` (not `release`).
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

## Code Standards

The pre-commit hook enforces these automatically, but run them locally before pushing:

```bash
cargo fmt --all                            # format (required)
cargo clippy --all-targets -- -D warnings  # lint (zero warnings allowed)
cargo build --release                      # confirm release build passes

# Frontend (only if you touched frontend/):
cd frontend && bun run lint && bun run typecheck
```

Additional guidelines:

- No `#[allow(clippy::...)]` suppressions without a comment explaining why.
- No `unwrap()` in production paths — use `?` or handle the error explicitly.
- Keep modules focused. New slash commands go in `crates/fegod-discord/src/bot/commands/`, new status providers in `crates/fegod-http/src/webhook/`.
- Static assets that ship with the Rust binary should be embedded via `include_bytes!` / `include_str!` — no runtime file reads. Frontend assets live under `frontend/public/` and are served by Next.js / nginx.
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

---

## Questions

Open an issue or use the `/feature-request` Discord command to suggest improvements.
