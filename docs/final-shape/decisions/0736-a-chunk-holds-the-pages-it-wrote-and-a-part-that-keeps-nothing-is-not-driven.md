# 0736: A chunk holds the pages it wrote, and a part that keeps nothing is not driven

Status: decided (2026-11-29), by the user: "make the room follow what the chunks actually keep: either fix what held
measures, or check it against RSS." Built. Amends 0435 §4 (chunks sized by the room the filed chunks leave) and
0117 step 3 (a kept part's run driven stratum by stratum).

## What was there

On the rules run over `all`, the CPU device, a DGX Spark (20 cores, Linux), occupancy averaged about 4.3 cores
(`tmp/refs/three/occ.sh`: each thread's CPU, the run's RSS, the scoreboard's jobs, the strata, the chunks' timeline,
on one clock). Two causes had nothing to do with the work:

1. **The sizing ledger counted 13.2 GB held against 4.9 GB RSS.** `sizing.rs` takes the room left for chunks at once
   as `limit·¾ − base − held`, where `held` adds each filed chunk's `Written::held`. `held` was each surviving block's
   `used − free_bytes`: the bump top less the free lists. Row blocks reserve 16 GiB and grow in place (0445), so
   `used` counts capacity that was allocated and never written. A probe (`Kept::resident`: every filed chunk's live
   blocks, each base once, `mincore` over `used`) found 10.4 GB counted against 1.5 GB resident. The first chunk
   counted 126 MB, of which 25 MB was resident. The room closed, and `at_once` fell from 8 to 1 by the run's middle.
2. **The cross run was driven though its part kept nothing.** A run with a kept part, under `drive`, passes
   `Hooks.maintain = Driver`, and the planner then turns the scoreboard off. A part's first run keeps nothing
   (`again::FIRST_RUN`), so the driver derived each of its 122 strata again, one at a time on the loop's thread:
   11.5 s, with nothing maintained.

## The decision

1. **A block holds the pages it wrote** (`rows::block_holds`): `min(used − free_bytes, resident bytes of [base,
   used))`. Device blocks hold nothing on the host, and a block shared by two relations counts once (`held_of`, by
   base). Where residence cannot be asked (not unix), the old count stands. This is Q314's "counted by what the engine
   writes", measured at page grain. Pages are touched by the program alone, so the count is the same on every run
   unless the machine pages the run out. The minimum keeps a freed relation's pages, which stay resident, from
   counting.
2. **A part that keeps nothing is not driven** (`Cell::keeps_nothing`: no relations, no late ones, no frames' derived
   rows). Its run goes on the scoreboard like any other.
3. `in_chunk_kept` returns each chunk's live blocks as weak handles (`Kept`), for the timeline's probe of what the
   filed chunks still hold (`RERAIL_TIMELINE`, the `sized chunk` marks: live bytes by life, resident, blocks).

## Measured

The rules run over `all`, the same machine, the CPU device. The same tree before (d26daffa4c) and after,
interleaved. Each run records the rest of the machine's CPU (`/proc/stat` less the run's own) and its threads'
run-queue waits:

| run | wall | the run's CPU | the rest of the machine | the run's threads waiting for a core |
|---|---|---|---|---|
| before | 39.2 s | 161 s | 266 s | 22.4 s |
| after | 25.6 s | 150 s | 76 s | 10.1 s |
| before | 47.4 s | 152 s | 92 s | 3.5 s |
| after | 24.0 s | 142 s | 16 s | 1.5 s |

Before's second run spent 9.6 s at 0.06 cores in "kept facts: the space's files opened". That is the machine's disk
and has nothing to do with this change. Without it, that run took about 38 s. Earlier befores at low load took
32.8–34.5 s. The main thread's "wait" for chunks fell from 15.7–17.9 s to 7.0–8.1 s. The chunk phase ends at
about 13 s instead of 20.7 s. `held` ends at 3.7 GB instead of 13.2 GB, and peak RSS is 6.4 GB instead of 6.1 GB.
The cross run on the board took 7.7 s, against 11.5 s driven.

The after tree is more sensitive to the machine's other load, because more chunks evaluate at once. One whole-run
A/B (`ab_all.sh`) took 48.7 s with the machine's load at 15 and 23.7 s at load 5–7. The befores in the same windows
took 33.7–34.5 s.

## The tail that remains

From the chunk phase's end (about 13 s) to the run's end (about 24 s), 1.3–3 cores are busy. The critical path of the
cross run's strata and the main thread's spans account for it:

- **Lattice strata run on the loop's thread in walk order.** `strand_reads_with` refuses a lattice ("a lattice"), so
  the loop runs each one when its walk reaches it, not when its inputs are ready. On the cross run's critical path,
  "producer ended → started (loop thread)" is 4.29 s. A replay of the run's strata trace gives 6.74 s as run, 3.97 s
  with the lattices started as soon as their producers end, and 3.60 s with every stratum on the pool.
- **The export's string annotations** (`export_names`): 1.6 s on one thread.
- **After the cross run, about 2.7 s:**
  - writing the outputs, 0.47 s;
  - the store writer's backlog of kept-fact puts, 3.9 s of the writer thread's time in all, of which the run waits
    about 2.2 s at its end;
  - the kept plans, 0.42 s.
- About 1 s before the cross run.
