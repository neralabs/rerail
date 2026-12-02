# AD-005: A writer notes the order its rows arrive in

**Status:** decided, 2026-12-01: step 1 ("represent and note") of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7). Builds on 0180 and 0187 (a relation's known sorted ranges) and
0750 (the class settles a head's rows in its first order). The user: "the rows must arrive in some known order. make
sure that we can represent that order, both in planning and at runtime. then use a plan which makes use of the order.
only if it's truly impossible should we either: sort into a useful order for the output, or run a hash."

## The problem

After 0750, close still put rows in order (`build_first`) for the relations whose writer recorded nothing. A count of
each one-row write's call site over the `all` corpus (`Rel::pushed_at`, profiled runs) named the writers. Almost all
are a closure's, plus one gate:

| Writer | Relations (rows a run) |
|---|---|
| a keyed closure's readers (the climb's ends, 0561) | `look_rr_dk` (1.93 M) |
| a keyed closure's walk | `walk_rr_dk` (934 k), `tgt_rr_dk`, `rf_value_head_rr_dk`, ... |
| a reach closure (bit rows and chains) | `rf_in_annot_rr_dk` (786 k) |
| a closure by distance | `resolved_names` (75 k), `rf_link` |
| a gate | `done_py_workspace_b` (29 k), `done_loaded_bff` |
| an answer's rows (`add`) | `py_from_imported` (108 k), `py_imported` (46 k) |

Each writer made its rows in an order it knew: from the rows it read, in their order. It recorded none of it.

## The decision

**The order rows arrive in is the writer's, carried from what it reads** (`plan::arrives`): a row made from a read
row lies in the read rows' order on the columns the writer carries from the order's leading columns, up to the first
it does not carry (`arrives::carried`). The rows from one read row lie together, so ties keep the read rows' order.

**Each writer notes it as it writes**, with nothing sorted and no row scanned (`closure::note_mapped`, over
`Sorted::ranges` of what it read). Debug builds check each run noted (`Sorted::note`'s assertion).

- A closure's walk: its seeds' (or the last depth's) order, less the walking column (`arrives::carried_but`).
- A keyed closure's reader: the walk rows' order through its head's columns (`Reader::from`).
- A gate: its source's order as it is.

`Arrives { cols, runs }` is the form the planner will carry (step 2). An answer's rows (`add`) have no order the
engine knows: the answer API is to say it, a later step.

## Measured

`all` corpus, a Linux farm host, `idc_tree_new`: findings identical to cf0c463a78's. Rows close found in no order of
their first order: `look_rr_dk` 1,934,893 → 507,005, `done_py_workspace_b` 29,214 → 0. The walks' rows are recorded
in order on their seeds' columns before the walking one, which is no first order; their seeds' order is the plan's to
choose (step 4).

## Tests

`order_at_close_tests`: a closure's rows recorded in its seeds' order as written; a keyed closure's reader's rows in
the walk's order; a gate's rows in their source's order. Each fails with its note taken out.
`arrives::tests`: an order carried up to its first column not carried.
