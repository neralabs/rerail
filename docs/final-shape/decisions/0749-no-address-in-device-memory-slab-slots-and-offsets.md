# 0749: No address in device memory: slab slots and offsets

Status: built (2026-12-01): steps 1 to 6; the Radeon not run (its host resets under load). Enforces decision 0260 §1
and 0266 §3 on every backend.

## Intro

No pointer and no device address is ever written into device memory, on any backend: Metal, CUDA, HIP, OpenCL or
the CPU. A reference is an offset within the same slab, or a descriptor of another slab and an offset in it. A
kernel is given each slab it reads, bound as its own argument, and resolves a descriptor against them into a
pointer held in a register, never stored. There is no fallback to the host: a device that cannot follow a stored
address runs everything, because nothing asks it to.

0266 §3 says this already ("only descriptors hold a reference; a kernel is given the base address of each block it
reads"). The engine did not keep it, and the cost showed on Apple's OpenCL (decision 0731): a buffer a kernel reached
only through an address stored in another buffer, never bound, read as zeros under GPU contention (10 test processes:
6 of 40 runs failed the join program's tests; with each launch waited for, 36 of 40). Binding each buffer again in a
launch before its use made 20 of 20 pass, and no address had changed. OpenCL 1.2 has no device address at all; Metal
needs `useResource` for a buffer reached this way; a driver may move or drop what no launch names.

## What broke the rule

| Where | The address it stored |
|---|---|
| `TapeView` (`reads/src/view.rs`): `at`/`at_high`, `source`/`source_high` | a document or source in another slab, as the difference of two slabs' device addresses (0353 step 4, 0471) |
| `zcache_for` (`slabs/src/lib.rs`) | the 16z cache, as its address less the view's document's |
| The view directory's homes (`ViewHome`, `clif/src/view_reads.rs`; `made/reads.rs`) | each home's host address and its device pointer; the codes' directory's |
| `PlacedDir` (`places.rs`, `join_stages.uglykl`) | the view directory and the tail block, by address |
| `JoinArgs` (`blocks/src/gpu.rs`) | the joined relations' bases and the output's |
| The preprocessor's files (`pp_eval.uglykl` `PpFile`, `pp_on.rs` `PpBatch`) | each file's tape, by address halves |
| The join program's `Job` (`join_stages.uglykl`, `JobDesc`, 0601) | about 25 buffers a job, by device address |
| The join program's size scripts (`Late::Abs`), sort and scan descriptors, `Rebase`/`readdress` | absolute addresses, rewritten when a buffer moves |
| The atoms directory (`DevAtoms`, 0478) | its spans |
| `has` sets (`v_set`) | the set's buffer |
| The fused joins' job table (`accel/gpu/src/gpu/join.uglykl`) | each job's buffers |
| OpenCL's `AddressProbe`, `ClBuffer::address`, `has_addresses`, the host-address mode | the addresses themselves, read by a kernel or taken from the host |

## Decision

1. **The type system refuses an address in memory.** `Buffer::device_address` returns a `DeviceAddress`: a
   buffer's identity, comparable, with no number in it, neither `Pod` nor `KernelField`. A line that writes one into
   a block or a buffer does not compile. A type is `Pod` (either: `rerail_vector`'s, a block's bytes, or
   `rerail_device`'s, a buffer's) only through `pod_struct!`, which destructures it by every field and requires each to
   be `Pod`, or `structure!`, whose fields are `KernelField`: scalars, `Ptr`/`Span` (offsets within their slab), and
   `SlabRef` (another slab's slot and an offset in it). No raw pointer, reference or `DeviceAddress` is either, so a
   record holding one does not compile. Records a kernel reads from memory are `structure!` types: their UKL text is
   generated from the Rust, so no kernel record declares a pointer field.

   What a type cannot see, a cast (`p as u64`) and a kernel's C, two rules of the rerail pack find:
   `rerail-no-address-as-integer` (a pointer or address made a number, a hand-written `unsafe impl Pod`) and
   `rerail-no-address-in-kernels` (a pointer in a record whose size a kernel asserts, a cast between a pointer and an
   integer). They are in Log until the conversion is done, then Steer.
2. **A launch binds its slabs as slots.** The slabs a launch reads are its arguments, a slot each, in a fixed number
   per kernel; slot 0 is the launch's own block. A batch whose level reads more slabs than a kernel's slots is split
   into levels that fit: scheduling, not a fallback.
   In the delta executor, a wide launch past the slots runs as two narrower ones (`op::execute`, `op::queue`), and
   L1's K0 pass, one instance whose reach grows with its documents (each document's symbols are a block of their own,
   a pure answer kept by key), runs over halves of its documents, each halved again while it does (`k0_pass`,
   `DocsIn::halves`): a cold step over 5 documents reached 21 blocks (`the_work_ledger_holds_p1_on_the_device`).
3. **`SlabRef`** is one 64-bit word: the slot in its top 8 bits, the offset in the slab below; 0 is none. A
   `TapeView`'s `at` is its document's offset in its slab and `at_high` that slab's slot; `source` and `source_high` the
   same for its source. The reads (CLIF, written once, decision 0310) resolve a view against the slot table they are
   given, on every reader: the CPU executor, the JIT, the kernels and SQLite's virtual tables.
3a. **The views (step 2's design, superseded).** The merge of Typing-support (2026-11-30) replaced these slot views with
   decision 0740's references: a view's home, a placed directory and an atoms directory hold a block's descriptor and an
   offset, 32 bits each. 0740 resolves a descriptor through a per-launch table of base addresses, which this decision
   forbids: step 3 replaces that table with the launch's bound buffers and their descriptors, resolved in registers.
   Step 2's design, kept for its record. A view is read where it lies; its reads take the slab its document lies in:
   - A stored `TapeView`'s `at` is its document's offset in its slab and `at_high` that slab's slot; `source` and
     `source_high` the same for its source; a 16z view's `side[0]` is its cache's slot (`side[1]` 0).
   - A kernel takes the document's slab into a register (`device_tape.h`'s `doc_slab`: `ukl_slab(bound, at_high)`),
     and every read adds `at` to it (`tape_doc`). The view itself is read in place, so a field the threads of one file
     read is one load (rerail-ukl-aot's `the_label_passes_parents_take_no_more_instructions` holds it there). A
     source is read in its own slot (`tape_source(bound, d)`).
   - A 16z view's reads take its cache by its offset from the document (CLIF's `side[0..1]`, written once, 0310): a
     kernel built with the 16z reads (`CLIF_READS_TAPE_Z`) reads the view through its own copy (`DOC_VIEW`), whose
     `side` is that offset, made of the bound slabs' pointers in registers. Format 16's kernels make no copy.
   - A function a barrier parts into phases takes the slabs as pointers (`UKL_SLABS_PARAMS`), not as a structure: its
     arguments are evaluated again in each phase.
   - A view directory's home (`ViewHome`) is a slot and an offset in that slot's buffer: `host` and `gpu` go. A
     directory's homes (three a document, the 16z cache's, the codes' directory's) name at most `UKL_SLAB_SLOTS`
     distinct buffers, the batch's slots; a batch over more is split.
   - The host's readers (the CPU executor, the JIT's callers, SQLite's virtual tables) are given the slots the same way:
     each buffer's host base, held by the reader, never written into a block.
   - `UKL_SLAB_SLOTS` is 8: a batch's `MAX_SLABS` (4) slabs, the 16z cache, the codes' directory and room. A batch
     (`DocTable::new`) binds its block at slot 0, its other slabs after it, the cache last, and is refused past 8.
   - A kernel whose own rows leave fewer than eight of a backend's buffer indices binds four slots (`UKL_SLABS4`,
     `slab0` to `slab3`; its slots 4 to 7 are none, never another slab). The interpreter's `run_batch` and
     `label_sweep` do: Metal has 31 indices, their own rows are 27 once the documents' tapes, sources and line starts
     are read in the slabs (the `nodes`, `children`, `source` and `lineStarts` rows go). Their callers refuse a table
     of more than four slots (`BATCH_SLOTS`, `BackendCapacity`: the wave is split), and `Launch::slabs` binds the
     slots the kernel declares and refuses more slabs than that.
