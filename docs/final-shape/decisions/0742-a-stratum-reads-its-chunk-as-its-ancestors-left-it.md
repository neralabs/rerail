# 0742: A stratum reads its chunk as the strata it reads from left it; a probe by values drawn once reads a value's mean rows

Status: built (2026-11-30); §3, plans the same run to run, built (2026-12-01). Follows Q88 and Q314 (chunk views, filed in the chunks' order), 0361 step 6 (broken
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
5. **Text hashes for symbol sketches.** A column of symbols is sketched by its texts' hashes, not by atom ids, so its
   distinct counts do not depend on interning order. On by default since §3; `RERAIL_SKETCH_TEXT_HASH=off` counts by
   id, to compare.

`RERAIL_CHUNK_SEEN=off` turns stratum views off.

## §3: Plans the same run to run

After §2, plans made at chunk level, outside any stratum, still differed between two runs, and chunks run at once
differed widely. Each cause below let a chunk read something whose value depended on when the threads ran.

1. **A chunk begins from the filed chunks alone.** `OrderedPlans::file` builds the next chunk's beginning from the
   last one's, with the chunk's own writes filed over it: plans, observations (`observed_filed`), the joins' memo
   (`memo_filed`, in `file_ops`'s order), choices (`with_filed`) and `filed` records. It no longer snapshots the run's
   records, which the run also writes outside every chunk (the cone's fixpoint, a phase's own run) at its threads'
   times. `begin` takes the run's plans as fresh entries, so what the run learns of a plan in place later (its price,
   its line's work) is not read through the chunk's copy of the map.
2. **A chunk's lines are its own.** The line runs a chunk's critical path reads (`lines_push`, `lines_take`) are
   kept on the chunk's view. One channel for the run let a chunk take the lines of the chunks beside it.
3. **Seeds planned ahead, never filed.** The strata loop plans a stratum's seed joins ahead of it (§2.4), read
   there alone, as a maintained level's are. It first planned them in the stratum's own view when nothing it read
   was still pending as its component was issued, and those plans were filed. Which strata had retired then is the
   threads' timing: on the hub's per-document rules a seed plan (`public_best_route_rr_dk`) was filed by whichever
   chunk happened to issue its stratum with its inputs done, chunk 37 in one run and 41 in the next. Its stratum's
   own run plans under another key, so no other plan stood in for it.
4. **Counters and samples by text.** A text-hashed column's AMS counters are kept by text (`JoinCounts::by_text`),
   and its Bloom sample is ranked by its texts' hashes (`offer_ranked`, `Reading::ranks`). Two ranked filters'
   shared keys are counted from their bottom-k samples (`shared_by_ranks`). Every key is offered to the sample, not
   just those the filter took as new: that choice followed the ids. Counters hashed two ways are never multiplied
   (`counters_of_different_hashes_are_never_multiplied`): a join over them takes the exact values of one side.
   The dense form, a window of ids, is not used for a text-hashed column.
5. **A relation's symbol columns are its layout's.** The planner noted which columns hold symbols by relation name,
   first note kept. A chunk projects relations (`dead_traits` to `id, d, name, kind, s`), and the first note came from
   another layout. Numbers were then hashed as atom texts. Where no atom held a value, it was hashed by id, and which
   values those were depended on the threads' timing: about 5,000 values a chunk in `dead_traits`, `declarations`
   and `inventory_at`. A set fixpoint's `rel` line now gives a symbol held as an atom as type `a`. It is read as `i`,
   and the relation keeps the columns as `Rel::syms` and `InRel::syms`, through `moved`, `based` and `compacted`.
   The notes are removed.
6. **An empty input does not depend on who read it first.** A rule over an empty input is left out
   (`native_stratum_`), and a batch's relation answered `may_hold_rows` by its made rows where a reader had made
   them. Whether one had was timing: the rule was left out in one run and ran in the other, filing a one-row
   observation that moved a chunk's inlining. It now answers by its counts, else by whether the batch has documents.
7. **A name constant is keyed by its text** (2026-12-01, found merging the phased-facts hub). A rule's name constant
   (`#n27900`, a string of its source lowered to the store's atom) is numbered as the run's threads interned the
   name: `#n27900` in one run was `#n27964` in the next. The rule's digest (`Body::key`) wrote that id, so every plan
   key of the rule changed run to run, and its plans were searched and filed again in every chunk. A name is now
   written by its text's hash, read in the run's atoms (`setfix::name_text_hash`); a kind or field atom, the
   grammar's, stays as it is. On the floor's linear sketch (0678 step 10) the statistic's hash places the join
   counters too, on add and on removal alike, and a text-hashed column takes no page of counts by id.

8. **A line's flag is read in its chunk's memo.** `joins::flagged`, which stops a slow line's checks in the order
   flagged, read the run's memo, which takes each chunk's writes as it is filed. Whether chunk 55 saw the flag chunk
   52 raised was a race; where it did not, the line was flagged again after its re-plan, a write filed in one run
   and not the other. It reads the chunk's memo, as `next_due` beside it does.

9. **A seed run from its level's pairs counts its steps as its walk does.** A level's seed joins are sent as one
   batch (decision 0100 §5) where their inputs held rows as the level was planned, which is the threads' timing; a
   seed the batch sent runs from its pairs, and one it did not walks under its line's budget. The pairs' run counted
   its first step's rows out as the lead rows a pair held, the walk every lead row that passed the atom:
   `reach_edges_rr_dk`'s seed over `module_names_rr_dk` did 2,067 rows of work in one run and 6,777 in the next, the
   same rows made. That moved its chunk's critical path (every line's `share`), its fanouts, and in some runs a
   later chunk's order. The pairs' run, the walk's and the class's at its site (`class_site::pairs_scan`), counts
   every lead row the batch took (`lids`) out of the first step and into the second.

With `RERAIL_JOINS=off` (no memo, no flags, no exploration) two runs were the same before item 9, to the
instruction (520.6 G, three runs): what differed was the feedback's reading of the work the lines counted.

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
stratum, still differed in 26 of 47 chunks run one at a time (§3 found their sources).

§3, two runs each, M1 Max, all chunk plans, the observations each chunk filed and the joins' memo writes compared:

| | Concurrent chunks (default) | Chunks one at a time |
|---|---|---|
| Before §3 | orders differ in 43–62 of 65 | 26 of 47 |
| §3 | 0 of 65; observations and memo writes the same | 0 of 47; the same |
| Merged with the hub (`0939e1e82d`), before item 7 | 65 of 65; memo writes 3 of 65 (hub alone: 64) | 47 of 47 |
| Item 7 | 3–6 of 65 (one rule, the same order); memo writes 3–5 of 65 | 2 of 47 (the same rule) |
| Items 3 (seeds ahead) and 8 | 0 of 65 in 5 of 6 pairs (2 in the other); memo writes the same, or one chunk's shares | 0 of 47 in 2 pairs; the same |
| Item 9 | 0 of 65 in 6 runs (every pair with run 1, and 2 with 3); memo writes the same | 0 of 47; the same |

The W head without the comparison's prints, the rows' hash the same in all six runs:

| | Run 1 | Run 2 |
|---|---|---|
| Default | 655.8 G | 656.6 G |
| One chunk at a time | 651.9 G | 651.5 G |
| `RERAIL_SKETCH_TEXT_HASH=off` | 650.9 G | 650.1 G |

Not profiled. Merged with the hub (item 7 in), M1 Max at load 22–30, back to back with the hub alone: 523 / 524 G
default against the hub's 513 / 515 G, 504 G one chunk at a time against 496 G. Not profiled. The rows are the hub's
in each mode, the same run to run, but differ between the two modes (65,431 findings against 65,937), as they do on
the hub alone. With items 3 and 8 as they are now, same host, load 6–15: 525 / 526 G default, 515 / 517 G one chunk at a
time (about 2% over 504 G there); not profiled. With item 9, load 3–5: 527 / 527 G default, 514 / 514 G one chunk at
a time; not profiled.

The W head here, idc_0677, is older than decision 0729: it declares no relation `cross_file`, so since 0729 every
relation of it is per file, and its reachability (`resolved_names` over re-exports, `flow0`) stops at each file's
edge (15,028 findings before the merge, about 65,400 after). The two modes' findings differed there by 5 roots, each a
dynamic import's (`dead_roots`), whose rule there joins a run-wide relation to per-file names; how the modes come to
differ on it was not traced, as the program is not the workload. The same workload since 0729 is
`idc_tree_new` (the tree's data-layer program, 69 `cross_file` declarations). On it, with item 9, M1 Max at load
4–11: the two modes' outputs are the same row for row (14,668 findings), and the same as the hub alone's; 580 / 582 /
581 G default against the hub's 577 / 573 / 574 G, 602 / 602 G one chunk at a time against 587 / 586 G. Not profiled.

## Tests

The rungs, in `planner` `ordered_tests`:

- a stratum's ancestors;
- a stratum's plans, joins' notes, choices and `filed` records: its own and its ancestors', never a sibling's;
- a stratum resumed;
- the filing order;
- what was planned ahead, read there alone.

Also: `filed` `a_snapshot_with_layers_files_them_in_order_over_it`, and `tests_logic`
`a_probe_by_values_drawn_once_reads_the_mean_rows_a_value`.

§3:

- `planner` `ordered_tests`: `a_chunk_begins_from_the_filed_chunks_never_from_the_runs_writes_beside_them` and
  `a_chunk_takes_the_lines_its_strata_ran_never_a_neighbours`.
- `setfix`: `a_symbol_columns_statistics_are_the_same_whatever_ids_its_texts_got` (4,000 texts, two id
  layouts) and `a_relations_symbol_columns_are_its_own_layouts_never_its_names`.
- `planner` `ordered_tests`: `a_lines_flag_is_read_as_its_chunk_began_never_as_the_run_filed_beside_it` (fails
  with the run's memo read).
- `setfix` `index_order_tests`: `a_seed_from_its_levels_pairs_counts_its_steps_as_its_walk_does`, walked and by
  class (fails in each with that path's old count).
- `setfix` `verdict_tests`: `a_name_constant_is_keyed_by_its_texts_hash_not_its_id`; `blocks`
  `a_sketch_placed_by_a_statistics_hash_removes_by_it` asserts its counters by the statistic's hash.
- `logic_core`: `counters_of_different_hashes_are_never_multiplied`. With `RERAIL_CHUNK_SEEN=off`, six rungs fail, as they
should.

## Amendment (2026-12-02): a binding drawn through the probed column is priced at its fan-out

§1's blend takes the binding's repeats at their mean (`dup`). Where a binding column is the probed column itself (a
self-join on it, `r(f, a), r(f, b)`), the binding repeats each value exactly as often as the column holds it, and
the fan-out (sq / rows) is exact: on 0209's skewed key the blend priced the second atom at 169 rows a binding, the
fan-out 225. Such a probe is priced at its fan-out (`search.rs`). Test:
`plan::joins::tests::heavy_values_price_a_skewed_three_way_self_join_by_its_third_moment`, red since §1.
