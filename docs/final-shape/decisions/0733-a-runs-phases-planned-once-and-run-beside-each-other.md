# 0733. A run's phases are planned once, and run beside each other

Status: built (2026-11-29), by the user's ask on the branch's open items: "Serial phases (item 2), not done. Each
phase is a whole corpus run of its own and starts after the phases upstream of it end. ... Overlapping phases and
chunks is the largest structural change left." This record covers both: the phases are changed, the chunks are not.

## Intro

A program that reads an earlier phase's export (`points_to__call_target_at`) has the phase run first, in its own
fact space (decision 0083 §1). A phase reading a phase of its own ran that one inside its own run, so the phases
were a tree walked depth first, one run at a time. The django policy over PostHog's 291 files reads `points_to` and
`py_names`; `points_to` reads `struct` and `types`; `types` reads `struct`. Walked as a tree, that is five runs one
after another: `struct` for `points_to`, then `struct` again inside `types`, then `types`, `points_to` and `py_names`.
`struct` ran twice because each run made only the exports its one reader read (an export no rule reads is no output,
and preparation drops every rule only it reached), and `points_to` and `types` read different ones. `py_names` reads
none of the others, and waited for all of them.

## The change

`phases::facts` plans the phases before any runs (`plan`): each phase once, for every export any of its readers
reads. A reader's relation is `<phase>__<export>` whichever program reads it, so the readers' memo keys stay as they
were. A phase's own reads depend on its outputs, so a phase whose exports grow is planned again, until none grows.
Phases that read each other are refused when the plan is ordered ("phases read each other: p2 -> p1 -> p2").

Each phase then runs as soon as the phases it reads have ended, and phases that read none of each other run at once.
A phase that starts while another runs, or with another, runs on a thread of its own (`rerail_accel::exec::service`)
in the run's context. That thread waits for its chunks as the caller's would, since nothing that waits for another
long job may itself be a job (decision 0100 §12). Meanwhile the caller runs the pool's jobs (`help_until_as`). A
phase that is alone runs on the caller's thread, as before. `RERAIL_PHASES_AT_ONCE=off` runs them one at a time, in
the plan's order. Each `PhaseRun` names the phases beside it (`beside`).

## Measured

PostHog's 291 files (callreal), get-handler-writes, cold, each in a fresh store, the same 5 findings on every run:

| | instructions | peak footprint | the combine step's CPU over its wall |
|---|---|---|---|
| before (3 runs) | 485.3 G | 643 MB | 2.13 |
| planned once, one at a time | 470.7 G | 637 MB | 2.27 |
| planned once, at once (2 runs) | 469.0 G, 468.0 G | 717 MB, 693 MB | 3.41, 3.28 |

The 15 G is `struct`'s second run. The timeline (`RERAIL_TIMELINE`) now has `struct` and `py_names` start together,
`py_names` end while `points_to` runs, and `struct` run once. The peak rises 50 to 75 MB, the two runs' rows held at
once. A one-file edit of the measured store costs 66.0 and 67.5 G, against 66.6 to 69 G before.

Test: `phases::tests::a_phase_read_by_two_readers_runs_once_and_phases_apart_run_at_once`. A phase read by two
readers for an export each runs once and makes both. Two phases that read none of each other start together, and a
phase starts only once the one it reads has ended. One at a time, the rows are the same.

## The chunks: measured, and kept as decision 0435 has them

Within a phase's run, chunks grow from 65,536 nodes and one evaluates at a time while they grow (decision 0435 §4):
a first chunk's bytes a node are unmeasured, so it runs alone, and the next is sized by it (§6, the same cut on
every run). On PostHog's 291 files growth stops at the second chunk, since eight times the first passes the
caller's most (262,144 nodes), so only the first chunk of each phase runs alone. Its joins run on the pool.

From the timeline of a cold run with the phases at once (each line's process CPU over its wall, the machine's other
load included): `points_to`'s first chunk took 0.26 s at 4.3 cores, its next two together 0.93 s at 5.5 cores. Run
at the later chunks' rate, the first would take 0.21 s, so overlapping it saves about 0.05 s of a phase's wall.
`struct`'s and `py_names`' first chunks ran beside each other's phase at 5.0 to 5.2 cores, the process's rate
throughout. Overlapping the first chunks would run unmeasured chunks together, which 0435 §4 exists to prevent, and
would add chunks, each running every file-local stratum once. So the chunks keep 0435's rule.

