# Upgrading Rerail

How to move from one Rerail release to a later one, and what `rerail migrate` does. The design is decision
[0809](final-shape/decisions/0809-an-upgrade-runs-repositories-unchanged-and-one-command-moves-what-the-new-release-reads-differently.md).

## In short

1. Run `rerail update`. It installs the new release and updates your installed rule packs to versions made for it. It
   copies your database to `~/.rerail/rerail.sqlite.pre-update` first, and it never writes a file in a repository.
2. Run `rerail migrate` in a repository you work in. It shows what your computer's Rerail and that repository need,
   writing nothing. Then run `rerail migrate --apply`: it applies your computer's part, copying everything it changes
   first.
3. Keep working without rewriting the repository just to satisfy a pack's open core range. Repository packs are
   checked rule by rule; a rule this engine cannot read is named, not silently dropped. Rule-language changes can
   still change findings: inspect the migration plan and run the rules' tests before choosing a syntax port.
4. Later, once every teammate, CI job and scanner of a repository runs the new release, one person runs
   `rerail migrate --apply --repository-files` in one checkout of it and commits what it wrote, through review like any
   change. Teammates get it with `git pull`.

`rerail update`, `rerail status` and the dashboard's Overview say when a migration is pending and name the command.

## What `rerail migrate` does

```
rerail migrate [--apply | --dry-run | --check] [--repository-files] [--json] [--repo <dir>]
               [--only <step>[,<step>]] [--choose <question>=<answer>]... [--all-repositories]
```

It runs in the checkout of the folder you are in (`--repo <dir>` for another), and plans every step from what is on
disk now:

