# AD-014: mutual and non-linear recursion

Status: R10 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device, a mixed runner
and Metal.

## Why

R8 (AD-012) and R9 (AD-013) built Δfix for a component whose rules read their own head once. R10 lifts both limits: a
component of several heads that read each other (`q` reads `r`, `r` reads `q`), and a rule whose body reads the
component more than once (`q(x, z) :- q(x, y), q(y, z)`). Both were refused (`reads_own_past_source`, `WHY_FIX_TWICE`
for the second read). The operations' invariants (0686) hold: every decision below is a device word.

## Round chains by part

A round chain is a term whose source reads the component, not only its own head: `source == head ||
reaches(source, head)` (`chains::round_chain`, `ch_round_chain`). In a mutual pair, `r(x, z) :- q(x, y), f(y, z)` is a
round chain of the component whose rows `q` adds, and its rows reach `q` again through `q(x, z) :- r(x, y), e(y, z)`.

## A step on any derived relation joins

AD-013 made a step on its rule's own head a join even when fully bound, so its frame keeps the row id and its
derivation's level counts the row. A step on any relation a rule derives now joins the same way (`chains::derived`,
`ch_derived`): in a mutual pair, `r`'s rule reads `q`, a head of the same component, and a semi there would lose `q`'s
level.

## A step past a gone row joins the before state

The chains already give each step past a term's source (in key order) `SIDE_SIGNED`: a row added joins the after
state, a row gone the before state (0328 §3). A step before the source is `SIDE_KEPT`, rows live in both. A component's
own reads ignored the side and read its rows present. With a body that reads the component twice, two rows gone in one
removal round that derive a row together were then lost by no term: each term read the other row as absent. R10's grid
found it (seed 13: `s(3, 0, 3)` kept after every `h` row was removed). A `SIDE_SIGNED` step of a −1 tuple now reads
a component's kept row as present also when its map entry is a runs row of this round's source (`LO..N`) with diff
< 0 (`Env::present`'s `gone`, `wv_present`'s). The derivation is lost once, by the term whose source comes first. That
costs one map lookup a kept match, as the presence test already did.

## The run's pattern indexes

A non-linear rule's term past its source reads the component as it is in the round: the kept rows, and every row the
run has written. Three designs, by their cost against P1 (work bounded by the change and the rows it touches, times a
probe):

- **A scan** of the run's rows each probe: O(rows so far) a probe, so a run's work is quadratic in its rows. Rejected.
- **Per-round consolidated layers** (AD-004's chain), each indexed: O(rounds) a probe. Rejected.
- **An index written as the rows are written**: O(1 + matches) a probe, O(1) a row written. Built.

The index lives in the component's map block, after the map's entries:

- **Layout.** `MAP_CAP_AT` holds the map's capacity (the entries now start at `MAP_AT = BODY_AT + 8`). At
  `px_at(cap) = MAP_AT + 4·cap`: a count, then `PX_MAX` (8) entries of `PX_WORDS` (5) words, `[k, mask, nb,
  buckets_at, next_at]`, then each pattern's buckets (place + 1, 0 empty) and its next words (one per runs place).
- **Patterns.** Each step past a term's source that reads a levelled output of the group (not a change, a given or a
  filter) gives a pattern: the output `k` and the mask of its known columns. Each pattern is sized once. More than
  `PX_MAX` is refused (`WHY_FIX_PATTERNS`).
- **Size.** `nb` is twice the output's runs capacity, a power of two, at least 16. The head's scan sizes it with the
  map and zeroes the buckets.
- **Writes.** A row written to the runs is pushed on its bucket in each of its output's patterns: in `head` (a +1 the
  launch claims) and in `retract` (a coming row). On a device by an atomic exchange of the bucket's head; the old head
  becomes the row's next word. A row is never removed: its sign in the runs says whether it is read.
- **Reads.** A probe walks one bucket (`each_run_match`, `wv_run_walk`), each row checked against its key and that its
  runs sign is positive. A run row enters the frame as `place | RUN_ROW` (bit 31), and the frame's reads of value and
  level take the row from the runs.

The device's read of a run row masks the place with `TAG_MASK`, not `~RUN_ROW`. On the M5 the second form, with an id
loaded from memory, was folded into a wrong address and read zeros for that row's cells (decision 0540's kind of fault):
round 2 of the square case saw only rows it already knew and placed none.

## Refusals removed

`reads_own_past_source` and `WHY_FIX_TWICE` are gone. A component's refusals are now the runs' room and
`WHY_FIX_PATTERNS`.

## The ladder (AD-010)

- **Draws.** R10's grid draws mutual and twice-read programs; a mutual draw is drawn again until it is stratified.
- **Other support** (the ladder's R10 edit, `Kind::Support`): a live row `(a, b)` of `e` or `f` removed and a way round
  it, `(a, c)` and `(c, b)`, added in the same step. Grids from R10 on draw it (`draw::supported`).
- **Keyed.** A negation of an atom of `_` alone (whether a relation is empty) makes a program not keyed: the doubled
  state's copy answers it too (R10's grid, seed 40).
- **Named programs.** `R10_PROGRAMS` (the mutual pair and the square closure) run as named tests on the twins and in the
  device ladder.

## C8's k at R10

In a sweep of 64 seeds a grid: R7 1.67 for each atom at most (15 of 64 compared), R8 2.25 (35), R9 3.50 (34),
R10 2.60 (32), within the 6 recorded.

## Checked

- `r10_mutual_recursion`, `r10_non_linear_recursion`, `r10_other_support` (a row gone for now, back at a higher level,
  then its own again), `r10_a_row_back_at_its_old_level` (gone for now and back at its old level in one step: its change
  cancels at commit) and R10's grid (16 seeds; 64 by hand), with R7–R9's tests and grids, on the CPU's twins.
- Every UKL version against its twin on the CPU's vector device and Metal, with new cases: the square closure's head in
  rounds 1 and 2, its gate, seed and join; the mutual pair's join and head; and the square closure's removal round,
  join and head, where two rows gone together lose a third (with the before-state read turned off, its join differs).
  The map's facts compare each pattern's words and each bucket's places.
- The device ladder with rung 10, on the CPU's vector device, a mixed runner and Metal.

The design's divergences are on their own page: *Δfix R10: As Built*.
