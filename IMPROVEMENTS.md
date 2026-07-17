# Improvement Guide

A prioritized, actionable playbook for making this repo more effective, cleaner, and easier
to maintain. It is written so that another contributor — human or AI — can pick any item and
execute it without re-auditing the codebase. Every finding below was verified against the
source as of v5.0.0 (2026-07); file/line references may drift as the code changes, so
re-locate the code by symbol name if a line number no longer matches.

**How to use this document:** work top-down. Priority 1 items build the safety net (tests,
CI) that makes every later refactor safe. Don't start the Priority 3 refactors before at
least the webhook/signature tests from Priority 1 exist. Each item states *what*, *why*,
and *how to verify*. Check items off (or delete completed sections) as you go.

**Ground rules for anyone working in this repo:**

- Read `CLAUDE.md` and `CONTRIBUTING.md` first — branch naming, conventional commits,
  release flow.
- The pre-commit hook (`.githooks/pre-commit`, wired by `./scripts/setup.sh`) runs
  `cargo fmt` + `cargo clippy -D warnings`, plus ESLint + `tsc --noEmit` for staged
  frontend files. Anything you commit must pass these.
- Verification commands:
  ```bash
  cargo clippy --workspace --all-targets -- -D warnings
  cargo fmt --all -- --check
  cargo test --workspace              # once tests exist (P1.1)
  cd frontend && bun run lint && bun run typecheck && bun run build
  ```

---

## Priority 1 — Build the safety net

### 1.1 Add a test suite (currently there are **zero tests** in the entire repo)

No `#[test]`, `#[cfg(test)]`, or `tests/` directory exists in any crate, and the frontend
has no test framework at all. This is the single highest-leverage improvement: everything
in Priority 3 is a refactor, and refactoring without tests is guesswork.

Start with the pure, deterministic functions — they need no mocks, no network, no Discord:

| Target | Location | Why it matters |
| --- | --- | --- |
| `verify_signature` / `decode_hex` | `crates/fegod-http/src/webhook/github/handler.rs` (~line 625) | **Security-critical** HMAC-SHA256 verification. Test valid sig, invalid sig, malformed hex, missing header. |
| GitHub webhook DTO parsing | `crates/fegod-http/src/webhook/github/dto.rs` | Core input path. Feed real GitHub payload fixtures (JSON files in `tests/fixtures/`) through `serde_json::from_slice`. |
| `Issue::is_pull_request` | `github/dto.rs:68` | Non-trivial URL-fallback logic. |
| The 9 `build_*_message` builders | `github/handler.rs:168–608` | Color/label selection per action (draft vs. merged PR, etc.). |
| Claude webhook: `parse_unix`, `latest_update_body`, incident/component color logic | `webhook/claude/handler.rs`, `dto.rs`, and `fegod-discord/src/discord.rs:52–104` | Embed color precedence rules are documented in CLAUDE.md but enforced nowhere. |
| `truncate` | `github/handler.rs:617` | Off-by-one / UTF-8 boundary edge cases. |
| Music helpers: `format_ms`, `progress_bar`, `LoopMode::cycle`, `shuffle_vec` | `crates/fegod-discord/src/bot/commands/music/helpers.rs` | Trivial to test, currently untested. |

For the frontend, defer a full test setup until there is real logic to test; the one
candidate today is the guild-ID validation / error-mapping in
`frontend/src/app/music/page.tsx:68–87`. If you extract that into a plain function
(see 4.2), a minimal Vitest setup covering it is enough.

**Verify:** `cargo test --workspace` passes locally and in CI (see 1.2).

### 1.2 Make CI run tests

`.github/workflows/ci.yml` runs fmt/clippy/build for the backend and
lint/typecheck/build for the frontend — but never `cargo test`. Add a
`cargo test --workspace` step to the backend job (after clippy, before/parallel to build).
Do this in the same PR as the first tests so the job isn't a no-op.

### 1.3 Fix the version-management contradiction

**Docs part done (2026-07):** CONTRIBUTING.md's Versioning and Release Process sections
now document the actual lockstep practice (bump `Cargo.toml` *and* `frontend/package.json`
in the same release commit).

**Remaining:** add a CI check (or a small script in `scripts/`) that fails if the
`Cargo.toml` workspace version and `frontend/package.json` version disagree, so the
lockstep can't silently drift again.

