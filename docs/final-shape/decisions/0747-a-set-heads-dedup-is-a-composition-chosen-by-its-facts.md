# 0747: A set head's dedup is a composition of a codec, a split, its duplicates within and its held rows, chosen by its facts

Status: decided (2026-11-29), by the user: "I want rust traits that can be combined to implement any strategy with a
common interface", "hashing should be done in SIMD", "we should have a lot of statistics and static analysis
information, including in some cases knowledge that there is a single output row. Make sure that it's all used",
then "go ahead" on the design page *Set Dedup Traits* (after *Set Dedup Strategies*). Built in six steps, with the
divergences below.

## What was there

A recursive set head's rows were made distinct in two ways: a sort of their packed keys where those fit a bitmap's
24 bits, else a claim of one shared hash table (12-byte places, atomics) and a probe of the relation's map, reading
the held row to compare. Its hash was `key_mix` (64-bit multiplies), hashed again, one row at a time, at the
placing after the gate and at the map's growth. The map started at 4,096 places and grew 4x at a time. Of the
engine's facts about a head, only its columns' bounds were read.

## The decision

1. **One generic dedup, `Dedup<C, S, W, H>`** (`ukl_rust::join_program::dedup`): a codec `C` (a row to its key:
   `Bitmap`, `Packed32`, `Packed64`, `IdFp`), a split `S` (`Whole`, or `ByHash`: parts by the hash's top bits, one
   thread's each, plain stores), its duplicates within `W` (`Sort`, `Table`, `Proven`, `One`), and its held rows `H`
   (`NoHeld`, `Bits`, `Map`, `Filtered`, `SortedRun`). Every combination is a round in, its kept rows out. The host
   encodes one method word a dedup (`Dedup::sorted`: its method, codec, and the filtered bit); the join program
   dispatches on it once a job.
2. **One row hash, the filters'** (`bloom::key`'s 32-bit multiplies, in lanes): the claim keeps it, and the mark's
   probe, the placing after the gate (code 7) and the map's growth (code 8) read it there. No row is hashed twice.
3. **The map keeps its rows by codec**: a packed key of 31 or 63 bits whole in its place (no row read to compare),
   else a row id and a fingerprint, the row read only where the fingerprints are equal. An empty place is 0.
4. **The map is in its rows' hash order**, so a split's part probes one run of it (its shard), and a held map past
   L2 splits its round into more parts.
