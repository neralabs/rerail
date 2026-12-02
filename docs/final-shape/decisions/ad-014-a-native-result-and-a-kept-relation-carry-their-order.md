# AD-014: A native result and a kept relation carry the order their rows lie in

**Status:** decided, 2026-12-02: step 4 of the design "Planned Row Orders"
(https://claude.ai/artifact/CyqcB76Xr5hyxFYLeayWg7), after AD-013. Step 4 is not done.

## The problem

The largest first scan in no recorded order on the `all` corpus was `nameref` (3.6 M rows offered by its readers'
walks), a relation with no name. It is a native result (a Rust form's rows, `retain_flat`), which is sorted whole and
its repeats dropped as it is held, then recorded in no order: every reader's plan took rows already in order as in
none. `retain` and `retain_cells` did the same. Their sort was counted nowhere.

A kept relation read in with its levels (`InRel::kept_leveled`) recorded its order only where its sort key
(`Packed::okey`) was its columns in turn from the first; the same entry read as a view records its key's order
(`KeptSource::order`).

## The decision

- **A native result's rows are recorded in the order they are sorted in** (`setfix::holds_sorted`): every column in
  turn, over every row, and the relation is held by its name. Its sort is counted at its site (`runs::note_ordered`).
- **A kept relation read in with its levels records its sort key's order**, as its view does: the whole row's where
  the key is the columns in turn from the first, else the key's columns.
- **A relation a run holds by `hold_maintained` (and `hold_as`) is named**, so the profile's details name it.

## Measured

`all` corpus, `idc_tree_new`, a Linux farm host, profiling build:

- Findings: identical to 61af181ed8's (14,737 lines). `RERAIL_ORDER_VERIFY=1`: no row out of its plan's order.
- First scans of ranges in no recorded order: 9,955,033 rows offered (AD-013's run: 11,757,343). Most of `nameref`'s
  readers now derive an order, which leads with none of their head's first order (`head v2 v0 v1 v3`, `v2` the
  document of `v0`): 3,486,867 rows offered so (1,637,065).
- Sorted in no planned run: 10,523,679 (10,351,986: runs differ by the order threads finish in). Every site:
  31,274,481, of which the native results' sort, counted for the first time, is 6,052,607.

No time is claimed.

## Tests

`order_at_close_tests::a_native_results_rows_are_recorded_in_the_order_they_are_sorted_in`: `retain_flat` and
`retain_cells` of rows given in reverse, held each once, recorded in order over every row, under their names.
