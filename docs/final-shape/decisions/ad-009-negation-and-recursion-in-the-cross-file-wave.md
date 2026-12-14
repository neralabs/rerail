# AD-009: negation and recursion in the cross-file wave

Status: J4 in progress (2026-12-02). Negation's change term is built and checked on the CPU device. Δfix (recursion,
by levels) follows.

## Why

The "Join Phase Build" page's J4: a negated step's change is a term of its own (D3), and a recursive component runs
round by round to a fixpoint (Δfix), its rows kept with their levels (0364). The Rebuild Plan's §10, step 2 checks
both: an anti-join whose matches come and go, and a transitive closure through edits.

## Negation's change term (D3)

A negated step `!r(k…)` is a factor N(k), "no row of `r` matches key k". In the kept form (0678 step 5, AD-008) its
three sides are:

- **its change**: the keys whose match flipped. A key whose match went ("none after" and not "none before") is +1, a
  key whose match came is −1: N's factor is "none after" minus "none before".
- **its kept side**: no match in the before state and none in the after state (not "no kept match": a key matched in
  one state only is no kept N).
- **its signed side**: no match in the state of the tuple's sign, as a positive step's.

The negated term's source walks `r`'s change. A changed row stands for its key when the key flipped (for a row added,
no row of the key in the before state; for a row gone, none in the after state) and it is the key's lowest row in its
own state. Each key whose match came has only rows added, and each whose match went only rows gone, so each flip is
one tuple: two probes a changed row, as P1 allows. The tuple's frame column is that row's id, so a column the source
binds is read in the row's own state, the one opposite its sign.

J3's refusal of a negation's term (`WHY_NEG_TERM`) is retired; its number stays so the others keep theirs.

## Checked

- Two rules with negations (`negations_whose_matches_come_and_go_keep_the_laws`): `lone(x, y) :- edge(x, y),
  !label(y, _)` (a set head, its negation a `_`) and `bare(x) :- edge(x, y), !label(y, 3), !edge(y, x)` (counted, a
  constant in a negation, `edge` negated against itself so a term reads a negation on the kept side), over random
  chains of edits, four seeds, the cache dropped at two steps: every law, and the cold rows and counts the rules'.
- Each operator's UKL version against its twin on the CPU device (`every_ukl_version_checks_against_its_twin`), with
  a delta of the two rules: a label's key gone whole, a key labelled anew, a reverse edge come and one gone; `source`
  (the negated terms' sources), `semi` (their negations), `head` and `retract`.
