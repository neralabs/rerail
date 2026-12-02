# 0751: A job declares what it writes, and conflicting jobs are never scheduled together

Status: built (2026-12-02). Steps 1 to 6, step 6 on every backend, the V100's included. Decided by the user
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
   block whole where declared so (`writes_all`), else the chunks the work declared it writes (`writes_chunk`,
   `writes_range`), else the block whole where a kernel binds it read-write (`Fence::writes`,
   `region::bind_address`): a job's footprint is what it binds, narrowed by what it declares. A lease's own bytes
   (a pooled lease's, which its holder's work alone writes), all of them; memory no ledger holds, all of it. Host
   and device may both update one word atomically only where the memory is coherent; on a copy an atomic is a write.
3. **Admission against the block's live footprints.** A job whose footprint conflicts with a live one (overlapping
   ranges: a write with anything; atomics with atomics only where coherent) is gated on that job's fence, not run
   beside it and not failed. Host changes to a shared block (`try_reserve_index`, `Rows::reserve`) are admitted the
   same way. Built at the ledger, where every footprint meets every other ("Admission at the ledger" below); the
   design page put it on the board's `Gated` and in the jobs' prepares (0723), which see only the board's jobs.
4. **The checks become proofs.** 0491's and 0487's checks stay. A job's actual accesses are checked against its
   footprint: the CPU's through its handles; the device's where the footprint is what reaches memory, a device
   keeping its own copy: `RERAIL_OPENCL_CHECK_WRITES=1` keeps the host's bytes as a submission starts and ends,
   writes its image back whole, and reports each byte the device changed outside what the work declared, and each
   byte the host changed meanwhile that the work writes, with the block, its kind and the chunk holding it. Q265's
   descriptor check stays as the end-to-end witness.

## Steps

