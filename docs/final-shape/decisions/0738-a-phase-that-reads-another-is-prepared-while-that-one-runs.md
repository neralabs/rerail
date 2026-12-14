# 0738. A phase that reads another is prepared while that one runs

Status: built (2026-11-29), by the user's ask on the phases' parallelism ("go ahead", option 1: prepare every
phase's program up front, while its upstream phases run), with "0.48 seconds for preparing the points_to program is
way too long".

## Intro

A run's phases are planned once and run beside each other (decision 0733), each as soon as the phases it reads have
ended. A phase's run prepares its program first: the passes, the file-local split and the parts' plans, before it
parses a file. On PostHog's 291 files `points_to` reads `struct` and `types`, so its preparation (0.31 s of CPU in a
profiling build, after the cuts below) started only once `types` had ended, and every other phase
waited for it in turn.

A program's preparation reads its inputs' names, never their rows. A phase's exports are the reading run's inputs:
their rows are bound as relations once the program is prepared, so an edit that changes them leaves the prepared
program, its plans and its key as they were (`corpus.rs`, `add_phased`). The prepared program's key (`prepared_key`)
holds the program's identity, its language, its switches and its inputs' declared keys.

## The change

`phases::facts` starts, as the run's phases start, a preparation ahead for each phase that waits for another
(`Ahead`). Each runs on a thread of its own, in the run's context (`run_state::Carry` and the profile's carry). It is
the phase's run as `run_planned` starts its first round, handed every relation the phase reads, with no rows
(`prepare_planned`). That run ends once its program is settled, prepared or found kept, and leaves it, with its key
and where it was found, for the phase's run. The phase's run takes it where it looks for a kept program
(`Ahead::take`), waiting for one still under way while the caller runs the pool's jobs. It takes it only under its
own key and for its own store's atoms: anything else it prepares itself, as before.

A phase's own stages (decision 0709) read rows. A preparation ahead runs none: a phase that has one fails its
preparation ahead, and its run prepares it. Only the run's own phases are prepared ahead, not a phase's stages.
`RERAIL_PREPARE_AHEAD=off` prepares each phase as its run starts. `PhaseRun::prepared_ahead` says whether a phase's
run took one.

The phases beside each other (decision 0733) ran on their threads in the profile's context alone. The run's own context
(`run_state::Carry`, decision 0442: its store, the planner's and setfix's parts) was not carried, so a test's phase
beside another ran on the process's store, not the test's. Both now enter it, inside the profile's.

## Preparation's own cost

Before the phases were prepared ahead, `points_to`'s preparation was cut (commits 88bdb01dd0 and 52f4fa33ec), all in
profiling builds:

- The file-local split is carried across an edit by an early cutoff, not by the transitive cone of the readers of
  what changed.
- A push's round is an edit of the last round, and a rule the push would push the same at its next level is held
  back two levels at once.
- The split's natives' inputs are found once, where a lookup by name ran in its fixpoints. That lookup was a sixth of
  a split's samples.

The splits' CPU over the run fell from 0.238 s to 0.135–0.145 s, and `points_to`'s preparation from 0.407 s to
0.314–0.330 s.

## Measured

PostHog's 291 files (callreal), get-handler-writes, cold, each in a fresh store, a profiling build, the same 5 findings
on every run:

| | instructions | each phase's run's own preparation, CPU | wall (shown, not compared) |
|---|---|---|---|
| prepared ahead (2 runs) | 412.7 G, 412.5 G | `points_to` 0.056 s, 0.053 s; `types` 0.023 s, 0.025 s | 10.45 s, 9.28 s |
| `RERAIL_PREPARE_AHEAD=off` | 411.6 G | `points_to` 0.339 s; `types` 0.052 s | 10.19 s |

