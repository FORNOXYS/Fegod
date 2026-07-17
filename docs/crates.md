# Workspace crates

The backend is a Cargo workspace: one binary (`fegod`) and five library crates.
The crates fall into two roles, and the dependency graph only ever points
**downward** (binary → adapters → leaf crates). There is deliberately **no edge
between the two adapter crates**.

```
                        ┌─────────────┐
                        │   fegod     │  binary — wires everything together
                        └──────┬──────┘
              ┌────────────────┼────────────────┐
              ▼                                 ▼
      ┌───────────────┐                 ┌───────────────┐
      │  fegod-http   │  adapter        │ fegod-discord │  adapter
      └──────┬────────┘                 └──────────────┬┘
             │        ╲                 ╱              │            (no fegod-http ⇄
             │         ╲               ╱               │             fegod-discord edge)
             ▼          ▼             ▼                ▼
     ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌────────────┐
     │ fegod-core │ │fegod-notify│ │fegod-player│ │ fegod-core │   leaf crates
     └────────────┘ └────────────┘ └────────────┘ └────────────┘   (depend on nothing
                                                                   in-workspace)
```

- **Leaf crates** (`fegod-core`, `fegod-notify`, `fegod-player`) are
  dependency-light and depend on nothing else in the workspace. They exist to be
  shared without dragging heavy trees along.
- **Adapter crates** (`fegod-http`, `fegod-discord`) talk to the outside world
  (HTTP / Discord gateway). They may depend on any leaf crate but **never on each
  other** — that edge is what issue #87 removed and CI now blocks.

## The crates

| Crate            | Role    | Responsibility                                                                                                      | In-workspace deps                            | Heavy external deps                                 | Consumed by                   |
| ---------------- | ------- | ------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- | --------------------------------------------------- | ----------------------------- |
| `fegod-core`     | leaf    | Env helpers (`load_dotenv`, `require`, `optional`) + `tracing` init.                                                | —                                            | dotenvy, tracing-subscriber                         | every crate                   |
| `fegod-notify`   | leaf    | Outbound Discord-webhook payloads (`WebhookMessage`/`Embed`), status color/label/emoji maps, `send_webhook`.        | —                                            | reqwest, serde, anyhow                              | `fegod-http`                  |
| `fegod-player`   | leaf    | Shared music-player state: `PlayerData`, `LoopMode`, `get_loop_mode`, `format_ms`.                                  | —                                            | lavalink-rs, serenity, songbird, parking_lot, tokio | `fegod-http`, `fegod-discord` |
| `fegod-http`     | adapter | Every HTTP route: REST `/api/*` (health, music) + webhook receivers `/webhook/*` (claude, github). Owns `AppState`. | `fegod-core`, `fegod-notify`, `fegod-player` | axum, utoipa, reqwest                               | `fegod` (binary)              |
| `fegod-discord`  | adapter | Discord bot framework, slash commands, Lavalink integration. Exposes `start()` and `new_lavalink_handle()`.         | `fegod-core`, `fegod-player`                 | poise, serenity, songbird, lavalink-rs              | `fegod` (binary)              |
| `fegod` (binary) | —       | Loads env, builds the Lavalink handle + `AppState`, runs `tokio::select! { http, bot }`.                            | all of the above                             | axum, tokio                                         | —                             |

