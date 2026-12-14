# AD-015: recursion among strata

Status: R11 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device, a mixed runner
and Metal.

## Why

R11 puts a recursive part among strata: below it a stratum it negates, above it heads that read it counted or negated.
And a program whose recursion runs through a negation is refused by name. Before R11 the ladder's staging refused
such a program itself, before lowering; the engine had no refusal of its own.

## Recursion through negation, refused by the lowering

`chains`' `finish` refuses each rule that negates a relation of its own recursive part: a negated trace step whose
relation is the rule's head or reaches it (`negates_own`, `ch_negates_own`; `reaches` as R10's round chains use it).
The code is `WHY_NEG_RECURSIVE` (9): "a negation of its own recursive part (recursion through negation: not
stratified)". The rules are marked first (`ITEM_NEG` in the item's flags word), then each mark becomes its refusal, so
every such rule is counted and the first by module and rule is named, whichever order they were found in. The marks
are made after the flags passes, when the item's third word holds flags (before them it holds the step counts). The
executor still never stratifies: strata are files (`k_order`), and a program the files cannot order is refused.

The ladder's `staged` no longer refuses: it lowers, and the lowering's refusal is its error.

## Nothing else changed in the engine

A part over a negated lower stratum reads that stratum's after state in every pass. The negation is an input to the
part's wave, and its change is a first-pass term like any input's. A head above a levelled relation reads the part's
output change: a counted head (`r(x, x) :- q(x, _)`) counts its derivations over `q`'s set rows; a negation (`!q(y, x)`)
reads `q`'s before and after states. R6–R10 built each of these. R11's tests and grid found nothing to fix.

## The ladder (AD-010)

- **Draws** (`Features::among`, R11 on). The part's head has an output below it and one above. The lower head gets a
  rule, and the part's recursive rule negates it. The head above gets a rule that reads the part either negated or
  whole with its columns projected away (counted).
- **`R11_PROGRAM`**: `p` from `g`; `q` a closure over `e` that negates `p` in both rules; `r` counted over `q`; `s`
  negating `q`. It runs as a named test and in the device ladder.

## C8's k at R11

In a sweep of 64 seeds: R11 2.71 for each atom at most (32 of 64 compared), within the 6 recorded.

## Checked

- `r11_an_edit_below_flips_a_negation` (`g(2)` added: every `q` row into or through 2 goes; removed: they come back),
  `r11_recursion_through_negation_is_refused` (a rule negating its own head; a rule negating a head whose rule reads
  its own), `r8_refusals_are_named` (its message now the lowering's), R11's grid (16 seeds; 64 by hand), on the CPU's
  twins; the chains' tests.
- Every UKL version against its twin on the CPU's vector device and Metal, with a new chains case: the two refused
  rules beside a negation of a lower stratum that is not refused.
- The device ladder with rung 11 and `R11_PROGRAM`, on the CPU's vector device, a mixed runner and Metal.

The agreed rung is built as written; there is no divergences page for R11.
