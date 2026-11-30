# 0730: A stratum runs once its own indexes are built, each index built once, beside the others

Status: decided (2026-11-28), by the user: "we need a scoreboard so that a strata is enqueued as soon as its indexes
are ready. No unnecessary phase boundaries. And the indexes need to be built in parallel." Built. Follows 0706
(indexes built ahead), 0707 (the device path's indexes built once, ahead of the strata that probe them), 0113 (strata
issued ahead on the host stream) and 0095 §5 (count tables).

## What was there

What a level's strata read that is built ahead of them was built by the strata loop's thread, all of it, before any
of them was handed to the stream:

- the indexes their membership steps pay for (0706: `prefetch_indexes`), in parallel among themselves, then a wait
  for all;
- the count tables they read (0095 §5: `prefetch_tables`), as one device batch;
- the indexes their seed joins probe (0707: `indexes_first`, `build_indexes`), as one device batch. On the CPU
  device that batch runs on the thread that flushes it, its launches one after another.

The loop did this at a level's first stratum (`plan.rs`, the level's wave) and at each look-ahead that issued
components (`issue::Board::issue`). Only then were the components submitted.

Measured on the rules run over `all` (an M3 Max, the CPU device, 107 runs of the planner): no stratum ran for 6.6 s of the
runs' 34.1 s, and the loop's thread spent 11.8 s in "issue: device waves". Of the profile's spans, "device wave
(indexes)" took 7.9 s of CPU, 5.8 s of it its own. In a typical run the critical path through the strata's producers
was 0.26–0.29 s of a 1.05–1.33 s span, and levels 16 to 21 each spanned 0.87 s while their strata ran 0.01 s in all.

## The decision

1. **What strata wait for is a list of items** (`setfix::ahead_items`, the `Ahead` type): each index of 0706 and
   0707 and each count table, with a key naming what it makes, an estimate, and a build that runs off the run's
   connection, on any thread, into the relation's block (decision 0353: nothing copied). The device's indexes are
   one item per stage (`SolverDevice::index_items`; `device::index_stages`, keyed by `ahead_key` on the block, or
   the view's source and constants, and the columns), each built in a batch of its own (`device::build_index`).
   Planning them (the join rules, their device plans) reads the connection's scope alone (its data: the derived
   relations, the bound sources, the memoized symbols; no SQL). Only the seed joins' specs (`seed_specs`, which read
   the planner's model) are made on the loop's thread.
2. **They are planned and built where the stratum runs** (`issue::Prep`, `issue::Built`): in its component's job,
   before its members run, on the job's own scope; or, for a stratum the loop runs itself, there
   (`Board::prepare_here`). The run holds one cell per key (`Built`): the first stratum that needs an item builds
   it, its items beside each other on the cores (`cores_map`); a stratum that needs one another is building waits
   for that build, running the pool's jobs meanwhile.
3. **A component is submitted when it is issued**, not when its items are built: no dependency goes through the
   loop's thread but its producers' ends. Before, a stratum's planning ended, the loop offered its builds, they
   ended, and the loop submitted its component: over `all`'s critical paths 10–12.6 s of 34.6 s waited so, of which
   the builds ran 1.1 s; the rest was the loop's thread late, in `help` running a whole job of the stream (9.5 s).
   So the loop's thread helps the stream only while no worker serves it (`loop_help`).
4. **Without the board** (strata not issued ahead, a maintained level), the items are built at once, as jobs of the
   stream, beside each other (`build_now`), and the level's strata then run.
5. Each key is built once, by the stratum that claimed it: two strata never build one index side by side (0707's 12.2 M rows
   built twice).

## Measured

On the rules run over `all` (an M1 Max, the CPU device, 107 runs of the planner; `RERAIL_STRATA_TRACE`):

| | before 0730 | items planned on the loop | items planned by jobs |
|---|---|---|---|
| wall | 38.8 s | 39.6 s | 37.8 s |
| no stratum running | 9.9 s (22%) | 5.7 s (10%) | 4.8 s (9%) |
| the loop's thread: building ahead or planning it | 10.8 s | 7.1 s | 0.02 s |