---

## Priority 2 — Reproducibility & automation

### 2.1 Pin the toolchains

- **Rust:** `clippy.toml` declares `msrv = "1.75"` and README/CONTRIBUTING promise
  "Rust 1.75+", but CI uses `dtolnay/rust-toolchain@stable` — MSRV is never actually
  checked. Either add a `rust-toolchain.toml` and an MSRV job in CI
  (`dtolnay/rust-toolchain@1.75` + `cargo check`), or drop the MSRV claim from the docs.
  Don't keep a promise nothing enforces.
- **Bun:** CI uses `bun-version: latest` (`ci.yml:86`) and `frontend/package.json` has no
  `packageManager` field. Pin a Bun version in both (e.g. `"packageManager": "bun@1.x.y"`
  and the same version in `setup-bun`). Two builds on different days should not use
  different toolchains.

### 2.2 Add dependency-update automation

There is no `dependabot.yml` or `renovate.json`. Add `.github/dependabot.yml` covering
three ecosystems: `cargo` (root), `npm` (`/frontend`), and `github-actions`. Weekly
cadence with grouped minor/patch updates keeps noise low. Optionally add a
`cargo audit` / `cargo deny` CI job for CVE scanning.

### 2.3 Remove dead/unused dependencies

`crates/fegod-discord/Cargo.toml` declares `axum`, `chrono`, and `utoipa` with zero usages
in that crate's source. Remove them (confirm with `cargo build` after removal — or run
`cargo +nightly udeps` / `cargo machete` to double-check). Dead deps inflate build times
for everyone.

Frontend: `frontend/src/hooks/redux.ts` exports `useAppDispatch`/`useAppSelector`/
`useAppStore` that are never imported anywhere (there are no Redux slices). Delete the
file. Also: the `lint-staged` config in `frontend/package.json:38–40` is dead — there is
no husky/hook-runner in the frontend; the actual pre-commit path is `.githooks/pre-commit`,
which invokes `bun x lint-staged` itself. Either leave a comment noting that dependency,
or move the lint-staged config to where the hook can't drift from it.

### 2.4 Speed up the pre-commit hook

`.githooks/pre-commit` runs `cargo clippy --workspace --all-targets -- -D warnings` on
every Rust-touching commit — potentially minutes on a cold cache. Consider moving clippy
to a pre-push hook (keep `cargo fmt` in pre-commit), since CI already gates clippy on
every PR. Also fix: the hook runs `git add -u` after formatting, which re-stages **all**
modified tracked files, not just the ones the author staged — it can sweep unrelated
working-tree edits into the commit. Restrict it to the staged file list the hook already
computed.

### 2.5 (Optional) Conventional-commit enforcement

CONTRIBUTING.md mandates conventional commits but nothing enforces them. A tiny
`commit-msg` hook in `.githooks/` (regex check on the first line) closes the gap cheaply.

---

## Priority 3 — Backend refactors (do after 1.1 tests exist)

### 3.1 Deduplicate the GitHub webhook handler (biggest win)

`crates/fegod-http/src/webhook/github/handler.rs` is **646 lines** and is the repo's main
god file. Two mechanical deduplications cut it roughly in half:

1. **The 9 `build_*_message` builders** (lines ~168–608) all repeat identical
   `WebhookMessage { embeds: vec![Embed { … footer: github_footer(), timestamp }], username: "GitHub", avatar_url: GITHUB_AVATAR_URL }`
   scaffolding plus the same inline "Repository" `EmbedField`. Extract a
   `github_embed(title, url, description, color, repo) -> WebhookMessage` helper so each
   builder only supplies what differs (title/color/description).
2. **The dispatch match** (lines ~77–149) repeats
   `match serde_json::from_slice::<T>(&body) { Ok(p) => build_x(p), Err(e) => { tracing::error!(…); return BAD_REQUEST } }`
   nine times. Collapse with a generic helper
   (`fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, StatusCode>`) or a small macro.

While you're in the file, move `verify_signature`/`decode_hex` into their own module
(e.g. `webhook/github/signature.rs`) so the security logic is isolated and testable, and
replace the hand-rolled `decode_hex` with the `hex` crate (or keep it, but test it — 1.1).

