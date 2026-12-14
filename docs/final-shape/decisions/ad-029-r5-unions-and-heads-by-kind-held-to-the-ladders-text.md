# AD-029: R5, unions and heads by kind, held to the ladder's text

Status: built (2026-12-04) on the CPU's twins, the CPU's vector device and Metal. Rung R5 of the *Delta Join Ladder*.
Paused at AD-023 for the *Priced Chain Orders* (AD-024 to AD-028), and resumed over the planned chains.

## The rung

- **Feature:** several rules of one head. A head is counted when any of its rules projects; otherwise it is a set head,
  rechecked (§A, 0328). Built at J3 (AD-008).
- **Cases:** a row derived by two rules, one lost: its count drops by one and the row stays. A set head's recheck
  finds the other rule.
- **Checkers:** all. Edits add *two derivations*.

## Two derivations: an edit kind

`draw::Kind::Twice`, drawn after a chain's first step where the program has unions (`Features::unions`), at R5 and in
every later rung with unions. It removes a live row of one pair input that has a second derivation: the other pair
input holds it too (two rules of a union), or another row of the same input shares its first column (two derivations
of a projection). Where no row has one, it adds a live row of one input to the other input, which gives a later step
a second derivation to lose.

## Named cases

- `r5_a_row_derived_by_two_rules_one_lost`: `p` counted, one rule projecting (`e(x, _)`) and one not (`g(x)`). A
  derivation is lost from each rule in turn, and one moves across the rules in one step. Every count is checked.
- `r5_a_set_heads_recheck_finds_the_other_rule`: `q` a set head of two rules that keep every variable. A row lost
  from one rule is rechecked and kept by the other; lost from both, it goes.
- `r5_a_set_heads_row_lost_and_found_in_one_step`: 0328's gain rule (a candidate that is also a gain is kept, with no
  recheck). A derivation moves from one rule to the other, then both rows swap rules at once.

## C8's k

The named cases' k is 4.50, 6.50 and 4.67 over two atoms each: at most 3.25 an atom. The grid at 64 seeds compared 53
cases, with k at most 4.00 an atom (seed 2, one atom). By longest body: 1: 4.00, 2: 2.50, 3: 2.00, 4: 2.38, 5: 2.00.
All under `K_PER_ATOM` 6.5 (AD-028).

## Tests

- The three named cases and `ladder::tests::r5_grid` (16 seeds; 64 run once).
- `r5_holds_on_the_device_or_mixed` (C10 at R5): on the CPU's vector device and on Metal (M5).
- R5 adds no operation, so C9 is unchanged (green on both devices at 8e3d899da5).
- The engine library's whole suite green (210): every later rung's grid draws the new edit where it has unions.
