# 0797. Repository rules precedence, version manifest, upgrade path and personal rules

Status: decided (2026-12-11). §1, §4 (experimental gate `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1`), and §5 built in PR #1575; §2 (#1607), §3, and non-experimental personal-rules UX (#1608) planned as follow-up issues. Complements decision 0796 (per-file `.engine "<semver>"` in `.rerail` rules).

## Intro

PR #1575 makes a repository's own `.rerail/rules/` in a main checkout run in every checkout of that repository on the same computer, committed or not (#1568), and carries them in `rerail rules export` / `import` (#1569). Review raised three larger lifecycle questions:

1. How people on different Rerail versions share `.rerail/` (`.rerail/rules/`, `.rerail/packs.json`, and future repo-level settings).
2. What the upgrade path looks like across a breaking rule-format change without automatically rewriting files across checkouts on a person's machine.
3. How someone keeps personal rules in a team repository.

The guiding rule for all three: easiest to maintain, least UX friction, and zero automatic writes into a user's repositories during `rerail update`.

## Decision

1. **Checkout precedence, recording and dashboard checkout scope (built, PR #1575).**
   - A main checkout (Git's `RepositoryIdentityLocation.main` persisted on `checkouts.main` when recorded — never flipped `false → true` without a person's recording — or a folder outside Git; `accepted = true`) has its `.rerail/rules/` recorded in `checkout_rule_files` (one row per checkout and file, joining `checkouts` for repository membership and `main`, cascading on delete/update from `checkouts`). Recording any accepted linked worktree automatically registers its Git-verified main checkout (`main = true`, `started = null`, inheriting the repository's on/off state) so users never need to run `rerail start` twice.
   - Every other checkout of the repository on this computer runs those main checkouts' recorded copies, committed or not, unless its own `.rerail/rules/` names that rule id or holds a broken file with the same name (even when its own JSON is unparseable mid-edit). Where multiple main checkouts on disk hold the same id, the clone recorded first wins (and receives `rerail rules import`).
   - A linked worktree's own `.rerail/rules/` are recorded for inspection (dashboard checkout picker) and never run in any other checkout until merged into a main checkout.
   - The dashboard repository menu lists accepted on-disk checkouts per repository and scopes rules, settings, violations, sessions (`sessions.checkout_path`, canonical `checkoutRealpath` plus cross-checkout worked-here attribution), and rule activity to the chosen checkout; Custom rules labels rule origin (`From main` vs `This checkout`) and checkout-scoped switch ownership.
   - Each recording mirrors one checkout's folder from a single-pass bounded folder snapshot (enforcing the 5,000-entry limit): a broken file keeps its last good copy (`rowStands`) for other checkouts; a deleted file, or one that now names another id or none, drops its row; an unlistable or oversized folder keeps its rows; a checkout gone from disk runs nowhere (invalidated on `RecordedRuleCache`'s sibling interval) and cascades away when forgotten.
   - `checkout_rule_files`, `checkouts.main`, and `sessions.checkout_path` are purely additive (`CREATE TABLE IF NOT EXISTS` / `ALTER TABLE ADD COLUMN`, `PRAGMA user_version` unchanged), so older Rerails can open, read, write, and delete checkouts from the same database safely.
   - Recorded rows are **never** deleted on a Rerail version change: stored copies are recompiled against the running engine on every catalog build (`worktree-pack.ts` `readDocuments`), and a file the running Rerail cannot load keeps its row and is reported as skipped under the main checkout's file path. `rerail rules export` writes dump v2 when repository rules are present (v1 otherwise), names every omitted linked/losing rule, and `rerail rules import [--replace]` preserves conflicting local `.rerail/rules/` files by default while exiting non-zero on hard refusals.

2. **Optional repository version manifest: `.rerail/rerail.json` (planned).**
   - A repository may declare its minimum Rerail version in `.rerail/rerail.json` at the repository root (outside `.rerail/rules/`, beside `.rerail/packs.json`):
     ```json
     { "core": ">=0.4.0" }
     ```
   - Putting the manifest outside `.rerail/rules/` ensures older Rerails (which scan every `*.json` directly inside `.rerail/rules/` as a rule document) ignore it completely, and leaves `.rerail/packs.json`'s strict `rerail.packs/1` schema untouched.
   - Range checking reuses the exact semver range logic installed packs already use (`src/engine/catalog/rule-catalog.ts`). This complements decision 0796 (per-file `.engine "<semver>"` in `.rerail` rules) by covering the whole `.rerail/` directory (JSON rules, `.rerail` rules, `.rerail/packs.json`, and future repo-level settings) in one check.
   - The file is optional: absent means no version floor. It is created or bumped only when a repository explicitly adopts a newer format or feature (such as via `rerail rules migrate` or hand-edit), never written automatically on `rerail update`.
   - **One behavior everywhere (hard gate, matching packs):** when the running Rerail is outside `core`, sessions skip `.rerail/` and `rerail scan` fails with one clear message: `"This repository needs Rerail ≥ X (you have Y). Run rerail update."`
   - Recorded copies from a main checkout carry or check that main checkout's `.rerail/rerail.json` range, so linked worktrees on older branches get the same upgrade message instead of a raw schema refusal.

3. **Upgrade and format-change path (planned when a breaking format change lands).**
   - `rerail update` never writes or rewrites files in any repository or worktree.
   - Any breaking rule-format change (`rerail.policy/v1` → `v2`) ships with at least one dual-read release that loads both formats side by side, plus an explicit `rerail rules migrate` command.
   - **Team repositories (`.rerail/`):** one person runs `rerail rules migrate` in a single checkout of the repository; it updates `.rerail/rules/` only in that checkout and bumps `.rerail/rerail.json`, committed through normal Git review. Other checkouts and teammates pick it up via `git pull`.
   - **Personal rules (`~/.rerail/`):** because personal rules live strictly on this machine outside any shared Git repository, upgrades and migrations run automatically on personal rules on first run if they have not already been migrated (idempotently, tracked so each migration runs once per machine, with a backup before writing). That covers both the one-time move from legacy SQLite `library_rules` into the filesystem layout (#1608) and future rule-format migrations on personal rules.
   - **Format invariants:** every rule format keeps a top-level string `"id"` in JSON documents (and `.policy "<id>"` in `.rerail` documents) so an older Rerail's `rowStands` preserves recorded rows rather than deleting them on downgrade; `rerail rules migrate` preserves rule IDs so worktrees on older branches never run both old and new IDs at once.

4. **Personal (individual) rules — single filesystem loader across two paths (experimental gate in PR #1575; full filesystem model in #1608).**
   - Personal rules live on the filesystem under `$RERAIL_HOME` (`~/.rerail/`) using the **same `.rerail`-shaped layout and loader** as a repository's `<repo>/.rerail/`: a `rules/` folder holding `.rerail` / `.json` rule files plus a symmetric config file declaring packs/folders and **which repositories** (or all repositories) each personal rule or pack runs on. One loader pattern applies to both roots (`<repo>/.rerail/` and `~/.rerail/`), so SQLite (`rerail.sqlite`) stays runtime state (sessions, violations, checkouts, recorded copies) rather than where users author rules.
   - `/rerail-create` continues to default to `<repo>/.rerail/rules/` (team rules); personal rules are explicit opt-in so coding agents never silently put team rules in `~/.rerail/` or dirty team repositories with personal rules.
   - A personal rule may not take a team rule's id (`409 team-rule-id-taken` in `library_rules_upsert`, and refused in `rerail rules add`). If a team later commits a `.rerail/rules/` rule with the same id, `.rerail/rules/` wins while the worktree pack is on (`rule-configuration.ts`), and the dashboard and status surface the shadowed state (#1608). Repository and checkout settings (`on`/`off`, `mode`) remain how a person overrides a team rule.
   - **Staged rollout:** PR #1575 keeps personal rules marked **experimental** behind `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1` (`personalRulesEnabled()` in `src/engine/experimental-features.ts`, gating the legacy SQLite creation path; off by default so `409 new-rules-in-repo` remains the default). #1608 moves personal rules to the shared filesystem loader at `$RERAIL_HOME`, runs the one-time migration from legacy SQLite `library_rules` on first run after upgrade, and retires the legacy `rerail rules move` nag for personal rules before graduating out of experimental.

5. **Compatibility and rolling-window upgrade verification (built, PR #1575).**
   - Fast unit tests verify that an older Rerail opening a database containing `checkout_rule_files` reads, writes, and cascade-deletes checkouts cleanly, and that future-format rule files or stored copies do not cause older Rerails to delete recorded rows or modify working-tree files.
   - The release upgrade journey (`journeys/flows/update-and-leave.journey.ts`, backed by `resolveRollingUpgradeCores` in `scripts/release/candidates/candidate-set.mjs`) tests upgrading from a rolling window of recent published stable releases (`latest`, the two releases preceding `latest`, and the oldest supported updater floor `0.2.1`), asserting that `rerail update` touches zero repository files, preserves rules/history/steering, and spreads uncommitted main-checkout `.rerail/rules/` to linked worktrees after the upgrade.

## Rejected

- **`.rerail/rules/rerail.json`:** older Rerails read every `*.json` directly inside `.rerail/rules/` as a rule document and would emit a schema error on the manifest itself.
- **Exact Rerail version pinning in `.rerail/rerail.json`:** blocks developers who update Rerail ahead of a repository unless core auto-switches versions per repo.
- **Soft gate in sessions + hard gate in CI:** two code paths to maintain and confusing partial enforcement locally compared to CI.
- **Auto-rewriting `.rerail/rules/` across checkouts during `rerail update`:** dirties working trees on the user's machine without consent.
- **Deleting `checkout_rule_files` rows on a Rerail version change:** drops last good copies of broken files and breaks downgrade/re-upgrade continuity.
- **Gitignored local files inside `<repo>/.rerail/` for personal rules:** forces `.gitignore` juggling per repo and does not automatically span sibling worktrees or clones of the same repository on this machine.
- **Keeping SQLite `library_rules` as the permanent authoring store for personal rules:** splits team rules and personal rules across two different storage models and loaders instead of applying one filesystem loader to `<repo>/.rerail/` and `~/.rerail/`.

## Checked

- `test/engine/storage/database-baseline.test.ts`: an older Rerail (pre-`checkout_rule_files` schema) opens a database holding populated `checkout_rule_files` rows writable and read-only, reads and writes its own tables, cascades `checkout_rule_files` cleanly when deleting a checkout, and preserves remaining rows.
- `test/engine/catalog/repository-rules/recorded-rules.test.ts`: a future-format rule file (`rerail.policy/v2`) with the same top-level `"id"` preserves the previously recorded row and leaves working-tree files untouched; a stored copy from a newer Rerail (`rerail.policy/v2`) is skipped under the main checkout's path while other recorded rules keep running and the row stays intact.
- `journeys/support.test.ts` and `journeys/flows/update-and-leave.journey.ts`: `resolveRollingUpgradeCores` selects the rolling window of published releases (`latest`, prior two releases, and the `0.2.1` floor), and `update-and-leave` verifies zero repo-file writes during `rerail update` plus uncommitted main-checkout `.rerail/rules/` steering linked worktrees after upgrade.
