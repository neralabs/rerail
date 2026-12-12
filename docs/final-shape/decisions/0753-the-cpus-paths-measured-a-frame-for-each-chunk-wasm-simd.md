# 0753: The CPU's paths measured; a frame for each chunk; wasm's SIMD as a target

Status: built (2026-12-02), in rerail-ukl-vec (`cl`, `exec`, `rs`, `ssa`), rerail-ukl-lanes (`wasm`, `each`,
`x86`), rerail-ukl-rust (`label_parents_avx2_w8`, `label_parents_avx512_w16`, `label_parents_wasm_w8`) and
rerail-ukl-label (`kernels`, `counts`, `paths`).

## The user's request (2026-12-02)

The opportunities on the UglyKL SIMD CPU paths: the JIT using SIMD properly, the AOT Rust's SIMD, wasm with SIMD,
WebGPU, and all of it in the explorer. The user: "work through all of these":

1. Measure the JIT against the AOT Rust, and AOT x86 on the Zen 5 host.
2. AOT wasm SIMD: a new target built the same way as x86.
3. Add the JIT and wasm stages to the explorer, running wasm live.
4. JIT improvements driven by step 1's numbers: widths per region first, then 256- and 512-bit types.
5. WGSL, after counting how many kernels can run on it.

This record holds steps 1 and 2 and the faults they found.

## 1. The measurement

`label_parents` (the label passes' parents, decision 0749's gate) over the gate's three documents, each path's parents
checked against the host's read. rerail-ukl-label's `paths` test (ignored: it measures) runs it:

- the AOT Rust of the processor (`rerail_ukl_label::kernels`): NEON at 8 lanes on aarch64; AVX2 at 8 and AVX-512 at
  16 on x86-64, each where the processor has its features;
- the JIT (the kernel's SSA compiled by Cranelift, `Exec::Ssa`) at 4, 8, 16 and 32 lanes, and the width its register
  pressure chooses (`pressure::width`), marked.

It counts the thread's instructions (`counts`: `thread_selfcounts` on macOS, now `perf_event_open` on Linux) and times
the fewest of five runs.

On the m3 (instructions a node, then ns a node):

| | records | numbers | random |
|---|---|---|---|
| host read | 106.1 | 493.7 | 132.4 |
| AOT NEON w8 | 89.1 (4.7 ns) | 110.6 (6.0 ns) | 94.8 (5.3 ns) |
| JIT w4 (chosen) | 430.9 (40.4 ns) | 472.2 (42.5 ns) | 456.3 (43.4 ns) |
| JIT w8 | 322.3 (26.1 ns) | 357.9 (27.2 ns) | 363.4 (29.8 ns) |
| JIT w16 | 288.6 (19.9 ns) | 320.7 (21.0 ns) | 364.1 (24.1 ns) |
| JIT w32 | 272.3 (15.5 ns) | 290.8 (15.7 ns) | 395.9 (22.2 ns) |

On the Zen 5 host (an AMD EPYC 9B45, a cloud guest): its kernel refuses the counter (`perf_event_paranoid` 4), so
times only (ns a node):

| | records | numbers | random |
|---|---|---|---|
| AOT AVX2 w8 | 53.3 | 98.9 | 55.2 |
| AOT AVX-512 w16 | 74.8 | 142.9 | 80.3 |
| JIT w32 | 23.3 | 24.1 | 38.5 |

What they say:

- **The JIT is 3 to 4 times the AOT Rust's instructions on the m3, and 3 to 8 times its time.**
- **The width the JIT chooses is its slowest.** The pressure model ranks 4 lanes cheapest (29,021 cycles a lane
  against 35,735 at 32), and 32 lanes run 2.6 times faster. The model does not count a chunk's calls (a call of
  `clif_f16_get` a node read is 8 calls at 4 lanes, 1 at 32) and counts 32 lanes' spills high. Step 4 starts here.
- **The x86 AOT Rust is 10 times NEON's time, and slower than the JIT at 32 lanes** (point 5).

## 2. Faults the measurement found, fixed

### A frame for each chunk (`cl::Places::cframe`)

Below 32 lanes the JIT runs a cross-lane kernel's SIMD group as chunks: each region of its code (between barriers and
exchanges) runs for one chunk, then the next. The frame (the lanes' variables, `FrameAddr`) is laid out by
variable, each lane's copy at `base + lane × stride`, and variables whose lifetimes do not meet share bytes. That is
sound when the lanes run in step. In chunks it is not: in `label_parents`, `tape_batch`'s temporary copies (72 and
80 bytes a lane) and `phase_parents`' copy of the view `d` (136 bytes a lane) share bytes. Chunk 1's temporaries,
written after chunk 0 had copied its `d`, land on chunk 0's lanes of `d` (the strides differ). After the barrier
chunk 0 read the tape's block pointers as its view, and so wrong parents, or a fault in `clif_f16_get`.

Each chunk now runs on a copy of the SIMD group's frame of its own:

- the chunk loop sets `fp = frame + chunk × cframe` (`Places::cframe`, the bytes of one copy);
- the runtime allocates a copy for each chunk (`exec`, 32 / width copies) and writes the parameters into each;
- a callee's frame is placed relative to `fp`, so it is in its chunk's copy too.

The memory is 32 / width times the frame: the price of chunks that run regions in turn.

`a_structure_in_the_frame_read_after_a_barrier_is_each_lanes` (rerail-ukl-vec) holds it at every width: a smaller
structure's copies, dead before a 136-byte one kept across a barrier, as `tape_batch`'s are. With one frame for all
chunks it fails at width 1.

