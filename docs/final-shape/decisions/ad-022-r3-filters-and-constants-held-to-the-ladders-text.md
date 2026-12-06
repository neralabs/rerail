# AD-022: R3, filters and constants, held to the ladder's text

Status: built (2026-12-03) on the CPU's twins, the CPU's vector device and Metal.

## What R3 asks

The *Delta Join Ladder*'s R3:

- **Feature:** comparisons between variables and constants; a fully bound atom as a test (a semi-join); arithmetic in
  a comparison where the chains have it.
- **Cases:** a filter that a rewrite flips; a fully bound atom whose row comes and goes.
- **Checkers:** all of R2's.

The generator already drew R3's comparisons (variable against variable or constant, every operator) and fully bound
atoms, and its grid passed under the new checkers. Its named cases were missing.

The chains have no arithmetic: a term is a variable, a number, a symbol or `_` (`chains::TAG_*`). So R3 has none to
hold.

## The named cases

- `r3_a_filter_that_a_rewrite_flips`: `x < y` (a set head) and `y != 3` (a counted head). The steps are rewrites on a
  row's key: one turns a pass into a fail, one turns a fail into a pass, and one does both on two keys.
- `r3_a_fully_bound_atoms_row_comes_and_goes`: `f(y, x)` bound by `e`, and `g(3)`, a constant's row, under every row
  of `e`. The test's row comes, goes on one key and comes on another, and comes again in the step that takes a row of
  the other side.

## C9 and C10

- **C9:** the filter's and the semi-join's versions are checked against their twins on the `two_rules` fixture
  (`wave_filter_two`, `wave_semi_two`).
- **C10:** `r3_holds_on_the_device_or_mixed`.

## C8's k at R3

At 200 seeds every case holds every checker. C8 compares 162 of the 200. The largest k is 3.75 an atom (seed 19),
within `K_PER_ATOM` (6.0).

## Checked by

- `ladder::tests::r3_*` (1.1 s with the grid); the grid at 200 seeds in 12 s.
- On the CPU's vector device and on Metal: `r3_holds_on_the_device_or_mixed`.
