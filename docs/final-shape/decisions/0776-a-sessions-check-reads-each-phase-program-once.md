# 0776. A session's check reads each phase program once, makes no digest nothing reads, and keys Django's names by the modules a file reads

Numbered 0729 where it was written.

Status: built. Follows decision 0728 (a session's check after an edit repeats no work its unchanged inputs gave),
whose Gaps it narrows. Builds on 0677 and 0710 (`py_names`, keyed reads), 0665 (a memo entry keyed by the settings
it reads) and 0168 (a batch's policies run as one pack).

## Intro

Decision 0728 left, on a 4-core box with the engine on 2 threads (the same scripts and corpora): the three
TypeScript-tree packs at 1.02–1.05 s after a one-file edit, Django at 4.7–5.1 s (1.7 s unchanged), Python at
13.4–17.5 s (3.0 s unchanged) in 2.4 GB. Each check was traced run by run (`RERAIL_TIMELINE` marks; each phase's
export rows and each file's memo misses written out), first to answer whether an edit's `py_names` rows really change.

- **The rows an edit changes are its own.** Appending `def steer_probe(...)` to `rest_framework/generics.py` adds
  exactly one row each to `py_names__exports`, `__exported_name`, `__defined` and `__plain_def` (module
  `rest_framework.generics`, name `steer_probe`), and one to `struct__def`, `struct__param`, `types__binds`,
  `types__owner`, `types__sig`; `points_to__proven_type_at` gains the new function's four. No other row, key or atom
  moves. The 17 Python files evaluated again are the edited one and the 16 whose `reads_at` rows name
  `rest_framework.generics`: their memo entries are keyed by every row of the modules they read (0665, 0710), and a
  name was added to one. The rows' meaning changed, so nothing is to be fixed in their keys; what a file reads of a
  module is the module's rows, not the names it resolves (see Gaps).
- **Django's phase read every module's names.** `dj_names`' file-local rules resolved a name through an import by
  `py_names__exports(m, x, q)` and `__exported_name(m, x)` with m split off the name, and `receiver_fn` read
  `py_names__defined(m, f)` with m its head's: a read of every module's rows (`SettingsScope::Of`, `All`). A function
  added anywhere missed 154 of the 155 files' entries for four relations (`dj_app_cls_here_at`, `dj_rcv_hook_at`,
  `dj_task_base_here_at`, `receiver_fn_at`): this was the phase whose file-local part read none of its files from the
  memo, and the 96 partial hits decision 0728 saw.
- **Each program read and lowered every phase program it reads.** A phase's run is shared by the batch (0728 §1),
  but each reader first read the phase's text (`settings::program_text`, its include graph by phase 0), lowered it
  (`rr::parse`), and did so again for each phase that one reads (`checked`, `loads_documents`); phase 1 read
  `sources.rerail` the same way. 18–50 ms a program: about 0.5 s of the Python pack's unchanged check (29 programs).
- **A digest nothing reads.** A run whose cross-file part answers requests (Django's main program, `points_to`)
  digested each document's rows of the cone's per-file relations at its end (`cone_digests`, `Report::cone_inputs`):
  0.23 s and 0.11 s of Django's unchanged check. No reader of the report reads it.

## Decision

1. **`dj_names` reads a module where the file's `reads_at` rows name it** (`phases/dj_names.rerail`), as
   `python/names`' `export_at` does: `dj_resolved_name`, `dj_name_exported`, `dj_rcv_sender`,
   `dj_rcv_sender_exported` and `dj_rcv_fn` join `docof(n, d), doc(d, p, _), py_names__reads_at(p, m)` before the
   module's rows, and `receiver_fn` reads `py_names__defined(m, f)` at the connecting call's file's `reads_at`. Every
   module a name through an import ends in is one the file imports, one above it, or one below what it binds, and the
   module defining a receiver is its own or one it imports (decision 0728 §6): the same rows, now keyed by the modules
   the file reads (`SettingsScope::OwnFile`).
2. **A session keeps each phase program read and lowered** (`phases::parsed`, `session::kept_phase`), on its `Handle`
   as its phase exports and groupings are, by the program's file, while that file and every file its text includes
   read as they did (one `stat` each, `LibraryFile::now`). `wanted`, `phase_program`, `loads_documents` and
   `source` (phase 1's `sources.rerail`) read through it. Outside a session each read is its own, as before.
3. **`Report::cone_inputs` and `cone_digests` are gone.** A pure deletion: `run_observed` went from 6,511 lines and
   2,153 condition tokens (`if`, `&&`, `||`, `for`, `while`, `=>`, `?`) to 6,506 and 2,152.
4. **A phase runs with the exports its readers read in this check or the one before** (`session::phase_exports`,
   `session::check`): 0728 §1 remembered every export any reader ever read, so a rule turned off kept its phase making
   its exports for the session's life. A check is a `runRr` request (`rr_host::run`), whose option groups each run a
   batch of their own; a batch outside a request (a command's `run-policies`) is a check of its own. Counted by batch
   at first, a request of three groups whose readers read different exports of a phase forgot its first group's
   exports by its third, so each group ran the phase with an export set of its own, a program of its own, at every
   check. The Django pack as three groups (9, 8 and 8 rules, three batches a check, the release CLI's `run-policies`
   lines in one session): unchanged checks 7.4–8.6 s, 11.1–11.9 s after an edit; with one export set for the
   check's groups, as `check` keeps it, 2.6 s and 6.3–7.1 s.

## Measured

As decision 0728 measured (the same box, scripts and corpora: 4 cores, 11 GB, the engine on 2 threads, the release
CLI, `RERAIL_TAPE_CACHE=off`; a session's cold first run, an unchanged run, then four one-file edits). Before: decision
0728's table.

| pack (rules on) | corpus | after a one-file edit, before → after | unchanged | session's peak memory |
|---|---|---:|---:|---:|
| the three together (67) | TypeScript tree | 1.02–1.05 s → 0.82–1.06 s | 0.78 → 0.79 s | 1.5 → 1.6 GB |
| django (25) | Django REST framework | 4.7–5.1 s → 3.4–4.0 s | 1.7 → 1.17 s | 1.6 → 1.5 GB |
| python (317) | Django REST framework | 13.4–17.5 s → 13.4–17.4 s | 3.0 → 2.84 s | 2.4 → 2.5 GB |

The complexity, TypeScript and JavaScript packs alone were not measured again: nothing here changes a run of theirs
but the phase programs read once (TypeScript's `tsx_names`).

The Python pack stays at 13–17 s after an edit: an edit's `py_names` rows really change (a function added is a new
name of its module), and every file that reads the module is evaluated again by each of the pack's 29 programs.
Dependency keys by name, what each file looked up of a module, are the route (Gaps).

## Gaps

- **Every pack's edit of a module re-evaluates the files that read it.** The rows an edit changes are the edit's own,
  and a file's memo entry is keyed by every row of each module it reads, though it resolves a handful of that
  module's names. Python's 29 programs each evaluate those 17 files again (0.1–3 s a program); Django's main program
  and its phases do too, `dj_names` now for 17 files, not 155. Keyed by what a file looked up, a module's new name
  would miss none of the 16 importers that never name it: a dependency the file's run records (the keys its reads of
  a setting bound, `name` with `module`), checked against the rows before the entry is taken. Not built.
- **The three TypeScript-tree packs together, 0.82–1.06 s.** Of the check: the edited file's chunks (0.2 s), the
  programs' preparation (0.25 s), six complexity programs whose language has no file in the tree (about 15 ms each),
  each pack's findings split and written per member (0.08 s).
- **Each program's fixed part.** Python's unchanged check is 29 programs of about 0.1 s: preparing the program
  (25 ms), its pack's findings read twice (split by member, then again for the members' suppressions, about 30 ms),
  binding the phases' exports again for each program (6 ms).

## Checked

- **Findings, the same.** The three TypeScript-tree packs', Django's and Python's: the session's runs (cold, unchanged,
  reverted; after the first edit) against runs with nothing kept on the same tree, and those against decision 0728's
  runs before and after the edit: 18 comparisons, each the same list (503 and 504, 1, 803).
- **The rule tests.** `rule_files_pass_their_own_tests` (the Python and Django packs' and the libraries' `.test`
  blocks): as before.
- **Tests.** `phases::tests::a_sessions_phase_program_is_read_again_once_its_file_changed` (a session's runs read
  the edited phase program, as a run of no session does); `session::tests::a_phases_exports_are_those_its_readers_read_since_the_last_check`
  (an export no reader read since the last check is no longer made; a check's three batches are one check, each
  running the phase with the same exports; another session's are its own).
