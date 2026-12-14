# AD-011: strata, a wave each, in k_order

Status: R6 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device, a mixed runner
and Metal.

## Why

A head read by a later rule is a stratum below it. The operations page gives Δphase as "the strata in `k_order`, each
planned in a round", and Δwave as "for a stratum". AD-006 lowers a program into its chains once, and each chain
already carries its module's stratum (`k_order`'s). So a stratum's wave runs that stratum's chains of the one
lowering. Its δ is the next stratum's input.

## What changed

- **The run's stratum** is a word of the run's binding: the relations block's `RL_STRATUM_AT`, a block the host
  writes for each run (decisions on device words, not host parameters). `NONE32` means every chain's, as before.
- **The frame operators own a tuple only when its chain is of the run's stratum** (`of_stratum` in the twin, at its
  two ownership sites; `wv_of_stratum` in `wv_ours`). The seed still writes a tuple for each chain of its list.
  Another stratum's tuples are owned by no operator at the first step, so they never reach the next frame. That costs
  one pass over the program's chain lists a wave: program-sized, not data-sized.
- **`Cross` has a `stratum`**, written into its run's relations block.
- **The composition** in the tests is the contract's pipeline (`pipeline_laws_with`). It is `pipeline_laws` with a
  check of the caller's at each state, given each stage's composed outputs and each stage's step (work, launches,
  phases). The ladder holds the composed outputs to its oracle there, and compares work at N and 2N.

## Cut off

A stratum whose inputs' heads are all unchanged is cut off on the host (L6): no launch. After a stratum that ran, its
output has a new layer even when its change is empty, because its runs are pushed as they lie and the host reads no
count (AD-004). The next stratum's launches then find that change empty on the device and do no work: rows read,
probes and rows written are 0. That is the ladder page's R6 checker ("the work of a stratum cut off is 0"). A launch
skipped on a device word would be the chained dispatch of the prior art (0674), which Δfix's gate adapts (R8).

## The ladder (AD-010)

- `ladder::lower` reads several documents (one module a stratum, with `k_order` rows of their own) and lowers them
  once. `ladder::staged` gives each head the stratum one past the highest head its rules read, and makes one wave a
  stratum over a `Layered` port set (the inputs and the four outputs in). A port the stratum does not read is wired
  to an empty input, so it cannot stop a cutoff.
- The draws let a rule read the outputs before its head's from R6 on (`Features::strata`), with negations too (R7).
- `strata_run` checks L6 and C1 through the pipeline. `strata_laws` adds C6 (the steps paired), C8 (each stage's work,
  phase by phase, at N and 2N), C8's k on the stages' summed work, and C11 (each stage's wave launches the same at
  every edit it was not cut off at).

## Checked

- `r6_a_change_that_cancels_cuts_the_next_stratum_off`: three strata, a counted head read by a set head. `e(1, 2)`
  added beside `e(1, 1)` changes `q` and not `r`, so `s`'s stratum does no work. `e(1, 1)` gone changes `r`, so `s`'s
  stratum works.
- `r6_three_strata_keep_every_invariant`: that program over random chains, every checker.
- R6's and R7's grids, 16 seeds each, and 200 each in a sweep. k at most 3.20 for each atom (R6), within AD-010's 6.
- The wave's and chains' tests; every UKL version against its twin; the device ladder, with R6's program and a case
  of R6's grid, on the CPU's vector device, a mixed runner and Metal.
