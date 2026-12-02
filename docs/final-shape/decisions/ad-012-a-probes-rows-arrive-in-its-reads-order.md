# AD-012: A probe's rows arrive in its read's order; the plan's orders are checked on the corpus

**Status:** decided, 2026-12-02: the first part of step 4 ("price orders in the search") of the design "Planned Row
Orders" (https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7). Follows AD-009 (a join's plan derives the order its rows
arrive in) and AD-010 (a head is settled by its plan's order). Step 4 is not done: its target is no wave's rows sorted
in no planned run.

## The problem

AD-009's derivation knew the order of a join's first scan alone: every later atom's rows came "in no order known", so
a probe ended the plan's order unless the scan's bindings were in it whole, and then added nothing. Of the `all`
corpus's 20.1 M rows settled by waves, 6.9 M came in planned runs; 13.0 M were sorted. The plan's order was checked
against the runtime in debug builds only, which the corpus does not run.

## The decision

**A later atom's rows for one key come in its read's order** (`setfix::probe_order`), by the read the walk's probe
(`cands::candidates`) or the class's (`class_site::ordered_as`) makes of it:

- an index's runs (`runs::Index`): one run (one of the wave's, for a delta) gives a key's rows on its columns past the
  key, then by id; several runs, or a component's rows pushed since its orders were made, none;
- a derived input's rows by value (`Csr::by_value`, ids in row order): its own order, where it lies in one recorded
  run whole (`InRel::runs`); a lattice's keyed row, or a component's row bound whole, is one row, in every order;
- a view's probes, a block's group, a component with no order: none.

**A slot's order may follow from others'** (`Arrives::deps`): a value made of ordered columns (an aggregate's, a
call's, `@doc`'s) and a head slot repeated are in order after the columns they are made of.

**A keyed batch an earlier step's row program takes in is no regroup.** A fused step (`Fused::steps`, its own or its
spanning form's) hands its rows past the steps it takes in: their batches never run, and their bindings stay in the
earlier batch's order.

**The corpus checks the plan** (`RERAIL_ORDER_VERIFY=1`, release builds): each head row the walk or a class makes is
compared with the last on its plan's order, as debug builds do; a row out of it is counted by relation
(`order verify: rows out of their plan's order, of <relation>`) and said once with its plan
(`setfix::plan_detail`: its first scan's step, each step's item and probe order).

**Sorts are counted by site** (`runs::note_ordered`, profiled: `rows put in order at <file>:<line>`, and
`rows put in order, every site`), so a sort moved from the settle to an order's build is seen moved.

## Measured

`all` corpus, `idc_tree_new`, a Linux farm host, profiling build:

- Findings: identical to 61af181ed8's (a `git archive` tree in its own target, run just before): 14,737 lines, the
  same bytes.
- `RERAIL_ORDER_VERIFY=1`: no row out of its plan's order. Its first run found the absorbed batches (`reach_edges`,
  `p0_edge_text`, `flowd`: the plan said the head came in order on a lookup's key).
- Waves' rows in planned runs, merged: 8,076,183 (AD-010: 6,859,930). Sorted in no planned run: 13,038,071. Every site:
  24,883,649 rows put in order (the settle's 13.0 M; the orders' builds 8.4 M, 2.4 M and 0.8 M; merges 0.2 M).
- Rows kept as they came instead (`RERAIL_SETTLE=came`): the settle sorted 47,173, but every site 73,469,605, the
  orders' builds sorting what the settle no longer did. Not the way to zero: the plan has to give the order.

No time is claimed.

## What is left of step 4

By the rows the writers offered (`unplanned rows: <why>: <relation>`): first scans of ranges in no recorded order
(views, held relations with no record: 11.7 M), plans whose order does not cover the head's first order (9.7 M: a
wildcard ends a scan's order, a view's probe has none, the head turns the columns), first atoms probed by a key or
reordered, morsels, a level's pairs (5.4 M walk, 5.2 M class), ranges in several recorded runs (2.1 M), and plans
deriving no order (2.0 M).

## Tests

`arrives::tests::a_value_made_of_ordered_columns_is_in_order_after_them`.
`order_at_close_tests::a_keyed_batch_a_row_program_takes_in_puts_no_binding_in_order`: a probe whose row program
takes in a lookup and a test after it, more rows than a batch; debug builds check every head row against the plan.
It failed before the fix, as the corpus did.