5. **The dedup is chosen by its facts** (`setfix::device::choose`, `DedupFacts` destructured whole, so an unread
   fact fails to compile; each fact has a test where it alone changes the choice; the choice is a profile line):

   | Facts | Dedup |
   |---|---|
   | one row of constants a round | `Dedup<C, Whole, One, Map>` |
   | a key that fits a bitmap (24 bits) | `Dedup<Bitmap, Whole, Sort, Bits>` |
   | one rule that makes distinct rows over its own relations | `Dedup<C, Whole, Proven, Map>` |
   | on the CPU, a large round, a held set an eighth of it at most, a key that sorts in 64 bits | `Dedup<Packed, Whole, Sort, SortedRun>` |
   | on the CPU, a large round | `Dedup<C, ByHash, Table, Map>` |
   | else | `Dedup<C, Whole, Table, Map>` (the GPU's) |
   | a map of 4 MiB or more with a held filter | the map read behind its filter (`Filtered`), decided each round |

   A round's size is its last round's rows, else its rules' plan estimates, else its room. The codec is its key's
   bits.
6. **A round's statistics**: rows in, firsts, held hits, kept, the hash pass's HyperLogLog registers, and the held
   filter's hits. They are the next round's facts.
7. **A map is made at the rows the head ended with before**: an earlier chunk's component of it (`joins::set_rows`),
   or its rows measured before the run (`prior_stats`, statkeep's), filed under its table's name
   (`joins::set_rows_key`). It is not grown to them.

## Where the build differs from the page

- **The split is the CPU's only.** The GPU runs `Whole` with shared cells, as the page allows.
- **The hash and key words for the placing (code 7) are written past the kept rows' columns**, not in a second
  structure.
- **The statistics are a buffer of words the program writes** (`ST_*`), read by the host between rounds.
- **The overlap comes from the held filter's measured hits in this round's hash pass** (`ST_MAY`), not from
  `bloom::shared` against a batch filter. The page's estimate comes before the probe; the hits are as early, and
  exact for what was sampled.
- **The held filter samples keys 1 in 16 by hash past 65,536 held rows.**
- **An empty round keeps the last statistics.**
- **An occupied place is marked by its top bit**, not by storing its key + 1.
- **The packed hash is recomputed from the key** where it is cheaper than keeping it.
- **The claim compares rows** where its codec is `IdFp`.
- **`Sharded` is the map in hash order**, its shard a run of places, and its growth is the whole map's. It is not a
  map a shard.
- **The SIMD insert into owned tables was dropped**: it was 14% slower than the scalar insert on the DGX Spark.
- **`One` and `Proven` are chosen only for map heads.** `Proven` holds only for a rule over its head's own
  relations. `One`'s fact is a head of constants: `at_most_one`'s other sources are not read.
- **`Filtered` is decided each round, on the device, by that round's `ST_MAY`.** The host's choice (a map of 4 MiB
  or more with a held filter) only lets it run.
- **`SortedRun`'s held run is made from the map at each round's start, not kept across rounds.** The map holds every
  row of the head, whichever rule's dedup or gate placed it, so a run made from it is whole. A run kept and merged
  across rounds would also have to take the gate's rows from other rules, which come in no order. The run's
  buffer holds as many keys as the map may grow to within the submission (16 times its places at most). Past that,
  the round looks its firsts up in the map instead. It runs on the CPU only.
- **The held rows from before the round size the map; they are not read by `choose`.** The exception is
  `SortedRun`'s eighth.
- **The profile's "set dedup" list keeps its top lines only**, so rarely chosen facts can fall off it.
- **`KeyOf` hashes the columns outside its key below the key's bits.** setfix checks the keys the layouts give it as
  rows are written (decision 0361 step 6) and keeps them only while they hold. A dedup on the key's columns alone
  would drop a second row of a key before that check saw it. With the other columns' 32-bit hash below the key,
  such a row is another key: it is kept and its write reports the break. Where the key holds, the hash is its key's,
  and the code is exact. It is chosen where the whole row packs in no 63 bits and a key packs in 31, its map then
  `Packed64` with no row read, and only where the CPU's program places the rows (`device host`): the GPU's placed
  rows are not checked. **It was off in the product** (`key_of_on`) until a profiling build measured it (below). Under Relax, a keyed closure's dedups took 13%
  more CPU than with row ids and fingerprints with 6,400 rows held, and 6.2 s against 3.7 s with 131,072: its placing
  packs and hashes each kept row, where `IdFp` places from the hashes it kept. Relax's build of the program's item
  loop left the dedup's inlines out, so a profiling build's measure decides.
- **The kept column filters (`bloom::Kept`, the sketches') are not read by the dedup.** A sketch takes a relation's
  rows as they are indexed (`indexed_to_n`), and the rows a device component writes are indexed when it ends. During
  its rounds a column's filter holds only the rows from before them, so it cannot rule a row out. The held filter is
  made from the map and added to at every placing, so it is current, and its hits in each round's hash pass decide
  `Filtered` for that round.

## Measured

On a DGX Spark, profiled (`stageprof.sh`); W on the Apple M3 Max:

| Step | `flow0`, CPU | `rf_method`, CPU | W instructions | W findings |
|---|---|---|---|---|
| 2 (the statistics) | rounds 393 → 388.5 ms | | 500 G | equal |
| 4 | 0.499–0.523 s | 0.526–0.572 s | 502 G | equal |
| 5 (the selector) | 0.474–0.483 s | 0.554–0.566 s | 496 G | equal |
| 6 (`Filtered`) | 0.471–0.499 s | 0.531–0.578 s | 504 G | equal |

`flow0`'s maps stay under 4 MiB, so `Filtered` is not chosen there, and its numbers are no claim for it.

`SortedRun` and the prior rows' sizing were checked under Relax alone, locally, on the CPU's join program. The
device suite (`setfix::device`) passed 83/83, and 83/83 again with every round split. Breaking `SortedRun`'s
probe fails its closure test. With nothing filed before the run, the prior-rows test sees 4 growths and fails.
One round of 2^18 rows, each twice, with no held rows, takes 3,483 ms by `SortedRun` against 4,202 ms by `ByHash`
for the whole component (best of 3, a Relax build). That is a relative figure only. There is no W or `flow0` run
of them.

`SortedRun` profiled (a profiling build, on the Apple M5 at loads of 46 to 82; the closure of
`a_large_rounds_sorted_run_against_parts_by_hash`, 4.9 million keys a run; thread cycles of three runs, in ms at 4.5
GHz; wall times swung 900 to 1,700 ms on the same code, so they are no measure). The CPU's wide sort was its cost:
every 1,024-key tile wrote and read 256 counts across a table of every tile's, in 7 passes of 8 bits.

| Phase | Before | After |
|---|---|---|
| The wide sort's histograms | 187.5 | 38.8 |
| Its scatters | 176.1 | 105.5 |
| Mark (firsts, the run's merge) | 68.7 | 48.2 |
| Its keys (and its run made) | 57.5 | 28.7 |
| `SortedRun`, all its phases | about 505 | about 234 |
| `ByHash`'s, the same rows | about 363 | about 307 |

- **The CPU's sort tile is 16,384 keys** (`metal_join::sort_tile`; a GPU group's stays 1,024), its rows its keys
  over its tiles (`join_program::tile_span`).
- **The CPU's wide sort takes 11-bit digits**, so a 54-bit key sorts in 5 passes, not 7 (`wide_digit_bits`, the
  digit's bits in its pass's shift word). A GPU's stay a byte.
- **The keys are made 8 rows at a time** (`head_keys`), each column's values loaded at once.
- **Mark loads and stores whole batches**: a copy of a batch's length was a `memmove` call a batch.
- **The run is merged in lanes**: each run key from the cursor up to the batch's last key is compared with every
  lane at once.
- **Write-combined scatters were dropped**: each digit's keys were held back a cache line and written a line at a
  time. That took 36% more cycles here.

Breaking the lanes' merge, or each part's least in the lanes' key, fails `SortedRun`'s closure test. `setfix::device`
passes 87/87, also split every round, and `metal_join::tests` 15/15 on the CPU's program, its index sorts' buckets the
host's.

**The CPU's wide sort is a pass by its keys' top digit, then each bucket sorted where it lies** (`metal_join::wide_top`,
`PK_WIDE_BUCKETS`, `join_program::wide_buckets`). A bucket whose distinct keys are a quarter of it at most is counted
in a small table, its keys sorted and each written back as many times as it came (`sort_counted`). The array it leaves
is the passes' own, so the mark, the scatter and each job's range are unchanged. A GPU's sort keeps its passes.

- **Why.** A run's rounds are at most 240,640 keys (1.9 MB, in L2), with about 350 distinct keys each, in no order.
  The 11-bit passes' scatter was a chain on each digit's write place, since keys of one digit came close together.
  On random keys of the same rounds the passes took 10.8 ns a key, on the run's own 17.5.
- **The spike** (`tmp/spikes/scatter`, on the 125 rounds' keys dumped from the timing test; one thread, CPU time,
  best of 9) put the options, in ns a key on the run's keys and on random keys:
  - the passes: 17.7 and 10.8;
  - the top digit and its buckets: 7.2–7.4 and 9.2;
  - each tile's duplicates dropped first: 1.6 and 12.2;
  - constant digits skipped: 14.6;
  - four interleaved scatter streams: 10.4 and 12.7;
  - prefetching: 19.8;
  - write-combining: 29.2.

  Instruments' CPU counters on the passes: 65% of slots stalled in the back end, 1% each on delivery and discards.
- **In the engine** (a profiling build, thread cycles of three runs): the wide sort 144.3 → 51.8 ms (histograms 38.8 →
  8.4, scatter 105.5 → 25.7, buckets 17.7). The process's CPU time a run, best of 3, in two runs:
  - by the top digit: 1,060–1,080 ms;
  - in passes (`set_wide_by_passes`): 1,124–1,134 ms;
  - `ByHash`: 1,181–1,184 ms.
- **Not measurable in the engine.** Two changes made no difference the engine's figures could show:
  - `mark_sorted`: a sorted dedup's mark in blocks of 64, the held rows read only in a block with a first. The spike
    put it at 0.85 → 0.50 ns a row.
  - A bucket already in order is left as it lies.
- **The stage profiler's cost.** It reads its counters by a system call around each item (`thread_selfcounts`), and a
  mark item is 256 rows: about 3,500 cycles an item measured, of which its loop is about 900. Its figures for cheap
  phases (the marks and keys above, here and in the table before) are mostly that. A sample without it puts the
  program's dispatch at 18 samples (`join_phase`) and rayon's at about 70, against the join's 1,800 and SQLite's 4,200.

Breaking `sort_counted`'s copies, or `mark_sorted`'s held rows, fails `SortedRun`'s closure test. `setfix::device`,
`the_join_programs_rust` and `metal_join::tests` pass 102/102, also split every round.

**The stage profiler reads the processor's tick counter, not a system call** (`stage_prof::ticks`, as MLDB's
`tick_counter.h`: arm64's `CNTVCT_EL0` at `CNTFRQ_EL0`, x86-64's `rdtsc` measured once against the clock). Its table
gives each kind's nanoseconds, the same within 8 times the item its time's half reaches (`ns_trimmed`), and the items
past that (`long_items`). A tick is the machine's time, so an item whose core another thread took is long, and is
counted there. With it on, the timing test's process CPU time a run was 1,073–1,196 ms, as without it. A mark's first
and held counts are noted with no tick read (`note`).

`RERAIL_STAGE_PROF_CLOCK` picks the clocks: `ticks` (the default), `thread` (the thread's cycles and instructions,
`thread_counts`, a system call at each end of an item), or `both`. The table's columns are the same with any
setting (`ns ns_trimmed long_items thread_cycles thread_instructions`); a clock not read leaves its columns 0. With
`both`, at loads of 75–82 on the M5, the long kinds' ticks were 1.5–3 times their thread cycles (the 549 items of
kind 9: 1,071 ms by ticks, 968 trimmed, 415 by the thread's cycles at 4.5 GHz). Other processes had the cores, and
the trimming takes out only items far past their kind's.

**`SortedRun` in `flow0`** (a DGX Spark, a profiling build, the rules over `all`, `RERAIL_STAGE_PROF_CLOCK=thread`;
three runs each way, alternating; `RERAIL_SORTED_RUN=off` the other side). `flow0`'s two-column head is chosen
`SortedRun`, with the same firsts (576,392) and held hits (87,716) either way:

| `flow0` | `SortedRun` | `ByHash` |
|---|---|---|
| its dedup and its sorts | 49.7–51.9 ms | 62.1–63.0 ms |
| its rounds | 353.4–360.0 ms | 365.3–369.9 ms |
| the stratum's CPU | 0.466–0.468 s | 0.474–0.489 s |

`rf_method`, `rf_super_method` and `reach_edges` are within each other's range either way.

**`KeyOf` is on in the product** (`key_of_on`; `RERAIL_KEY_OF=off` the other side). A profiling build on a DGX Spark
(`a_keyed_set_heads_key_of_against_row_ids`, best of 3, the process's CPU time) measured `KeyOf<Packed64>` against
row ids and fingerprints:

| Rows | `KeyOf` | `IdFp` |
|---|---|---|
| 6,400 | 501.0 ms | 514.0 ms |
| 131,072 | 7,678.4 ms | 7,844.6 ms |

Relax's 13% and 6.2 s against 3.7 s were its build's. In the rules over `all`, no head of `flow0`, `rf_method`,
`rf_super_method`, `rf_target` or `reach_edges` is chosen `KeyOf`: their stages' items are the same on and off.
`setfix::device`, `the_join_programs_rust` and `metal_join::tests` pass 102/102 with it on, and 102/102 split every
round, on the Spark.
