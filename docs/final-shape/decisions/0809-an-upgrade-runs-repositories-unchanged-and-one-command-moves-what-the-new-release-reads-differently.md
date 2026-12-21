# 0809. An upgrade runs repositories unchanged, and one command moves what the new release reads differently

Status: decided (2026-12-18) by a maintainer. Builds 0797 §3 (the upgrade path, `rerail rules migrate`) as `rerail
migrate`, and records the rule-pack gate 0.3.0 added without a decision. Complements 0798 (`.engine`), 0800 and 0807
(`.rerail/rerail.json`, `rerail config migrate`).

## Intro

npm's `latest` is 0.2.7. The next release promoted to it takes every default-channel machine across 0.3.0 to 0.3.3 at
once, each machine on its own day, so a team on two releases is the normal case. What those releases changed, for a
person who upgrades:

1. **Rule packs kept in a repository.** 0.3.0 refuses a pack whose `package.json` core range admits a release before
   0.3.0 and that ships `.rerail` rules (`RERAIL_PACK_CORE_FLOOR`, `admitsPreBreakingCore`), and tells the person to
   run `rerail packs update`. For a published pack that advice works. For a pack kept in the repository it cannot:
   every range 0.2.7 satisfies admits a release before 0.3.0, so no range runs on both, and a team that edits the
   range for 0.3 loses the pack on every machine still on 0.2.7. A pack with `pack.json` and no `package.json` is
   refused too.
2. **The configuration.** `.rerail/packs.json` can move into `.rerail/rerail.json` (0800, 0807). A release before 0.3.0
   reads neither the manifest nor its packs and scans without them (0800 §7).
3. **The rule language.** 0.3.0 changed `.rerail`'s semantics (typed columns, cross-file relations, embedded
   documents). Some 0.2 rules still compile and mean the same; some compile with a lint; some do not compile. 0.2.7
   ignores `.engine`, so `.engine` cannot keep a 0.3-only rule away from it.
4. **Custom rules.** Rules a person made with 0.2.x live in this computer's database (`library_rules`), with their
   attachments and settings. 0797 §3–4 makes files their source of truth: the team's in `<repo>/.rerail/rules/`,
   a person's own in the Rerail home.
5. **What did not change.** The database schema is additive since 0.2.7 (`PRAGMA user_version` unchanged), every
   shipped pack and rule id is unchanged, and the shape of rule settings (`on`, `mode`) is unchanged.

0797 §3 promised a dual-read release and a `rerail rules migrate` command for a breaking format change. 0.3.0 shipped
neither, and the pack gate in (1) is recorded in no decision.

## Decision

1. **An open core range does not force a repository rewrite.** A compatible repository pack needs no range edit
   merely because the range also admits 0.2.7. Its rules are read individually on the new release; rules that cannot
   load are named. This does not promise unchanged findings for every rule-language construct across 0.3.0.
   - **A pack kept in the repository is judged by its rules, not by a range.** The pre-0.3.0 gate of item (1) applies
     to published packs alone, whose remedy (`rerail packs update`) exists. A pack a repository lists by `path` runs on
     a core its range admits by semver, prereleases included (`>=0.2.1` admits 0.3.4), and each of its rules loads, or
     is refused on its own and named with why, as a rule in `.rerail/rules/` is. A rule whose `.engine` is newer than
     the engine is refused alone, never its whole pack.
   - A refusal of a pack kept in the repository names the file to change and a change that fixes it, never
     `rerail packs update`.
   - Set-up offers a repository's packs as ready only when the session's catalog loads them: one reader of a pack's
     verdict (0800 §4).
2. **This computer's state moves on its own, once.** What lives only on this computer (the custom rules in its
   database, the packs installed in its home) is migrated by Rerail at its first run after an update, idempotently,
   with a backup first, under the home's lock (0797 §3). `rerail update` may write the home and the database; it
   writes no repository file.
3. **A repository's files move only by command, for the team, after the team.** Rewriting `.rerail/rules/`, the
   repository's packs or its configuration is one person's change in one checkout, committed through review, made
   once every teammate, CI job and scanner of the repository runs the release that writes it.
