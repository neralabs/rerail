# 0786. A session keeps no run's blocks, and its memo and the process's programs hold what its checks read first

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session), 0728 and 0729
(a session's check reruns what the edit changed, reading each phase program once), 0063 (the session), 0077 (its
retained cross-file part) and 0325 (relations in shared blocks).

## Intro

A repository with the complexity, javascript, typescript and react packs on (99 rules) over a 1,600-file TypeScript
checkout: each pack's run of its own takes 6 to 253 s and at most 1.7 GB, about 537 s together, but the daemon's
resident session, which runs all 99 rules in one process, grew to 4.6 GB and was stopped at 820 s, unfinished
(a 2 vCPU test VM, 1 engine thread). The child was then started again at the next rules load, cold, forever (0727 §6).

Measured on an 18-core Mac (engine on 2 threads, no tape cache, the product's settings; the machine's load average
noted, 30 to 60 from other work), Rerail 0.2.4's engine:

| run | wall | peak memory | findings |
|---|---:|---:|---:|
| each pack in a process of its own | 6 + 222 + 243 + 315 = 786 s | 1,643 MB (javascript) | 1,935 |
| one session, all 99 rules, first run | 1,015 s | 2,731 MB | 1,935 |
| the same session, a one-file edit's check (profiling build) | 1,592 s, as long as its first run (1,641 s) | 3,068 MB | 1,935 |

The session's memory was not where 0727 expected it. Clearing each holder in turn at the first run's end (a measuring
build) gave: the memo of file-local rows 51 MB, the kept statistics 293 MB, the prepared programs 103 MB, and the
cross-file parts' kept relations 3.3 GB of the process's 5.1 GB footprint, though those relations' rows were 3 MB.

Four causes:

1. **A kept relation kept the whole block it lay in.** A run's relations lie in shared 64 MB blocks
   (`setfix/rows.rs`, `FACTS_BYTES`), each given back with the last relation in it (decision 0325). A session keeps
   each cross program's derived relations for the next run (`retain::after`), so every program's run left at least one
   block held, with every dead relation the run had made in it: the session's memory was the sum over its programs
   (163 here), where a run of its own lets all of its blocks go. `Kept::bytes` counts a relation's rows, so the kept
   part's 256 MB budget never saw it.
2. **The memo of file-local rows was emptied at 65,536 entries** (`memo::HELD_ENTRIES`, 0727): an entry per file and
   program, 163 programs over 1,600 files, so each check emptied it twice and the check after an edit found no entry
   of the programs it ran first: it parsed and evaluated every file again.
3. **The process's combined, prepared and planned programs were cleared whole at 128** (`corpus::PROGRAMS_KEPT`,
   0728): a check of 163 programs cleared them at every check, so each check combined, prepared and planned them all
   again.
4. **A file added anywhere missed every TypeScript file's memo entries.** `tsx/modules.rerail`'s `by_file` reads
   `package_for(f, dir)` at `governed(d, f)`'s path, which `governed` fills from the file's own `doc(d, f, _)`. The
   settings scopes (decision 0665, `memo::settings_scopes`) took a path as the file's own only where its rule reads
   `doc` itself, so they keyed `by_file`'s readers (the TypeScript programs' outputs) by every file's `package_for`
   rows, which a new file adds to. With the typescript pack over the checkout, a check after adding a `.ts` file read
   0 of 1,595 files from the memo and took 83 s, as long as the first run (125 s), against 4.6 s after an edit.

## Decision

1. **A kept relation lies apart from the run's blocks** (`InRel::kept_apart`, `Rows::apart`). `retain::after`
   copies each relation it keeps whose rows lie in a shared block into a block of its own, sized to its rows, ids as
   they were, with its indexes and statistics; the statistics kept by its address (`measured`, `patched`) follow it.
   A relation started from a kept one shares its segments, so a later run copies only the rows it added. Rows kept
   apart and merged for a reader (`in_block`) are merged apart too. The run's blocks go back when the run ends.
2. **The session's memo holds by bytes, by program** (`memo::Held`): every entry within 512 MB, scaled with the
   engine's memory budget (decision 0126), however many. Past the budget a program no check has read since the latest
   began goes first, the one read longest ago; where every program held was read in this check, the new entry is not
   held. A check reads its programs in the same order each time, so the programs it reads first stay and the rest
   are evaluated again, rather than each new program's entries taking the place of those the next check reads first
   (a cache emptied, or one that lets the oldest go, held none when the next check came round). Each file keeps its
   newest `MEMO_CONTENTS` contents under a program. The session tells the memo when a check begins
   (`Handle::begin`), outside the session's lock. A lookup hands out the held entry (`Arc`), not a copy.
3. **The process keeps 256 programs, by the same rule** (`session::ProgramsKept`, `corpus::PROGRAMS_KEPT`): combined
   programs, prepared programs and their plans' choices, each by its program's key; past the bound, one no check has
   used since the latest began goes, else the new one is not kept. The process counts its sessions' checks
   (`session::checks`).
