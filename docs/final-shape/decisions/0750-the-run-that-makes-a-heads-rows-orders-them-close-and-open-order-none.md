# 0750: The run that makes a head's rows orders them; close and a reader's open order none

Status: decided (2026-12-01), by the user: "NEITHER must sort or deduplicate, that is the job of the classes". Changes
the default of b45f114508 (Drop-in Join Classes, step 4), which kept a wave's rows in the order they came.

## Intro

A relation's close (`setfix::close`, `InRel::moved`) and a reader's open (`InRel::index`, `made_index`) move rows and
read what was recorded about them. They put no row in an order and drop no repeat. The run that makes a head's rows
does both: its classes dedup each row as it is offered (decision 0747), and its settle puts a wave's rows in the
relation's first order (`Fresh::settle`) and records that order (`Fresh::known`, `Rel::sorted`, the block's known
ranges, decision 0478 step 5c). Close then finds each order's rows where they lie, and a reader whose key is the
order its rows are recorded to lie in reads them in place.

## What it replaced

b45f114508 kept a wave's rows as they came (`settle_as_came`) and left the first order unbuilt while no probe bound
it (`defer_first`). Close builds every order of a frozen relation (`index_rest`), so the deferred sort ran there:
`build_first` took 1.73 s of the `all` corpus's closes (1,823 calls), engine close about 3.7 s in all.

| `all` corpus, classes on, one profiled run each | rows kept as they came | sorted as they settle |
|---|---|---|
| close: first orders built | 1.73 s (1,823) | 0.27 s (195) |
| engine close, in all | about 3.7 s | about 1.3 s |
| strata CPU | 94.5 s | 90.4 s |
| run, real / user | 29.2 / 155.0 s | 27.5 / 150.1 s |

The sort did not just move: the run's CPU fell by 5 s, as a wave's rows are sorted while they are in a core's cache
and the relation's orders are then made of runs in place.

## The rules

1. A head's rows are put in its first order, distinct, by the run that makes them (`Fresh::settle`'s sorted settle;
   `RERAIL_SETTLE=came` keeps them as they came, a measurement's other side).
2. A maintained relation's kills since its start lie ascending as they are made (`Rel::kill_row` places each), each
   once: close neither sorts nor dedups them.
3. A reader's probe of a relation by columns its rows are recorded to lie in (in any order of those columns) reads that
   order's runs in place (`InRel::lies_on`, probe path 15), not a hash index built in its block. A relation declared
   sorted whose rows came in order on another column (decision 0456 K7, `sorted_on_one`) keeps no order, only the
   record, and was given a hash index at each reader's open.
4. Close and open count the rows they put in an order (`runs::ordered_here`, per thread); the tests hold them at zero.

## Tests

- `setfix::order_at_close_tests::a_head_made_of_rows_in_no_order_is_frozen_with_none_ordered_at_its_close`: a head
  whose rows come in no order on its first column; under `RERAIL_SETTLE=came` close put 3,000 rows in an order.
- `setfix::order_at_close_tests::a_reader_probing_the_columns_a_relation_lies_in_builds_nothing`: a derived relation
  by its first order's columns, and a relation laid out on column 1 by column 1; without rule 3 the second built an
  index in its block.

## Not covered

A reader whose key is not an order the rows lie in still builds its index at its open (probe paths 10 and 13: about
2.5 s each on the `all` corpus after this). Those rows lie in one order and the key needs another, which only an index
answers; rule 1's run does not know its readers' keys.
