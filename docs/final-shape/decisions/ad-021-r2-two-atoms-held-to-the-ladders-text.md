# AD-021: R2, two atoms, held to the ladder's text

Status: built (2026-12-03) on the CPU's twins, the CPU's vector device and Metal.

## What R2 asks

The *Delta Join Ladder*'s R2:

- **Feature:** a join on one key, on two keys and with no key (a cross product); a set head keeping every variable
  against a counted head.
- **Cases:**
  - both sides changed in one step, the tuple counted once;
  - a set head's row lost and found again in the same step (the gain rule);
  - a cross product's change.
- **Checkers:** all of R1's. The edits add both sides.

The generator already drew R2's features, both sides included (`draw::kinds`, AD-020), and its grid passed under
R1's checkers. Two of R2's named cases, and a version check for the cross product, were missing.

## The named cases

- `r2_both_sides_changed_in_one_step_count_each_tuple_once`: `q(x, z) :- e(x, y), f(y, z)` (counted) beside
  `s(x, y, z)` over the same join (a set head). The case covers:
  - a tuple whose two rows both come in one step is one derivation (`q(4, 6)` count 1, `q(1, 3)`'s second);
  - both of a tuple's rows gone in one step take it once;
  - a rewrite of both sides.
- `r2_a_cross_products_change`: `s(x, y, z) :- e(x, y), g(z)` (a set head) and `p(x) :- g(x), f(_, _)` (counted, each
  of `f`'s rows a derivation). The steps change one side, the other, both, and then one side to ∅.

## The gain rule goes to R5

0328's gain rule keeps a removal candidate that is also a gain in the same step, with no recheck. That needs a set
head row with two derivations. A set head whose rule keeps every variable has one derivation a row, since its body's
rows are fixed by the head row. Since AD-020, a `_` projects too, so a head row with two derivations is either
counted, or it is a union's: R5. The case is R5's, beside its "a set head's recheck finds the other rule". The ladder
page says so.

## C9: the cross product's version

A probe with no key walks every row of a layer (`trace.h`'s `probe_open`, `probe_bound`). No fixture reached it. The
fixture `two_rules` now has `pairs(x, y, t) :- edge(x, 2), label(y, t)`: a join with no key, a set head. A wave's
group holds `OUTS` (8) runs, so it is a set head, which needs no counts run.

## C10

`r2_holds_on_the_device_or_mixed`: R2's grid at four seeds, on the device and a mixed runner. It shares its body with
R1's (`rung_on_the_device_or_mixed`).

## C8's k at R2

At 200 seeds every case holds every checker. C8 compares 176 of the 200. The largest k is 4.00 an atom (seed 175),
within `K_PER_ATOM` (6.0).

## Checked by

- `ladder::tests::r2_*` (named cases 1.2 s with the grid), the grid at 200 seeds in 20 s.
- On the CPU's vector device and on Metal: `every_ukl_version_checks_against_its_twin` and
  `r2_holds_on_the_device_or_mixed`.
