# 0764: UglyKL on WebGPU: the kernels' census

Status: accepted (2026-12-03).

Decision 0753's step 5 is WGSL, after counting how many kernels can run on it. Decision 0440 §3.4 set the route: a
back end of UglyKL's IR, not the C macros, since WGSL is not a C dialect. This record is the count.

## What WGSL lacks

The new module `ukl_vec::wgsl` reads a kernel's vector tape (after inlining, with its levels). For each kernel,
`census` counts what WGSL either does not have or has only as an extension:

| Need | WGSL | Counted as |
|---|---|---|
| 64-bit floats | none | block |
| A pointer written to a buffer or to threadgroup memory | none (and never allowed here) | block |
| A wait on another group's progress (`Yield`, a grid barrier's) | no promise that groups run together | block |
| SIMD group operations (ballot, shuffle, reductions, lane id) | the `subgroups` extension, at a size the device picks: these need 32 | extension |
| Arithmetic of 64-bit integers that are not addresses | none | a pair of 32-bit words |
| Byte and halfword reads of a buffer or of threadgroup memory | words only | a word's read and a shift |
| Byte and halfword writes there | words only | a word's atomic `and` and `or` |
| A pointer kept in a lane's frame | no pointer as a value | its buffer's number and an offset |
| A copy of bytes between memories | none | a loop of words |
| A `switch` case falling through | none | written out |
| A barrier under a condition not the dispatch's own (`Level::Uniform`) | refused by WGSL's uniformity analysis | the condition through `workgroupUniformLoad` |
| More than 8 storage buffers, more than 16 KiB of threadgroup memory | WebGPU's default limits | buffers packed, or a higher limit asked of the adapter |

A kernel's fit (`wgsl::Fit`) is one of:

- `Core`: none of these needs.
- `Emulated`: only costs.
- `Subgroups`: also the extension.
- `Blocked`: any block.

## The count

`tests::wgsl_census_of_the_trees_kernels` (ignored: it measures) reads every `.uglykl` file in the tree (2026-12-03):

| Fit | Kernels |
|---|---|
| Core | 34 |
| Emulated | 41 |
| Subgroups | 28 |
| Blocked | 0 |
| Not read | 20 |

None is blocked: no kernel uses 64-bit floats, writes a pointer to device memory, or waits on another group.

Of the 20 not read:

- 13 files lowered on their own fail. They are pieces the engine assembles with other text: `pp_*.uglykl`, `join.uglykl`,
  `join_sort.uglykl`, `block_common.uglykl`, `match_tests.uglykl`.
- 7 kernels the vectorizer refuses: a sync point some SIMD group lanes skip. These are `label_micro`, `tier1`'s six
  `json_t1_*` kernels and `json_t2_long`. That is the CPU path's question, not WebGPU's.

The largest kernels are also the ones furthest from core WGSL, with every kind of emulation at once:

- `join_stages`' `axis_count` and `axis_write`: about 2,000 64-bit integer operations, 25 buffers, 4 fallthroughs.
- `batch_runtime`'s `run_batch`: 72 copies, 32 buffers.
- `label_passes`' kernels.

The 64-bit counts are upper bounds on real 64-bit data. Most of them are `size_t` offsets into a buffer, and WebGPU
binds at most 4 GiB, so offsets fit in 32 bits. The back end can narrow an offset where it is only ever added to a
buffer's address.

## What follows

The back end writes WGSL from the vector tape, a thread at a time. WGSL runs SIMT itself, so there are no masks, and
the tape's control flow is already structured. The plan:

1. A pointer is a buffer's number and a byte offset. The buffer is known where a pointer has one origin (a kernel
   parameter), and is a `switch` over the bindings where it does not.
2. A lane's variables whose address is never taken become WGSL variables. The rest of its frame is a private array
   of words.
3. The costs as in the table, then subgroups.

Each kernel the back end writes is checked against the CPU path's results, `Core` kernels first.
