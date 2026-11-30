# 0749: No address in device memory: slab slots and offsets

Status: in progress (2026-11-30). Enforces decision 0260 §1 and 0266 §3 on every backend.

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
3. **`SlabRef`** is one 64-bit word: the slot in its top 8 bits, the offset in the slab below; 0 is none. A
   `TapeView`'s `at` is its document's offset in its slab and `at_high` that slab's slot; `source` and `source_high` the
   same for its source. The reads (CLIF, written once, decision 0310) resolve a view against the slot table they are
   given, on every reader: the CPU executor, the JIT, the kernels and SQLite's virtual tables.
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
2. `TapeView` slots; the CLIF reads take the slot table; `DocViews` and the 16z cache bind slots.
3. The join program: `Job` and its records of `SlabRef`s; the kernels bind slots and resolve at a job's start; size
   scripts, sort and scan descriptors by slot and offset; `Rebase`/`readdress` removed.
4. The atoms directory, the `has` sets, the fused joins' job table.
5. The address machinery removed (6 above).
6. Verified: every backend's tests; Apple's OpenCL under 10 concurrent processes; the Radeon; the GB10; CUDA.
