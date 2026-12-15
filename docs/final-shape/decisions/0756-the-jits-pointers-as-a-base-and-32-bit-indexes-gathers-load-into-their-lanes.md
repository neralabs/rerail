# 0756: The JIT's pointers as a base and 32-bit indexes; gathers load into their lanes

Status: accepted (2026-12-02).

Decision 0755 found where the JIT's excess over the AOT goes at w32 on the M3: spills are 58% of it, and lane moves
35%. Most of it was 64-bit per-lane pointers. The JIT made each one as two 64-bit vectors per four lanes, which it
then took apart lane by lane. The AOT keeps such a pointer as `At { base, idx, scale }`: one uniform base, and the
32-bit index of each lane. This record gives the JIT the same form. It also gives a gather a load that goes straight
into its lane.

## A pointer as a base and each lane's 32-bit index (`Rp::At`)

`cl`'s value forms gain `Rp::At { base, idx, from, scale, iota }`:

- **`base`:** a uniform 64-bit value.
- **`idx`:** the lanes' 32-bit integers, in 32-bit lanes.
- **`from`:** the index's type, which gives sign or zero extension.
- **`scale`:** a constant.

Each lane's value is `base + extend(idx) * scale`.

It is made by:

- a frame variable's address (`FrameAddr`): the frame's start, with the lane number as an iota index, scaled by the
  stride;
- a widening `Cast` of 32-bit lanes to 64 bits: base 0, scale 1;
- `+` or `-` of a uniform value, which changes the base;
- `*` by a constant, or `<<` by a constant, which changes both base and scale.

A load or store of each lane then makes only that lane's address: extract its index, extend it, scale it, and add
the base. The extend and scale fold into AArch64's `uxtw #k` addressing. The AOT does the same. Any other use makes
the 64-bit lanes once (`at_lanes`), cached for the block. The save area keeps an `At` across regions as its base and
index parts (kind 3).

## A gather's lane loaded into its vector (`load_lane`)

Before this, a gather built each part as a splat of lane 0's load, then an `insertlane` of each other lane's load.
Cranelift's e-graph places pure instructions at their first use. So the `insertlane` chain sank after all the loads,
and 32 loaded scalars, with their addresses, were live at once and spilled. At w32 on the M3, one gather of
`label_parents` took 197 instructions for 32 lanes. Each lane was an extract, an address add, a load, and a store of
both the loaded value and the address to the stack.

rerail's Cranelift gains `load_lane x, p, Idx`: `x` with lane `Idx` loaded from `p`. It can load, so it keeps its
place among the other loads, and each lane's value goes into its vector at once.

- **AArch64:** `ld1 {vN.T}[k], [xA]` (`VecLoadLane`). The lane goes in `Q:S:size`; its encoding was checked against
  llvm-mc at each lane size.
- **x86-64:** `pinsrb`/`pinsrw`/`pinsrd`/`pinsrq` from memory. At 256 bits, `split_wide` loads the lane into the
  half that holds it, as it does for `insertlane`.

`cl`'s `gather` uses it for lanes of 4 and 8 bytes that fill the register's lane: lane 0 is a splat of its load
(`ld1r`), and each other lane is a `load_lane`.

## A fault it exposed: `PreserveAll`'s restores at 256 bits

On the Zen 5 at w8, gathers of 8-byte lanes gave wrong parents for `records`. The IR and the gather's own machine
code were both correct. The fault was in decision 0755's patch to x64's frame code:

- `gen_clobber_save` aligns each vector register's offset to 32 bytes within the clobber area;
- `gen_clobber_restore` aligned the offset from `rsp`.

Upstream, at 16 bytes over a 16-byte-aligned base, the two agree. At 32 bytes over a base such as `0x450`, each
vector register was restored from 16 bytes above where it was saved. So a `PreserveAll` callee returned its caller's
vectors corrupted wherever it clobbered them. Which registers it clobbered depended on register allocation, so the
fault came and went with unrelated changes. The restore now computes each offset as the save does.
`wide_tests::a_preserve_all_callee_restores_whole_vectors_from_where_it_saved_them` fails without the fix.

## Measured

`label_parents`, ns a node (records / numbers / random), from `paths::the_label_parents_on_each_cpu_path`:

| | before `At` | `At` | `At` + `load_lane` |
|---|---|---|---|
| M3, JIT w32 | 14.8 / 15.6 / 21.2 | 13.7 / 15.8 / 19.7 | 11.9 / 12.6 / 17.8 |
| M3, instructions a node, w32 | 268 / 287 / 391 | 269 / 287 / 393 | 248 / 266 / 367 |
| Zen 5, JIT w32 | — | 18.1 / 18.6 / 30.6 | 15.7 / 15.9 / 25.2 |
| Zen 5, JIT w16 | — | 17.5 / 18.5 / 22.3 | 16.0 / 16.9 / 20.5 |

The AOT on the M3 is 4.3 / 5.4 / 4.8 ns a node. The JIT is now 2.8 / 2.3 / 3.7 times the AOT, against 3.2 / 2.7 /
4.2 times before.
