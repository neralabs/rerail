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

- Without `--apply` it shows the plan: for each step what it would write, the diff of each file, and each rule, setting
  and pack it would move, keep or refuse, with why. At a terminal, it then asks whether to apply your computer's part.
  `--dry-run` shows the plan and never asks; `--json` prints it as a `rerail.migrate/1` document.
- Without `--only`, the plan also reports an installed-pack refresh pending for the running core. `--apply`, or
  confirming the interactive plan, runs the existing pack updater; planning and `--check` use only filesystem state.
  A failed refresh exits 1, remains pending and can be retried. `--only` limits the named source-migration steps and
  excludes this global installed-pack refresh.
- `--apply` applies the steps of your computer. The steps of the repository write files every teammate's Rerail reads,
  so they wait until you add `--repository-files`: that says everyone who scans the repository runs this release.
  The configuration step is last, since a release before 0.3.0 reads no packs from `.rerail/rerail.json` and would
  then scan the repository without them. It also waits for earlier unresolved repository reports: a late configuration
  repair must not enable an earlier skipped step only on rerun. If the existing manifest is itself their blocker,
  review `rerail migrate --only configuration`, repair it with
  `rerail migrate --apply --repository-files --only configuration`, then rerun the complete plan.
- Before a step writes, `rerail migrate` copies each file it changes, and the database when the step changes it, into
  `~/.rerail/backups/migrate-<time>-<pid>/`, listed in its `backup.json`. To undo, copy them back.
- Run again, it finds nothing left to do and writes nothing. A run stopped part way (a crash, Ctrl-C, a full disk) is
  finished by the next one. Configuration uses two file operations: a stop after writing `rerail.json` but before
  removing `packs.json` leaves a tree newer readers refuse loudly until the rerun completes it. This is resumable,
  not a multi-file atomic transaction. Two runs on one computer at once: the second stops at once and says so.
- A step that needs your choice (whether a rule is the team's or yours alone) asks at a terminal; elsewhere it waits
  and prints the `--choose <question>=<answer>` that answers it. Nothing is guessed.
- It exits 1 when it refused something (each says why and what to do), when a step failed, or with `--check` when a
  step `--apply` would run has something to do. A step waiting for `--repository-files` or for an answer is not a
  failure.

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

The database schema remains additive. Mechanical personal-rule ports preserve the original legacy-readable row
payload while the target reads its converted projection. Authored personal edits, including JSON edits, are
conservatively flagged when legacy compatibility is not established. Managed activation of a core before 0.3.0
refuses those flagged rules by id. An arbitrary older binary cannot be made to understand a newer rule by a file it
ignores.

Repository migration is not reversible merely by downgrading the core. In particular, 0.2.7 ignores
`.rerail/rerail.json`; after `configuration` removed `.rerail/packs.json`, it can silently scan without those packs.
Do not pull a migrated repository into an older scanner. Restore the repository files too when reverting the team's
migration. `rerail.sqlite.pre-update` and `rerail migrate`'s backups hold the files as they were before.

Older `content-v*.sqlite` caches are retained: an older runtime may still use them, including during a downgrade.
They are caches, not missing migrations. Nested packs still need explicit `path` entries in the repository's
configuration; this upgrade does not discover and add them automatically.
