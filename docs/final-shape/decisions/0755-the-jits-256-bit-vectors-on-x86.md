# 0755: The JIT's 256-bit vectors on x86

Status: in progress (2026-12-02).

Step 4 of decision 0753's request, its second part: 256- and 512-bit types in the JIT. This record holds 256 bits
(AVX2); 512 bits (AVX-512) follow on the same pieces.

## Why it is work in Cranelift first

The JIT (`cl`) compiles the SSA with Cranelift, whose x64 back end lowers vectors of 128 bits only
(decision 0754 §5):

- `rc_for_type` refuses a vector wider than 128 bits;
- no lowering rule matches one;
- its assembler defines each VEX instruction at 128 bits (`vex(L128)`) only.

Its encoder already writes the 256- and 512-bit lengths, VEX's and EVEX's, and EVEX's displacement scaling at each.

On AArch64, NEON's registers are 128 bits, so this changes nothing there.

## The pieces

1. **Cranelift's types.**
   - A 256-bit vector type (`I8X32`, `I16X16`, `I32X8`, `I64X4`, `F32X8`, `F64X4`) is a vector register's, where the
     target has AVX2.
   - Its spill slot is 32 bytes.
   - A call keeps no 256-bit value in a register: on x86-64 no vector register is kept across a call by the
     platform's convention. `PreserveAll`, which `cl` uses for a function that keeps its callers' registers, saves
     each register whole.
2. **Cranelift's instructions.**
   - The assembler's meta makes a 256-bit twin (`vex(L256)`, the format's name and `Y`) of each VEX instruction on
     a list of mnemonics, each checked for what it does at 256 bits.
   - At 256 bits, `vpshufb`, the unpacks and the packs work on each 128-bit half apart, and their lowering rules
     say so.
   - AVX2's own instructions have no 128-bit twin, so they are defined directly: `vpermd`, `vpermq`, `vperm2i128`,
     `vextracti128`, `vinserti128`, and the shifts by each lane's count (`vpsllvd`, `vpsrlvd`, `vpsravd`,
     `vpsllvq`, `vpsrlvq`).
3. **Cranelift's lowering.** A rule for each operation `cl` emits on a 256-bit type, beside the 128-bit one.
4. **`cl`'s register width.**
   - A lanes value at width `w` is `w × bits / 256` registers of a 256-bit type where the target has AVX2 and `w` is
     8 or more; otherwise 128-bit ones, as now.
   - The 16-byte shuffle constants, lane moves and masks are written for either width.
5. **The pressure model.** x86's files hold 16 registers of 8 lanes, so a lanes operation is one instruction for up
   to 8 lanes.
6. **The measurement.** `label_parents` and the four kernels of decision 0754 on the Zen 5 host, at 128 and 256
   bits.

## Progress

- **Pieces 1 and 2, and 3's first rules (2026-12-02).**
  - `wide_vectors` (a shared flag) makes a vector register's spills, reloads, the allocator's moves, its spill
    slots and a callee's saves of it 256 bits wide (`Callee::canonical_type`).
  - `rc_for_type` gives a 256-bit type a vector register.
  - The assembler's meta has 130 256-bit instructions (`instructions/wide.rs`).
  - The lowering has loads, stores, constants, adds, `and`, `or`, `xor` and the 32-bit splat at 256 bits.
  - `a_function_of_256_bit_vectors_runs_as_its_lanes_do` (rerail-ukl-vec, x86-64 with AVX2) runs a function of
    them on the Zen 5. Between its add and the rest, it calls a function that writes all 16 `ymm` registers: its
    values are kept whole across the call.
