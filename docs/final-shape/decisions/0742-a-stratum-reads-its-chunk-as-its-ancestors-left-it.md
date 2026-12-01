# 0742: A stratum reads its chunk as the strata it reads from left it; a probe by values drawn once reads a value's mean rows

Status: built (2026-11-30). Follows Q88 and Q314 (chunk views, filed in the chunks' order), 0361 step 6 (broken
layout facts), 0274 (join trials).

## Intro

Two runs of the W head (idc_0677, all, M3, CPU) planned different join orders for the same lines, and their
instruction counts were different too. The rare swing in `reach_edges`, priced at 2.7 M rows and reading about 60 M,
was the largest of these differences. This record covers three causes, and the change made for each:

- the probe pricing that made the swing look cheap;
- a chunk's strata reading one another's writes as the threads happened to run;
- statistics keyed by atom ids, which vary with the order the threads interned them.

## Decision

1. **Postings by value.** A probe of a column by a variable that other atoms bind (`by_cols`) is priced between two
   ends. At one end the binding draws each value once, and the probe reads a value's mean rows (`card / ndv`, at
   least 1, at most the fan-out). At the other end the binding repeats its values as often as the relation's rows
   do, and the probe reads the fan-out. The blend uses `dup`, the fewest rows a value among the binding columns:
   `mean + (1 − 1/dup)(fan − mean)` (`search.rs`, basis `postings by value`).
   W's `reach_edges` probes `class_id($mid, $c)` by `structural_protocol($c)`'s 750 protocols, one row each.
   Before, it was priced at 24 classes a protocol from the common classes' rows.
2. **A hint keeps it.** W's program (outside the tree) says `.shape class_id after structural_protocol`. A fixed
   order that breaks a `.shape … after …` directive is searched again.
3. **Stratum views.** In a chunk, a stratum runs in a view of its own (`ChunkView::layer`). The view holds:
   - the chunk as it began;
   - the writes of its ancestors (the strata it reads from, and theirs: `strata_ancestors`), filed over it in their
     order.

   It never sees a sibling's writes, even when the sibling finished first. Every record the planner reads gets a
   view: plans, observations, the joins' memo, choices, and the `filed` records (`Broken` among them). A stratum
   resumed after its device wave is back in the same view. A chunk's writes are filed its own first, then its
   strata's in program order. The view's key is `(program, stratum)`, where the program is a hash of the strata's
   relation names.
4. **What the loop plans ahead is private.** The strata loop plans a level's seed joins ahead (`seed_specs`), but only
   for a stratum that has not run yet, which is timing. Those plans go to an `Ahead` view of the chunk as it began.
   Only that view reads them, and they are not filed.
5. **Text hashes for symbol sketches**, behind `RERAIL_SKETCH_TEXT_HASH=on`. A column of symbols is sketched by its
   texts' hashes, not by atom ids, so its distinct counts do not depend on interning order. It is off by default for
   now: ids that were not held (run-made strings, `>= DEFERRED`) are still hashed by id.

`RERAIL_CHUNK_SEEN=off` turns stratum views off.

## Measured

Pricing, `reach_edges` on the W head:

| Order | Before | After | Rows read |
|---|---|---|---|
| The good one | — | 315 K | 51.5 K |
| The swing | priced below the good one | 2.7 M | about 60 M |

The W head was 666 G with the pricing and 666 G without it. With the order forced to the swing, the hint refused it
and the run took 665 G.

Chunk zero: with chunks one at a time (`RERAIL_CHUNKS_AT_ONCE=1`) and strands off, two runs planned the same orders
in all 48 chunks. What remained differing were statistics keyed by atom ids: AMS fan and square counters, and HLL
counts over ids that were not held, for example 73,031 against 76,228. Run-to-run differences come from concurrency
inside a chunk, and those are what the stratum views address.

Two runs each, M3. Each cell is the number of chunks whose stratum plans differ between the two runs:

| | W head | Chunks one at a time | Concurrent chunks |
|---|---|---|---|
| Before | 666 G | 38 of 48 | 35 of 66 (all plans) |
| Views, shared ahead view | 663 G (one at a time), 674–676 G | 35 of 48 | 65 of 66 |
| Views, private ahead view | 662–664 G (one at a time), 672–674 G | 12–13 of 47 | 43–62 of 65 |

The views cost about 1% on the default W head, which has not yet been profiled. Plans made at chunk level, outside any
stratum, still differ in 26 of 47 chunks run one at a time. Their sources are not yet found. Candidates are the
run-wide records outside the views (`RunPlans::orders`, `stored_near`, setfix's `Observed`, `Paid` and `Built`) and
the id-keyed statistics.

## Tests

The rungs, in `planner` `ordered_tests`:

- a stratum's ancestors;
- a stratum's plans, joins' notes, choices and `filed` records: its own and its ancestors', never a sibling's;
- a stratum resumed;
- the filing order;
- what was planned ahead, read there alone.

Also: `filed` `a_snapshot_with_layers_files_them_in_order_over_it`, and `tests_logic`
`a_probe_by_values_drawn_once_reads_the_mean_rows_a_value`. With `RERAIL_CHUNK_SEEN=off`, six rungs fail, as they
should.
