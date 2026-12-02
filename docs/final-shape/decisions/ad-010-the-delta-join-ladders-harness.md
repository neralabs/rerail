# AD-010: the delta join ladder's harness

Status: R0 built (2026-12-02). The *Delta Join Ladder* page's rungs R1 to R15 are checked in it.

## Why

The ladder builds the delta join engine one rung at a time, and every rung is held to the same invariants: the
engine's rows against a simple engine that is correct by construction, its laws over edits that break delta engines,
its work over a doubled state, and its launches and host reads. R0 is that harness, written once, so a rung adds its
programs' features and nothing else.

## What R0 is

`delta_exec::ladder` (built with the crate's tests and `test-hooks`, so the device crate runs it too):

- **One schema** (`Schema`): inputs `e/2`, `f/2`, `g/1`, `h/3`; outputs `p/1`, `q/2`, `r/2`, `s/3`, each with a
  counts port after them: eight outputs, one group of the wave's (a counted head's counts are bound in its group).
  A program is lowered from its text as one module (`ladder::op`): L1's K-form, then `chains`, as the bootstrap does.
- **The oracle** (`spec`): a parser of the rule text and a naive evaluator by value, sharing no code with the engine.
  Each stratum is evaluated again over everything derived until a pass adds nothing. It gives each relation's rows,
  a counted head's derivations (its positive atoms' tuples of rows: a `_` joins, a fully bound atom tests, a negation
  or comparison multiplies nothing), a recursive row's cold level (the pass that made it), and a witness from below
  (0364). Its own tests are hand-computed.
- **The draws** (`draw`): programs from the features a rung allows (`Features::of`), and chains of edits whose kinds
  are the ladder's §4: from ∅, add, remove, both, identity, to ∅, rewrite, undo. Fixed seeds; a failure prints the
  case whole.
- **The checkers** (`check`): C1 (a cold run at every state is the oracle's, counts included); C2 to C5 (the
  contract's harness, its reference the cold run C1 holds); C6 (the chain with its steps paired); C8 and C11
  (`doubling`); C14 (refusals named at lowering). C12 holds wherever they run in the crates' tests: the heap watch
  fails any twin's allocation.

## C8 and C11, as built

C8 runs each edit over the state, then over the state beside a disjoint copy of it (every value plus 1000). Where
the oracle's change of every output is the same at N and at 2N, each edit's work must be too: its rows read, probes
and rows written, and phase by phase its launches and items.

It compares only programs that are **keyed** as the engine walks them. A term starts at its source atom's change,
positive or negated, and takes the other positive atoms in body order. Each of those must have a constant, or a
variable bound before it. A program that is not keyed reads some atom whole: a cross product, or every derivation
that a fully bound negation's flip changes. What its edits touch then grows with that relation, which P1's bound
(work at most k·(|δin| + |δout| + |touched|)) allows. Every grid requires C8 to have compared one case in eight at least.

C11 counts the operator's own launches, its `wave_*` operations. Every edit that is not the identity makes the same
number, and the wave reads the host at most once a step. The traces' folds (`merge`, `refs`) are excluded: they come
when a trace's sizes call for them, under the traces' own law.

On a mixed runner each launch is placed by its seed, and the CPU and a device count a phase's items differently. So
there the phase-by-phase ledger is not compared. The work and the launch count still are. A device launch's `reads`
entry is the validation word's count, not a phase.

## Checked

- The oracle's own tests: a join, counts, a filter, a negation, a wildcard, a repeated variable; a closure's levels
  and a witness only from below; a negation in a cycle refused; a program's text parses back.
- The checkers catch a wrong engine (`the_checkers_catch_a_wrong_engine`): a join on the wrong column, a lost
  filter, a lost negation, a lost key.
- R0: J3's four rules and J4's two negations, four seeds each, every checker.
- The grids of R1, R2, R3, R4, R5 and R7, sixteen seeds each, on the CPU's twins. In a sweep of 200 seeds each (1,200
  cases, `RERAIL_LADDER_SEEDS=200`) every checker holds: the engine J3 and J4 built already runs those rungs' programs.
- The same on the device crate's bench (`the_ladder_holds_on_the_device_or_mixed`): R0's programs and a case of each
  grid, on the CPU's vector device and a mixed runner, and once on Metal.

## C8's k (R1's exit)

P1's measure of an edit, by the oracle: |δin| + |δout| + |touched|. Touched is the input rows of every derivation
that reads a row the edit changed, or that is a derivation in only one of the two states (a negation's flip). An
edit runs one term for each of the program's atoms, so k is recorded for each atom (`K_PER_ATOM`). An edit's work
(rows read, probes and rows written) is at most 6 times its measure for each atom of the program.

In a sweep of 200 seeds a grid, the largest found was: R1 3.00 (one atom), R2 2.75, R3 3.00, R4 5.50 (four atoms),
R5 5.00 (seven), R7 4.25 (eight). A case past the bound breaks C8. A rung that needs more stops and asks.

## Not in R0

- C13 (each recursive row's level and witness): the oracle answers it, and the checker over the engine's levels
  comes with Δfix (R8).
- R6 (strata) needs programs of several waves. One cross-file wave is one stratum.