- **Pieces 3 to 6: the JIT in 256-bit registers (2026-12-02).**
  - The CLIF has `vlow`, `vhigh` and `vconcat` (the halves of a vector and their pair; type functions
    `half_vector` and `double_vector`).
  - `legalizer/split_wide.rs` runs after the e-graph where `wide_vectors` is set. It makes each 256-bit operation
    the x64 lowering has no 256-bit rule for into the same operation on its halves. Lane reads and writes pick a
    half; `vall_true`, 16-bit `vhigh_bits` and the narrowings combine the halves' results. `whole` is the list of
    the 256-bit rules.
  - x64's `lower.isle` has 256-bit rules for subtraction, negation, 16- and 32-bit multiplication, `bnot`,
    `band_not`, `bitselect`, minima and maxima of 8- to 32-bit lanes, every integer compare, shifts, float
    arithmetic, 32-bit int-to-float conversion, widenings, `vhigh_bits` and `vany_true`. `vany_true` is a rule of
    `is_vany_true`, so a fused branch on it tests all 256 bits.
  - `vlow` is `vextracti128 $0` into a register of its own. Returning the 256-bit value's register as the 128-bit
    value's corrupted `label_parents` at 32 lanes: a gathered index had bit 31 set, and the store faulted.
  - `cl.rs` takes its register width from `Regs { w, bits }`: 256 bits at 8 lanes or more on x86-64 with AVX2
    (`RERAIL_UKL_VEC_128` forces 128). `pressure::register_lanes` counts a 256-bit register as 8 lanes.
  - Tests: `wide_tests.rs` (lanes of each half, compares, selects and widenings, a branch on a high-half lane,
    every compare condition and their logic). rerail-ukl-vec: 78 of 78 on the Zen 5, 74 of 74 on the M3.
- **Measured on the Zen 5 (profiling build, 2026-12-02), `label_parents`, ns a node (records / numbers / random):**

  | width | 128-bit registers | 256-bit registers |
  |---|---|---|
  | 4 | 25.3 / 28.3 / 28.1 | 25.3 / 28.4 / 28.4 |
  | 8 | 19.8 / 22.3 / 23.4 | 19.1 / 21.1 / 22.7 |
  | 16 | 20.8 / 22.9 / 29.5 (chosen) | 18.9 / 19.9 / 23.8 |
  | 32 | 22.8 / 23.5 / 37.5 | 18.7 / 18.9 / 31.5 (chosen) |

  - The best width gains 5–11%: 18.7 / 18.9 against 19.8 / 22.3 on records and numbers. On random it is 22.7
    against 23.4, at 8 lanes.
  - AOT AVX2 at 8 lanes runs at 6.2 / 7.8 / 6.8: the JIT is still 3 times slower.
  - On random the model chooses 32 lanes. 8 lanes measures faster there (22.7 against 31.5).
  - `width_times`' many-values kernel: 547, 459, 370 and 393 us at 4, 8, 16 and 32 lanes, against 545, 431, 425
    and 424 at 128 bits. The model chooses 8; at 128 bits it chooses 4, which is the slowest of the four there.
    The split-float product is unchanged (12.2 us at 32 lanes, against 11.8).
- **Where the JIT's 3 times comes from (M3, 2026-12-02, `label_parents`):** instructions, not slower ones. The AOT
  NEON runs 89 / 111 / 95 instructions a node, the JIT 268 / 287 / 391 at its chosen 32 lanes; the times are in the
  same ratio. A time profile (xctrace on the M3, the JIT's code map, `RERAIL_PATHS_PROFILE`'s repeated runs) splits
  the JIT's excess over the AOT's at 32 lanes into:
  - Spills and reloads: 58%. The JIT's stack traffic a run is 9 times the AOT's.
  - Lane moves around each gather: 35%, 11 times the AOT's. The JIT does less other arithmetic than the AOT.
  - Both are the JIT's representation of 64-bit lanes. Every pointer is each lane's 64 bits: at 32 lanes 16 of
    the 32 NEON registers, so pointers spill and each gathered lane's address is reloaded and extracted. The AOT
    holds an aggregate's address as a uniform base plus each lane's 32-bit index (`At`), and a 64-bit value whose
    high half is 0 in 32-bit lanes (`Z`). Without those two (a temporary switch in `rs.rs`) the AOT runs 145 / 169 /
    152 instructions a node and is 1.8 times slower. `Iota`, `Lin` and `Cmp` change nothing.
  - Ruled out: the runtime around the JIT, inlining, the AOT's paths for few lanes and its same-address loads (10%).
  - On AArch64 each chunk's resumption was a jump table with Cranelift's `csdb` speculation barrier: a third of the
    time at 8 lanes (27.7 / 27.6 / 29.4 ns a node, 18.3 / 19.7 / 20.9 without it), 2–5% at 32 lanes, where a group is
    two chunks. The barrier now follows `enable_table_access_spectre_mitigation` (a patch to the vendored
    Cranelift), which the JIT turns off. x86-64's jump tables have no barrier.
  - So the JIT's next step is `At` and `Z`: an aggregate's address as a base and a 32-bit index, and 64-bit values
    with a zero high half in 32-bit lanes.
