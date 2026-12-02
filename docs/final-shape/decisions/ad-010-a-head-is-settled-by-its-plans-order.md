# AD-010: A head is settled by its plan's order

**Status:** decided, 2026-12-02: step 3 ("settle by the plan") of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7). Follows AD-009 (a join's plan derives the order its rows arrive
in). The design: "Where the planned order covers the head, the settle sorts nothing: dedup by neighbours, runs merged
linearly."

## The problem

A join's head rows came to the head's fresh rows (`Fresh::offer`) as rows in no order known. Each row was compared
with the last on the relation's first order (`breaks`, decision 0187): the order found after the fact. The wave's
settle then merged the stretches of at least `IN_ORDER` rows between breaks and sorted the rest. A writer whose plan
knew its rows' order compared every row anyway, and a short stretch of it was sorted.

## The decision

**A writer whose plan's order covers the head's first order writes planned runs** (`Fresh::plan_run`,
`Fresh::plan_end`). The plan's order is AD-009's (`setfix::planned_arrives`), from the order the writer's first scan
reads its range in. It covers the head when `Arrives::holds` the first order's columns (fixed columns anywhere).

- A walk opens a run where its first atom scans its range, and a new one at each batch of its last ordering keyed
  batch (each batch a run, AD-009). It ends the run when it leaves the plan's loop (a second scan, a binding past a
  batch) or ends.
- A class run (`class_site::run_into`) opens one around a run once over a first scan of its whole range, its rows
  offered. Class probes keep their bindings' order.

In a planned run no row is compared with the last: its start is a break, nothing else is. The settle takes each run
as known in order, however short, when every row since the last settle came in one. It merges the runs
(`runs::sort_pieces` over known pieces, nothing sorted) and drops repeats as neighbours. Rows outside any planned run
keep the found order (`breaks`) as before; those are the writers steps 4 and 5 plan for.

Debug builds check the planned order against each row the walk or class offers (AD-009's check), and each run the
settle notes (`Sorted::note`'s assertion).

## Measured

`all` corpus, `idc_tree_new`, a Linux farm host, profiling build:

- Findings: identical to 61af181ed8's (a `git archive` tree in its own target, run just before): 0 files differ.
- The waves' settles took 6,859,930 rows in planned runs and merged them. They sorted 13,013,549 rows in no planned
  run, over 388 relations. The largest: `reach_edges` 804,443; `rf_fn_seen_rr_dk` 732,354; `flowd` 666,236;
  `binding_rr_dk` 655,580; `rf_ref_rr_dk` 611,806 (`settle: a wave's rows sorted, of <relation>`).

No time is claimed.

## Tests

`order_at_close_tests::a_planned_heads_waves_are_settled_with_no_row_put_in_order`: two rules write one head from two
inputs in order with rows in common, by the walk and by the class. No row is put in order (`runs::ordered_here`), and
none is compared with the last (`ROWS_COMPARED`). The same rules over the rows in no order compare and sort them.
Either way, the head holds the inputs' set in order, recorded so.