Profiled (`RERAIL_PROFILE`, own CPU): the strata's own work is the same (the program run, 30.4 s and 30.7 s; the
engine's joins, 23.8 s and 24.2 s), and the CPU under strata fell from 103.0 s to 94.6 s, the indexes built in them
now built as items (4.1 s, against 7.9 s of the device's index waves). The planning, in jobs, takes about 4 s of CPU.

### The strata's time, on an idle host

The strata's summed time (each from its start to its end) rose from 64.8 s to 87.7 s in the runs above. That was the
host's load, not the strata: the M1 Max runs other checkouts' commands, at loads of 8 to 28. On an idle host (spark1, load
under 5; `RERAIL_STRATA_TRACE`'s new columns, `MemberTime`):

| | before 0730 | 0730 | 0730, waves flushed as their groups park |
|---|---|---|---|
| strata time | 95.1 s | 86.8 s | 86.2 s |
| of it, members parked on their wave | 7.2 s | 4.4 s | 3.8 s |
| of it, running: own CPU | 68.4 s | 66.4 s | 65.5 s |
| of it, running: off CPU | 17.2 s | 13.9 s | 14.8 s |
| no stratum running | 6.9 s | 5.0 s | 4.3 s |

A member's time is its start to its end, so a member parked on its device wave (decision 0123 §6) counts the members
its job runs after it, and its wait for the wave, as its own. That wave went out only when the loop's thread reached
the component's first stratum (`retire_at`), and the loop's thread runs the stream's jobs while it waits (`help`): on a
loaded host, where the stream starts fewer workers (`cores_slowdown`: 43,000 to 49,000 starts held for the cores at
load 22, against 3,000 idle) and the loop's thread runs two thirds of the jobs itself, the members parked 52 s in all.
So:

6. **A group's wave goes out once every component issued with it is parked or done** (`Board::collect`), not when the
   loop reaches it. At load 22: parked 52.3 s, then 39.4 s.

7. **The seed joins' batch is a job of the stream** (`Board::send_wave`, `wave_job` on `Db::detached`;
   `prefetch_joins` takes the connection's scope), ranked above the components it feeds: the loop's thread sent it
   between a component's issue and its submission (2.3 s of `all`'s critical paths).
8. **The loop retires whatever ends first.** Waiting for a stratum's component, the loop's thread no longer takes
   that component's queued job and runs it whole (3.6 s of the paths, no other end retired meanwhile): it collects
   what ends and runs the stream's jobs only while no worker serves it. With no worker serving (its starts held), it
   runs the awaited job itself: no one else would, and on a thread inside a stream's job (a run that is one) its
   help claims nothing. Without that, a run over `all` waited for ever, the pool's threads idle (seen by lldb).
9. **A job started inside a stream's job takes no thread of its own** (`score::Unit::nested`): the stream counted
   it among others' jobs on the cores. That was not why the stream held its starts back. The stream's trace splits
   the starts it holds by cause (`StreamCounts`): the rules over `all` on a 20-thread Linux machine held 7,674 for
   the cores, 0 of them for the machine's load, 630 for its own workers filling the pool, and 7,044 for others' jobs:
   the program's runs overlap (up to 6 at once, two or more for 9.7 s of the 15.9 s some run is under way), and at
   those holds 7.5 strata of other runs and 1.4 AST matcher waves ran on average. The pool was full, so holding the
   start was right. Of the 544 starts the floor held, 159 were held by a floor the workers' start latency had raised
   above the prior.
10. **The oldest run first** (`stream::Streams`). The streams open on an executor are ranked by when they opened.
   A corpus run's chunks are each a planner run with its own stream, and the chunks are filed in order from the
   front of a bounded flight, so the oldest run in flight is the one the others wait behind. A stream that holds a
   start back for others' jobs asks for a thread; a younger stream's worker, between two jobs, gives its thread
   instead of claiming the next one, and wakes the older stream's waiter, which starts a worker. Over the rules on
   `all` (two runs each, the same 20-thread Linux machine), the younger runs gave 2,211 and 1,286 threads. Wall:
   34.28 s and 33.09 s before, 34.00 s and 32.84 s after. Spans: 36.65 s and 34.11 s before, 37.85 s and
   33.98 s after. That is within the runs' own spread: the planner runs cover about 16 s of the 33 s, and three or
   more ran at once for only 3 to 5 s of those.

## What changes

- `prefetch_indexes`, `prefetch_tables`, `prefetch_device_indexes` and `SolverDevice::build_indexes` are gone, for
  `ahead_items` and `SolverDevice::index_items`.
- The level's seed joins (decision 0100 §5, `prefetch_joins`) still go out as one batch: it is begun, not waited
  for.
- Count tables are one launch each, not one batch for the level.
