# 0741: A relation's keys are checked in a slice where its rows are written, and a key that held is kept with its rows

Status: built (2026-11-30). Amends 0361 step 6 (keys checked where rows are written) and the device-bound probe's
one-row measure (`Csr::at_most_one`, 66b1b2a1d7).

## Intro

A probe of a relation whose key names at most one row is a lookup: its one row, no loop. For a derived input the
engine measured that by building the relation's index in its block and reading its buckets. On the W head (idc_0677,
all, M3, CPU) the fork pass's `pn_dl_path_module` (`docof(f, d)` and `dl_path_module(d, m)`, one row a node) had its
index built once in every chunk for this alone: 1,096 profile samples, about 4–6 G instructions of 651 G.

Its key was known. The layouts analysis (decision 0361) proves `pn_dl_path_module` `Key([0])` from `docof`'s and
`dl_doc`'s keys. But the planner's shapes, which give a stratum its `key` lines, were made from the program before
the planner's passes, so the relations those passes make (`pn_…`) had none.

## Decision

1. **The shapes are the run's version's.** After the passes, the model's shapes are made from the version the run
   reads, so a pass's relation has the keys its rules prove, checked where its stratum writes it.
2. **A key that held is kept with the rows.** When a stratum's relation is closed (`InRel::moved`), each key checked
   over every row it wrote, none skipped (rows a GPU placed are not checked, `KeyCheck::upto`), is noted in its block
   (`Held::keys_held`, `InBlock::note_key_held`) with the rows it held over. `Csr::at_most_one` reads it first
   (`InBlock::key_held`): a key among the probe's columns, over the same rows, makes it a lookup with nothing built.
   A key a row broke is noted nowhere, and the probe is measured as before.
3. **The check is a cheap one for a gross failure.** Checking every row was a hash map over the whole relation, as
   dear as the index it saved (`check_key` 72 → 814 samples, the W head 656 G). Now every row of the first 4,096 is
   checked, and past them only the rows whose key hashes into one 64th of the hashes (top bits), every row of such a
   key: a key broken in many values is found; one value of two rows, one time in 64. A row outside the slice costs a
   read of its key in place (`Rows::range_reader`) and a hash. `RERAIL_KEY_CHECK=full` checks every row as before;
   `RERAIL_KEY_CHECK=off` checks none and takes each key as held.

The user chose the checked form over taking a proved key without any check (2026-11-30): a key inferred from a
declared key of an input, which nothing checks, or from rows a GPU wrote, would otherwise be trusted unseen.

## Measured

W head, M3, idc_0677 on all, CPU, findings' rows the same in every run:

| | W head | index builds to measure (`keys_one`, `own_index`) | key checks | the device's own index |
|---|---|---|---|---|
| before (4e76f9a35e) | 651 G | 1,096 | 72 | 267 |
| key kept, every row checked | 656 G | 326 | 814 | 389 |
| key kept, the slice (this) | 644 G | 335 | 96 | 384 |

## Tests

- `key_tests::a_key_checked_where_its_rows_were_written_makes_its_probes_lookups`: a checked key noted and read, a
  broken one not.
- `key_tests::a_key_broken_in_many_values_is_found_past_the_first_rows`: a hundredth of 100,000 keys twice is found.
- The three earlier key tests (small relations, checked whole), and the device lookup parity tests.