| Step | Kind | What it moves |
|---|---|---|
| `personal-rules` | this computer | custom rules an earlier Rerail kept in its database, into files in your Rerail home |
| `custom-rules` | the repository | rules you choose to share with the team, from your computer into `.rerail/rules/` |
| `repository-packs` | the repository | the rule packs the repository keeps in its own folders |
| `rule-syntax` | the repository | the repository's rule files, to the rule language of this release |
| `configuration` | the repository | `.rerail/packs.json` into `.rerail/rerail.json` ([repository packs](repository-packs.md#the-file)) |

- Without `--apply` it shows the plan. Default machine-only planning discovers repository rule files without compiling
  them or running their tests, and labels native rule-language validation as deferred. Preview the complete repository
  syntax changes and refusals with `rerail migrate --dry-run --repository-files` or `rerail rules migrate --dry-run`.
  Explicitly selected steps (`--only`) also get their complete preview. A full preview shows each file's diff and each
  rule, setting and pack it would move, keep or refuse, with why; it writes nothing. At a terminal, the default plan
  asks whether to apply your computer's part. `--dry-run` never asks; `--json` prints a `rerail.migrate/1` document.
- Without `--only`, the plan also reports an installed-pack refresh pending for the running core. `--apply`, or
  confirming the interactive plan, runs the existing pack updater; planning and `--check` use only filesystem state.
  A failed refresh exits 1, remains pending and can be retried. `--only` limits the named source-migration steps and
  excludes this global installed-pack refresh.
- `--apply` applies the steps of your computer. The steps of the repository write files every teammate's Rerail reads,
  so they wait until you add `--repository-files`: that says everyone who scans the repository runs this release.
  Configuration waits for unresolved repository steps. If the existing manifest blocks those steps,
  review `rerail migrate --only configuration`, repair it with
  `rerail migrate --apply --repository-files --only configuration`, then rerun the complete plan.
- Before a step writes, `rerail migrate` copies existing files it changes, and the database when it already exists and
  changes, into `~/.rerail/backups/migrate-*/`. Its `backup.json` records each path's before-run state in `files`
  (`copy: null` means that path did not exist before the run, even if later steps rewrote it). Daemon sync backups keep
  the same before-run `files` entries and append later overwritten copies under `history` (and per-rule row arrays in
  `personal-rules.json`, oldest first). To undo a run, first stop Rerail and close editors/agents that could write these
  files. Follow `files`: remove paths whose `copy` is null and restore the other listed copies to their original paths.
  If `database` names a saved database, remove the home's `rerail.sqlite-wal` and `rerail.sqlite-shm` while writers are
  stopped, then restore that database copy as `rerail.sqlite`. Review the restored repository with Git before restarting
  scanners.
- Close editors, agents and older daemons before `--apply`: the lock cannot stop other programs writing files.
  Run again, it finds nothing left to do and writes nothing. A run stopped part way (a crash, Ctrl-C, a full disk) is
  finished by the next one. Configuration uses two file operations: a stop after writing `rerail.json` but before
  removing `packs.json` leaves a tree newer readers refuse loudly until the rerun completes it. This is resumable,
  not a multi-file atomic transaction. Two runs on one computer at once: the second stops at once and says so.
- A step that needs your choice (whether a rule is the team's or yours alone) asks at a terminal; elsewhere it waits
  and prints the `--choose <question>=<answer>` that answers it. Nothing is guessed.
- It exits 1 when an applicable step refused something or failed, or with `--check` when a step `--apply` would run
  has something to do. Repository problems remain visible without `--repository-files`, but do not fail a
  machine-only run. A step waiting for repository consent or an answer is not a failure.

## Teams on two releases at once

Teammates update on their own schedule, and a CI job or a hosted scanner may pin a release. Until the repository's
files are migrated, each release runs the repository as it did. Once they are, a release that cannot read them refuses
them and says to update, with one exception: a release before 0.3.0 reads neither `.rerail/rerail.json` nor the packs
it lists, and scans with `.rerail/rules/` alone. That is why the repository's steps wait for `--repository-files`.

| The repository's files | 0.2.x | 0.3.0, 0.3.1 | 0.3.2, 0.3.3 | 0.3.4 and later |
|---|---|---|---|---|
| as they are (`.rerail/packs.json`, rules as written) | runs them | runs them, but for a pack kept in the repository whose `package.json` admits a release before 0.3.0 | the same | runs them |
| after `configuration` (`.rerail/rerail.json` with `packs`, `core` `>=0.3.2-0`) | runs `.rerail/rules/` only, without the packs | refuses, says to update | runs them, as above | runs them |
| with `channel` or a pack without `version` (`core` `>=0.3.3-0`) | runs `.rerail/rules/` only | refuses, says to update | 0.3.2 refuses and says to update; 0.3.3 runs them, as above | runs them |

A rule pack kept in the repository is judged by its rules from 0.3.4: one whose rules load runs whatever release before
0.3.0 its `package.json` also admits. Releases 0.3.0 to 0.3.3 refuse such a pack, so a team that wants those releases
to run it updates them to 0.3.4.

## Going back to an earlier release

Mechanical personal-rule ports keep originals for supported 0.2.7 rollback. Older 0.3 releases and pre-feature main
builds do not read the converted home files: managed activation refuses them once personal rules are ported, even
without authored edits. Authored or new personal rules need a file-aware release. An arbitrary older binary can
bypass these managed checks.

A file-aware release can repair an installation even when the running engine is unavailable. Activating an
unmarked older core still needs a working engine for its compatibility lock; run that command from a working Rerail.

Restore repository files as well as the core when reverting a team migration: 0.2.7 ignores `.rerail/rerail.json`
and can scan without its packs. Use Git, `rerail.sqlite.pre-update` and the migration backups. See
[decision 0809](final-shape/decisions/0809-an-upgrade-runs-repositories-unchanged-and-one-command-moves-what-the-new-release-reads-differently.md)
for the compatibility contract.

Older `content-v*.sqlite` caches are retained: an older runtime may still use them, including during a downgrade.
They are caches, not missing migrations. Nested packs still need explicit `path` entries in the repository's
configuration; this upgrade does not discover and add them automatically.
