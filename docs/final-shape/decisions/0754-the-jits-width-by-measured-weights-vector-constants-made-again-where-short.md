# 0754: The JIT's width by measured weights; vector constants made again where registers run short

Status: built (2026-12-02), in rerail-ukl-vec (`pressure`, `cl`) and the vendored Cranelift (`remat_vector_constants`).

Step 4 of the user's request in decision 0753 ("JIT improvements, driven by step 1's numbers: widths per region
first, then 256- and 512-bit types"), its first part: the width the JIT chooses. Decision 0753 found it chose 4 lanes
for `label_parents`, its slowest width, 2.6 times 32 lanes' time.

## 1. What the model missed

The pressure model (`pressure::lane_cost`) costs a lane of the kernel's work at each width. At 4 lanes or more, a
lanes operation is the same vector instruction a lane at every width; what changes with the width is the uniform
work (shared by the width's lanes) and the spills. Its old weights:

- a uniform operation, load or branch a quarter of a cycle (four integer instructions a cycle);
- each register past the target's at a loop's peak a store and a reload (two thirds of a cycle), each time round.

With those, the uniform work was too cheap to matter, and 32 lanes' spills (4,671 registers a lane at a loop's peak,
against 59 at 4) decided: 4 lanes. Measured, a uniform operation costs far more than a quarter of a cycle. Its
branches dominate (30,661 of `label_parents`' 50,424 uniform operations, each times how often its block runs,
19,023 of them on whether any lane is on: a mask's reduction and its move out to a register, on the chain to the
branch). Most of the peak's registers are spilled outside the loops that do not read them.

## 2. The parts and their weights

`LaneCost` is now the work a lane by part (`pressure::lane_parts`), and `Weights` the cycles of each
(`pressure::WEIGHTS`), apart:

- uniform work split into operations, values that take no work (constants, arguments, parameters: a register or a
  move), loads, branches and jumps, and branches on whether any lane is on;
- spills split into a loop's peak, and the registers of the values it carries round (its header's parameters) past
  the target's;
- calls, for each of a width's sets of lanes, and the registers live across them (before, not costed).

`pressure::parts_json` prints a kernel's parts at a width; `width_times` (rerail-ukl-vec) and `paths`
(rerail-ukl-label) print them beside each width's measured time, the data the weights are fitted to.

The weights were fitted on the M3 (the profiling build) to four kernels' times at each width:

| kernel | 4 | 8 | 16 | 32 | fastest |
|---|---|---|---|---|---|
| `label_parents`, records (ns a node) | 39.2 | 24.1 | 18.5 | 14.5 | 32 |
| the split-float product (us a launch) | 33.0 | 18.6 | 13.3 | 9.9 | 32 |
| few values | 25.5 | 23.5 | 23.1 | 23.8 | 16 (8 to 32 within 3%) |
| 20 accumulators in a loop | 237.6 | 319.0 | 301.2 | 282.0 | 4 |

- **A uniform operation, load or branch: 2.15 cycles** (a lanes operation at half a cycle, the unit).
  `label_parents`' times at 4, 8 and 16 lanes are 2.61, 1.68 and 1.28 times 32's; this weight gives 2.60, 1.68 and
  1.23 with the spills apart. One weight fits all three ratios.
- **A register carried round a loop past the target's: 2.1 cycles each time round; one at the peak otherwise, 0.1.**

No pair of weights for one spill count chose every kernel's fastest width by more than 1%:
- `label_parents` at 32 needs a spill cheaper than 0.395 of a uniform operation;
- the 20 accumulators at 4 need one dearer than 0.401.

Their spills differ. The accumulators are carried round their loop (at 32 lanes, 79% of their peak's registers);
`label_parents`' peak is mostly values held across code that does not read them (carried: 14%).

With the carried count apart, the weights choose each kernel's fastest width with a 7.7% margin. A larger uniform
weight gives larger margins, but only by making the vector work, the unit, count for nothing. The weights stay where
the uniform weight fits `label_parents`' measured ratios.

The JIT now runs `label_parents` at 32 lanes: 15.3, 16.3 and 22.2 ns a node on the gate's three documents, against
41.3, 43.2 and 43.7 at the 4 it chose before.

## 3. Vector constants made again where registers run short

The 20-accumulator kernel at 8 lanes (435 us) was slower than at 16 (355). Its loop reloaded from the stack not only
the accumulators but each multiplier's vector and the lanes' ids each time round: Cranelift's e-graph hoists a
loop-invariant splat of a constant (a `vconst`) out of the loop, and the register allocator cannot make it again, so
it is spilled and loaded each time round.

Making each `vconst` again in each block that uses it (a `remat` rule) gave 317, 302 and 282 us at 8, 16 and 32
lanes, but 306 at 4 (from 234). At 4 the constants fitted the registers, and each time round they cost a `movi`
each: 80 vector instructions a round against 60, 31% slower.

So it depends on the loop's pressure:

- Cranelift has a flag of its own, `remat_vector_constants` (rerail's patch: the shared settings, `remat` in
  `opts.rs`, a `vconst` rule in `remat.isle`).
- `cl` sets it for a compile where a loop's own vector values exceed the target's vector registers at the width
  (`pressure::loops_short_of_vectors`).

At 4 lanes the 20 accumulators fit: no flag, 238 us. At 8 to 32 they do not: the flag, 317 to 282 us.

## 4. Widths per region: what they could gain

Each region of a chunked kernel at a width of its own. `pressure::block_bound` bounds what it could gain:

- over the kernel's blocks, the sum of each one's cost (its work, its own peak's registers past the target's, a
  loop's carried ones at its header) at the one width whose sum is least;
- against the sum of each one's at its own best width;
- with nothing for a change of width between blocks.

For `label_parents` (`paths` prints it): 31,958 at one width, 30,507 each at its own, 4.5% less.

So no region-level widths for it. The 4.5% is before any cost of changing width. `label_parents` now runs at 32
lanes, unchunked. A region at a narrower width would make it chunked, and each boundary would cost:

- a store and a load of each register it keeps, for each chunk;
- the chunk loop and the dispatch.

In the model, at 16 lanes, the boundaries cost 431 cycles a lane (48 their operations, 383 their registers): the
bound less them is 1,020 cycles, 3.2%.

The model also counts chunks' cost low. It puts `label_parents` at 16 lanes 7.7% over 32 (32,162 against 29,870);
measured, it is 27% over (19.2 against 15.3 ns a node). The cost of chunking that the model does not see is several
times the 3.2% left, so a region at a narrower width loses.

## 5. 256- and 512-bit types

Cranelift's x64 back end lowers 128-bit vectors only: its assembler's encodings carry a 256-bit length (VEX.L), but
no instruction is defined at it, no lowering rule matches a 256-bit type, and no register class holds one. On
AArch64, NEON's registers are 128 bits. The 256-bit types (AVX2) are built in decision 0755.
