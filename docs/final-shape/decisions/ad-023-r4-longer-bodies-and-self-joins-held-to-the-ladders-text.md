# AD-023: R4, longer bodies and self-joins, held to the ladder's text

Status: built (2026-12-03) on the CPU's twins, the CPU's vector device and Metal.

## What R4 asks

The *Delta Join Ladder*'s R4:

- **Feature:** longer chains in key order; one relation read twice or three times in a body.
- **Cases:**
  - a self-join whose relation changes (a term for each occurrence; the kept form between them);
  - a body whose term order differs from its key order.
- **Checkers:** all. The edits add *self*. C8's k is recorded for each body length.

The generator drew bodies of up to four atoms, self-joins included, and its grid passed. Missing were R4's named
cases, the *self* edit, the k for each body length, and a body of five atoms.

## The draws

- **The *self* edit** (`Kind::SelfJoin`, drawn from R4): rows of one pair input that join one another in one step
  (`a → b`, `b → c`, a loop `c → c`), and a live row of it gone. The chains are drawn apart from the program, so a
  body that reads that input twice meets the step's change on both of its reads (Δe ⋈ Δe).
- **Body length:** §2 caps a generated body at 4 atoms, while R4 says "three to five". Five-atom bodies in the
  generator took R11's grid from 6.9 s to 76 s, past §6's "a few seconds", because its recursive programs derive many
  rows. So the generator keeps §2's 4. A five-atom body is a named case, and C8 records k for it there.
- **k for each body length:** the grid prints the largest k an atom by its programs' longest body
  (`Program::longest`).

## The named cases

- `r4_a_self_join_whose_relation_changes`: `e` read twice (a counted head) and three times (a triangle, a set head).
  A loop added meets itself on both reads, one derivation. A rewrite moves the loop, and the triangle's rows come and
  go with one of its edges.
- `r4_a_body_whose_term_order_differs_from_its_key_order`: `r(x, w) :- e(x, y), h(x, y, w), f(x, w)`, all three
  changed in one step. The middle term starts from `h`, reads `e` before it in key order (the rows kept) and `f`
  after it (its sign's side). A derivation swapped in one step keeps its count.
- `r4_five_atoms_round_one_key`: five atoms around `x`, so every term is keyed from whichever atom it starts.
- `r4_a_five_atom_body`: a walk of four `e` edges into `f`, each count a number of walks (up to 3).
  - C8 cannot compare it. A term from a later atom reaches `e(x, a)` with nothing bound, since its chain runs in key
    order (`Program::keyed`), so it reads `e` whole. That is what R4's "chains in key order" gives.

`named_case` prints C8's k. The k an atom is 1.75 for the self-join, 2.00 for the term order, and 0.93 at five atoms.

## The engine: a capped probe's delta reads by its key and its cap

The *self* edits broke C8 on R9's closure (`r9_a_closure_keeps_every_invariant`, seed 0, edit 5): at 2N, one more row
walked, and one more tuple through each later frame operator.

- **The cause:**
  - Edit 1's layer of the closure's trace was folded at N and still a delta at 2N. The fold schedule follows the
    trace's size, as a log-structured store's does.
  - A removal round's check probes the closure capped below its level (0364; `State::matching_below`). A folded layer
    is ordered by its key then its level, so its probe never gives a row past the cap.
  - A delta has only a key bucket on its first column. Its row of the key past the cap was walked and given, then
    `present` dropped it. The count phase's bound (`matching_bound_below`) had counted it too, which reserved a frame
    place that `write` left a hole. Every later operator then took the hole as an item.
- **The fix:** a row at or past the cap is none of the probe's key, which is how a layer that narrows the cap treats
  it.
  - In a key bucket it is read alone, as the bucket's other keys are. In a scan it is walked, as before.
  - The bound counts a delta's rows of the key under the cap only, on the row its key compare reads.
  - The twin is `ProbeIter`'s hit and `matching_bound_below`'s delta bucket. The device is `probe_past` in
    `trace.h`'s `probe_next` and `probe_bound`.

## Fixed in R1's work (AD-020)

- `wave::tests`' `two_rules_op` binds `starts`' counts. `starts(x) :- edge(x, _)` is counted since AD-020, and its
  three tests (two rules keeping the laws, work as the edits, scratch blocks kept) had been refused since R1's commit.
  R1 ran `wave_tests::`, a filter that matches no test (the module is `wave::tests`).
- `layout.h` is written by its generator (`RERAIL_WRITE_LAYOUT=1`, `ukl::tests::the_layout_header_is_the_twins`), not by
  hand. `SET_WIDTH_AT` sits where `layout_h` puts it.

## C9 and C10

- **C9:** the probe's change is in every version that probes a trace, and each is checked against its twin
  (`every_ukl_version_checks_against_its_twin`) on the CPU's vector device and Metal.
- **C10:** `r4_holds_on_the_device_or_mixed`.

## C8's k at R4

At 200 seeds every case holds every checker. C8 compares 131 of the 200. The largest k an atom is 4.00, within
`K_PER_ATOM` (6.0). By the longest body:

| Longest body | Largest k an atom | Seed |
|---|---|---|
| 1 | 4.00 | 160 |
| 2 | 3.00 | 80 |
| 3 | 3.50 | 38 |
| 4 | 4.00 | 153 |
| 5 | 1.50 | 53 |

A body of 5 here is 4 atoms and a test. The named five-atom case gives 0.93.

## Checked by

- `ladder::tests` (every rung's grid and named cases, 11 s), the R4 grid at 200 seeds (11 s), and all of
  `rerail-delta-exec`'s library tests.
- On the CPU's vector device: `every_ukl_version_checks_against_its_twin`, `the_ladder_holds_on_the_device_or_mixed`,
  and `r1`–`r4_holds_on_the_device_or_mixed`.
- On Metal: the version check, the ladder, `r4_holds_on_the_device_or_mixed` and
  `the_laws_hold_on_the_device_or_mixed`.
