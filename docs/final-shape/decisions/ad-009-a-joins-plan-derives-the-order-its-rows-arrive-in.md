# AD-009: A join's plan derives the order its rows arrive in

**Status:** decided, 2026-12-01: step 2 ("derive in planning") of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7). Follows AD-005 (a writer notes the order its rows arrive in),
which gave the closures, gates and answers their orders; a join's rows still came to `Fresh`, which found their order
after the fact (`breaks`, each row compared with the last).

## The decision

**A join's head order is its plan's** (`arrives::of_join`), derived from the planner's `JoinSpec`, its items in plan
order, as a nested loop:

- The first atom's rows come in its input's order (`input(item, source, keyed)`): carried through its arguments to
  slots, past its constant and bound columns, up to its first column it does not bind (a wildcard, an aggregate's
  own).
- A later atom extends the order with its probe's order (the probed order's columns past its key) only while every
  slot an atom bound so far is in the order: bindings equal on the order are then one binding, and the probe's rows
  order their ties. A slot made from others (a call's, an aggregate's, `@doc`'s, a copy's) does not end that; a copy
  stands in its source's place.
- Filters keep the order.
- The head's order is the slots' order carried through its terms (`carried`); its constants and the slots bound
  before the walk are `fixed`, in order anywhere (`Arrives::holds`).
- The runs are the first atom's: a rule reading its relation's delta, which arrives a run a wave, makes its rows a
  run a wave.

**A relation's order is its writers' together** (`arrives::together`): each writer's rows (each rule's, a recursion's
seed's and its waves') a run of their own, on the longest of a writer's orders every writer's rows hold.

**The walk's reordering is the plan's to know.** The walk's keyed batch (decision 0706 E5, `kinds::Keyed`) puts each
batch of up to 256 bindings in order by its key's first slot, ties as they came. The derivation models it
(`regroup(item)`): the bindings then lie on that slot, then on the order they came in where that was one run (a
batch is a stretch of it), each batch a run. The batch's sort is a sort the plan does not choose yet; step 3 settles
the walk by the plan, and step 4 prices it against an order the bindings already have.

**Debug builds check the runtime against the plan.** A join keeps the planner's spec (`JoinRule::planned`, each step's
item with it), and its walks and classes derive their order from it (`setfix::planned_arrives`). A walk whose first
atom scans a range recorded in one run of an order derives its head order from that order and the walk's keyed batches
(`OrderCheck`), and asserts each head row it makes comes after the last on it, starting again at each batch of the
last ordering batch. A class run over a first scan of its range does the same (class probes keep their bindings'
order: a chunk's matches in its rows' order). Where the order covers the head's first order, it is what the head's
fresh rows note (AD-010), and `Sorted::note` checks each run noted. It stops checking where the walk leaves the plan's
loop: a morsel's or a cut's rows, a reordered scan (`scan_order`, `walked_in_order`, a screen), a binding past a
batch.

## Tests

`arrives::tests`: a scan's order carried to the head, ended by a wildcard, past a constant; a probe extending it only
while the scan's bindings are ordered whole; a head dropping a variable; filters, calls, copies and constants; the
runs and the slots bound before; a recursion's waves and two rules giving their relation's order; a keyed batch
ordering by its key, then as the bindings came.
`order_at_close_tests::a_walks_rows_arrive_in_the_order_its_plan_derives`: a turned scan and a probed one through the
keyed batch, every row checked (`ORDER_CHECKED`). Its first run found the keyed batch's reordering, which the
derivation did not know.
