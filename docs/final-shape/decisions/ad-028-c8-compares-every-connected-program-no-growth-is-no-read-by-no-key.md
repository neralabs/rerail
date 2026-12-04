# AD-028: C8 compares every connected program; no growth is no read by no key, and k is 6.5

Status: built (2026-12-04) on the CPU's twins, the CPU's vector device and Metal. P9 of the *Priced Chain Orders* page
(PZ5NZ9G72mFKWy7RzNRh2w), its second part: `Program::keyed` by connectivity. The user chose k 6.5 (2026-12-04).

## Keyed by connectivity

`Program::keyed` (`ladder::spec`) says where C8 compares a program's work over a doubled state. It walked each term's
atoms in body order, and a body whose next atom shared no bound variable was not keyed, even where the planner reaches
it by a key in another order. It now takes the closure: from a term's change, any atom with a constant or a bound
variable joins next, whatever its place. `p(x) :- a(x), c(y), b(x, y)` is keyed (from `a`: `b` by `x`, then `c` by
`y`); `p(x) :- a(x), c(y), b(x, z)` is not (`c` shares no variable). The head-constant and negated-`_` exclusions stay.

C8 then compared many more programs, and five cases broke.

## A relation no run binds is empty

R7's seed 4: every line of `s(12, v0, v0) :- h(_, v0, v1), p(v2), e(v2, v0), ..., !r(5, _), !e(v2, v1)` was
`PLANNED_UNPRICED`, and ran in key order. There, `h`'s term reads all of `p` before anything binds `v2`, and `p`
doubles at 2N. `r` is never edited or derived, so the run binds no entry for it. The wave reads such a relation as empty
(`wave::rel_find`'s callers), but the planner refused to price a step with no entry. It now prices it as empty
(`Line::head`, the UKL's `po_price`): no rows. A view is still not priced.

## No growth: no read by no key

C8 compared the edits' summed work at N and 2N, and broke R4's seed 2 (276 at 2N against 267) and R10's seed 14 (626
against 624). Neither reads a row of the copy:

- R10: the recheck from `r(v3, v5)` probed `f` by `v3` and tested `e` at N; at 2N it probed `e` by `v5` and tested `f`
  (an estimate dividing by `e`'s distinct values, which the copy doubles). Both are AD-025 groups, and each binding is
  proposed by the side with fewer matches. When the member proposes, the join's probe by its whole key, for the frame's
  row, counts its one row walked: one row a binding, four in all.
- R4: a line planned one edit later at 2N (an edit grows a relation by a smaller fraction there), so its step 3 walked
  `e`'s four matches where N's planned order had probed `f` first and found none.

The ladder's C8 says "the same edit over the doubled state costs the same". That stood in for P1, cost follows the
deltas, before plans were priced. A priced plan follows the state's statistics, which the copy dilutes even after an
edit, so it can take a different keyed order at 2N. Equal cost to the row cannot hold.

P1's guarantee is checked exactly instead:

- **What growth is.** The copy's values are 1000 past every value of the base, its edits and the program's constants.
  A keyed program writes no head constant a body reads. So a probe by any key never reaches a copy row. Only a read of
  a state by no key does: a step that binds no column and walks its whole side.
- **Counted in the operations.** The wave counts those rows: `wave::CD_SCANNED_AT`, a u64 in the candidates' header
  beside the run's work, zeroed at the first seed. Each frame operator's write adds the rows of a step that `scans` (a
  source or join of a trace's state, not the change, no column bound or constant; the UKL's `wv_scans`). The host's one
  read of the header takes it (`dir.words::<8>`), and `contract::Work` carries it as the excess `SCANNED`.
- **The check** (`check::guarantees`). Where C8 compares (keyed, the oracle's change the same at N and 2N), no edit at
  2N reads a row by no key. The sizes' totals are no longer compared.

## k is 6.5

The five-atom path `q(x, y) :- e(x, a), e(a, b), e(b, c), e(c, d), f(d, y)` (R4's named case) is now keyed and
compared. Its edit `+e(6, 1)` derives nothing (measure 1) and costs 32: k 6.4 an atom, past 6. About 27 is the dead end
1→2→3→{3, 4} that every order walks before `f` fails. The rest is a tie between `e(c = 1, d)` and `e(a, b = 6)`,
priced alike; the first has a row, the second none. R6's seed 6 needs 6.2 (99 over 16).

A per-binding pick (each join step counting every later join whose key is bound, the fewest walked) was measured
first, with a temporary counter. The count probes cancel the rows saved: R6 saves 5 rows for 12 probes, 3 for 2 with
only joins of 2 matches or more counting; the five-atom case saves nothing at that threshold, and 1 row for 4 probes
below it. It was not built.

Neither program is q-hierarchical. Constant work an update is possible for exactly those queries (Berkholz, Keppeler
and Schweikardt, PODS 2017; for the rest, not under the OMv conjecture, proved for queries without self-joins). So no
fixed k holds for every connected program, and k stays a recorded number. The user raised `K_PER_ATOM` to 6.5.

## Metal: a saturating multiply without a division

The planner's kernels had not run on Metal since P3 (AD-024 to AD-027 ran the CPU's vector device). On this M5 the
back end (AGXMetalG17X) crashed making `plan_order_order`'s and `plan_lines_fold`'s pipelines
("XPC_ERROR_CONNECTION_INTERRUPTED ... after multiple retries"). Each kernel's pipeline was made alone from the
module's Metal (`ukl-metal apple10`, `tmp/metal-pipes.swift`), with `pl_fold` cut part by part. The trigger was
`sk_sat_mul` (`<ukl/delta/sketch.h>`) of two run-time operands: its overflow test `b > MAX / a`. A plain 64-bit
division of the same values compiled. `sk_sat_mul` now multiplies by 32-bit halves: both high halves set saturate, the
middle term (one product, the other high half being 0) past 32 bits saturates, then the low product plus the middle
shifted, saturating on a carry. It is the exact saturating product, as the twins' `saturating_mul`, so no answer
changes. Both pipelines compile (2.1 s and 0.9 s).

## Tests

- `ladder::tests::keyed_programs_reach_every_atom_by_a_key`: the closure's two new cases.
- `ladder::tests::c8_counts_a_read_by_no_key_as_growth`: `q(x, y) :- g(x), g(y)` with `g(4)` added reads `g` whole by
  no key, its copy too at 2N, and C8 compares it as broken.
- `ukl::tests::a_join_by_no_key_counts_its_rows`: the wave's join of `g` by no key counts 9 rows (the signed side's 5,
  the kept side's 4); the changes' own rows are not counted.
- C9: `wave_join_cross`, the join's launch over that case, its UKL version against its twin (the header's new word
  among the candidates' facts).
- `ladder::tests::r4_a_five_atom_body`: compared now, k 6.4.
- Green on the CPU's twins: the engine library's whole suite (210), every grid R1 to R12 with every connected program
  compared. Green on the CPU's vector device and on Metal (M5): C9 (`every_ukl_version_checks_against_its_twin`), C10
  (`every_order_gives_the_same_answers_on_the_device_or_mixed`), R1 to R4, the whole ladder, P7's and P8's cases.