Before this, every width of the JIT below 32 gave wrong parents or faulted on the gate's documents; now each gives
the host's.

### A uniform atomic that reads only (`ssa::atomic_once`)

`ssa::splits` counted a uniform atomic as two regions (the lane that does it, then the rest), and `cl` emitted a
uniform atomic load as one plain load with no split: the region after it was missing (a panic in `start_block`).
`ssa::atomic_once` is now the one rule for both: an atomic is done once for the SIMD group only where it changes its
word (not a load, not an atomic that leaves its word, not an unread exchange or store), and only then splits.
`ssa::leaves_word` moved from `cl` to `ssa` with it. A region `ssa::regions` names that the code made none for is an
error naming the instruction, not a panic.

### The x86 Rust's saved values (`rs`, `slot`)

A phase's saved value had `32 × p` bytes, `p` being the registers a value takes: 8 bytes a lane on NEON's 4-lane
registers, half that on AVX2's 8-lane ones and a quarter on AVX-512's 16-lane ones. Saved 64-bit values overlapped,
and the x86 `label_parents` faulted. A slot is now `8 × w` bytes, 8 a lane. NEON's text is unchanged, byte for byte.

## 3. wasm's SIMD as a target

`rs::Target::Wasm`: wasm's 128-bit SIMD (`simd128`), a register of 4 lanes of 32 bits: NEON's own shape. So it is
built as x86 is (decision 0747):

- **The vocabulary** (`rerail_ukl_lanes::wasm::simd128`) is NEON's names over `core::arch::wasm32`: `v128` for
  every register type, each element-wise operation wasm's instruction. What wasm has no instruction for is each
  lane's:
  - a shift by each lane's own count (wasm shifts every lane by one count, taken mod 32);
  - a constant right shift by 32 (0, or the sign, as NEON's).
- **The preludes** (`wasm::w4` to `w32`) are the generator's, as NEON's and x86's are.
- **The lanes' macro** (`each::lanes`) and the vocabulary's test macro are shared by x86 and wasm: one definition.
- **Features.** The text's functions carry `#[target_feature(enable = "simd128")]` (`rs::for_target`).
- **A kernel's Rust.** `label_parents` at 8 lanes (`label_parents_wasm_w8`), checked in beside AVX2's and AVX-512's
  (`the_label_parents_kernels_rust_on_other_targets_is_the_checked_in_one`, `rs::kernel_for`).
- **The explorer** shows each kernel's wasm Rust as a stage.

rerail-ukl-lanes' tests run as wasm under wasmtime (`--target wasm32-wasip1`, `-C target-feature=+simd128`, 15
tests, the vocabulary's among them). The tests that start threads (wasip1 has none) and those of a read-only page
(no `mmap`) are not built there.

rerail-ukl-label's gate runs as wasm too: `label_parents_wasm_w8` gives the host's parents on its three documents
(`kernels` has it on wasm32). What that took:

- the JIT's measurement (`paths`) and its dev-dependency on rerail-ukl-vec are not built on wasm (Cranelift's JIT
  has none);
- rerail-vector's probe's origin (`base`) is 0 on wasm, where code has no load address (`dladdr`);
- rerail-ukl-rust's join program holds its 240-byte jobs where pointers are 64 bits (C's layout there);
- the tape format's lz4 is C: the wasm build names a C compiler with wasm's back end for that target alone
  (`CC_wasm32_wasip1`, Homebrew's clang; the farm's wrapper has none).

## 4. The explorer's JIT and wasm stages, and wasm runs

The explorer's data (`examples/explorer.rs`, now with `test-hooks`) holds:

- the JIT's machine code of each kernel (each function's, `cl::compile_listed`, at the width its pressure chooses);
- each kernel's wasm Rust (one SIMD group of 32 lanes);
- a run for each kernel that can run as wasm (`RUNS`: eight of the ten; `follow` reads the tape's block rows and
  `tile_mma`'s Rust is refused): its groups, its inputs (a fixed pattern) and each output's words by the interpreter.

The page holds the eight kernels' wasm as one module, and runs a kernel's on its run's inputs in the browser, checked
against the interpreter's outputs. Each of the eight gives the interpreter's outputs (checked under Node too).

## 5. The x86 AOT Rust's cost

The AVX2 kernel is 80,000 instructions, against NEON's 18,000 (the timed test binaries, disassembled). AVX-512's is
150,000. AVX2's has 1,024 calls, NEON's 109.

Of AVX2's calls, 770 are `_mm_loadu_si128` and 218 the lanes' mask maps (`cmap2` by `from_fn`, NEON's 109). Its
`cmovb`, `sub` and `cmp` (about 5,000 each) are not in NEON's.

The prelude's own loads and stores are now plain unaligned reads and writes (`read_unaligned`), not the intrinsics'
calls. The time did not change: the 770 calls are the library's (rerail-simd's x86 chunks, `ld`).

Not the cause: the library crates' baseline features. rerail-simd picks x86's instructions at compile time
(`cfg(target_feature)`: SSE4.1's 32-bit minimums and products, AVX2's per-lane shifts), and the crates are built for
baseline x86-64. The whole build for x86-64-v3 (`-C target-cpu=x86-64-v3`) times the same, to 0.5 ns a node.

Open: why the x86 Rust takes 10 times NEON's time. The Zen 5 guest refuses the counter and `perf`, so the next look
needs a host that allows them.
