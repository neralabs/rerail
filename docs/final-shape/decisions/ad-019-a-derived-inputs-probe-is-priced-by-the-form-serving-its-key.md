# AD-019: The join search prices a derived input's probe by the form that would serve its key

**Status:** decided, 2026-12-05; **superseded in part by AD-018 P5 (`38f5e8cf47`)** on merge with
`benchmarks-on-integration` (`61a4a225ba`). AD-018 P5 (`serving::Shapes` + `InRel::lying_lead` + `serving::read_price`
in greedy and subset search) replaces `Orders::Derived`, `access::Lying`, and `access::make_ns` (avoiding double-pricing
and AD-019's +0.8% CPU regression). AD-019's relation-keyed `access::Readers` map and `union_len` merge counting remain
kept for held inputs (0706 §3).

Originally pass 2 of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7, section "Pass 2"), after AD-018 ("The Order Planner"), which
chose a read's form once its plan had fixed its key. Decision 0706 §3 priced a probe's order in the join search for
the run's inputs alone.

## The problem

To the join search, a probe of a derived input by any key cost its rows and nothing more. So it took orders that
made the reader's open build a keyed copy of an earlier stratum's relation, two at times, where another order read
both in place. Seen on the rules' reference graph (step 4, the page "W's Reference Graph"): with each read taken to
its pair once (`rpair`), `look` was planned `bound_in -> swalk -> rpair`, probing `swalk_rr_dk` and `rpair_rr_dk` on
(doc, x, s) and (doc, x, s0), keys neither lay in.

## The decision

- **A derived input whose rows the run holds is priced as a held input is, by the form that would serve its probe**
  (`search.rs`, `orders`, `order_cost`). The step's bound columns form a mask, priced at the first that applies:
  - **in place, 0**, where the relation's lying order leads the mask (as a set): the order its keyed readers found
    (`access::lying_of`), else its default first order, every column in turn;
  - **shared**, where its readers probed that key before (`access::readers_of`): the make over its readers, as 0706
    §3 shares a held input's order;
  - **absent** otherwise: the least make of the forms a reader's open makes (AD-018's block hash index, order made
    ahead, value bitmaps) over the relation's rows (`access::make_ns`).

  The price, in ns over `PROBE_NS`, is added once to the step, as 0706's is. `RERAIL_ORDER_PRICES=off` turns it off
  with 0706's.
- **"Whose rows the run holds"** is a derived relation whose sketch's counts the model read: an earlier stratum's.
  The model's `held` set lists the run's inputs only, so a first build gated on it priced nothing. The inline
  decision's estimates, made before any relation is held, price no order.
- **The lying order is a filed record** (`access::Lying`, decision 0742), written at each keyed read of a derived
  relation (`access::note_lying`): its columns in turn as far as every row lies in them (`InRel::lying_order`,
  `lies_on`'s test).
- **The records are read on demand**, once a join a search: the lying order the first time a probe binds part of
  the relation, the readers only when a probe misses that order. The readers record is keyed by relation, then by
  the order's columns, and an order's readers across layers are counted by merging the sorted sets. Read up front
  for every join of every search, by `Access` ranges, with a set made of the layers' union each time, the two records
  cost +1.2% of `all`'s CPU at equal instructions.

## Unchanged

Held inputs' prices (0706 §3); the forms' choice after planning (AD-018); a relation's first order (`plan_orders`).

## Tests

- `plan::tests::a_derived_inputs_probe_is_priced_by_the_form_that_serves_its_key`: unpriced, the input of fewer rows
  leads; priced, the order that probes each input by a key its order leads is taken.
- `block_index_tests::a_keyed_read_files_the_order_its_relations_rows_lie_in`.
- `block_index_tests::an_orders_readers_are_counted_once_across_the_records_layers`.

## Measured on the all corpus

Against c2ec909a83, HEAD's rules over `all`, alternating, on a Linux farm host (10 big cores, the profiling
profile); findings identical in every run (14,668):

| engine | CPU s | instructions G | cycles G |
|---|---|---|---|
| c2ec909a83 | 84.7, 84.0, 84.4 | 1087.8, 1085.2, 1087.5 | 328.2, 325.2, 326.8 |
| this decision | 85.1, 85.0, 85.1 | 1086.1, 1084.8, 1084.9 | 329.5, 329.1, 329.3 |

Instructions -0.15%, CPU and cycles +0.8% (+0.6% over the six pairs of this build and the one before it). Cycles
sampled, one run each, differ by 36 samples of 16,164 (+0.2%), `readers_of` 27 of them; the rest of the CPU is
spread thinly, as more cycles for fewer instructions: the plans the prices choose read less but not in a cheaper
memory order, which the search does not price.

Step 4 of the reference graph's sequence on it (each read taken to its pair once, `rpair`): `look` is planned
`swalk -> bound_in -> rpair`, one make where it was two, priced below the `rpair`-led order; the rules cost +0.4% CPU
and +0.7% instructions over HEAD's (85.5, 85.3 s), as `rpair` and `look` are stored (0.43 s and 0.35 s) and `swalk`'s
work (2,431,612) equals the per-read walk's (2,432,379): on `all`, a (start scope, name) pair is read about once.
