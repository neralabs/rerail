# AD-001: A run's device launches queued as one command

**Status:** decided, 2026-11-30. Builds 0736's open item ("queuing a run's launches between the host's two points as
one command, the needs and refusals read at its end, is the next step").

## The problem

A launch is one command (0736, Step 4), and every launch waited for its own: `on_device` bound it, ran its phases,
waited, read its meter, moved the blocks' tops (`claimed_to`) and let its fence go. l0's cold boot run is 12 device
launches, about 39 ms on Metal (the M1 Max), each about a command's floor plus its wait.

## The decision

**A batch.** The directory holds an open batch (`Directory::open_batch(device)`, closed by `close_batch`). While one
is open, a UKL version's launch is queued, not run: bound, its pins handed to its fence, its phases encoded into the
batch's one command (`OnDevice::encode`), and its record kept (the operation, its version, its instances' slots and
params, its meters, its bound state, its fence). Nothing waits.

**The flush.** The batch is committed and waited for once (`op::flush`) when the host reads or pins a block a queued
launch uses (`Directory::pin`, the one door to a block's bytes: `read`, `launch`), lets go of one (`release`), or
closes the batch. Then each launch's record, in order, is finished as `on_device` finished it: its meter read back
(`OnDevice::read_back`), its claims made the blocks' (`claimed_to`), its fence completed, its phases charged. The
host's own operations (the twins, `answer_load`, `parse`) pin their blocks through the same door, so a host point
flushes what it reads and nothing else.

**Fronts chain on the device.** A queued launch cannot take its slots' fronts from the host (`Block::used`): an
earlier launch of the batch may not have run. The batch keeps a fronts table on the device, a word a block the batch
writes; its first use writes the block's top there (a host copy staged in the command, in order). Each launch's
command begins with `delta_batch_in` (one thread), which loads each written slot's front from the table, and ends
with `delta_batch_out`, which stores them back. The capacities stay the host's: no block grows inside a command.

**A stop for the rest.** An instance that overflows (`REACH`) or faults stops its own phases (`DELTA_STOPPED`), as
before, and `delta_batch_out` sets the batch's stop word: every later launch's `delta_batch_in` marks its instances
stopped and the launch skipped, so nothing runs on data an earlier launch did not finish. At the flush, the first
launch with a need or a skip ends the in-order finish there: its instances that need room grow (D6) and, with every
later launch whole, are queued again into the batch and flushed again (each record's reruns bounded as `execute`'s,
32 for a device). Their blocks are held by the records until then (a block the host let go meanwhile lives on).

**What stays.** One launch outside a batch is a batch of one, run as before. The validation mode (`work_word`, a
CPU-written word a launch) runs each launch on its own. The twins never queue.

## Consequences

- A run's commands are its host points: each time the host reads what the device wrote. The cold boot run's are
  `answer_load` and `parse` (host operations) and the reads its host code still makes between launches (a selection's
  length, a sealed parts block, `docs_of`'s node bound, `room_of`'s sizes, `k0_pass`'s rows written, a commit's
  roll-up due), each a flush. Making those reads the device's is how a run becomes fewer commands; each is counted by
  `RERAIL_KERNEL_TIMES`'s command lines.
- `Block::used` read by the host during a batch is stale for a block a queued launch writes: the host reads it only
  through a pin (which flushes) or after the flush.
- `pin_block_queued` (blocks): a pin made only to be handed to a fence in the domain of the GPU uses already queued
  on it, which are earlier in the same in-order command, so they do not conflict; a CPU use does.