4. **One command: `rerail migrate`.** `rerail migrate [--apply | --dry-run | --check] [--repository-files] [--json]
   [--repo <dir>] [--only <step>[,<step>]] [--choose <question>=<answer>]... [--all-repositories]`.
   - Its steps, in this order: `personal-rules` (this computer: database rules into the home, item 2), `custom-rules`
     (the rules a person chooses for the team, into `.rerail/rules/`), `repository-packs`, `rule-syntax` (the
     repository's rule files to this release's language), `configuration` (`.rerail/packs.json` into
     `.rerail/rerail.json`, through `rerail config migrate`'s own planner). The configuration is last: it is the one
     step a release before 0.3.0 cannot follow.
   - Each step plans from what is on disk and writes nothing while planning. The default machine-only plan discovers
     repository rule files without native compilation or tests, reporting that validation is deferred rather than
     claiming the files are validated. An explicit repository preview (`--dry-run --repository-files`), selected
     steps (`--only`), and `rerail rules migrate` obtain the full native-validated syntax plan: each file's diff and
     each rule, setting and pack moved, rewritten, kept or refused, with the reason and fix. Direct syntax-planner
     callers retain full validation by default; applying a discovery plan validates before writing. `--apply` applies
     this computer's steps; repository writes still require `--repository-files`, the statement in item 3.
   - Before a step writes, existing files and the existing database it changes are copied into
     `<home>/backups/migrate-<time>-<pid>/`, listed in `backup.json`. File records with `copy: null` retain prior absence,
     including a newly created database and sidecars. Later steps cannot replace that absence with an after-image.
     Undo requires quiescent writers: remove absent-before paths, restore recorded file copies, and restore a saved
     database without stale WAL/SHM files. Every write goes through one writer: a file is
     replaced whole (a temporary file renamed over it) and left alone when it already holds the text; a database
     change is one transaction.
   - After a step applies, it is planned again; a plan with something still pending is reported as a step that did not
     finish, a bug. So a second run writes nothing, and a run stopped between writes is finished by the next.
     Configuration is resumable, not multi-file atomic: after writing the new manifest and before removing the old
     packs file, newer readers refuse both lists until a rerun removes the matching old list. Differing lists stay
     refused for the person to reconcile.
     Configuration also waits when an earlier repository step refused, failed, did not converge or is waiting for an
     answer. Otherwise a late gate repair can enable that skipped step only on rerun, breaking whole-command
     idempotence. An invalid manifest can be repaired first by explicitly selecting `--only configuration`.
   - One run at a time per home (`locks/migrate.lock`): a second is refused at once.
   - A choice the data cannot make (whether a rule is the team's or a person's) is a question: asked at a terminal,
     else answered with `--choose <question>=<answer>`; unanswered, the step waits, and nothing is guessed.
   - It exits 1 when installed-pack refresh fails, an applicable step refuses an item, fails or does not finish, or,
     with `--check`, when a step `--apply` would run has something to do. A repository step without consent and a step
     waiting for an answer are not failures; deferred validation is not a success claim. `--json`
     prints `rerail.migrate/1`.
   - It runs on the invoked Rerail, like configuration checking and scanning, rather than forwarding a new npm/npx
     installation's migration command into an older managed CLI that does not know it.
   - Without `--only`, installed-pack refresh pending for this core is included in the plan and `--check`; the
     existing pack updater is called only after explicit or interactive apply consent. A failed refresh remains
     pending and exits 1. `--only` excludes that global refresh and limits the named source-migration steps.
5. **Pending is said where the person looks.** Each step has a detector that compiles no rule and uses no network
   (`src/engine/migration/pending-migrations.ts`). `rerail update` and `rerail status` print one line for this
   computer's steps (`run rerail migrate --apply`) and one for the repository's (`rerail migrate shows the plan … with
   --repository-files once everyone who scans it runs <release>`); the dashboard's Overview shows the same from
   `GET /api/migrations`.
6. **What every migration keeps.**
   - Ids: a rule, pack or setting keeps its id; a moved rule is never run under two ids.
   - Nothing silently dropped: each rule that ran before runs after, or is named with why and what to do.
   - Settings: every `rule_settings` and `rule_attachments` row resolves to the same rule or pack, in the same
     repository, checkout and folder.
   - Idempotent and resumable, as item 4 checks after every step.
   - No repository file written by `rerail update`, a session, or anything but `rerail migrate --repository-files`
     and the commands it is made of (`rerail config migrate`).
   - Downgrade: mechanically ported personal rules retain their original 0.2.7-readable row payload and a separate
     target projection; `PRAGMA user_version` is not raised. Staged core metadata declares
     `rerailCapabilities.personalRuleFiles: 1` when it implements this reader. A version floor is insufficient:
     unmarked 0.3 readers can reject the retained 0.2 syntax or read stale pre-edit data. Only validated 0.2.7 rollback
     may use unchanged mechanical originals; authored/new/unsynchronized rules and unmarked, unvalidated readers are
     named and refused under the same native home lock before activation. A declared capable reader needs no inventory
     check, so first install/repair still works without a source engine; an unmarked target fails closed until safe
     native locking is available. Arbitrary older binaries cannot be gated.
   - Repository downgrade has a hard limit: after the consented configuration migration, 0.2.7 ignores
     `rerail.json` and may silently scan without packs. Consent is a rollout prerequisite, not a guarantee against
     later arbitrary downgrades or pulling migrated files into an old checkout.
   - No key an older reader's strict schema refuses (`tags`, `languages` in a repository's `pack.json` or JSON rules)
     is added by a migration while such readers may scan the repository.
