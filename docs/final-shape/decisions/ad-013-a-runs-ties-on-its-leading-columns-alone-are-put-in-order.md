# AD-013: A run led by the first order's leading columns has its ties alone put in order

**Status:** decided, 2026-12-02: step 4 ("price orders in the search") of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7), after AD-012. Step 4 is not done.

## The problem

Of the writers whose plan derived an order, most derived one that covers only the head's first order's leading
columns: a wildcard ends a scan's order (`pos rf_ref_sym v0 _ v1 v2 v3 _`), a probe of a view has none, the head
drops a column the order goes through. AD-010 took such a writer's rows as in no order: each was compared with the
last, and the stretches between the rows out of order shorter than `IN_ORDER` were sorted whole. A partial order the
plan knew was thrown away and found again, in part, by comparing rows.

## The decision

**A writer whose plan's order holds the first order's leading `m` columns writes runs led by them**
(`setfix::led_by`, `Fresh::plan_run_led`): the longest leading part `Arrives::holds`. As AD-010's runs, none of its
rows is compared with the last, and its start is a break. The settle takes each such run as known, once it has put
in order the rows tied on those `m` columns, each tie on its own (`settle: a led run's ties put in order`): a row
alone on its value is not moved. Then the runs are merged as AD-010's are. The design's "a sort into an order a later
reader also uses": the head's first order, which its dedup and its readers read.

A writer whose order leads with none of the first order is in no planned run, as before. Debug builds and
`RERAIL_ORDER_VERIFY=1` check a led run's rows against its leading columns.

## Measured

`all` corpus, `idc_tree_new`, a Linux farm host, profiling build:

- Findings: identical to 61af181ed8's (14,737 lines). `RERAIL_ORDER_VERIFY=1`: no row out of its plan's order.
- Waves' rows in planned runs, merged: 14,254,004 (AD-012: 8,076,183). Sorted in no planned run: 10,351,986
  (13,038,071). Led runs' ties put in order: 2,898,509.
- Every site: 25,200,531 rows put in order (24,883,649). The ties are sorted whatever order they came in; before, a
  long stretch of rows that happened to be in order was found so by comparing every row, and merged.

No time is claimed.

## What is left of step 4

By the rows the writers offered: first scans of ranges in no recorded order (11.8 M: `walk_rr_dk`, `rf_site_rr_dk`,
`rf_fn_at_rr_dk`, views of the store's relations), walks whose scan is reordered or whose first atom is probed, a
class's view parts and probed first scans (10.6 M), ranges in several recorded runs (2.1 M: `rf_expr_rr_dk`), plans
deriving no order (2.0 M: `flowd`), and orders leading with none of the first order (1.6 M).

## Tests

`order_at_close_tests::a_led_runs_ties_alone_are_put_in_order`: `pos in v0 _ v1`, head `(v0, v1)`, by the walk and by
the class: the 2,000 rows tied on `v0` are put in order and the 1,000 alone are not; none is compared with the last;
the head holds its rows in order, recorded so.