4. **A path a relation carries from its own document is its own** (`Scopes::owned`, `own_paths`): a derived
   relation's column every rule of it fills from its own `doc` path, or from such a column, to its fixed point as the
   carried folders' (`named`). A setting read at such a path keys the entry by the file's own rows; a column one rule
   fills from any other path is no own path, and its readers read every file's rows as before.

Rejected:

- Running each pack in a session process of its own (the TypeScript side's): the resident processes live side by
  side, so their memory is still the sum, and it changes none of the four causes.
- Counting the blocks a kept relation holds against the kept part's budget: past it the kept parts are dropped whole,
  so the next check would derive every cross-file part again; copying the kept rows out costs their size (2.8 MB for
  all 169 kept parts over `web/`).
- One shared open block for kept relations: each check replaces kept relations, and the dead ones would keep such a
  block as a run's block was kept. A block per kept relation goes with it.
- A byte bound that lets the oldest entries go: a check reads every program in turn, so it would hold none of them
  when the next check came round, as the count bound did.
- Spilling the memo to the session's store on disk: a write per entry in the first run and a read and decode per
  entry in each check, where the bound above leaves only the programs past 512 MB to evaluate again. Not measured.

## Measured after

The same Mac, Rerail 0.2.4's engine and this one (both release builds) side by side, so both saw the same load. One
session, all 99 rules, its first run, then a check after a one-file edit (`tmp/b2/pair.sh`, `measure.mjs`), causes
1 to 3 fixed:

| corpus | engine | first run | its peak | check after the edit | findings | load average |
|---|---|---:|---:|---:|---:|---|
| `web/` (441 files) | 0.2.4 | 251 s, 254 s | 2,685 MB, 2,680 MB | 61 s, 98 s | 355 | 28 to 44 |
| `web/` (441 files) | this | 255 s, 262 s | 1,424 MB, 1,412 MB | 54 s, 90 s | 355 | 28 to 44 |
| the whole checkout (1,594 files) | 0.2.4 | 1,851 s | 3,189 MB | 829 s | 1,935 | 40 falling to 17 |
| the whole checkout (1,594 files) | this | 2,071 s | 2,313 MB (2,565 MB in the check after the edit) | 274 s | 1,935 | 40 falling to 17 |

With all four causes fixed, the engine of this decision's branch (with decisions 0785, 0787, 0789 and 0791 beside
it), over the whole checkout, side by side at a load of 6 to 18 (`tmp/b2/final.sh`, `final.mjs`; peak resident
memory per run; 1,935 findings and no failure in every run):

| engine | first run | after a one-file edit | after a new `.ts` file | after the edited file is restored |
|---|---:|---:|---:|---:|
| 0.2.4 | 403 s, 5,548 MB | 392 s, 6,029 MB | 401 s, 6,567 MB | 492 s, 6,802 MB |
| this | 164 s, 1,637 MB | 7.0 s, 1,683 MB | 7.1 s, 1,745 MB | 6.6 s, 1,756 MB |

Each pack alone in a session over `web/`, a check after a one-file edit (causes 1 to 3 fixed, load about 30):
complexity 1.8 s, javascript 2.4 s, typescript 0.9 s, react 21.8 s.

## Checked

- `rows::tests::kept_rows_lie_apart_from_the_run_s_blocks`: rows kept apart share no block with the run's, read the
  same by id, are copied once, and a relation started from them copies only its own rows.
- `retain::frame_tests::a_kept_relation_lies_apart_from_the_runs_blocks_with_its_statistics`: a relation the run made
  in a shared block is kept apart by `after`, its rows the same, its measured statistics under its new address.
- `memo::tests::a_session_memo_holds_what_its_budget_fits_however_many_entries` (80,000 entries, every one found
  after a new check begins), `past_its_budget_a_memo_keeps_the_programs_its_checks_read_first`,
  `a_memo_holds_a_files_newest_contents`.
- `session::programs_kept_tests::past_its_bound_the_programs_a_check_ran_first_stay`.
- `corpus::tests::a_path_carried_from_its_own_document_keys_its_settings_as_its_own`: `by_file`'s shape keys its
  reader by the file's own settings; a column one rule fills from a string keys it by every file's, as before. The
  typescript pack over the checkout, a session's check after adding a `.ts` file: 0 of 1,595 files read from the memo
  and 83 s before, 1,594 of 1,595 and 1.4 s after (127 findings both; load 10 to 40).

## Left open

- The memo (up to 512 MB), the kept statistics (293 MB at the end of the first run over the whole checkout, before
  the React libraries' rewrite) and the prepared programs (103 MB for 83 programs) are still one each per program,
  held for every program; with the branch's pack rewrites the session peaked at 1.6 to 1.8 GB.
- How much of the last table's first-run time is this decision's and how much the React libraries' rewrite (0787) is
  not separated: under a load of 40, causes 1 to 3 alone left the first run's time as it was (2,071 s against
  1,851 s; 255 s against 251 s), and checks after an edit took 274 s and 54 to 90 s.
- A check after a one-file edit over `web/` with Rerail 0.2.4's engine and this one panicked when the file was
  restored to the content the first run read (`range start index 5 out of range`, `plan/output.rs`); decision 0791
  fixes it.