4. **A kernel resolves once.** A job's descriptors are resolved against the bound slots at the job's start into
   pointers held in registers, before its inner loops.
5. **Relocation goes.** A buffer that moves is a new binding of its slot; nothing in memory changes, so `Rebase` and
   `readdress` are removed.
6. **The address machinery goes:** `AddressProbe`, `ClBuffer::address`, `has_addresses`, the OpenCL host-address
   mode's stored addresses, `use_buffer`'s address list, and every "runs on the host where the device has no
   addresses" path.

## Steps

1. Done: `pod_struct!` (every hand-written `unsafe impl Pod` converted; it refused `AtomId`, `Branded` and `Class`,
   which were `Pod` unchecked); `SlabRef` in `rerail-blocks`; `<ukl/slabs.h>` (`UKL_SLABS`, `ukl_slabs`,
   `ukl_slab_at`) and `Launch::slabs`, tested by `a_kernel_reaches_other_slabs_by_their_slots` (the CPU, Apple's
   OpenCL, Metal); the two rules and their cases. `DeviceAddress` opaque lands with the conversion: the compiler lists
   its sites.
2. Done (`9123813459`), then superseded at the merge of Typing-support by 0740's references (3a): `TapeView` slots;
   the CLIF reads take the slot table; `DocViews` and the 16z cache bind slots.
