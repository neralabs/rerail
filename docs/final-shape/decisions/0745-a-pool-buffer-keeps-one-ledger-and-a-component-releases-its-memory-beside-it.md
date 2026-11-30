# 0745: A pool buffer keeps one ledger, and a recursive component releases its memory beside it

Status: decided (2026-11-29), by the user: "the cross run's critical chain ... profile it and cut that cost" and "the
hang from item 4 ... reproduce it ... find the wait cycle, and fix it". Built.

## What was there

The cross part's critical chain ends with `flow0`, a set recursion of 29 rounds in 9 submissions on the host join
program: 0.82 s on one thread. A sample of the data layer's rules over the corpus on an Apple M3 Max (`sample`, every
stack under `fixpoint_here`): 662 samples, of which about 400 were not the joins:

1. **116 in the device pool's lock** (`Memory::pool`), at each lease and return, contended by every thread's strata.
2. **About 140 in the lock of the list of blocks by address** (`ledger::BLOCKS`), which every bind reads
   (`of_address`). Each lease made a ledger of its own (`Pooled::of`: `Tracked::new`, a sorted insert under the
   write lock, the 50 samples of `memmove`), and its return let it go (`let_go`: a walk of every live block under the
   write lock).
3. **About 110 releasing the component's memory on its thread** as `device_rounds` and `fixpoint_here` ended: its
   heads' deltas, their indexes, and its set heads' dedup maps and bitmaps (`munmap`, `madvise`, `Ledger::free`).
4. The pool's trim released buffers under its lock, and so did `drop_idle` and `drop_free`.

## The decision

1. **A pool buffer keeps one ledger from when it is made to when it is released** (`Idle`). A lease of an idle
   buffer is held by that ledger (`Tracked::on`). Its return keeps it found by its address (`Tracked::keep_ledger`).
   The pool's release forgets it (`ledger::forget`) before the buffer goes. `BLOCKS` is written as buffers are made
   and released, not at every lease. A ledger let go is found among those at its address, not by a walk of all.
2. **The pool releases buffers after its lock**: `Pool::trim` returns them, and the caller drops them unlocked;
   `drop_idle` and `drop_free` take the idle buffers out, then drop them.
3. **A recursive component's memory it is done with is released on a thread of its own** (`release_beside`): its
   heads' deltas as `device_rounds` ends, and its set heads' maps and bitmaps as `fixpoint_here` places the heads.
   Not a pool job: one spawned from a pool's thread goes on that thread's own queue, and it ran it at its next wait
   (30 of 369 samples).

`parking_lot`'s locks for the pool and `BLOCKS` were tried: the waits moved to its parking and yielding (715 samples
under the fixpoint, against 662), so the std locks stay.

## Measured

- **On the M3 Max** (samples under `flow0`'s fixpoint, 1 ms each): 662 before; 470 with the kept ledger; 296 and 369
  with the deltas released beside it (the second run also ran 30 samples of the maps' release on its own thread,
  which item 3 then moved to a thread of its own). The pool lock's waits went from 116 to 6.
- **On a DGX Spark** (`occ.sh`): `flow0` 0.826 s before, 0.809 s after; the chain's end 0.11 s sooner; the run's wall
  19.34 s, within its noise. Linux's locks and unmapping cost little there: `flow0`'s time there is its joins.

## The hang

At launches split from 32 groups (`INLINE_POOL_GROUPS` lowered, a measurement only), one run of two on a DGX Spark
was killed at its 600 s cap. It did not happen again: 4 of 4 runs under gdb on a DGX Spark, 10 of 10 on the M3 Max
(lldb attached only to a run still alive at 90 s) ended. The host of the killed run dropped its connection twice and
went off the network later that day. The first guess, a queue lock held across a launch, is wrong: an inline flush
takes its worker out of the list before it runs (`Root::Inline`). The threshold stays 4096; nothing is changed for
it.

## Tests

`a_lease_the_queue_reaches_goes_back_after_its_work` now checks the pool's idle list: a lease dropped under queued
work is not back in it until the work completes, and back, it keeps its one ledger, quiet, which the next lease of
it holds it by. Library tests of blocks, accel, tests-logic, tests-corpus and tests-rr: 975 of 975 pass.
