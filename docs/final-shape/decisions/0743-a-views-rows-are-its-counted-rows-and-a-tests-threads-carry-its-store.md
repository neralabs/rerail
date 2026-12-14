# 0743: A view's rows are the rows its first rows count, and a test's threads carry its store

Status: decided (2026-11-29), by the user: "do all of these" and "never ignore red tests" (two tests red before
0742: `a_syntax_sources_column_bounds_hold_its_rows` and `aggregate_demand_keeps_the_candidates_a_whole_stratification_keeps`).
Built.

## What was there

1. **A view's walk gave a row for every node whatever its count.** `Viewed::each_row_projected` walked the
   document's nodes and never stopped at `n`, the rows the views' first rows give it. `end_point` has a row for each
   node only where its program reads it (`Making::end_point`: each node's end made among its positions). For a
   program that does not read it, its count is 0, yet a scan gave every node with `p` = -1 (`end_id`, no end made).
2. **`op` was counted for a program that does not read it.** Its rows' names (`ViewDoc::names`) are made only where
   the projection wants `op`, but the first rows counted `c[9]` rows always, so a scan read an empty names table.
3. **Three columns had no bounds before their rows were made** (`Source::col_bounds`): `doc`'s three, since `doc`
   became a tape row view (71c9df6fc9: `RowsView<DocRow>` gives none), and `text.s`.
4. **`in_parallel`'s threads were no test's.** The test harness gives a test its own store, copied from the template
   (`test_store::own`), on the test's thread, and a job carries it (`run_state::Carry`). `in_parallel` spawned
   unnamed threads with the test's object but not its run context, so their runs used the process's store
   ("a store asked for off a test's thread"). Every test process's unnamed threads shared that store, and waited on
   one another's leases. Alone, `aggregate_demand_keeps_…` lowered its 57 policies in 3.8 s. In the crate's run it
   timed out at 240 s, and `a_rule_files_tests_are_no_part_of_its_program` did too when it ran beside it.

## The decision

1. **A view's walk gives at most `n` rows**, the count its first rows hold.
2. **`op` is counted only where the projection wants it**, as `spread`, `end_point`, `field` and `next_sibling` are.
3. **A tape row view gives its columns' bounds by what they hold** (`TapeRows::col_kind`, over `Batch::bounds_of`):
   `doc.d` a key, `doc.path` and `doc.module` atoms. `text.s` is an atom (`Viewed::col_kind`).
4. **`in_parallel` enters the test's run context on each thread** (`Carry::here`, `enter`), so its runs use the
   test's store.

## Tests

`a_syntax_sources_column_bounds_hold_its_rows` passes. `aggregate_demand_keeps_…` passes in 1.1 s in the crate's
run (it timed out at 240 s), and tests-rr's whole run takes 19 s (252 s). Library tests of tests-lang, tests-corpus,
tests-rr, tests-logic and facts: 1014 of 1014 pass.