3'. Every table of bases (0740's `Bases`, `REF`, the CPU device's host table) replaced: a launch binds its buffers, n
   of them, and the n descriptors they are; a reference's descriptor is matched among them to its buffer argument, in
   registers. Leases come out of a few big slabs, so that n stays small (the join program reaches 13 buffers a job, 48
   a level, 26-161 a program as leases are now).

   3'a. Done: a kernel is passed whole blocks only. The device layer's `Buffer` is a block's one buffer (`Whole`) and
   a range of it (`at`, `len`): a range is bound as the block's buffer at its offset, made resident as the whole
   buffer, copied and filled at its offset, and the Metal buffer of a range is refused (`Buffer::metal`). A pool lease
   below `SLAB_MIN` is a chunk of a region (`shared::Region`: a block over one pooled 64 MB buffer, with a free list),
   handed out as a range of the region's buffer; it keeps its own ledger, so a queued use still holds it, and goes
   back to its region when that work completes. A region left empty goes back to the pool, which keeps it idle under
   the budget as any slab. A thread leases from its own shard of regions (16), so the join workers meet at no one
   lock and a launch's leases lie in few regions; the CPU device's shards of idle small leases are removed. A
   ledger made inside another names the outermost (`Ledger::named`, `outermost`): a reference to a lease names its
   region, so one word of the table resolves every lease in it. Two buffers over the same pages are never made:
   the first try, a 4 GB lease block wrapped once for the references while each lease kept a wrap of its own, failed
   on Metal (54 of 74 device tests), where two wraps are two resources that no hazard orders.
   Measured over the setfix device and join_rust tests (5,804 launches on the CPU device, 5,824 on Metal): a
   launch binds 2 to 26 blocks, 3 to 11 in nearly all; before, 30 to 141, all but 1 to 9 of them leases. The launches
   past 16 are the made views' homes: a document's tape made in the heap, each a ledger of its own
   (`made/reads.rs`, `Layer::home`), which go into blocks next.
   The join capture keeps whole blocks too: a lease is captured as its region, a buffer of the program's own as a
   range within it (`within <name> <parent> <offset>`), which the join lab lays out in the region's memory and binds
   on Metal as a range of the region's one wrap. `ledger::placed_outer` finds the block a reference names.
   3'b. Done: the tables of bases are gone from the join kernels (`join_run`, `axis_count`, `axis_write`). Each binds
   `UKL_BLOCKS` (`<ukl/blocks.h>`): 20 block slots (`blk0`..`blk19`) and one row `blkd` of two words a slot, the
   block's descriptor and the bound buffer's offset from the block's first byte. `ukl_ref` matches a reference's
   descriptor against the slots, in registers; the CLIF view reads take the same `UklBlocks` (`ViewBases`). The host
   side (`metal_join::Binds`) binds each descriptor's longest buffer once; more than 20 blocks in one launch is a hard
   failure. A view directory's homes are bound with it: on a device they are the view's resident buffers already
   (a home no buffer holds is refused by the views layer, `views.refused.source_unplaced`); the CPU device wraps a
   home's block in place. The CPU device's Rust (`join_program::Blocks`) takes the same argv. `descriptor::host_table`
   is removed; the setfix and lanes tests that run the Rust by hand resolve through `Blocks::host`.
   To fit 20, a program's sort rooms are shared across its levels (`Program::sort_rooms`, reused when the bound
   fits), and a sort room under `SLAB_MIN` is a region lease: a level's four 16 MB sorts were four blocks each,
   which made launches of 22. Measured over the setfix device and join_rust tests: at most 18 blocks a launch.
   The join capture writes each slot as a region (`block <slot> <region> <offset>`), the codes directory by its
   digest (`codes <slot> <digest>`), and a slot it could not write as `unresolved_in <slot> <descriptor> <why>`; the
   arena on Metal, device-only, is found as the program's `counts` region by its device address. No relocations
   file: the join lab rebinds the same slots on its own buffers and the references resolve unchanged.
   3'c. Done: every other kernel that read documents through a table of bases binds their blocks. The tape's reads
   (`device_tape.h`) take `TapeBlocks`, the kernel's `UklBlocks` by address (`ukl_block_in`: ukl-vec's Rust takes no
   aggregate by value), in place of the `chunk` table (`DocBase`). The label passes' kernels and `anchor_selection`
   bind `UKL_BLOCKS8`; the packed batch (`run_batch`, `label_sweep`), at Metal's 31 buffers, binds `UKL_BLOCKS3` in
   place of its four rows that were all the table (`nodes`, `children`, `source`, `lineStarts`). The preprocessor's
   `pp_run` binds `UKL_BLOCKS` in place of `data` (`PpData`). A kernel of fewer slots binds the same `UklBlocks` and
   the same 20-slot row; the used slots come first, and the search ends at the first unused one. The host's side
   is `slabs::DocBlocks` (`blocks_of`, `DocTable::bind`, `pp_eval::Unit::data`): each block a buffer from its first
   byte (its slab's buffer, as a range where the block starts inside it), its row a pool lease; more blocks than a
   kernel binds is refused. `slabs::bases_of` is removed. ukl-aot's label batch lays its documents in one block, as
   the residency lays documents in a slab, and the label passes' Rust (`label_parents_w8`, `label_leaves_w8`, the
   32-lane ones) is written again from the new source. That found a fault of ukl-vec's Rust (`rs.rs`): a thread's
   structure in memory (an address-taken local, here the kernel's `UklBlocks`) lived in the chunk's frame, so in a
   function with barriers a later phase read a new frame's zeros through the pointer kept from the first. Such a
   structure now lives in the chunk's saved state, its address the same in every phase; one copied whole from a
   call's result and only read (the kernel's blocks) is one row there for every lane, copied once, not a row a lane.
   The kernels of at most eight slots hold `UklBlocks8` (eight blocks and the row), not the twenty slots' struct:
   the parents' guard (`the_label_passes_parents_take_no_more_instructions`) holds at its 114 instructions a node.
   A block slot is every block a kernel reaches, read or written, so a launch binds its slots as read
   (`GridComputeFunctionArgument::pins_written`, one rule for the join's launches and the device's binds); what writes
   a block pins it as its own work's write (a join's job, `Pass::hold_for_later`). Since step 3'b each launch pinned
   every block it bound as written, and a block only read moved its version
   (`a_kernels_write_moves_its_blocks_version_and_a_read_does_not`).
   `SlabRef`, `<ukl/slabs.h>` and the launches' `slabs()` (step 1) are removed: a reference is 0740's, resolved by
   `<ukl/blocks.h>`; `a_kernel_reaches_other_blocks_by_their_descriptors` replaces the slab-slot test, and the
   launches bind with `blocks()`. The two rules name references and blocks.