Why `fegod-notify` and `fegod-player` are separate crates (not one `fegod-lib`,
not folded into `fegod-core`): each is independently shared and carries an
unrelated dependency tree. Keeping them apart means a future crate that only
needs to send a Discord webhook pulls in reqwest — not the whole
serenity/songbird/lavalink music stack — and `fegod-core` stays dependency-free
for the coming `fegod-db` (see Phase 8, issues #99/#100).

## Layering rules

Every crate sits in one of four **tiers**, and a dependency may only ever point
to a **strictly lower** tier:

```mermaid
graph TD
    subgraph BINARY [BINARY tier]
        fegod
    end
    subgraph ADAPTER [ADAPTER tier]
        http[fegod-http]
        discord[fegod-discord]
        migration["fegod-migration (incoming)"]
    end
    subgraph DOMAIN [DOMAIN tier]
        notify[fegod-notify]
        player[fegod-player]
        db["fegod-db (incoming)"]
    end
    subgraph FOUNDATION [FOUNDATION tier]
        core[fegod-core]
    end

    fegod --> http & discord & migration
    http --> notify & player & core
    discord --> player & core
    migration --> db
    notify & player & db --> core
```

That single "strictly lower tier" rule gives you, concretely:

1. A **leaf/domain crate must not depend on an adapter crate** — that would be an
   upward edge. Leaf crates stay light.
2. The **two adapter crates must not depend on each other** (same tier is not
   *strictly* lower). Shared types go into a domain crate that both can read —
   this is exactly what `fegod-notify` / `fegod-player` are for.
3. **Domain types don't cross the API/Discord boundary raw.** HTTP DTOs map
   explicitly (e.g. `fegod-http`'s `LoopModeDto` is built `From<LoopMode>`), so a
   shared-type change can't silently reshape the OpenAPI contract. **This is a
   hard requirement for the incoming `fegod-db`:** sea-orm entity structs must
   never appear in an HTTP DTO or a Discord embed — handlers map entity → DTO in
   `dto.rs`, so a schema change can't break the generated frontend types (#100).

All of this is enforced in CI (and the pre-push hook) by
[`scripts/check-layering.sh`](../scripts/check-layering.sh): it reads the resolved
graph from `cargo metadata`, classifies each crate via a `role_of()` table, and
fails on any edge that isn't strictly downward — **or on any `fegod-*` crate the
table doesn't classify**, so a new crate cannot silently land outside the rules
(#99, #102). `fegod-db` and `fegod-migration` are already pre-registered in that
table for the `feat/db-and-oauth` branch and stay dormant until they exist.

## Adding a new crate

**First decide whether you actually need one.** Add a crate only when the code is
either **shared by ≥2 crates** or **carries a heavy dependency** you don't want
everywhere. A helper used by one crate belongs in that crate.

Then:

1. **Create the crate.** `crates/<name>/Cargo.toml` + `crates/<name>/src/lib.rs`.
   Inherit workspace settings so versions stay in lockstep:

   ```toml
   [package]
   name = "fegod-<name>"
   edition.workspace = true
   version.workspace = true

   [dependencies]
   fegod-core = {workspace = true}   # if needed
   serde = {workspace = true}        # every external dep via workspace = true
   ```

2. **Register it in the root `Cargo.toml`.** Add the path to `[workspace] members`,
   and add a `[workspace.dependencies]` entry so other crates can depend on it:

   ```toml
   [workspace]
   members = [ …, "crates/fegod-<name>" ]

   [workspace.dependencies]
   fegod-<name> = {path = "crates/fegod-<name>"}
   ```

3. **Pin any new external deps in `[workspace.dependencies]`** (single-version
   discipline), then reference them from the crate with `{workspace = true}` —
   never a bare `version = "…"` inside a crate manifest.

4. **Depend on it** from consumers with `fegod-<name> = {workspace = true}`.

5. **Classify it for the layering guard — required.** Add the crate to
   `role_of()` in [`scripts/check-layering.sh`](../scripts/check-layering.sh) with
   its tier (`FOUNDATION` / `DOMAIN` / `ADAPTER` / `BINARY`). CI **fails on any
   unclassified `fegod-*` crate**, so this isn't optional. Picking the tier *is*
   the layering decision: a leaf/domain crate must not depend on an adapter; the
   two adapters must not depend on each other.

6. **Tests from day one.** CI's `changes` job already globs `crates/**`, so a new
   crate is type-checked, linted (`clippy -D warnings`), built, and tested with no
   workflow change. **DB-backed crates need a service, though:** repository/entity
   tests either use an in-memory SQLite handle, or the Backend job gains a
   `postgres` service container and the tests read `DATABASE_URL`. Migrations must
   be proven to apply against a fresh Postgres (`migration up`) in CI — don't
   introduce a crate with zero tests.

7. **Land the env + config in the same PR.** Any new `DATABASE_URL` / secret /
   key the crate reads goes into `.env.example` **and** the single canonical env
   table in the [README](../README.md#environment-variables) in the *same* PR that
   adds the crate — the two must never drift.

8. **Add its log target** to the `RUST_LOG` default in `src/main.rs` (and the
   README env table) if the crate emits `tracing` output.

9. **Update the docs:** this file's table + graph, the README *Project layout*
   section, and the CLAUDE.md architecture walkthrough.

See [CONTRIBUTING.md](../CONTRIBUTING.md) for the narrower "new slash command" and
"new status provider" recipes, and [CLAUDE.md](../CLAUDE.md) for the full
architecture walkthrough.
