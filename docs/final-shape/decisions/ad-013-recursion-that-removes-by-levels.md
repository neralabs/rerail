# AD-013: recursion that removes, by levels

Status: R9 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device, a mixed runner
and Metal.

## Why

A recursion whose edits remove rows needs 0364's removal by levels: a recheck alone keeps a cycle's rows after their
support goes (the ring). The *Δfix by Levels* page (revision 3) gives the design: removal, candidates decided a level
at a time, lowest first; then adds, round by round, each row levelled by the derivation that made it. R8 (AD-012) built
the adds; R9 builds the removal in front of them. The operations' invariants (0686) hold: every decision below is a
device word, and the host still reads one word a batch of rounds.

## Δfix's phases

Three words in the candidates' header: the phase (`CD_PHASE_AT`: `PH_REMOVE`, `PH_READD`, `PH_ADDS`), the level the
removal decides (`CD_LEVEL_AT`, `L`), and the lowest pending level as the gate's reduction finds it (`CD_LOWEST_AT`,
`LEVEL_TOP − level`, the highest; 0: none). A delta starts in the removal, a cold run in the adds.

- **The first pass** (round 1) is the delta's terms. A chain that ends at the component's set head takes an input
  change's −1 tuples only: its +1 wait for the adds' first round, since a row added while the removal runs would hide
  a row gone for now that it derives. Any other chain takes both signs, in the first pass only (`Fix::wants`). The
  round chains (below) are not seeded in round 1: their source, the run's rows, is still empty.
- **A round** is: the gate at the round's start (`MODE_LEVEL`); the check; `retract`, settling the check's candidates
  (`MODE_LEVEL`); the gate at the terms' start (`MODE_TERMS`); the terms.
  - The gate at a round's start stops the rounds when a runs block is past its room. In the removal it takes the
    lowest pending level into `L`, or with none pending moves to `PH_READD`. In `PH_READD` or `PH_ADDS` it moves to
    `PH_ADDS`, and a round whose terms wrote nothing is the fixpoint.
  - The check runs the recheck chains of the round's candidates. In the removal: those pending at `L`, the
    component's reads capped at levels below `L`. In `PH_READD`: the rows gone for now, uncapped.
  - `retract` settles them. A pending candidate a check derived is kept, else going (−1 at its kept level). A row gone
    for now that a check derived is coming (+1 at the level its check gave).
  - The terms of a round past the first read the component's change alone: the round chains over its rows `LO..N`.
    `PH_READD`'s terms also read the inputs' +1 tuples held back from the first pass.
- **Candidates** are 8 words (`CW_*`): relation, row, derived, place, level, state. A component's −1 head row becomes a
  candidate (`CS_PENDING`, with its kept level) when the before state holds it and its key is not yet known. A check's
  end writes `derived` as the highest `LEVEL_TOP − level` among its derivations, by an atomic max on a device. The
  states move `PENDING → KEPT | GOING → GONE` and `GONE → COMING → READDED`.

## The component's map

R8's map held the rows a round wrote. It now holds every key the run knows:

- **Entries.** An entry is a row of the runs (`k << 28 | place + 1`: added, gone for now or levelled again, the key's
  latest) or a candidate (`MAP_CAND | k << 28 | cand + 1`). A key's entry is replaced as its row moves on.
- **Size.** Twice the keys it can hold: the runs' capacities and the kept rows.
- **What a run reads.** A component's kept row is read where present: its key has no entry, or a candidate's. In a
  removal check it must also be below `L`. A row gone for now is read only as a round's source.
- **Claims.** A −1 is a candidate when the before state holds it and its key has no entry. A +1 is written when there
  is no entry and the before state does not hold it, or when its entry is a runs row with diff < 0 (gone for now,
  derived again).
- **On a device**, a key is set once a launch (the head's claim). A key the map held at the launch's start is found
  where it lies and replaced: the slots before it on its probe were full then, so only keys known at the start are
  compared. A new key takes the first empty slot by compare-and-swap and passes every full slot uncompared. Entries
  written in the launch are never read in it.

## The pick list

The check seeds its candidates from a pick list (`pick`, a scratch block: a count, then candidate places), not every
candidate times every recheck chain each round. The gate's third phase, `pick`, appends each candidate the pass
checks, by an atomic count on a device. The gate's first phase, `lowest`, is the reduction for `L`. 0328's recheck in a
run of rounds picks too (the candidates outside the component), so its seeds follow the edit as well.

## What chains changed

- **The round chains** are the terms whose source reads their head's own relation. `finish` lists them first among
  the terms and counts them in `CH_ROUNDS_AT`. A round past the first, outside `PH_READD`, seeds them alone.
- **A step on its rule's own head always joins**, bound or not. A fully bound step would otherwise be a semi, which
  keeps no row id, and the derivation's level would miss the row it read (found by R9's grid: `q(2, 4)` written at
  level 1).
- **The chain block's facts** now compare the cross-file lists in order and `CH_ROUNDS_AT`. They compared neither,
  and the UKL `chains` ran with no round chains while every UKL check passed.
- `WHY_FIX_GONE` is removed. `WHY_FIX_TWICE` now applies only to the cross-file chains (not the checks) of a pass that
  reads no input's change.

## The ladder (AD-010)

- **C8's measure.** Touched is now every row a touched derivation reads, of any relation, not only the program's
  inputs. Before R9 a body read only inputs (or, in strata, lower heads, whose changed rows δout counts). For a
  recursion, a removal rechecks heads whose derivations read the component's own rows. Under the old measure, removing
  `e(1, 3)` while many `q(x, 1)` survive costs work with the number of `x`, against a measure of 2, so no removal could
  meet P1. k is unchanged (6 for each atom).
- **Keyed** also walks a recursive head's rules from the head, as its candidates' rechecks do. And a program is not
  keyed when a head with a constant is read by a body: the doubled state's copy shares that value, and each copy's rows
  reach the other's by it (R9's grid, seeds 18, 56 and 61).
- **The grids from R8 on** draw a keyed program for every other seed: a program with recursion is drawn keyed one time
  in ten, and C8 must compare one case in eight. R8's grid compared 7 of 64 before.
- R9 draws edits that add and remove, with negation over the strata below. `R8_PROGRAM`'s program case draws them too.

## C8's k at R9

In a sweep of 64 seeds a grid: R8 2.25 for each atom at most (35 of 64 compared), R9 3.50 (34 of 64), within the 6
recorded.

## Checked

- `r9_the_ring`, `r9_a_deep_cut_and_its_undo`, `r9_a_diamond`, `r9_a_way_in_moves`,
  `r9_a_closure_keeps_every_invariant` and R9's grid (16 seeds; 64 by hand), with R8's tests and grid, on the CPU's
  twins; the ladder's, the wave's and the chains' tests.
- Every UKL version against its twin, with new cases over a removal (`0 → 4 → 3` cut, `reach(6, 3)` kept through 7,
  `reach(0, 3)` gone for now and levelled again at 3): the head's candidates, the check's seed, source, join and head,
  `retract` going and coming, the gate's three phases in the removal, the re-add, the terms and 0328's recheck.
- The device ladder with rung 9, on the CPU's vector device, a mixed runner and Metal.

The design's divergences are on their own page: *Δfix R9: As Built*.