7. **Per-rule `on` and `mode` in the repository** (0800 §8's next step) is a prerequisite of moving a rule that is off
   into `.rerail/rules/`: until it exists, such a rule stays on this computer and is reported, not moved.
8. **Installed-version reports are not new pins.** Adding this computer's selected packs to the repository writes
   versionless entries following the channel, retaining attachment folders and existing explicit pins/configuration.
   Installed versions appear only in the report.
9. **Old content caches are retained.** An active older runtime can still use `content-v*.sqlite`; deleting those
   caches is not a prerequisite of migration. Nested repository packs still require explicit configuration paths.

## Rejected

- **Editing a repository pack's range to make 0.3 accept it:** every range 0.2.7 satisfies intersects `<0.3.0-0`, so the
  edit drops the pack on every 0.2.7 machine. A range trick (`>=0.2.1 <0.3.0-0 || >=0.3.0-0`) fails the same test.
- **Migrating repositories during `rerail update`, or at a session's start:** writes into working trees without their
  owners asking (0797 §3), and moves a team before its slowest member.
- **One `--apply` for every step:** a person who just updated would rewrite files their teammates' older releases read
  differently; the configuration step alone makes 0.2.x pass scans without packs.
- **A command per format (`rerail config migrate`, `rerail rules migrate`, `rerail rules move`) and no single entry
  point:** the person has to know which formats changed between their two releases. The per-format commands stay
  for the cases they serve; `rerail migrate` plans through the same functions.
- **Guessing whether a database rule is the team's:** a wrong guess either dirties a team repository with a personal
  rule or hides a team rule on one machine. The default keeps it on this computer, which writes nothing shared.
- **Writing the plan's files without a backup because Git has them:** uncommitted edits and the database are not in
  Git.

## Checked

- `test/engine/migration/upgrade-migration.test.ts`: a plan writes nothing; an applied plan is not pending when planned
  again, and a second run makes no write; a run stopped before each write, run again, leaves the same files as one
  run; a step of the repository's waits without `repositoryFiles` while one of this computer's applies; an unanswered
  question waits and an answered one applies; a step still pending after it applied is reported as not finished; the
  backup holds each changed file as it was; a second run on the same home is refused while one runs.
- `test/cli/migration/migrate-cli.test.ts`: on a repository with `.rerail/packs.json`, `rerail migrate`, `--dry-run`
  and `--apply` show the configuration step with its diff and leave the repository as it is; `--check` exits 0, and 1
  with `--repository-files`; `--apply --repository-files` writes `.rerail/rerail.json`, removes `.rerail/packs.json`,
  keeps a backup in the home, and a second run is a no-op; the lines `rerail update` and `rerail status` print name the
  pending step and are gone once it is applied.
- `test/cli/config/config-cli.test.ts`: `rerail config migrate`, now planned by `planConfigMigration`, says and writes
  what it did before.