3'd. The 16z cache is its batch's, and no view names it. Before, a view held the cache's offset from its tape
   (`TapeView::side[0..2]`): a difference of two buffers' device addresses (`slabs::zcache_for`, the views layer's
   `made::reads`), written into a view that outlives the batch whose cache it named.
   - Lifetimes. A view lives as long as its document (`Resident::view`, a growth's rows); a batch's block lives for
     the batch. A view never refers to what it outlives, so the cache is not named from a view at all.
   - Where it lies. The cache is a region of the batch's own block, sized as `view::cache::Spec::configured` sizes
     it, at an offset the block's header records. Every 16z read takes the cache's first byte as its own pointer
     (`zc`; the tape family's third pointer, the view family's fourth), and every word and entry of it is an offset
     from there: an offset in one block.
   - Reuse. An entry is a pure function of a frozen tape block (its key: the tape's id and the block). So a cache
     kept past its batch is reused as it is, never cleared, and one dropped and started again empty is as correct.
     By default each batch has a fresh one. A longer-lived cache is a batch's reference to it, in its block's
     header; a held batch's renewal in the facts layer reuses the held one, as it does now. A cache owned by the
     residency waits for the statistics to show blocks decoded again and again.
   - Statistics, always on and cheap. Exact: decodes (misses), bytes decoded, duplicates, failures, waits. Sampled:
     lookups and hits where the key's hash has its low 4 bits zero, counted 16 each; and hits on entries made
     before this batch (carried), judged by their generation's epoch against the batch's first. Reported to the
     profile (`zcache.*`) at release, with the hit rate and decodes per 16z node read.
   - Steps: (1) the reads take the cache's first byte (the UKL's `tape_f16z.h`, the CLIF's `z_block`, `dead_entry`,
     `count_failed`; the JIT's task context and `jit::Reads`; `ZCache::view_for` names no cache); (2) the slabs'
     batch holds the cache in its block, `zcache_for`'s lease and its write of `side` removed; (3) the views layer
     the same, `ViewDir::cache` removed; (4) the statistics; (5) a case of `rerail-no-address-as-integer` for an
     address difference written into a view.
   - Done: step 1.
   - Done: step 2. The slabs' batch has one block (`DocTable::batch`, a pool lease): its `n` views, then its cache at
     `cache_at(n)`, the views' size rounded to 64. Every kernel binds it as its documents (`docs`, `files`), so the
     three copies of the views each consumer made (the anchor scan's, the label passes', the packed batch's) are
     gone. A kernel's `TapeBatch` holds its blocks and the cache's first byte (`tape_batch(blocks, docs, n)`), which
     its reads pass on. The header that places the cache is the view count every kernel already has: no word
     records it. `zcache_for`, its lease and its write of `side` are removed; a batch's view keeps the document's
     `side` (`a_batch_over_several_slabs_reads_each_document_where_it_lies`). The views lie only there:
     `DocTable::views` reads them at the block's start, each written into its slot as it is numbered.
   - Done: step 3. The views layer's cache is the longer-lived kind above: the batch's (`Docs::cache`), which a
     held batch's renewal reuses (`a_held_sessions_batch_keeps_no_cache_between_runs`). So it stays a block of its
     own (a pool lease), and the batch names it from its block's header as the design says: the directory's home
     `3n` and `ViewDir::cache`, a descriptor and an offset, which the join's reads resolve (`view_zcache`). What is
     removed is the views layer's write of `side`: the cache's device address less the tape's, into each 16z
     view. `ViewDir::cache` is kept, not removed as the step list said: it is that header reference.
   - Done: step 4. The statistics mode (`STATS`, `RERAIL_ZCACHE_STATS`, `Spec::with_stats`,
     `count_statistics`) is gone: every cache keeps its statistics, in the three lookups alike (the host's
     `cache::lookup`, the CLIF's `cache_lookup`, the UKL's `clif_tc_get`). The header grows to 128 bytes: exact
     decodes (`MISSES`), their bytes (`BYTES`, a u64 over two words), waits, duplicates and failures; sampled
     lookups, hits and carried hits (`LOOKUPS`, `HITS`, `CARRIED`: a lookup whose slot hash has its low 4 bits
     zero, `SAMPLE`); and the batch's first epoch (`FIRST`, which `init` sets and `cache::begin` sets again where a
     batch reads a cache kept from another). A carried hit is one on a generation older than `FIRST`: an entry
     of the earlier batch still in the generation that was the head when this one began counts as this batch's,
     so carried hits are a lower bound. `Counts::named` reports the sampled counts scaled by 16, the bytes in KiB
     and the hit rate in thousandths (`zcache.hit_permille`); the slabs' batch at its drop, the views layer at its
     release, each what it counted since it began (`Counts::since`), so a cache two batches share is not counted
     twice. Not done: decodes per 16z node read. No read counts the nodes it reads; `zcache.misses` against
     `zcache.blocks` (the batch's 16z blocks) gives decodes per block. Test:
     `the_hosts_and_the_jits_lookups_count_alike`.
   - Done: step 5. `rerail-no-address-as-integer` revision 2, clause `device-address-arithmetic`: a sum or
     difference with a buffer's device address in one expression (`device_address()? + at`, `.wrapping_sub(..)`
     of one). Its cases hold the removed `side` write, caught. It sees one expression: an address bound by a `let`
     and subtracted later passes. It matches two sites left: the views directory's device address
     (`device_chunk.rs`, `dir_on_device`) and the join capture's (`join_capture.rs`).
   - Found on the way: an index over a view (`queue_index`) named its directory but did not bind its homes, so on
     the CPU device the join program's Rust read through a null codes table (step 3'b; 50589ebfd8).
3. The join program: `Job` and its records of `SlabRef`s; the kernels bind slots and resolve at a job's start; size
   scripts, sort and scan descriptors by slot and offset; `Rebase`/`readdress` removed.
   Done (3 and 4 with it): every record holds references from the moment it is written. A job reaches a buffer as
   its reference (`Job::reach`: the block's descriptor, as a kernel binds it, and the offset), so its descriptor's
   words, its parameters, its segments' counts, its scan levels, its sort passes and its size scripts' ops are
   references as made; `Binds::refer_words` and `find`, which rewrote each address into a reference before a launch,
   are removed, and the binder only checks that each reference names a block it binds (on the CPU device, a block no
   buffer holds is wrapped in place). A buffer the host cannot read (a sort's room, the arena on the M1 Max) is named
   by its reservation's own descriptor (`DeviceOnly`, `reference_in`). A block wrapped again (grown, an arena or a
   sort's room mapped further) is bound again by its reference (`Binds::rewrap`); no record changes, so `Rebase`,
   `retext` and `readdress` are removed. The views' directory is a reference too, the host's and the device's alike
   (`ViewInPlace::dir`, `ViewsInPlace::dir`, `HostDir::dir`, a placed relation's `PlacedDir`), and so is a `node`
   view's table by kind (`KindTableAt::dir`); `dir_on_device`'s address arithmetic is gone. The `has` sets
   (`Stage::v_set`) are references; the atoms directory's place already was one, and is now reached as one. A
   tape's home keeps no device address (`HomeOf::device` is the slab's buffer). The join capture writes no device
   address (`region` lines lose theirs; the arena on Metal is found as the `counts` buffer itself), and the join lab
   places a size op's reference through the blocks it binds (`Loaded::script_ops`). The two sites
   `device-address-arithmetic` matched (3'd (5)) are gone with them.
   The fused joins (`sort_all`, `probe_all`, decision 0100 §9): their job tables hold references, each kernel binds
   `UKL_BLOCKS` and resolves its job's references once at its start (`bound_blocks` on the host). Any device runs
   them (`Fused::can`: a device), so the batch's per-probe path for a device without addresses (`space.rs`'s
   `Job::Each`) is removed.
   The preprocessor's device batch (`pp_on`) names each buffer by its offset in the arena from a base of its own
   (`ARENA_BASE`), on every device; the kernel already read each as the arena's pointer at its offset from `hb`. A
   test kernel that took a tape, a cache, lines and the codes' directory by address
   (`the_view_reads_are_the_hosts_rows`) binds them as buffers.
   Tests: the join program's (`metal_join::tests`, 16) and the node texts read in place (2), on the CPU device and
   on the M3's Metal; the fused joins' (`probe`, 5) on the CPU device and Metal; the view reads and the
   preprocessor's device rungs on Metal.
4. The atoms directory, the `has` sets, the fused joins' job table. Done with 3.
5. The address machinery removed (6 above).
   Done. The device layer gives no address: `Buffer::device_address` is gone, and the backends' own (CUDA's
   device pointer, the CPU's host one) are the crate's, for binding a launch's arguments and naming a copy. A
   buffer's identity is `Buffer::same` (the same object, at the same offset and length), and whether two buffers
   reach a block's memory through one mapping is `Buffer::one_mapping` (the CPU's and CUDA's wraps of the same
   memory are one; Metal's are two resources; OpenCL's may be two images), which the join program's check of a
   block written through two wraps asks. `Device::has_addresses` and `allocations_have_addresses` are gone with
   OpenCL's `AddressProbe`, `ClBuffer::address`, its launch's list of host allocations reached by address
   (`CL_KERNEL_EXEC_INFO_USM_PTRS_INTEL`) and the test of a kernel writing through a table of addresses. Intel's
   unified shared memory stays a kind of allocation, checked at the opening by a kernel writing to one it is passed
   (`writes_host_allocations`). An OpenCL reservation is the host's pages wrapped, each `map` a larger wrap (as
   0731 made it): where the device follows the host's addresses a larger wrap is the same mapping; elsewhere it is an
   OpenCL buffer of its own, as macOS 15's Metal's is, and a launch binds the last (`Reserved::buffer`, a program's
   kit bound again by `Binds::rewrap`), never two. Step 5 first made it a fixed allocation of its first bytes there,
   and a program's arena could not grow (`a_program_cut_from_one_that_parks_reads_its_rows`, step 6). The views are read in place on every device: a tape's home names its
   slab's buffer, the codes' directory and the 16z cache need no address, and the tests that expected no in-place
   reads where buffers had no address (`views_read_on_the_device_are_the_hosts_rows`, the slab batches') expect them
   everywhere. The fused joins and the views' batches run on any device (`Fused::can`, `DocTable::new`).
   The opaque `DeviceAddress` (step 1) is not made: with no address given out of the device layer there is none to
   wrap, and the type system's refusal is `pod_struct!`'s (a pointer is not `Pod`) with the rules'.
   Tests: the join program's, the node texts' and the views read in place (19) on the CPU device; on the M3's
   Metal with the slab batches, the pools' and the fused joins'.
6. Verified: every backend's tests; Apple's OpenCL under 10 concurrent processes; the Radeon; the GB10; CUDA.
   The GB10 after step 5: a run first counted here as its pass (28) ran on this Mac instead, its host not taking the
   command; its own runs follow below.
   Binding whole blocks (2026-12-01). A launch binds a block as its whole buffer: a lease's slot is its region's
   buffer, its offset in `blkd` the region's from the block's first byte (`Binds::new`, `bound_blocks`); a block
   reached through two wraps where neither holds the other is refused. OpenCL binds a row as two arguments, the
   whole buffer and the offset the kernel adds (the shim's `GEN_OUTER_PARAMETER_RWBUFFER`): a sub-buffer was a second
   image of the block's memory, and Apple's OpenCL kept the two apart within a launch (the fused joins' and the
   accel tests' failures there). The CPU device wraps another backend's lease as its region's whole memory and binds
   the lease as a range of it (`on_device`): a wrap of each lease's own bytes was a buffer each, several under one
   descriptor.
   A discrete CUDA device (the V100): the join program's, the node texts', the views read in place, the slab
   batches', the fused joins' and the levels' (32) pass. The M3's Metal: the same set with the pools' and the
   device layer's (45) pass; the M1 Max's Metal the join program's (16).
   Apple's OpenCL (the M1 Max): 6 of the join program's 16 tests pass. The other 10 find an index marked built that
   holds no row: its build read every key as one (its buckets all in the first). At 42291a1289, before step 3, 12
   of 15 passed there, so 7 failures came with steps 3-5. Not the cause, each measured there: the buffers' sync at
   each submission (`RERAIL_OPENCL_SYNCED=1`), how many buffer arguments a kernel binds (34 written, and one
   buffer bound in 34 arguments at its offsets), the reservations (wrapped fails the same), a second OpenCL buffer
   over live pages (none made), `const` rows, and the chain's dispatches (`RERAIL_PROGRAM_BUDGET=1`). Turning off a
   scan's own tiles (`RERAIL_SCAN_OWN_TILES=1`) fails 13 of 16. The Radeon's run was lost with its host.
   Where it came from, each revision's tree run on the M1 Max's OpenCL: step 2 (9123813459) passes 15 of 15; the
   merge of Typing-support after it (2801b8053d) fails 11 of 16 with the same buckets; Typing-support alone
   (045ab9b237) runs no join program on OpenCL (`UnsupportedBackend`). The merge brought 0740's references, which
   the join program then resolved through a table of base addresses in device memory (`JB[r >> 32].p`), meaningless
   to Apple's OpenCL. Step 3'b replaced the table with the bound blocks, and the failures stayed: every reference a
   job record holds names a block the launch binds (`Binds::new`, which would refuse one).
   The cause (read back from the device, as Apple's OpenCL prints nothing from a kernel's `printf`): the merge also
   brought the chain (decision 0674, `ukl/chain.h`), whose finisher runs the next phase itself where it is light
   (`prog_finish`, `JOIN_INLINE`). An index's keys phase wrote its keys (its first thread read its write back), and
   the level sort's first histogram, run by that phase's finisher in the same dispatch, read zeros there: the sort
   ran on stale keys, and the keys reached memory after it, over its output. Apple's OpenCL does not show a group
   the plain writes of another group of its dispatch, fenced or `volatile`; OpenCL 1.2 promises it nowhere, and
   NVIDIA's and AMD's give it. Such a device (one whose sub-groups the shim emulates) is `UKL_DISPATCH_INCOHERENT`
   (`ukl/backend.h`), and there the program runs one phase a dispatch (`JOIN_INLINE` 1): the next is the next
   dispatch's, which sees every write before it. The program's Rust keeps 256 (the host's groups see each other's
   writes); its digests are the source's again. Not the cause, measured: the radix tiles over `volatile` memory,
   the groups past a sort's tiles, the aliasing of the kit's buffers and the blocks' slots (all ranges of one
   buffer).
   The GB10's OpenCL: the join program faulted (`-36`, then `-9999`) in 15 of its 16 tests, from before step 6
   (d314279eef the same) and with or without host addresses (`RERAIL_OPENCL_HOST_ADDRESSES=0`). At step 2 the join
   was `join_phase`; `join_run`, the chained program the merge brought, had not run there. Its arguments were sound
   (each row a range of the kit or a block, the chain's counts at their word), and an unbound reference was ruled
   out (none found, read with the fault avoided). It is NVIDIA's OpenCL compiler (the driver's of 580.95.05), as
   decision 0731 met on the join program before: with the optimizer off (`-cl-opt-disable`) the 16 pass; with
   ptxas's optimization alone off it faults; with the scans' and sorts' code left out it faults, and with the
   stages' left out; registers capped at 128 fault too, and a kernel of a private frame up to 8 KB runs there, so
   neither registers nor the stack. Not the SIMD groups: NVIDIA's warps not inlined fail the same, and so does the
   emulation (`RERAIL_OPENCL_SUBGROUPS=0`). The same source passes under NVIDIA's CUDA compiler on the GB10, and
   on Apple's OpenCL. Found by halves (2026-12-01, the optimizer on): the size scripts' items alone (the other kinds
   passed over) fault (every kind passed over, no fault: its tests fail for the work not done); `size_one` inlined, its
   division guarded, or it alone not optimized (`optnone`) fault; `phase_light` a call faults. `prog_finish` alone not
   optimized passes the 16, and so does `phase_enter` alone a call, optimized: the fault is the optimizer's on
   `phase_enter` inlined into `prog_finish` (the loop over phases passed over as empty, `phase_reset`'s and
   `phase_after`'s atomics). Nothing there is undefined in C that was found. So `phase_enter` is a call on NVIDIA's
   OpenCL alone (`UKL_OPENCL_NV_APART`, ukl/backend.h; inlined elsewhere), and `join_run` is built optimized there as
   everywhere. (Before, `join_run` was built without the optimizer there, `-cl-opt-disable`.) On the way, `ukl_ref` no
   longer adds an offset to no block (0), which C leaves undefined: alone it did not fix the fault.
   The V100's OpenCL (a measurement beside the step, its CUDA being the discrete device's backend): its warp probe
   faulted and its compiler failed to build `join_run` (`-9999`). The probe of whether kernels follow the host's
   addresses (`follows_host_addresses`) faulted first, in a context of its own, and NVIDIA's driver then failed the
   device's own context too: a device not sharing the host's memory is no longer asked. Then its warps are the shim's,
   `join_run` builds, and the join program's 16 tests pass but two (2026-12-01):
   `an_index_past_a_full_directory_goes_in_a_block_beside` and `the_device_reads_a_fork_through_its_base`, a relation's
   descriptor overwritten while its index was built (Q265). The V100's OpenCL buffers are `synced`: the driver's image
   of each block the work names is written back whole into the host's pages at the submission's end, over a word of a
   descriptor the host wrote meanwhile (decision 0731's fault, which the GB10 left by its kernels following the host's
   addresses). A discrete device's OpenCL has no such way out, so this stays open there. (Closed by decision 0751: a
   submission writes back only what its work declared; both pass on the V100's OpenCL since, 2026-12-02.)
   After these (2026-12-01), the step's set (the join program's, the node texts', the views read in place, the slab
   batches', the fused joins', the levels', the pools', the device layer's and OpenCL's own, and the join program's
   digest; 46) passes on each: the GB10's OpenCL and its CUDA, the CPU device, the M3's Metal, and Apple's OpenCL on
   the M1 Max at 10 tests at once. The V100's CUDA: the join program's, the node texts' and the views read in place
   (19) pass. Not run: the Radeon, its host unreachable (two runs lost with it).

## Amended 2026-12-02: a program cut at its blocks, one atoms directory a batch, fewer atoms blocks

The dead-code run on `all` bound by `logic --metal` stopped at "a program reaches 39 blocks, past the 20 a launch
binds", before and after the sealing changes of 0622 (41 blocks before them; 21 with every relation sealed). Its
blocks, by kind: eleven atoms directories of 80 KB, one a stage; five pending atoms blocks; the rest chunks, facts,
scratch and leases. Three changes, each a cause:

- A batch's atoms directory grows in place (`AtomsDir::grow`, `DevAtoms::grow`): the store's atoms appended to the
  same runs move its entries' ends, and every job of the batch, queued or launched, reads the one directory. Before,
  each stage that read symbols after an atom was interned made a directory of its own, a block each.
- The pending atoms start at 8,192 and each next block has four times the last's room (`PENDING_GROWTH`; 0478 step
  2a, twice the last before): five blocks on this run become three. Their pages are taken as atoms are appended.
- A job whose blocks would take its program past the 20 slots, with the most blocks a program's own buffers have
  taken (`OWN_BLOCKS`, at least 8), cuts the program (`Batch::cut`): the work encoded so far launches on its own,
  as a cut at a grown wrap does. A program of rounds (`again_on_rewrap`) is one launch and is not cut; with the two
  changes above its largest bound 20. The run cut 5 programs.

The run completes on Metal. Its findings are not the CPU's (16,042 against 14,668), and differ from run to run on a
subset of `all` (3,893 and 5,462 against the CPU's 3,662) with the binary from before these changes as well, which
gave 3,893 where it did not stop at the slots: the device's waves (`RERAIL_DEVICE_WAVES=off` gives the CPU's rows;
`RERAIL_DEVICE_JOINS=off` does not), not the blocks.

## Amended 2026-12-02: the delta executor's blocks in regions

Ported from the abstraction-design branch, the delta executor (AD-001 to AD-016) binds its blocks under the same
20 slots. Its wave's first launch (`wave_source`) reached 27 blocks, and the ladder's `k0_pass` 33: each block of its
directory was memory of its own, a descriptor each. The user chose 3'a's answer for it: "the directory places small
blocks (scratch, runs, symbols) in a few shared regions, so many blocks are one descriptor".

- A directory made `with_regions` (every run's, `Bench::on`, and every check's) makes each block of at most a
  quarter of a region as a chunk of one (`dir::DirRegion`: a block of 64 MB, 16 MB where the directory keeps copies
  in a device's domain, with a free list). The chunk's block is `Block::over` a backing that names its region
  (`Backing::outer`): its ledger is named by the region's (`Ledger::named`), and a device binds the region's buffer,
  made once, at the chunk's offset (`Block::device_buffer`), never a wrap of the chunk's own pages.
- A block let go gives its chunk back to its region, for the next block of its size, and a new block takes the first
  room in the oldest region. Without that, a trace's long-lived layers lay in the regions of the times each was made:
  the ladder's `k0_pass` reached 29 chunks, made from the bench's first blocks to its last, and 4 blocks of their own.
- That was not enough: a trace's layers outlive the blocks made beside them, so each kept a region of its own era
  alive, and the ladder's `docs_of` (R12's documents) still reached 28 chunks in more than 20 regions. The blocks
  that become traces' layers (a trace's runs, `consolidate`'s and a fold's outputs) are made in regions of their own
  (`dir::LAYERS`, `Directory::set_group`), apart from the blocks an operation makes and lets go. A group a trace
  was tried first: the wave's first launch writes the runs of 8 traces, which then took 8 regions.
- In a device's domain a region has one copy (`Directory::copy_for`, the device's `replica` of the region's bytes),
  and a chunk's copy is its range of it (`region::MirrorRange`, `Mirror::upload_at`).
- A slot binds a buffer whole, at the offset of the whole buffer's first byte in its descriptor (`DeviceSlots::bind`):
  every block of the descriptor resolves within it, whichever was bound first.
- A new block over a backing that may hold earlier bytes is made zero where it does (`Directory::adopt_new`, as
  `grow_body` was): the runs index reads its empty slots as zero.

Each operation's twin check, the boot runs on the device's memory and on replicas within a 192 MB budget, and the
ladder on the device and mixed pass with every launch at 20 blocks or fewer.
