# 0751: A job declares what it writes, and conflicting jobs are never scheduled together

Status: being built (2026-12-02). Steps 1 and 2 built; step 3 in part (an index's room). Decided by the user
(2026-12-02), on the V100's OpenCL failures: "the engine is supposed to handle this by identifying hazards and not
scheduling invalid simultaneous write jobs on the same block of memory ... design the solution which needs to be
fundamental in the scheduling of jobs", then "go ahead" on the design page ("Hazards in Job Scheduling"). Follows
0487 (one ledger a block), 0491 (regions held by handles), 0730 (the board), 0731 (the driver's images).

## The problem

The V100's OpenCL failed two join tests (`an_index_past_a_full_directory_goes_in_a_block_beside`,
`the_device_reads_a_fork_through_its_base`): a relation's descriptor overwritten while its index was built (Q265).
A batch built index 4 of a relation while another reserved index 5 in the same block (`nindex` 5). NVIDIA's OpenCL
on a discrete card keeps its own image of each buffer (`synced`), and the submission's end mapped the image back
over the whole block: `nindex` 4 again. 0731 met the same write-back on the GB10 and left it there by binding host
addresses; nothing made it impossible.

What was built detected conflicts and did not schedule around them:

- 0491's handles fail at once on two writers, or a read beside a write. A GPU bind pins the whole block, and the
  CPU writes its other chunks meanwhile: right only where the device writes in place, byte for byte.
- OpenCL's `synced` image was a device copy outside the region model: no `Mirror`, and `Device::domain` 0.
- Nothing orders jobs by memory. The board gates on items built; `Facts::ix`'s `InFlight` is a hand-written wait for
  one structure; `Rows::reserve` asks for "the relation's lock, or no kernel is running".

## The shape

1. **A footprint for every job**: the block, bytes and mode (read, write, atomic) of what it reads and writes. Built
   from what the job holds: its region handles and rooms on the host; for a join program, what its encoding writes.
   A submission's footprint is its fence's uses (`Fence::writes_chunk`, `reads_chunk`), each now naming its fence.
2. **Measured in what the device writes.** In place (Apple's GPU, the CPU device, Apple's OpenCL, the GB10's CUDA
   and OpenCL, CUDA's pinned pages on a discrete card): the exact bytes. A device keeping its own copy (OpenCL's
   images): what it writes back, which is the declared write ranges and nothing else of a block
   (`ledger::written`, `Watch::written`). Each byte goes by the innermost live ledger holding it: a block's, the
   chunks the work declared it writes (`writes_chunk`), or the block whole where declared so (`writes_all`); a
   lease's own bytes (a pooled lease's, which its holder's work alone writes), all of them; memory no ledger holds,
   all of it. A block a kernel binds read-write (`Fence::writes`) is held, not written back. Host and device may
   both update one word atomically only where the memory is coherent; on a copy an atomic is a write.
3. **Admission against the block's live footprints.** A job whose footprint conflicts with a live one (overlapping
   ranges: a write with anything; atomics with atomics only where coherent) is gated on that job's fence, not run
   beside it and not failed. The board's `Gated` gains memory as a cause beside items. Host changes to a shared
   block done at once today (`try_reserve_index`, `Rows::reserve`) move into the prepare of the job that needs them
   (0723), and are admitted with it.
4. **The checks become proofs.** 0491's and 0487's checks stay. In test builds a job's actual accesses are checked
   against its footprint: the CPU's through its handles, the device's through the launch capture (`join_capture`).
   Q265's descriptor check stays as the end-to-end witness.

## Steps

| # | Step | State |
|---|---|---|
| 1 | A use names its fence; what a fence writes of a range (`ledger::written`); `writes` (a bind's hold) apart from `writes_all` | built |
| 2 | OpenCL's images written back by range (`Watch::written`, `sync` by offset and length) | built |
| 3 | The join program's footprint: its writes in blocks declared on each submission it launches in; the capture checks writes against it | in part: an index's room (`Program::writes`) |
| 4 | Admission on the board and stream: jobs gated by memory | |
| 5 | Host changes to shared blocks in prepares; `InFlight`'s wait and the lock conventions gone where the table covers them | |
| 6 | Every backend | |

## Measured

After steps 1 and 2, with an index's room declared (2026-12-02): the join program's 16 tests pass on the GB10's
OpenCL with its images kept (`RERAIL_OPENCL_HOST_ADDRESSES=0`, the V100's way); before, the write-back of nothing
undeclared lost the program's control words (a pooled lease in a scratch block, now written back as a lease's own)
and then a block bound read-write was written back whole (`Region::pin`'s `writes`, now a hold). The join program's,
the ledger's and the regions' tests (46; 49 on Metal) pass on the GB10's CUDA and OpenCL, the CPU device and the
M3's Metal. The V100 not run: its guest's cloud sign-in had expired.