| # | Step | State |
|---|---|---|
| 1 | A use names its fence; what a fence writes of a range (`ledger::written`); `writes` (a bind's hold) apart from `writes_all` | built |
| 2 | OpenCL's images written back by range (`Watch::written`, `sync` by offset and length) | built |
| 3 | The join program's footprint: its writes in blocks declared on each submission it launches in; the device's writes checked against it | built |
| 4 | Admission: jobs gated by memory | built, at the ledger: a submission after conflicting earlier ones (`Fence::admit`); a CPU access after a conflicting GPU use (`Ledger::cpu_locked`) |
| 5 | Host changes to shared blocks admitted; `InFlight`'s wait and the lock conventions gone where the table covers them | built: `Rows::reserve`'s and `try_reserve_index`'s words through the gate; the table covers neither the lock nor `InFlight` |
| 6 | Every backend | |

## The join program's footprint (step 3)

A program's jobs name what they write in blocks as they are encoded (`Program::writes`, by address), and each launch
declares it on its submission's fence (`Fence::writes_range`): an index's room (its buckets, its rows and marks);
each relation a copy or a fold writes rows of, its rows' chunks and its counts (`len`, `needed`) read at each launch,
so rows its gates reserved further between launches are declared at the next; a relation's length a round's end
sets; a key map's slots and a bitmap's words a dedup or a fold writes; the store's kept cache. Between launches
(`Kit::grow_rooms`) a key map grown and a live index's rows moved are declared from the next launch on
(`MapGrown::addr`). The slabs the parse passes write, and every other kernel's read-write bind, are footprints by
their binds (§2).

## Admission at the ledger (steps 4 and 5)

Admission is at the ledger, where every job's footprint meets every other's, not on the board alone: the board never
runs two jobs that write one relation (each relation has one producing stratum, its readers wait for its retire, and
an item is offered once the relation it builds on was made), so the conflicts left are bytes of a block two jobs
share, which only the ledger sees. Two gates:

- **A submission is committed after the conflicting ones made before it** (`Fence::admit`, in
  `rerail_accel::gpu::shared::Queue::flush`). A use a fence declares that conflicts with a use of a fence made
  before it on another thread (overlapping bytes, either a write) makes it wait, at its commit, until that fence is
  committed: on the one queue its work then runs after the other's, whichever thread encoded first. Fences of one
  thread go in its program order; only earlier fences are waited for, so no two wait for each other. Counted
  (`ledger::admitted_after`).

- **A CPU access is gated on a conflicting GPU use.** A CPU access the ledger checks (R4: a guarded region's reads
and writes, `Ledger::cpu_read`, `cpu_write`) that conflicts with a GPU use queued on its bytes waits until the use's
fence completes (`Ledger::cpu_locked`, signalled
as a use ends), counted (`ledger::gated`). It fails only where the wait could never end: a use of a fence its own
thread made and has not committed (`Fence::thread`). The host's changes to a relation's descriptor declare their
words there: a column's chunk entries, `nchunks` and `reserved` (`Rows::try_reserve_keeping`), an index's directory
entry and `nindex`, and a dead index's room taken again (`try_reserve_index_cap`). None of them is a word the
device's work writes (step 3: rows, counts, rooms), so they are admitted beside it, now by the gate and not by
"the relation's lock, or no kernel is running". They are gated where they are made, not moved into a job's prepare:
the gate admits them the same way wherever they run.

What the table does not cover stays: the relation's lock orders two host threads changing one relation's
directory, which no device use is part of; `InFlight` carries an index's builder's completion and whether it wrote
the index whole to the batch that takes it, which is not an order of memory (the taker's reads run after the
builder's writes on the one queue already).

## Measured

After steps 1 and 2, with an index's room declared (2026-12-02): the join program's 16 tests pass on the GB10's
OpenCL with its images kept (`RERAIL_OPENCL_HOST_ADDRESSES=0`, the V100's way); before, the write-back of nothing
undeclared lost the program's control words (a pooled lease in a scratch block, now written back as a lease's own)
and then a block bound read-write was written back whole (`Region::pin`'s `writes`, now a hold). The join program's,
the ledger's and the regions' tests (46; 49 on Metal) pass on the GB10's CUDA and OpenCL, the CPU device and the
M3's Metal. The V100 not run: its guest's cloud sign-in had expired.

After step 3 (2026-12-02): the join program's and the device strata's tests (102) pass on the GB10's OpenCL with its
images kept, before 9 failing (a fixpoint's rows, its levels, a set head's grown map lost at the write-back); the
check (§4) reports no byte written undeclared across them (72 tests; one, `text_functions_on_the_device_are_the_cpus`,
past its launch budget under the check's copies of whole blocks). The same 102 pass on the GB10's CUDA and OpenCL
and the CPU device; on the M3's Metal 105 of 106 with the ledger's gate.

After steps 4 and 5: the ledger's tests (32, with the gate, the admission's order and the cycle between them) and
the blocks crate's (130) pass; the join program's and the device strata's (104) on the GB10's CUDA, its OpenCL with
images kept and the CPU device; 106 of 107 on the M3's Metal. The one,
`a_launch_captured_names_its_shapes_and_regions`, failed on the M3 at this decision's start too, and passed on
another Mac: the M3 maps two of the launch's blocks at multiples of 4 GB (`0xd_0000_0000`), where a record's pair of
small 32-bit values (19, 13) reads as an address inside one. The capture no longer counts a word into a region at a
multiple of 4 GB (`join_capture`), and the test passes on the M3. On Apple's OpenCL 104 of 107: the capture test, and
two of node texts (`a_nodes_text_on_the_device_is_read_where_its_source_lies`,
`a_stages_node_texts_past_the_arena_run_again_in_one_program`: "no symbol"), which fail the same before this
decision.

Step 6 on Apple's OpenCL (2026-12-02): the node texts' failures were a finisher sizing the next phase from a count
another group of its dispatch claimed, read by a plain load, which Apple's OpenCL answers from a cache that write has
not reached (88af0a6c14); counts are read atomically since, and a canonical text's bytes stored coherently there
(276d10eddf). The M3's Apple OpenCL: 107 of 108, the capture's replay failing (its control words: the device runs a
phase a dispatch, the replay's Rust inlines phases). The M1 Max's: 102 of 108, five tape walks giving a node's
previous one as its parent there alone (its Metal passes them), and the capture's replay; both fail the same before
this decision.

Step 6 on the V100 (2026-12-02), its CUDA and its OpenCL (images kept, the shim's warps): the ledger's and the
regions' tests (32) and the join program's and device strata's (76) pass, the two this decision began from
(`an_index_past_a_full_directory_goes_in_a_block_beside`, `the_device_reads_a_fork_through_its_base`) among them on
its OpenCL. Run by `cargo test` there (the host has no nextest), every test a thread of one process: the capture's
test then captured other tests' launches beside its own, and a timing test missed its wave; each of the three that
failed so (with a recursive set's made texts on OpenCL) passes run alone, on both.
