# AD-003: A block lives where its writer runs

**Status:** decided, 2026-11-30: AD-003's step A2 (the host code into operations), as its residency design. Builds on
0440 §7.2 (memory domains, replicas by the directory), 0491 (the region's versions and mirrors) and AD-001. The user:
"the memory is already on the GPU so the next step should stay there; getting GPU memory onto the host can be terribly
expensive"; "On some GPUs we do have device memory, and some devices don't support coherent or host access at all. We
will need to do explicit replicas, with a fast-path coherent/shared path"; "It needs to be possible to read back only
a part of a block to the host, for example a result code."

## The problem

A2 was to remove the `sync_host` loops at a flush and at a launch's end. Those loops ran only in a device domain of
its own (`Gpu::discrete`), which one test made. Every run used `Gpu::host()`, domain 0: on a discrete card every
block was host memory the GPU read over the bus (CUDA's `cuMemHostRegister`), so no block was ever in the card's
memory, and removing the loops changed nothing. Nothing placed a block in a device's memory, a freeze dropped a block's
copies and read its length from the host's bytes, and a host read of one word moved its whole block.

## The decision

**A device says what its memory is** (`rerail_gpu::device::MemoryKind`, from the device's attributes, never its name):

| Kind | Devices | Where a block lives |
|---|---|---|
| `Unified` | Apple's, a GB10's, an integrated GPU, the CPU device | the host's memory, read in place (domain 0) |
| `Managed` | NVIDIA's discrete cards on Linux | the card's managed memory, which the host addresses and the driver migrates (domain 0) |
| `Mapped` | a discrete card beside pinned host memory | a replica in the card's memory (domain 1) |
| `Private` | a device with no coherent host access (an OpenCL driver's image) | a replica in its memory (domain 1) |

`Gpu::new` takes the domain the kind calls for; `RERAIL_DEVICE_MEMORY=replicas` (or `host`) forces one. On a managed
device the directory makes every block in the device's memory (`Kernels::memory`, `Directory::with_memory`,
`region::DeviceMemory`): one copy, read in place by both, which the driver moves (0353: the memory hierarchy).

**A block is born in its writer's domain.** In a domain of its own, a launch places every block it reaches before it
binds them (`op::place`, `Directory::place`): a copy in the device's memory (`region::DeviceCopy`, private storage),
zeroed on the device, sized to the block's capacity. A write leaves the latest version there. A block read there goes
up once a version. When a block's capacity grows (`Directory::grow`), its copies grow on the device
(`Region::grow_copies`, `Mirror::grown`), nothing through the host. A copy holds its block's capacity and moves whole:
a kernel writes anywhere within it, past the block's used bytes too (`order` appends at its cache's own cursor).

**Nothing comes back when a launch or a flush ends.** The two `sync_host` loops are gone. A host use brings what it
names, at the moment it starts: a CPU-placed launch or a host read pins for the host (`Pins::Host`) and moves each
block a device holds the latest of (`Directory::to_host`); a device's launch pins for the device (`Pins::Device`,
`Pins::Queued`) and moves nothing. Each move is marked `// host point: a move` and counted (`Directory::moved`).
`engine-no-device-readback` is now a Steer rule at zero findings: a `sync_host` or `sync_host_range` with no mark is
refused.

**A host read may name a range.** `Directory::read_range(op, id, at, len)` moves those bytes alone, from the domain that
holds the latest version into the block's own host bytes at the same offset (`Region::sync_host_range`,
`Mirror::download(at, ..)`, `rerail_gpu::device::copy_to_host_sync`). The region records the ranges the host holds
(`Access::host_ranges`, cleared when the version moves); a range pin (`pin_range`) reads a range it holds; a whole pin
still needs the whole block. The validation mode's count is read this way (4 bytes).

**A freeze keeps the copies.** `Directory::freeze` reads the body's length word as a range (8 bytes; the residency
design took the length from the launch's meter, but the meter's front is the block's, and the freeze trims to the
body's own length, which its writer leaves in that word), carries the
open block's copies to the frozen block's region (`Region::carry`, `Region::adopt`; 0440: a frozen version's replicas
are never invalidated), and freezes the block where it lies. A block frozen with its host bytes behind is a record: it
is not writable, and its header's stamp and page protection wait for the download that brings its bytes. A read in
place of a block whose host bytes are behind panics (`Block::bytes`): a stale read is never silent. A kept block's
file is the host's, so its bytes come back before it is frozen.

**A device domain holds its copies within a budget** (0440 §7.3): the least of `RERAIL_DEVICE_MB` and what the device
can hold (`Device::memory_budget`: CUDA's and HIP's free memory, Metal's recommended working set). Placing a copy past
it evicts the copies no launch reached for longest (`Directory::reserve_room`; `Directory::reached` stamps each launch's
blocks), never one of the launch's own; a copy a queued launch uses goes once the batch's launches are done. A copy
that alone holds its block's latest version is brought to the host first (`Region::drop_copy`), a move counted.
When no copy can go, the launch fails naming the budget: nothing falls back to the host on its own.

## What it measures

The boot run of l0 in a domain of its own on the M5 (Metal, replicas forced: `Gpu::discrete(1)`) finds what the CPU
finds. 74 copies placed (252 MB of capacity); 40 moves to the host, 114 MB. Those moves are the host reads the B steps
of AD-003 remove: each one gone is a move gone. Within a budget of 192 MB, 12 copies are evicted (115 MB), one move
more, and it still finds what the CPU finds.

## Tests

- `region::tests::a_range_comes_back_alone_and_a_freeze_keeps_the_device_copy`: a range moves alone, the rest stays
  behind, a read in place of stale bytes panics, a freeze carries the copy with nothing moved, the first download
  stamps the frozen header.
- `op_tests::a_block_a_device_wrote_stays_there_until_a_host_use_names_it`: nothing comes back at a launch's end; a
  range read moves 8 bytes; the freeze moves its length word alone and keeps the copy; the next device read uploads
  nothing; a host launch brings the block once.
- `op_tests::a_device_domains_copies_stay_within_its_budget`: the copy reached longest ago goes, an owner's version
  brought to the host first; with every copy kept, the placement fails naming the budget.
- `delta_device::tests::the_boot_run_on_replicas_moves_only_what_the_host_reads` and
  `the_boot_run_on_replicas_within_a_small_budget_is_the_cpus`: the above, on Metal.

## Open

- The managed path and the replicas on a discrete card (R5's measurement: the boot run pinned, managed and with
  replicas, on the V100) are built and not measured: from 2026-11-30, validation is local Relax only.
- Under Relax the CPU device's kernels write other facts than their twins at R1's tree too (`order`, `semi_change`;
  a bus error once): the device tests here run on Metal (`RERAIL_GPU=metal`).
