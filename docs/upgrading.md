# Upgrading Rerail

How to move from one Rerail release to a later one, and what `rerail migrate` does. The design is decision
[0809](final-shape/decisions/0809-an-upgrade-runs-repositories-unchanged-and-one-command-moves-what-the-new-release-reads-differently.md).

## In short

1. Run `rerail update`. It installs the new release and updates your installed rule packs to versions made for it. It
   copies your database to `~/.rerail/rerail.sqlite.pre-update` first, and it never writes a file in a repository.
2. Run `rerail migrate` in a repository you work in. It shows what your computer's Rerail and that repository need,
   writing nothing. Then run `rerail migrate --apply`: it applies your computer's part, copying everything it changes
   first.
3. Keep working. Your repositories run as they are: their `.rerail/rules/`, the rule packs they keep in their own
   folders and their `.rerail/packs.json` keep their meaning, so teammates still on an earlier release and you run
   the same rules from the same commit.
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
- `--apply` applies the steps of your computer. The steps of the repository write files every teammate's Rerail reads,
  so they wait until you add `--repository-files`: that says everyone who scans the repository runs this release.
  The configuration step is last, since a release before 0.3.0 reads no packs from `.rerail/rerail.json` and would
  then scan the repository without them.
- Before a step writes, `rerail migrate` copies each file it changes, and the database when the step changes it, into
  `~/.rerail/backups/migrate-<time>-<pid>/`, listed in its `backup.json`. To undo, copy them back.
- Run again, it finds nothing left to do and writes nothing. A run stopped part way (a crash, Ctrl-C, a full disk) is
  finished by the next one. Two runs on one computer at once: the second stops at once and says so.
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

The database keeps every table an earlier release reads; no step deletes a row an earlier release needs. An earlier
release opens it, and runs the rules it can read. `rerail.sqlite.pre-update` and the `rerail migrate` backups hold
the files as they were before.
