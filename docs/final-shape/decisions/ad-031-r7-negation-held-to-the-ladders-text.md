# AD-031: R7, negation, held to the ladder's text

Status: built (2026-12-04) on the CPU's twins, the CPU's vector device and Metal. Rung R7 of the *Delta Join Ladder*.
Negation was built at J4 (7b9280cbdd) on the CPU only; this record holds it to the rung's text and runs it on Metal.

## The rung

- **Feature:** a negated atom on a key and on `_`, against a constant, against the head's own body relation, and over a
  lower stratum's head.
- **Cases:** D3's flips both ways; a negation's kept side (no match before or after); a negation whose relation is
  derived in the stratum below and changes in the same step.
- **Checkers:** all. Edits add *flip*.

## The flip edit

`draw::Kind::Flip`, drawn where a rung has negation (R7, R9 and later). Following the ladder's edit table, "a negated
key's match comes in one step and goes in the next; a key labelled anew; a key's last match gone": a row of `e` or `f`
is taken as the key of another input (the other pair input the whole row, `g` its first column). The flip has three
forms:

- **comes:** a key that input lacks is added;
- **goes:** a matched key is taken, its last match;
- **anew:** a value no input holds, as a row of `e` or `f` and its key, added in one step.

The drawn form is tried first, then the others, so a step is empty only where no form can flip. (Without that, 58 of
224 flip steps were empty: no free value or no key lacking.) A flip drawn after a flip, or `Undo`, makes a match come
in one step and go in the next.

## Named cases

- `r7_a_negations_flips_both_ways`: `p(x) :- e(x, _), !f(x, _)`. `f(1, _)`'s match comes; one of its two matches
  goes (no flip); its last goes (`p(1)` back); then `f(2, 1)` comes on the other key.
- `r7_a_negations_kept_side`: `q(x, y) :- e(x, y), !f(x, y)`. `e`'s changes probe `f`'s kept rows: `(3, 5)` meets none
  and `(3, 4)` meets `f(3, 4)`. `f`'s change `(9, 9)` meets no row of `e`.
- `r7_a_negation_of_a_lower_strata_head_that_changes_in_the_same_step`: `q(x, y) :- f(x, y), !p(x)` over
  `p(x) :- e(x, _)`. `p` moves from 1 to 2; then `p(1)` comes back in the step that adds `f(1, 6)`.
- `r7_flips_make_and_take_matches`: over chains of flips alone, at least 80% of steps change a key another input holds.

## C8's k

The named cases' k: 4.33 and 4.00 over two atoms, and 4.75 over three. The grid at 64 seeds compared 37 cases, with k
at most 4.20 an atom (seed 20). By longest body: 1: 1.00, 2: 1.62, 3: 2.07, 4: 1.75, 5: 4.20, 6: 3.00, 7: 1.92. All
under `K_PER_ATOM` 6.5.

## Tests

- The named cases and `ladder::tests::r7_grid` (16 seeds; 64 run once).
- `r7_holds_on_the_device_or_mixed` (C10 at R7): on the CPU's vector device and on Metal (M5).
- R7 adds no operation, so C9 is unchanged.
- The engine library's whole suite green (215): every later rung's grid with negation draws flips.
