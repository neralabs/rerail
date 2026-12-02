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
