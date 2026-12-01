# AD-002: A run's host points only where the host needs the answer

**Status:** decided, 2026-11-30. Builds on AD-001. The user, on item 2: "it's okay that extra kernels run after a
refusal, they should immediately bail so that the refusal isn't held up".

## The problem

AD-001 queued a run's launches as one command between its host points. l0's boot run was still 12 commands, each a
single launch, because the host read something right after nearly every launch:

- a commit's control (its refusal and roll-up due), and its runs' length and overflow, to size the layer;
- the freeze of a block a queued launch wrote (a freeze takes the block's only handle);
- L1's selection: its rows' length, its overflow, its parts' count;
- `docs_of`'s documents, `cache_open`'s held word and `room_of`'s rooms, each read after its own launch;
- `k0_pass`'s control (its refusal, the rows it placed), and `drop_parts`' rows pushed.

Most of these are checks or bookkeeping: their answer changes nothing the host does next, unless it is a refusal.

## The decision

**Refusals are faults.** A launch that refuses its data (`consolidate`'s and `merge`'s, `k0_pass`'s) writes its reason
in its control, as before, and also raises its fault word with `DELTA_REFUSED` (`ukl/delta/op.h`). The batch's stop word
then makes every later launch bail at once (AD-001's skip). On the device, the host reads the reason from the control
of the launch that refused. A launch run alone ends refused as its twin does (the registry's check of a refusal case
compares what each wrote); in a batch, the flush fails at the launch that refused and does not run again the launches
its stop word skipped.

**Checks after the launches.** `Directory::check_after` queues a check of what the launches so far wrote. The checks run
in order at the batch's flush, once the launches are done, or at once when nothing is queued. A check's `Err` fails the
flush. When a launch refused, the checks of the launches up to it run first, so the error is the precise one (a
commit's `refusal_of`, k0's module and node). A check holds the blocks it reads until it runs.

**Host steps put off.** A freeze, a reference or a release of a block a queued launch uses, or a block an earlier put-off
step names, waits for the batch. These steps are made in order at `close_batch`, after its flush (`Directory::make_put_off`).
A reference splits in two: its entry in the referring block's table is written at once when nothing queued uses that
block (a read of it, such as a trace's chain check, sees it), and only the hold of the block referred to waits. A put-off
step holds no block: what it names stays alive because its release waits too. Meanwhile:

- `refs` includes the references waiting, so a launch reaches what its block will refer to;
- `is_fixed` takes a block whose freeze is waiting as fixed, since nothing writes it after its launch;
- a block's own waiting hold does not keep it from being frozen;
- a block whose release waits stays alive until then.

**Frozen blocks read with no wait.** A frozen block no launch writes, so a host read of one does not flush the batch
even when a queued launch reads it. The host keeps what it wrote itself: `k0_pass`'s holders are a list on the host,
not a chain read back from the blocks.

**Sized from what the host knows.** A commit makes its layer from its runs block's room, which `open_runs` notes in the
directory (`Directory::note`/`noted`), not from their length. L1 sizes its documents from its selection's room.

**Reads gathered.** `docs_of` and `room_of` are split into a launch and a read (`DocsIn::launch`, `DocsOf::finish`,
`room_launch`, `room_read`). L1 queues its selection, `docs_of`, `cache_open` and `room_of`, then reads all four at one
host point: the documents (the host binds the blocks they name), the parts, whether the cache held the run's before,
and the rooms.

**Roll-ups only where one may be due.** A roll-up stays right after its commit, on every runner: the geometric
trace's laws (a layer at most half the one below, after each commit) and the launches a run makes are the same on the
CPU and the device. `due_to_merge` merges only when twice the new layer's rows pass the rows of the layer below it. The
new layer's rows are at most its runs' room, and a frozen head's rows are its own header's. So when twice the room is
at most the head's rows, no roll-up can be due, and the commit's check waits for the batch. Otherwise the check runs
once the launch is done (a host point) and the roll-up follows. A small change over a large trace, an edit's usual
commit, makes no host point. Making the roll-up a later trace commit's instead was tried and broke both laws.

**Work counted at the end.** In a batch, `drop_parts` and `k0_pass` do not read what they pushed. L1 registers one check
that counts each runs block's rows pushed. Its count goes to the directory's late work, and `Instance::step` adds it to
the step's `Work` after its outputs' reads, so a step's work stays exact.

## What stays a host point

Each of these needs an answer only the device has before the host can go on:

- **The step's room check.** `Instance::step` reads each output's runs for overflow and emptiness. An overflow reruns
  the step at the size needed, and an empty runs block is not committed. Removing this read needs the run as one 0731
  phase: runs sized from kept needs, a short room making the run go again.
- **Binding the blocks `docs_of` names.** The host must hold them, and put them in the launches' descriptor tables.
  Removing this read needs a device-side directory of the blocks' addresses.
- **Content names.** A blob's sha256 (`BlobRows::house`), computed by the host over the bytes, and a cache's key:
  the digest of its inputs' states (`Trace::digest`), read from the header the commit's `consolidate` wrote.
- **A roll-up that may be due** (above), and the roll-up's read of its layers' sizes.
- **The world's answers.** `named_blocks`' missing documents, which the host loads.
- **The host's own operations** (`answer_load`, `parse`).

## Consequences

- l0's cold boot run on the CPU device: 9 commands, from AD-001's 12. Each one left is a host point above: the cache
  key's digest, the step's room check, the two roll-ups the cold run makes, `house`, `named_blocks`, the documents'
  bind, the step's room check again, and the run's end.

- With a batch open, a refusal is reported at the flush that reaches it, not by the call that queued the launch. The
  run fails as before. The trace heads the host had set meanwhile are not rolled back.
- `close_batch` takes `&mut Directory`: it makes the steps put off.
- `Directory::freeze` of a block a queued launch writes returns at once. The block is frozen at `close_batch`, and is
  read as it lies until then.
