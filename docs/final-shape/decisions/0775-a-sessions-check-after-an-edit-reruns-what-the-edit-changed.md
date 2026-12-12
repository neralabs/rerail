# 0775. A session's check after an edit repeats no work its unchanged inputs gave, pack by pack

Numbered 0728 where it was written.

Status: built. Follows decision 0727 (a checkout's `.rerail` rules check each edit in a resident session), whose Gaps
it closes in part. Builds on 0063 (a session reruns what an edit changed), 0096 §3 (a session's statistics kept by
file), 0168 (a batch's policies run as one pack), 0183 (a warm batch recomputes nothing), 0263 (a library's relations
are closed), 0677 and 0710 (`py_names`, keyed reads) and 0702 (a phase makes only the exports its reader reads).

## Intro

Decision 0727 measured a warm session's check after a one-file edit on a 4-core box, 2 engine threads: the
complexity and TypeScript packs inside a hook's second, the JavaScript pack at 1.3–1.5 s, the three TypeScript-tree
packs together at 1.9–2.3 s, the Django pack at 25 s and the Python pack at 102–111 s with 6.9 GB, on Django REST
framework (586 files, 155 Python). Each was profiled run by run (`RERAIL_PROFILE`, one report a top-level run), and
each miss had a cause of its own that the session did not see:

- **A phase ran once a program.** The Python pack's 317 rules ran as 109 programs, and each ran the phases it reads
  (`py_names`, `struct`, …) as a run of its own, under a program of its own: the exports its reader reads are the
  phase run's outputs (0702), and two readers of different exports are two programs. The session kept each one's rows,
  so it ran and kept `py_names` about a hundred times.
- **A pack refused for one rule ran 82 rules alone.** 82 of the Python rules ask the same guests and are one group
  (0168); one of them, UP031, adds rules to `pct_value`, which pyflakes-format declares closed (0263). Alone, a rule's
  program is its own, libraries and all (`rr::read_file`), and the clauses extend its copy; in a pack the libraries
  are held once, every member's, and the pack is refused. A refused pack runs its members alone: 95 programs of one.
- **Every memo hit's export rows were held again.** A session counts each file's export rows into the cross-file
  part's inputs as its content changes (0096 step 3), so an unchanged file's memo hit holds nothing again. That keeper
  was made only for a run holding base relations for its cross-file part (`stored`); the JavaScript pack's 25-rule
  program holds none, so each run replayed all 595 memo hits' export rows, 64 MB of values, 0.8 s, edit or none.
- **The process's program caches were cleared at every check.** The combined program (32), the prepared program (16)
  and the planner's choices (16) are kept for the process, cleared whole when full. A check of the Python pack runs
  about 60 programs (its programs, their constants' runs, the phases): each cache was cleared within every check, and
  every program combined, prepared and planned again (7.7 s of the unchanged run's 10 s).
- **`pt_type_miss` fanned out.** Its rule joins each value position's types with each supertype of each of them
  (`pt_type_miss(n, u) :- pt_tsub(n, t0, u), type_of(n, t0), type_of(n, t), !pt_tsub(n, t, u)`): 292,152 rows to
  24,249,334 on Django REST framework, where `self` in a base class's method has the types of every subclass. Past the
  cross-file part's retained budget (0077), its stratum ran again at every check: 10.3 s of the Django pack's 14.2 s
  unchanged run.
- **A from-import read every module of its package.** `py_names`' `reads_at(p, m)` names the modules file p reads the
  phase's rows of, and a file's memo entry is keyed by those rows (0665, 0710). Its rule for the modules below one an
  import names took `from rest_framework import serializers`'s `rest_framework` too, so 72 of the 155 Python files
  read every module of `rest_framework`, and an edit of any missed all their entries: the Django pack evaluated 96
  files again after a one-line edit (6.2 s), each Python program as many.
- **A read of every module's rows missed on any setting's change.** A memo entry's relation that reads a setting
  through no key of its file's (`dj_class_at(d, m, mq) :- doc(d, _, _), py_names__class(m, mq)`, every class of the
  run) was keyed by every row of every setting (`SettingsScope::All`), so a function added anywhere (a `py_names__defined`
  row) missed the Django pack's entries of 96 files still, past the change above.
- **Each check read its policies and its findings' files again.** A batch reads each policy's header, guest requests
  and closed-relation check before its runs (`tools::policy_groups`), parsing the text three times; and the
  suppressions stage parses every file a finding is in (`rr_host::spans`). The three TypeScript-tree packs' check spent
  about 0.15 s there, with nothing changed.

## Decision

1. **A batch runs each phase once for its programs** (`phases::run_phase`). Within a batch (`phases::Batch`, every
   `run-policies` and `runRr` run), a phase's run over the same documents and settings (its program, the reader's
   language and options, phase 1's documents, what was handed down) is kept with its exports' rows: a reader of
   exports it made takes them, and a reader of others runs it again with those and every export read before. A
   session (`session::phase_exports`) remembers, per phase, every export its readers read, so each check after the
   first runs each phase once, with all of them, under one program the session keeps. An export's rows are the same
   whichever others the run makes: the rules it reaches are the same. A run taken again is reported with the plans and
   what the first run consulted, which the reader's record names.
2. **A rule that adds to a library's closed relation runs alone, and its group packs** (`tools::policy_groups`,
   `rr::adds_to_closed`): such a policy is a group of its own, as one whose own clauses ask for guests is.
3. **A session keeps its statistics by file wherever its run exports rows to the cross-file part**
   (`corpus::keeps_statistics`), base relations held or not, so the exports are counted by file and no memo hit holds
   them again. (A single call replacing the inline condition in `run_observed`; lizard cannot split that function, and
   its condition tokens went from 1,638 to 1,636.)
4. **The process keeps `PROGRAMS_KEPT` (128) programs combined, prepared and planned**: more than a check of the
   Python pack runs.
5. **`proven_type` counts instead of telling types apart pair by pair** (`python/points-to-solve.rerail`): u is a
   proven type of n when as many of n's types are subtypes of u as n has types. Every `pt_tsub(n, t, _)` row has
   `type_of(n, t)`, so the counts are equal exactly when no type misses. `pt_type_miss` is gone. Its strata are now
   the size of `pt_tsub`, and kept.
6. **`reads_at` reads below the modules an import binds, not below `from m import x`'s m** (`phases/py_names.rerail`,
   `bound`): `import pkg` binds pkg and `from pkg import sub` binds pkg.sub, whose modules below a name of the file's
   may end in; `from pkg import x` binds x alone. m itself, and the modules above it, are still read. Every name the
   file's rules resolve is in a module it imports, one above, one below what it binds, or one its exports' definitions
   are in, all still read; the Python and Django packs' rule tests (83) pass as before.
