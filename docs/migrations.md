# Database migrations & deploy policy

The workspace will gain a Postgres database (`fegod-db` entities +
`fegod-migration`, the sea-orm `migration` binary) as `feat/db-and-oauth` lands.
This doc is the contract for how migrations run during a deploy and how to
recover when one goes wrong (issue #101).

## Where migrations run in a deploy

[`scripts/deploy.sh`](../scripts/deploy.sh) runs migrations **after** the release
binary is built and **before** the service restarts, backing up first:

```mermaid
flowchart LR
    pull[git pull] --> build[cargo build --release]
    build --> backup[pg_dump backup]
    backup --> migrate[migration up]
    migrate --> restart[systemctl restart]
    migrate -- fails --> abort[["abort — service NOT restarted;<br/>restore backup, investigate"]]
```

- The step is a **no-op until the DB lands** — it is skipped unless the
  `fegod-migration` crate exists *and* `DATABASE_URL` is set in `.env`.
- A **failed migration aborts the deploy** (`set -e`). The service keeps running
  the *old* binary; it is never restarted onto a half-migrated schema.
- Backups are written to `backups/pre-migrate-<timestamp>.dump` (custom format,
  gitignored); the newest 10 are kept. If `pg_dump` is missing or fails (e.g. the
  first-ever deploy against an empty database) the deploy continues with a loud
  warning — install `postgresql-client` on the host so real backups happen.

## Backward-compatibility policy

**Every migration must be backward-compatible with the *previous* release.** The
deploy order above means there is always a window where the new schema is live
while the old binary may still be handling requests (and a code rollback can put
the old binary back without touching the schema). So:

- **Additive changes are safe in one release**: new nullable columns, new tables,
  new indexes.
- **Destructive changes take two releases** (expand → contract):
  1. **Release N (expand):** add the new shape; write to both old and new; keep
     the old column/table. Deploy.
  2. **Release N+1 (contract):** once N is confirmed healthy and no rollback is
     pending, drop the old column/table. Deploy.
- **Renames are a destructive change** — do them as add-new + backfill +
  drop-old across two releases, never a single `ALTER ... RENAME`.
- **Never** put a data migration that can't be re-run (non-idempotent) in the
  same migration as a schema change; a retry after a partial failure must be safe.

This is the counterpart to the frontend's instant `--rollback`
([deploy.sh](../scripts/deploy.sh)): because the schema is always compatible with
release N-1, rolling the **code** back never requires rolling the **schema** back
— which is exactly the self-inflicted outage the two-release rule avoids.

## Running migrations by hand

```bash
# apply all pending (what deploy runs)
DATABASE_URL=postgresql://… cargo run --release -p fegod-migration --bin migration -- up

# inspect / step
cargo run -p fegod-migration --bin migration -- status
cargo run -p fegod-migration --bin migration -- down    # revert the last migration
```

`migration` is the standard sea-orm migration CLI (`up`, `down`, `status`,
`fresh`, `refresh`, `reset`). It reads `DATABASE_URL` from the environment.

## Restoring from a backup

If a migration wedges the database, restore the pre-migration dump the deploy
took (custom format → `pg_restore`):

```bash
# stop the service so nothing writes during the restore
sudo systemctl stop fegod

# newest backup
latest="$(ls -1t backups/pre-migrate-*.dump | head -1)"

# restore into the same database (drops & recreates objects)
pg_restore --clean --if-exists --no-owner \
  -d "$DATABASE_URL" "$latest"

# redeploy the matching (previous) code, then start again
./scripts/deploy.sh <previous-tag> --backend-only
```

Match the restored schema to the code you run: a backup taken before release N's
migration pairs with release **N-1**'s binary.

## CI

Migrations must be proven to apply cleanly against a **fresh** Postgres in CI
(`migration up` from empty) when the DB crate lands — see the "Adding a new
crate" checklist in [docs/crates.md](crates.md).