Three runs took a program prepared ahead: `points_to`, `types`, and the policy's stage (`staged_5a61af2a5488`).
`points_to`'s preparation ahead took 0.57 s of CPU, while `struct` and `types` ran. That includes the run's own work
before it prepares (reading the program, the run's settings, its connections), which its run does again: the extra
1 G of instructions. `py_names` and `struct` read no phase, start at once, and prepare as before.

Test: `phases::tests::a_phase_that_reads_another_is_prepared_while_that_one_runs`. p2 reads p1. p2's run takes its
program prepared ahead, on the test's store; p1, which starts at once, does not. With `RERAIL_PREPARE_AHEAD=off` the
rows are the same and no phase's run takes one. `prepared::identity_tests::fresh_and_restored_programs_have_identical_relation_identities`
holds the report's origin: a phase's program read from the store by its preparation ahead is reported as from the
store.

## The run's own program (2026-12-03)

The run's own program, the reader of every phase, still waited for all of them and then folded its constants and
prepared alone. On the 50-file data layer that was 1.2 s of the main thread after the phases' 3.5 s, nothing else
running.

`phases::start` plans the run's phases and starts `facts` on a thread of its own (`rerail-phases`, in the run's
context). It hands the run what its preparation reads of them, both the plan's: the relations `facts` will hand it
(`hand_on` names every planned read, rows or none), and how each is keyed for its readers (`PhaseRun::keys`, bound
by `phased::bind_keys` for the split's settings). The run adds the names as inputs, folds its constants and prepares
its program as before, and takes the phases' rows and runs where it first reads them (`under_phased`, the memo's
digests under their rows). The phase runs' plans and frames are named there too, in the same order in the manifest:
the run adds no plan of its own between. A debug build checks that the planned keys are the runs'. A run that fails
before it takes them waits for the phases all the same (`UnderWay`'s drop): they run in its context. A phase's own
run, a preparation ahead and the constants' run take theirs inline, as before.

Measured on the 50-file data layer, cold, fresh stores, both engines at once, a profiling build: the whole run 15.07
to 13.74 s, 13.19 to 11.84 s, 13.38 to 12.18 s; the csv the same, cold and warm.

### The phases' programs, read ahead

The plan of the run's phases (`start`) lowered each phase's program where it first met it: a phase 0 run each, one
after another on the main thread, 1.2 s of the 50-file data layer's after phase 1. `phases::read_ahead` plans them on
a thread of its own (`rerail-phases-read`) from the moment the run's program is combined, beside the stages' cut, and
drops the plan: each program is kept for the process (`lowered_entry`), and `start` reads it kept. The run waits for
the read before phase 1. Both are runs nested in the run, whose writes stay queued to its end (the nested-run rule
above), and both lower the same modules: run at once, phase 1's waves read entries the read's runs had queued, and
`RERAIL_SQL_STRICT` refused the run ("a read of a queued write"), two runs of three.

Not done: phase 1 beside the cut too. It reads only the program's settings, scope and `.phase`, which the cut leaves
as they were, so it could start with the read. Run one after the other on the read's thread (either order), or with
phase 1's listing and digests on a thread of their own beside the read (they run no wave), the read and phase 1 took
as long as the cut: the phases started at the same time, and the whole run took the same, four pairs of four. With the
listing beside the read, one run of four was refused as above, in the program's cone of requests.

Measured as above, against the engine of the previous section: the whole run 11.51 to 10.27 s, 11.53 to 10.16 s,
15.74 to 13.18 s; phase 1 starts 0.2 s later, the run's preparation ends 1.3 s sooner; the csv the same, cold and warm.

## Taken, or the run stops (2026-12-03)

By the user's ask: "failure to use a prepared program should be a panic. no fallbacks. then fix the panics".

A phase's run that finds its program prepared ahead takes it, or panics (`Ahead::take`). Each failure is a panic
that names the phase and the cause:

- the preparation failed, panicked, or ended before its program was prepared;
- its key is not the run's (both keys, in hex);
- the program is of another type;
- the program holds another store's atoms;
- the program was taken already.

Before, the run prepared its program again in each of these cases, the whole preparation on the run's critical path,
and nothing showed that the preparation ahead had failed.

Two causes were fixed:

- **A preparation ahead ran its phase's stages** and failed, as a stage reads rows. It now takes from the stages'
  plan what they hand the phase, as the run's own program does (`phases::planned_ahead`), and runs none.
  `phases::facts` asserts that a preparation ahead never reaches a stage.
- **The prepared key differed from the run's.** The phase's run reads the relations its stages hand it
  (`struct__*`, `types__*`, `sources__source_library` on the data layer) as inputs, so the plan's names include
  them.

Measured with decision 0765 (both needed: with the panics alone, one run in four was refused by
`RERAIL_SQL_STRICT`); see there.

## A session's run takes its session after its phases (2026-12-03)

A session's run (decision 0063) holds its session for the run, and its phases, run beside its preparation, are the
session's runs too, each holding it in turn. The run took its session after it started its phases, and waited for
them where it first read their rows, still holding it: where the preparation reached the session before a phase did,
each waited for the other. A slower cut (`RERAIL_CUT_CHECK`, decision 0729) or a different build's timing hung
`a_contexts_staged_read_is_made_again_on_an_edit` at 600 s. Now a session's run waits for its phases before it takes
its session (`session::would_hold`); outside a session nothing changes. A session's run gives up no overlap it had:
where its phases took the session first, which was every run that passed, it waited for them there all the same. The
session's and stage tests pass under `RERAIL_CUT_CHECK=1` and `RERAIL_SPLIT_CHECK=1`, and the session test with
`RERAIL_FARM_LOCAL=1` in its environment.
