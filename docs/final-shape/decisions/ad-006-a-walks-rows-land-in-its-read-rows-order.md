# AD-006: A walk's rows land in its read rows' order

**Status:** decided, 2026-12-01. Follows AD-005 (a writer notes the order its rows arrive in), whose walks were
recorded only on the seeds' columns before the walking column, so close sorted the ties of every depth's rows.

## The decision

**A keyed walk writes each depth's rows in its read rows' own order** (`closure::push_in_order`). A read row's rows
are made with the walking column anew; where they ascend on it (the rest's probe reads its edges in their order), they
lie in the read rows' order `c`. The runs of the read rows of one group (equal on `c`'s columns before the walking
column) are merged on `c`, a merge of runs, no sort. So each depth is one run in the seeds' order, noted as it lands,
and close keeps the depths as runs (`Index::add_run_led`, decision 0187), sorting nothing.

**Several walks** (several recursive probes of one relation) make their rows walk by walk: their lists are merged on
(read row, walked value) first, so each read row's rows lie together.

**Where a read row's rows do not ascend**, its group is pushed as made and noted on the columns before the walking
column: nothing is sorted to make them ascend. A reach closure (bit rows and chains) makes a seed's rows in its reach's
order, which is no order of values; putting them in order would sort the nodes or each reach, which moves the sort
rather than removing it. Its readers read the prefix's rows and test the walked column; choosing that is the plan's
(the design's step 4).

## Measured

`all` corpus, a Linux farm host, `idc_tree_new`: findings identical to cf0c463a78's. Rows close found in no first
order (against cf0c463a78): `look_rr_dk` 1,934,893 → 0, `walk_rr_dk` 934,169 → 0, `tgt_rr_dk` 22,249 → 0,
`rf_value_head_rr_dk` 14,230 → 0; `rf_in_annot_rr_dk` (a reach closure) 785,633 → 762,950. Close's first orders:
0.33 s → 0.10 s.

## Tests

`order_at_close_tests`: a keyed walk's and its reader's rows in the seeds' order; two walks' rows merged into it
(fails without the merge); a reach closure's rows in order on the seeds' columns before the walking one.
