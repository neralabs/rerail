# 0760: The JIT's region starts recomputed for each set; its strided loads and stores

Status: accepted (2026-12-02).

After decision 0759, `label_parents` on the M3 at w8 was 259 instructions a node in the JIT, against the AOT's 89.
This round read the hottest code in a w8 profile for what has no counterpart in the AOT's Rust. Most of it sat in
the pointer-jumping loop: a loop of 32 rounds inside the loop of rounds between barriers.

## An inner loop was a region of its own (`ssa::regions`)

A chunked kernel (w < 32) runs each region for one chunk after another, and keeps the values live at a region's
start in the save area. The inner loop has no barrier and no group-wide decision (`group_decisions` marks only the
outer loop's test). Yet each of its rounds stored its vectors to the save area, tested the chunk loop's state, went
back through the dispatch and read them all again. Its header was a region start.

The cause was in `regions`' fixed point, which never cleared its labels. On its first pass the outer loop's header
took its entry's label, and so did the inner loop's blocks. Once the outer header became a start (`Join`), the
inner header saw `Join` from the outer header and the stale entry label on its back edge, and became a start too.
Recomputed from no labels, every block of the inner loop has the outer header's label.

`regions` now computes the labels from none for each set of starts. It adds one start at a time, the first block
in reverse postorder whose predecessors differ, until none differ. In `label_parents` the full-lane function's
starts are now block 175 only (they were 175 and 176), and the other function's are 180, 181 and 202 (they were 180
to 183 and 202).

Test: `tests::a_loop_inside_one_with_a_barrier_starts_no_region`. The same kernel, with the inner loop and
unrolled, must have as many region starts, and both run as interpreted at every width. Without the fix it fails, 4
starts against 2.

## Strided loads and stores (`cl::Cg::strided`)

A lane's address that is `lane 0's + j * step` (its `Steps`) took one of two forms. Where `step` was the element's
size, the address was contiguous and took a vector load. At any other stride it was an `Rp::At` gather: for each
lane, take its index out of the vector (`mov w, v.s[k]`), then scale and add it (`add x, base, w, lsl #2`). The
AOT's Rust reads a stride as one base pointer and a constant offset for each lane (`vld1q_lane_u32` at `t + j *
128`, `vst1q_lane_u32` likewise). The pointer jumping's `shared[lid * 32 + k]` and `parents[gid * 32 + k]` are
such strides, 128 bytes apart.

- **A load where every lane runs:** lane 0's address once, and each lane's load at its constant past it
  (`load_lane` from `base + j * step`).
- **A store:** where every lane runs, each lane's store at its constant offset (`str w, [x, #j*step]`). Under a
  mask, each lane's constant past lane 0's, selected against the scratch area as before.
- **A masked load:** as the AOT does, a branch on whether every lane of the chunk runs (`vall_true` of the mask's
  parts). If they all run, the strided loads; else the gather as before, because a lane that does not run (a
  bound's test) may have no place to read. Only where the chunk fills its registers (`w >= 4`), for lanes of 4 and 8
  bytes.

Tests:
- `tests::loads_and_stores_evenly_apart_are_each_a_constant_past_the_first`: full loads, a full store and a masked
  store, each a lane's row of 12 words apart. At 4 to 32 lanes the code scales no lane's index into an address: at
  most the kernel's own 5 such addresses, where the old forms had 1 to 3 a lane.
- `tests::masked_loads_evenly_apart_read_a_stride_where_every_lane_runs`: masked loads where some chunks run all
  their lanes (`lid < 37`) and where none do (`lid % 3`). Both run as interpreted at every width.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0759) | regions | + strided |
|---|---|---|---|
| M3, instructions a node, w4 | 354 / 390 / 376 | 284 / 322 / 306 | 277 / 315 / 299 |
| M3, instructions a node, w8 | 259 / 290 / 294 | 218 / 249 / 252 | 211 / 243 / 247 |
| M3, instructions a node, w16 | 224 / 252 / 287 | 195 / 224 / 258 | 187 / 216 / 250 |
| M3, instructions a node, w32 | 208 / 224 / 312 | 208 / 224 / 312 | 200 / 217 / 305 |
| Zen 5, JIT w8, ns a node | 17.3 / 18.4 / 19.7 | — | 14.0 / 15.3 / 16.5 |
| Zen 5, JIT w32, ns a node | 12.5 / 12.6 / 20.2 | — | 11.5 / 11.8 / 18.9 |

The region fix changes only chunked kernels, so w32 is unchanged by it. The AOT on the M3 is 89 / 111 / 95.

## Seen, not in `label_parents`

A lane's division by a constant that is not a power of two goes through `f64` (`scvtf`, `fdiv`, `fcvtzs`) where a
multiply-high would do. `label_parents` has none, so it is not in this round.