7. **A memo entry reads every file's rows of the settings it reads so, and of those alone** (`memo::SettingsScope::Of`):
   each key a relation reads carries the settings it stands for (`Reach`), and an entry is keyed by the file's own rows
   and every row of those settings (`SettingsDigests::of_these`). A relation still keyed by a column reads all, as
   before.
8. **A policy's grouping facts are kept by the session, a findings' file's parse for the process** (`rr::grouping`,
   on the session's `Handle` as its phase exports are, so they go with it; `rr_host::spans::parse`), by the text, while
   every library file it includes reads the same, and by the file's text.

## Measured

As decision 0727 measured (the same box, scripts and corpora: 4 cores, 11 GB, the engine on 2 threads, the release
CLI, `RERAIL_TAPE_CACHE=off`; a session's cold first run, an unchanged run, then four one-file edits: a function
appended, appended to again, another file appended to, the first restored). Before: decision 0727's table.

| pack (rules on) | corpus | after a one-file edit, before → after | unchanged | session's peak memory | nothing kept |
|---|---|---:|---:|---:|---:|
| complexity (8) | TypeScript tree | 0.19–0.21 s → 0.19–0.20 s | 0.19 → 0.17 s | 176 → 182 MB | 1.7 → 1.7 s |
| typescript (23) | TypeScript tree | 0.61–0.73 s → 0.52–0.57 s | 0.48 → 0.40 s | 1.0 → 1.0 GB | 39 → 40 s |
| javascript (36) | TypeScript tree | 1.28–1.52 s → 0.73–0.78 s | 0.87 → 0.61 s | 1.7 → 1.1 GB | 39 → 39 s |
| the three together (67) | TypeScript tree | 1.9–2.3 s → 1.02–1.05 s | 1.9 → 0.78 s | 1.4 → 1.5 GB | — → 71–76 s |
| complexity (8) | Django REST framework | 0.21–0.23 s → 0.22 s | 0.21 → 0.20 s | 0.1 → 0.1 GB | 1.1 → 1.0 s |
| django (25) | Django REST framework | 24.6–25.0 s → 4.7–5.1 s | 14.1 → 1.7 s | 3.9 → 1.6 GB | 24 → 20–22 s |
| python (317) | Django REST framework | 102–111 s → 13.4–17.5 s | 28 → 3.0 s | 6.9 → 2.4 GB | 303 → 116–120 s |

