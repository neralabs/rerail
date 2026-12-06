# AD-012: recursion that only adds, rounds in batches

Status: R8 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device, a mixed runner
and Metal. Its batches of 32 rounds, and the host's 64-batch bound, are superseded by AD-017: the wave's run is an
UglyCL program whose loop of rounds the device ends.

## Why

A linear recursion (`reach(x, z) :- reach(x, y), edge(y, z)`) whose edits only add rows is Δfix's adds: the delta's
terms, then rounds, each over the rows the round before it wrote, until a round writes none. The *Δfix by Levels*
page (revision 3) gives the design; the siblings' rounds (`class_gate`, the chained dispatch of 0674) give the gate.
The operations' invariants (0686) hold throughout: every round's decision is a device word, and the host reads a word
only to queue a bounded batch more.

## What a run with a recursive component does

- **The component** is the outputs whose shapes keep a level column (0364). They are in one group of the wave's
  (`fix_group`, else an error), and a recursive part of a program is one stratum.
- **Round 1** is the wave's own launches: the cold chains of a cold run, the terms of a delta.
- **From round 2**, a component's change is the round's rows: places `LO..N` of its runs, read where they lie, each
  with its diff. Every other relation is read at its after state, and its change is empty. A component's relation is
  always read at its kept state (`RL_BEFORE`). Its rows this run wrote are read only as a round's source.
- **The gate** (`wave_gate`, one item, after each round's head) moves the words in the candidates' header: `LO` = the
  old `N`, `N` = the runs' length. A round that wrote nothing ends the rounds (`FIX_DONE`). A runs block past its
  room stops them (`FIX_STOP`), and the step runs again at a room grown. A refusal ends them too.
- **Batches**: the executor queues a batch of 32 rounds (`ROUNDS`), and after each one reads the header (one range
  read: count, refusal, work and the rounds' end). Only while rounds are left does it queue another batch, at most
  64 (`BATCHES`). A round past the end does nothing: the seed writes no tuples once `CD_DONE_AT` is set.
- **Rechecks** (a delta's candidates) run after round 1's terms, which make the candidates.

## Levels

- A row's level is one past the highest level of the component's rows its derivation read: a kept row's level column,
  or a round's source row's in its runs. It is 1 when it read none.
- A row derived by several claimants in one round takes the least level among them. Each claimant writes
  `LEVEL_TOP − level` into its set entry's `SET_LEVEL` word by an atomic max, so the level does not depend on which
  claimant wins the race.
- Every head of a program with recursion is levelled in the ladder. A non-recursive head's level is always 1.

## Each row once in the run: the component's map

- A row an earlier round wrote is never written again. The head's claim looks it up in the component's map (`H_MAP`):
  each entry is the output in the group, above `MAP_SHIFT`, and the row's place in its runs plus one. Entries are
  found by the key's hash and compared by the key's cells where the runs hold them.
- Round 1's head scan sizes the map once: twice the levelled runs' capacities, at least 16, rounded up to a power of
  two. The scan reaches the map's room before it claims any place. A scan that returned for room after claiming would
  leave places claimed and never written: rows of zeros that a later round read as derivations (found by R8's grid).
- The head's write puts each row it writes into the map, by compare-and-swap on the device.

## What chains and the contract changed

- **Recursive heads are never counted.** A projecting rule's item is marked `ITEM_RECURSIVE` when its head reaches
  itself through the rules' trace steps (a walk with mark bits over the items, the program's size, cleared after).
  A head with such an item is a set, levelled, never counted.
- **A levelled relation's identity is its key.** The contract compares rows by key (`oracle_rows` truncates the level).
  `levelled_rows` reads them whole, and the pipeline's check is given each stage's whole outputs, so C13 can read the
  levels.

## Refused, by name

- At lowering (the ladder's `staged`): a rule that reads its recursive part twice (the rounds' in-run indexes, R10),
  and a rule that negates its own part (not stratified).
- On the device: a step past a round's source that reads the component (`WHY_FIX_TWICE`), and a component's row gone
  in a run of rounds (`WHY_FIX_GONE`: the removal by levels, R9).

## A run again for room is the same launch

A device returns a slot's need after its whole command, and the runner runs the launch again at the room it needed.
A twin grows its slot inside the phase and runs the phase again. So a device's retry counted as a second launch, and
a mixed runner's launch counts differed between edits (C11). `settle_launch`, `drive` and `charge_header` now take
whether this is the launch's first run. A run again for room charges its turns, but none of its phases is counted as
a launch.

## The ladder (AD-010)

- `Layered<LV>` and `Strata<LV>`: with `LV` every output is levelled (`ladder::levelled`). `strata_run` dispatches on
  whether the program has recursion.
- **C13** at every state: each recursive row's level, as the threaded pipeline holds it, has a witness from below. After
  the first edit (from ∅) the levels must equal the oracle's cold levels.
- **The draws**: R8 adds a head's base rule and a linear recursive rule (its first atom its head), with no negation, over
  chains whose edits only add (`draw::adding`).
- **C11 for rounds**: the directory counts its range reads by reader. `r8_a_closure_over_a_40_edge_chain` checks one
  header read per batch: 40 rounds are two batches, an edit of 2 rounds one, and an attempt stopped for room reads
  once before it runs again.

## Checked

- `r8_a_closure_over_a_40_edge_chain`, `r8_an_edge_joining_two_closed_parts`, `r8_a_closure_keeps_every_invariant`,
  `r8_refusals_are_named`, R8's grid (16 seeds), and the ladder's other tests and grids, on the CPU's twins.
- The wave's and chains' tests.
- Every UKL version against its twin, with cases for rounds: seed, source, join and filter at round 2, the head at
  rounds 1 and 2, the gate at rounds 1 and 2, all over a closure whose edit adds two edges to a path.
- The device ladder, with R8's program and a case of R8's grid, on the CPU's vector device, a mixed runner and Metal.
