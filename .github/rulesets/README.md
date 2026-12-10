# Repository rulesets

Source-of-truth definitions for the GitHub rulesets on this repo. GitHub does
not read this directory — the files are applied by hand and kept here so the
rules are reviewable and reproducible.

| File | Protects | Rules |
|---|---|---|
| `protect-main.json` | default branch | PR required (squash only), CI checks required, no force-push, no deletion. Admins may bypass **only through a PR** (needed by `scripts/bump-version.sh --pr`, which merges with `--admin`). |
| `protect-release-tags.json` | `v*` tags | Tags can be created but not moved or deleted (publishing a release triggers the production deploy). Org admins may bypass. |

## Applying

**UI:** Settings → Rules → Rulesets → New ruleset → Import a ruleset, then pick
the JSON file.

**CLI** (repo admin):

```bash
gh api -X POST repos/FORNOXYS/Fegod/rulesets --input .github/rulesets/protect-main.json
gh api -X POST repos/FORNOXYS/Fegod/rulesets --input .github/rulesets/protect-release-tags.json
```

To change an existing ruleset, edit the JSON here and `PUT` it to
`repos/FORNOXYS/Fegod/rulesets/<id>` (find the id with
`gh api repos/FORNOXYS/Fegod/rulesets`).

The required check names in `protect-main.json` must match the job `name:`
values in `.github/workflows/ci.yml` — rename them together.