### 3.2 Deduplicate the music code

- **`get_loop_mode` exists three times** with identical bodies:
  `bot/commands/music/controls/handler.rs:170`, `fegod-http/src/api/music/handler.rs:19`,
  and inline in `util/lavalink_events.rs:51`. Move one canonical version next to
  `PlayerData` (it's re-exported from `fegod-discord` already) and delete the others.
- **The queue mutate pattern** (`get_queue → collect → clear → append`) repeats in five
  places (skip, shuffle, queue-remove, queue-move, and `player_info`). Extract a
  `mutate_queue(player, impl FnOnce(&mut Vec<TrackInQueue>))` helper. This also fixes the
  swallowed-error smell: `let _ = queue_ref.clear();` is ignored in all five sites and
  `append` runs regardless — handle or at least log the failure in the one shared helper.
- **The interactive collector loop** ("disable buttons on expiry") is duplicated between
  `player_info/handler.rs:174–320` and `queue/handler.rs:95–166`. Extract a shared
  component-collector helper.
- `build_now_playing_embed` takes 10 positional args behind
  `#[allow(clippy::too_many_arguments)]` — replace with a params struct and drop the allow.

### 3.3 Fix the crate boundary

`fegod-http` depends on `fegod-discord` only to reach `discord::{WebhookMessage, Embed,
send_webhook}` and the music types `{PlayerData, LoopMode, format_ms}`. That inverts the
intuitive layering (HTTP shouldn't be coupled to the Discord crate's internals). The clean
fix: move `crates/fegod-discord/src/discord.rs` (webhook message types, colors,
`send_webhook`) into `fegod-core` (or a new small `fegod-webhook` crate), and move the
music player state types (`PlayerData`, `LoopMode`, `format_ms`) into `fegod-core` or a
`fegod-player` crate. Then `fegod-http` and `fegod-discord` both depend downward only.
This is a medium-size refactor — do it after 3.1/3.2 shrink the surface, and keep the
re-exports temporarily so downstream code migrates gradually.

This matters more than it looks: the workspace is about to grow (a `fegod-db` +
`fegod-migration` pair already exists on the `feat/db-and-oauth` branch — see §6). Every
new crate that needs to send a Discord webhook or read player state will otherwise be
forced to depend on all of `fegod-discord` (serenity, poise, lavalink and their build
times) just to reach a few shared types. Fix the layering before the crate count doubles.

### 3.4 Consistent error handling

Three conventions coexist: commands use `Box<dyn Error + Send + Sync>`, util modules use
`anyhow::Result`, HTTP handlers return bare `StatusCode`. Standardize:

- Bot side: `anyhow` everywhere (poise is happy with it).
- HTTP side: keep axum types, but adopt one `ErrorResponse` JSON shape for all `/api/*`
  errors.

Also address the panic surface, worst-first:

- `src/main.rs:47–48`: `TcpListener::bind(...).unwrap()` — turn into a readable error
  ("port 8080 already in use?") instead of a panic backtrace.
- The ~8 `.lock().unwrap()` sites: low real-world risk (no locks held across `.await`),
  but a poisoned mutex would crash a handler. Cheapest fix: switch these
  `std::sync::Mutex` uses to `parking_lot::Mutex` (no poisoning, no `unwrap`) in one
  mechanical PR.
- `ctx.guild_id().unwrap()` in `play`, `web`, and the `player_guard!` macro is safe only
  because the commands are `guild_only` — add a comment stating that invariant where it
  isn't already obvious, or use `let Some(..) else { return … }`.

### 3.5 Extract hardcoded values into config/constants

Move to `BotConfig` / env (things a deployer might change):

- GitHub issue assignee `"WytheHuang"` — `crates/fegod-discord/src/util/github.rs:42`.
- Anthropic model `"claude-haiku-4-5-20251001"` — `util/anthropic.rs:27` (model IDs age;
  an env var with this default keeps `/report` working when the model is deprecated).
- Default `RUST_LOG` filter in `src/main.rs:14` currently includes `tower_http=debug` —
  noisy default; consider `tower_http=info`.

Keep as named constants (fine where they are, just centralize per module): idle-disconnect
300s, collector timeouts 180/120s, `DELIVERY_TTL` 60s, avatar/logo URLs.

Small fixes while you're there:

- `util/anthropic.rs:56–57`: comment says "Truncate to 60 chars", code takes 80, and the
  prompt asks for under 60 — make all three agree. The `.chars().take(80)` fallback is
  also duplicated in `report/handler.rs:110–112`; share it.
- `webhook/claude/dto.rs`: six structs carry `#[allow(dead_code)]` for fields that are
  deserialized but never read. Either delete the unread fields (serde ignores unknown JSON
  keys, so parsing still works) or keep them with a doc comment explaining they document
  the payload shape — and make `ComponentUpdate` consistent with whichever you choose.
- `webhook/github/handler.rs:41–53`: dedup-map eviction only runs when the
  `x-github-delivery` header is present. Bounded in practice, but move the
  `retain(...)` prune outside the `if let` so eviction never depends on header presence.

---

## Priority 4 — Frontend cleanups

### 4.1 Generate API types from the backend's OpenAPI spec

The backend already serves a utoipa-generated OpenAPI document, yet
`frontend/src/types/{music,health}.d.ts` are hand-written ambient globals that must be
kept in sync with the Rust serde structs by hand — a silent drift risk. Set up
[`openapi-typescript`](https://github.com/openapi-ts/openapi-typescript) (dev-dep):
export the spec to a JSON file (add a small `cargo run` flag or a script that hits
`/api-docs/openapi.json` on a dev server), generate `src/types/api.gen.ts`, and add a CI
step that regenerates and fails on diff. Delete the hand-written `.d.ts` types once
callers migrate.

### 4.2 Deduplicate the static pages

`tos/page.tsx` and `privacy/page.tsx` duplicate ~60 lines each: an identical `Section`
helper component (verbatim in both files), plus a near-identical page shell (logo header,
"← Home" link, `max-w-[680px]` wrapper, title block, footer). Create a shared
`components/legal-page.tsx` (or a `(legal)/layout.tsx` route group layout) and a shared
`Section` component. While doing it, hoist the repeated literals into one constants module
(`src/lib/constants.ts`): the GitHub repo URL (repeated ~6×), the Discord invite URLs, the
`"fegod_guild_id"` localStorage key (used twice in `music/page.tsx`), and the
"Last updated" date (hardcoded in both legal pages).

### 4.3 Slim the state layer — or commit to it

RTK Query currently backs exactly 3 endpoints with zero Redux slices, wrapped in a
store/provider/typed-hooks scaffold. Two valid paths; pick one:

- **Keep RTK Query** (it does earn its keep via `pollingInterval` + tag invalidation on
  the music page) but delete the unused scaffolding: `hooks/redux.ts` (never imported).
- **Replace with SWR or a small fetch hook** if you want to drop `@reduxjs/toolkit` +
  `react-redux` entirely — reasonable at this scale, but only worth it if you're already
  touching the data layer.

Don't leave it half-committed as it is now.

### 4.4 Accessibility & metadata

- `music/page.tsx` has **no heading at all** and its Guild-ID `<Input>` has only a
  placeholder — add an `<h1>` and an `aria-label` (or visible label).
- Both `/` and `/music` are `"use client"` pages, so they can't export `metadata` and
  inherit the generic root title. Split each into a thin server component that exports
  `metadata` and renders the client component.
- Standardize external links on `rel="noopener noreferrer"` (the music page does it right;
  tos/privacy/footer use only `noopener`).
- Remove `escHtml()` in `music/page.tsx:17–23`: it entity-escapes `data.track.uri` before
  putting it in an `href`, which React already escapes — and it will corrupt any URL
  containing `&`.

---

## Priority 5 — Deploy & ops

> **Done (Phase 6, 2026-07):** 5.1–5.4 landed. Deploy script now publishes
> atomic frontend releases with a `current`/`previous` symlink and a `--rollback`
> flag; the production hostname is reconciled on `fegod.fornoxys.com`; the env-var
> tables are de-duplicated (README canonical, CLAUDE.md links to it); Lavalink
> setup is documented in `docs/lavalink.md`. 5.5 (containerize) remains optional.

### 5.1 Give the deploy script a rollback path — **done**

`scripts/deploy.sh` is otherwise solid (`set -euo pipefail`, pre-flight checks, builds
before restart, post-restart health check), but the frontend deploy is not atomic: a
mid-build failure can leave `frontend/out/` partially overwritten while nginx keeps
serving it. Fix: build into a temp dir (or let Next build into `out/`, then `rsync` to a
versioned `releases/<tag>/` dir and flip a `current` symlink that nginx points at). The
symlink flip also gives you instant rollback: `ln -sfn releases/<prev> current`. Record
the previously deployed ref at the start of the script so a `--rollback` flag knows where
to go.

### 5.2 Reconcile the production hostname — **done** (`fegod.fornoxys.com`)

Three sources disagree: `nginx.conf:3` says `fegod.fornoxys.com`, `.env.example:57` says
`https://fegod-dc-bot.fornoxys.com`, README uses `fegod.fornoxys.com`. Pick the real one
and fix the others (only the repo owner knows which DNS name is live).

Note: the GitHub repo is named `FORNOXYS/Fegod` (renamed from `Fegod-Discord-bot` in
2026-07), so `https://github.com/FORNOXYS/Fegod.git` in README/CONTRIBUTING is correct.
Local clones with the old remote URL still work via GitHub's redirect, but should be
updated: `git remote set-url origin https://github.com/FORNOXYS/Fegod.git`.

### 5.3 Deduplicate the env-var documentation — **done**

The full backend + frontend env tables live in **both** `README.md:147–169` and
`CLAUDE.md:58–80`. Keep the canonical table in README (or a `docs/CONFIG.md`) and have
CLAUDE.md link to it — two hand-maintained copies will eventually disagree.

### 5.4 Document Lavalink setup — **done** (`docs/lavalink.md`)

Music playback requires an external Lavalink v4.2+ server, but the repo contains no
`application.yml` example and no setup steps — just two env vars and a link. Add a
`docs/lavalink.md` (or README section) with a minimal known-good `application.yml`,
the plugin list if any, and the docker one-liner to run it locally.

### 5.5 (Optional) Containerize

There is no Dockerfile. The server needs `libopus-dev`, `cmake`, cargo, bun, nginx,
systemd — all provisioned by hand. A multi-stage Dockerfile (rust builder + bun builder →
slim runtime) plus a compose file that includes Lavalink would make local dev and disaster
recovery dramatically easier. Optional because the current systemd deploy works; do it
when the hand-provisioned host becomes a liability.

---

## Priority 6 — Growing the workspace (DB/ORM and future crates)

The workspace will gain more crates soon: `feat/db-and-oauth` already adds `fegod-db`
(sea-orm entities, Postgres) and `fegod-migration` (sea-orm-migration + its own
`migration` CLI binary), plus OAuth, sessions, an `/api/admin/*` CRUD surface, an audit
log, runtime config flags, and an admin UI. The rules below keep the workspace clean as
that lands and as more crates follow.

### 6.1 Enforce a layered dependency graph

Target shape (arrows = "depends on"):

```mermaid
flowchart TD
    fegod["fegod (binary)"]
    http[fegod-http]
    discord[fegod-discord]
    migration[fegod-migration]
    db["fegod-db<br/><i>entities, repos — no HTTP/Discord deps</i>"]
    core["fegod-core<br/><i>env, logging, shared plain types</i>"]

    fegod --> http & discord & migration
    http --> db
    discord --> db
    migration --> db
    db --> core
```

- **Leaf domain crates stay dependency-light.** `fegod-db` on the branch correctly
  depends only on sea-orm/serde/chrono — keep it that way. It must never depend on
  `fegod-http` or `fegod-discord`.
- **Adapter crates (`fegod-http`, `fegod-discord`) may depend on domain crates
  (`fegod-db`, future `fegod-player`/`fegod-webhook`), never on each other.** The current
  `fegod-http → fegod-discord` edge (3.3) is the one violation; fix it before adding new
  crates that would copy the pattern.
- Rule of thumb for "does this deserve a new crate?": shared by ≥2 crates, or it has a
  heavy dependency the rest of the workspace shouldn't pay for (sea-orm, serenity), or it
  ships its own binary (migrations). Don't create crates for single-consumer code.

### 6.2 Keep DB types out of the API/Discord surface

Sea-orm entity structs should not appear in HTTP DTOs or Discord embeds. Keep the
existing `dto.rs` convention: handlers map entity → DTO explicitly. This costs a few
lines per endpoint and buys you the ability to change the schema without breaking the
OpenAPI contract (which the frontend will consume via generated types, 4.1).

### 6.3 Migrations are part of deploy, with a backup story

When the DB lands, `scripts/deploy.sh` must run `migration up` **after** the backend
builds and **before** the service restarts, and take a `pg_dump` first so a bad migration
is recoverable. This dovetails with 5.1 (rollback): a code rollback that skips a schema
rollback is the classic self-inflicted outage — write down the policy (e.g. "migrations
must be backward-compatible with the previous release; destructive changes take two
releases").

### 6.4 Update the automation for every new crate

New crates silently fall outside existing tooling unless these are touched:

- **CI path filters** (`.github/workflows/ci.yml:29–44`): the backend filter must cover
  the new crate paths (a `crates/**` glob is more future-proof than listing each crate).
- **CI services**: DB-backed tests need a Postgres service container in the workflow (or
  use sqlite in-memory for entity/repo unit tests and keep Postgres for a smaller
  integration job).
- **Env docs**: `DATABASE_URL`, OAuth client IDs/secrets, session keys, etc. must land in
  `.env.example` and the *single* canonical env table (5.3) in the same PR that adds them.
- **Workspace hygiene**: new deps go through `[workspace.dependencies]` (the branch
  already does this — keep it), and the version stays workspace-inherited
  (`version.workspace = true`).
- **Tests from day one**: `fegod-db` repositories and migration up/down are far cheaper
  to test at introduction than to retrofit — don't repeat the current zero-test state
  (1.1) in the new crates. Migrations especially: CI should run `migration up` against a
  fresh Postgres to prove they apply cleanly.
- **Docs**: update the architecture/workspace-layout sections of `CLAUDE.md` and README
  when the branch merges — they currently describe a 3-crate workspace.

---

## Housekeeping (anytime, 15 minutes)

- Delete stray files: `frontend/.env 2.example` (iCloud duplicate), `.DS_Store` files in
  root, `.github/`, `frontend/`, and `frontend/src/` (they're gitignored but noisy —
  consider adding a global gitignore locally).
- `crates/fegod-http/src/lib.rs:16`: OpenAPI `info(version = "0.0.0")` is a placeholder
  overridden at runtime — add a `// overridden at runtime from CARGO_PKG_VERSION` comment
  so it stops looking like a bug.
- Standardize tracing imports: `webhook/claude/handler.rs` imports `tracing::{error,
  info}` then also calls `tracing::debug!`; everywhere else uses fully-qualified macros.
  Pick fully-qualified everywhere (the majority style).
- `vendor/audiopus_sys/` (vendored libopus via `[patch.crates-io]`, ~4.9 MB, 414 files)
  includes upstream CI files (`.travis.yml`, `.gitlab-ci.yml`) that can confuse tooling —
  consider deleting those files from the vendored copy, and add a `vendor/README.md`
  explaining why the patch exists and when it can be dropped.

---

## Suggested execution order

| Phase | Items | Rationale |
| --- | --- | --- |
| 1 | 1.1 (signature + DTO + color tests), 1.2, 1.3 | Safety net first; docs contradiction is a 10-minute fix. |
| 2 | 2.1–2.3, Housekeeping | Cheap, independent, no refactor risk. |
| 3 | 3.1, 3.2 | Big dedups, now protected by phase-1 tests. |
| 4 | 3.4, 3.5, 2.4 | Error handling & config polish. |
| 5 | 4.1–4.4 | Frontend pass in one focused PR series. |
| 6 | 5.1–5.4 | Ops improvements, coordinate with a real deploy window. |
| 7 | 3.3 | Crate re-layering — do **before** merging `feat/db-and-oauth` if possible, so new crates land on the clean graph. |
| 8 | §6, 5.5 | Apply the workspace-growth rules as the DB branch merges; containerize once Postgres+Lavalink make hand-provisioning painful. |

Keep PRs small and single-topic (the repo prefers squash-merge). Every refactor PR should
show `cargo test --workspace` green and, where behavior could change (webhook rendering,
music queue ops), include before/after evidence in the PR description.