The Python pack runs as 29 programs where it ran as 109, so its run with nothing kept takes 40% of the time it took.

## Gaps

Decision 0729 traced them: an edit's `py_names` rows are its own, the phase with no memo hit was `dj_names` (it read
every module's names), and each program read and lowered its phase programs again. After a one-file edit, Django
3.4–4.0 s (1.17 s unchanged); Python still 13–17 s.

- **The three TypeScript-tree packs together, 1.02–1.05 s, at a hook's second.** Each pack alone is inside it. Their
  check runs 12 programs (profiled, run by run): the three biggest packs' runs 0.22–0.32 s each, mostly the edited
  file's evaluation and phase 1; the JavaScript-only packs' 0.03–0.07 s each; and six complexity rules whose language
  has no file in the tree, 15 ms each for a run that reads nothing. Grouping the batch is 0.04 s.
- **The Django pack, about 5 s.** Within OMP's and Pi's 10 s; a hook steers a step later. Profiled after the edit, its
  program evaluates 17 files again (the edited one and those that read its module's rows), and its phases run once:
  `dj_names` derives 4 of its 16 memoised relations again in 96 files (they read `py_names`' rows of every module, so
  a function added anywhere misses them: a quarter of the check), `points_to` maintains its strata (a tenth), and one
  phase's file-local part reads none of its 155 files from the memo at all.
- **The Python pack, 13–17 s, 2.4 GB.** 29 programs, each evaluating again the files whose `py_names` rows changed
  (17 of 155 for an edit of `generics.py`: the file, its importers and the modules that read its exports), 0.1–3 s a
  program by its rules (`wait`, most of a check's CPU), and preparing its delta. Fewer programs need the guests a pack
  makes told apart by who asked for them (decision 0168's "not taken"): the 29 are 15 groups of different guest
  requests and 14 that run alone.

## Checked

- **Findings, the same.** Of every row above, the session's runs (cold, unchanged, reverted; after the first edit)
  against runs with nothing kept on the same tree, and those against this branch's base before the change, before and
  after the edit: 42 comparisons, each the same list (Python 803 findings, the three TypeScript-tree packs 503 and
  504, complexity 347/348 and 121/122, TypeScript 115, JavaScript 41, Django 1). `proven_type` and `possible_type` over
  Django REST framework, before and after its rewrite: 40,729 and 91,273 rows, the same.
- **The rule tests.** The Python and Django packs' and the Python library's `.test` blocks (83): the same passes as
  before.
- **Tests.** `phases::tests::a_batchs_programs_take_one_run_of_a_phase` (a batch's readers of a phase take one run,
  growing its exports as readers read more); `rr::tape_tests::a_policy_that_adds_to_a_librarys_closed_relation_runs_alone_and_the_rest_pack`
  (alone, the policy extends its copy; its group packs, each member finding what it finds alone; before, `[1, 1, 1]`);
  `corpus::tests::a_relation_reads_its_own_files_settings_only_through_its_own_path` names the settings each read of
  every file's stands for.
