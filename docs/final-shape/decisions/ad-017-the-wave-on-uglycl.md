# AD-017: the wave on UglyCL

Status: built (2026-12-02), steps U1 to U7 of the *Δwave on UglyCL* page (agreed 2026-12-02, option 1), on the CPU's
twins, the CPU's vector device, a mixed runner and Metal. Supersedes AD-012's batches of rounds.

## Why

From R8 (AD-012) Δfix queued its rounds in batches of 32, each round's operations launched whatever the fixpoint, and
the host read one word after each batch: about 2,700 launches a Δfix run, about 95% of its rounds past the fixpoint,
each launch about 20 µs of host bookkeeping on the CPU's runner. The ladder's grids took 21 s (R8) to 80 s (R12) on the
twins, and the device ladder 980 s on Metal. Batches of operations queued to a bound are not a delta engine's cost: a
run's launches must follow the rounds its change needs.

## What was built

- **The wave's run is an UglyCL program (decision 0731) of delta operations.** `wave::text` writes it, a program for
  each shape (its longest chain, its groups of outputs, its recursive component's group, its pass), checked once and
  kept (`wave::program`). The single-file wave is one pass; the cross-file wave its first pass, a delta's rechecks and
  retractions, then its rounds: `(loop #:most (+ MAX_ROUNDS 1) #:until (= more 0) ...)`, a round's gate, pass,
  retraction, gate and pass. A pass is defined once, for both waves.
- **Delta operations are UglyCL kernels.** `build.rs`'s interfaces give each its `Declared` rows and its params as a
  `DeclaredStruct` (`program::declarations`). A `WORD` row is a slot of the run's control words, its word's index
  passed by `(at w)`, a new UglyCL expression.
- **The delta runner is UglyCL's `Launcher`** (`program::run`): the run's control words are one block; gate code runs
  as the operation `uglycl_gate` (its twin `gate::run_in`, which allocates nothing; its UKL version
  `ukl/uglycl/gate.h`, the interpreter UglyCL's own kernel runs); a park is a host read of control words. On the CPU
  the words read are kept until gate code, or an operation's `WORD` row, writes them: a turn reads its guard and its
  park's word.
- **Loops the device ends run in batches of turns (U1, UglyCL for every program).** `Launcher::batch`: 1 on the CPU,
  1, 2, 4, … on a device, a park between. No turn past the loop's end is launched on the CPU, and at most twice the
  turns needed on a device.
- **Guards on the device (U6).** `Runner::run_guarded`: a guarded launch's command begins with `delta_guard`, which
  reads the guard's words through the launch's table and clears every phase's go word where they fail. No host wait.
  A launch that ran no turn charges nothing, as a twin's under a failed guard is not run. On a device a run's launches
  queue into one command (the directory's batch, AD-001), the host waiting only at a park.
- **`wave_gate` writes the word `more`** (rounds left) after every gate, which the loop ends on.
- **A recursion depth limit.** `MAX_ROUNDS = 1024`, checked by the gate on the device; a run past it is refused by
  name (`WHY_DEPTH`, 6: "a recursion past MAX_ROUNDS (1024) rounds"). It holds even though a stratified program over
  finite rows reaches its fixpoint: it bounds a run's work. `ROUNDS`, `BATCHES`, `more_rounds` and the host's batch
  bound are gone.
- **A launch's host cost (U7).** The directory reuses descriptor tables' blocks (none mapped a launch), keeps a
  block's whole region from its first pin, sweeps only the blocks let go (not every block it ever held), and reaches
  a launch's blocks through a set (linear).

## C11, restated

C11 said every edit makes the same launches. With rounds that follow the data, each stage's launches are `a + b ×` its
gates, the same `a` and `b` at every edit (`check::one_line`): its chains' launches for each round its data runs, and
none otherwise.

## Costs (P1)

A round: O(its change) work, and O(longest × operators) launches. A run: O(Σ its rounds' change + R × longest), R the
levels its change reaches, R ≤ 1024. On the CPU nothing is launched past the fixpoint; on a device at most R + 1 turns
more. A turn's host reads on the CPU: two; on a device: O(log R) parks a run.

## Measured (2026-12-02, this Mac, loads 37–54)

| | Before | After |
|---|---|---|
| R8 grid, twins | 21 s | 2.2 s |
| R9 grid | 32 s | 1.7 s |
| R10 grid | 30 s | 2.7 s |
| R11 grid | 70 s | 7.1 s |
| R12 grid | 80 s | 10.5 s |
| R8 launches a case | 49,000–137,000 | 6,500 (104,203 for 16 cases) |
| R11 launches a case | 215,000–403,000 | 19,000 (304,209 for 16 cases) |
| Device ladder, Metal | 980 s | under 184 s (with every UKL version's check) |
| Device ladder, CPU's vector device | | 116–146 s (with the checks) |

The 40-edge closure's edits read the control words 2 × (rounds + 1) + 1 times each, and the candidates once an
attempt. `r8_a_recursion_past_the_depth_limit_is_refused`: a path of 1,030 edges, refused after 1,024 rounds, in 0.56 s.

## Checked

The twins' R8 to R12 ladder tests and grids, the wave's tests, trace, contract and drop tests; every UKL version
against its twin and the device ladder (device and mixed) on the CPU's vector device and Metal; UglyCL's own tests and
its GPU tests on both devices; the replica and budget tests.
