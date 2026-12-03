# 0765: UglyKL on WebGPU: the WGSL back end

Status: accepted (2026-12-03).

Decision 0764 counted what WGSL lacks for each kernel. This record is the back end that writes the kernels as WGSL:
`ukl_vec::wgsl::write`. Its runner is the new crate `rerail-ukl-webgpu`, which validates with naga and runs on wgpu.

## How a kernel is written

The writer reads the kernel's vector tape: the same bodies, levels and frame places the CPU paths compile. It writes
WGSL a thread at a time. WGSL runs SIMT itself, so the masks are not needed.

- **The frame.** A thread's frame is a private array of words, at the places the vector tape gives a lane's
  variables. Each body of the tape is a WGSL function of its frame's base. A call's frame starts past its caller's
  region, as in the code tape (`code`). The arguments are a binding of words (binding 0), copied to the frame's
  start; `Shader::arguments` lays them out.
- **Pointers.** A pointer is two words: its space and its byte offset. Space 0 is an integer (a null pointer, or an
  offset made a pointer); 1 is the frame; 2 is threadgroup memory; 3 is the program's constant memory; 4 + i is the
  kernel's i-th pointer parameter's buffer. A pointer is never a device address, so a pointer that a kernel keeps in
  its frame is that pair too. Pointer arithmetic is on the offset. A pointer parameter's argument is its buffer's
  space and offset 0.
- **Memory.** Every memory is words, read and written by one function a space (`wld`, `wst`) that switches on the
  space. A byte, a halfword or an unaligned word is its words' bits: a read of one or two words and shifts; a write
  of a masked word or two.
  - In a kernel with atomics or narrow writes, threadgroup memory and the buffers it writes are `atomic<u32>`. A
    masked write is then an atomic `and` and `or`, so another thread's bytes in the same word survive.
  - The program's constant memory is a constant array.
- **Types.** A `bool` is a `u32` of 0 or 1. Integers of 8 and 16 bits are `u32` and `i32`, normalized after each
  operation as `ops::norm` normalizes them. A 64-bit integer is two words, low first; its operations are functions,
  division a loop of 64 steps. There are no 64-bit floats (none in the tree, 0764).
- **Control.**
  - An expression's effects are statements, in the tape's order, each value a `let`.
  - `&&`, `||` and `?:` evaluate their second operand under an `if`.
  - Loops are WGSL `loop`s. A `for`'s step is its `continuing`, and a `do`'s condition is a `break if`.
  - A `switch` is the index of the case it starts at, then one pass of a loop through the cases from there. A
    `break` leaves the loop. A `continue` sets the switch's flag and breaks out, and the flag continues the loop
    around it. So a fallthrough is the next case's `if`.
- **The SIMD group.** These use WGSL's subgroups:
  - ballots, shuffles (each kind), sums, minima and maxima;
  - the lane: `subgroup_invocation_id`.

  UglyKL's SIMD group is 32 lanes, so the runner refuses a kernel with subgroup operations on a device whose
  subgroup is not 32. It measures that size with a probe kernel, because an adapter on Metal reports 4 to 64 (its
  width is per pipeline). WGSL has no subgroup barrier: a subgroup's invocations run together on these devices, and
  `SubGroupBarrier` writes nothing.

  naga 30 (wgpu's) does not parse `enable subgroups;` yet; with the device's feature it takes the operations
  without it. `Shader::web` puts the directive in, for a browser.
- **Sizes.** The workgroup's size is three `override` constants, set at the pipeline. Threadgroup memory is the
  kernel's own, plus the `local` bytes the writer is given.

## Results (2026-12-03)

**The tree's kernels.** `tests::wgsl_sweep_of_the_trees_kernels` (ignored: it measures) writes every kernel the
vectorizer reads and validates each with naga. Of 103, all 103 are written and valid:

| Census fit (0764) | Kernels |
|---|---|
| Core | 34 |
| Emulated | 41 |
| Subgroups | 28 |

**Runs on the M3's GPU (Metal, through wgpu).** Each run's buffers are compared with the CPU interpreter's
(`rerail-ukl-webgpu`'s tests; `ukl_label`'s `paths`):

- **The explorer's kernels:** `fill`, `count_kinds`, `cold` (a called function), `tg_histogram` (threadgroup memory,
  atomics, barriers), `group_sum`, `simd_scan`, `block_scan` and `ballot_compact` (subgroups). `ballot_compact`'s
  values are compared as a set, since its groups' order is their atomics'.
- **The `gpu` crate's library tests, with its inputs:**
  - `t_loads`: every width, every address, bit fields.
  - `t_stores` and `t_word_stores`: unaligned stores beside other threads' bytes.
  - `t_bits`: 64-bit counts and high products.
  - `t_simd` and `t_group`.
- **`label_parents`:** on the three documents of decision 0763 (records, numbers, random), every document's parents
  are the CPU's. It reads its documents through its block row and slots, offsets in its buffers, so it needed
  nothing of its own.

One bug was found by the runs, not by naga: a `bool`'s load read its whole word, so a byte beside it, written by
another call, made it true. It now reads its byte.

## Limits

- **Performance is not measured.** The runner makes a new pipeline for each run. `label_parents`' first run took
  5.5 s, mostly compiling the pipeline; later runs took about 26 ms with buffer copies. A frame of words in private
  memory, memory through a switch on spaces, and atomic words in kernels with atomics all cost. Measuring them is the
  next step, against Metal's own path for the same kernels.
- **Offsets are 32 bits:** at most 4 GiB a buffer, which is WebGPU's own limit for a binding.
- **A pointer made an integer and back** keeps only its offset. Its space is lost.
- **Not yet run in a browser.** wgpu's Metal is the device here, and Tint's uniformity rules are stricter than naga's.
  A barrier under a condition that varies (0764's `uniform-load`) passes naga, and would need its condition through
  `workgroupUniformLoad` for Tint.
