# 0747: The CPU's vector code on x86-64: AVX2 at 8 lanes, AVX-512 at 16

Numbered 0744 until 2026-11-30: final-rerail-shape's 0744 to 0746 took those numbers first. Commits 8f4fe11a34 and
463628f596 cite it as 0744.

Status: built (2026-11-29), in rerail-ukl-vec's Rust generator (`rs.rs`), rerail-ukl-rust (`x86`, `delta_avx2`,
`delta_avx512`) and the CPU device's group (rerail-delta-device).

## The user's request (2026-11-29)

"An AVX-512 / x86 back end for the generator, which today writes only NEON for arm64". This is item 4 of the next
steps the user approved with "--> do these", after decision 0739: "The natural width for the CPU is usually 4 or 8,
or maybe 16 on AVX-512".

## What was there

The generator wrote NEON (`core::arch::aarch64`):

- a value's lanes were `p` registers of 4 lanes (`uint32x4_t`), and a 64-bit value's were `2p` (its low halves, then
  its high);
- each operation was a NEON intrinsic's name in the text it wrote.

The CPU device's delta programs were its Rust at 8 lanes (two registers), on aarch64 only (`rerail_ukl_rust::delta`).
x86-64 had none.

## The shape

1. **A target: its registers' lanes.** The generator takes a target with the width (`rs::Target`):

   | Target | Lanes a register |
   |---|---|
   | NEON | 4 |
   | AVX2 | 8 (a ymm) |
   | AVX-512 | 16 (a zmm) |

   A value is `w / lanes` registers. Every place that took a register's lanes as 4 takes the target's:
   - a lane's register and its place in it;
   - the lanes' indexes (`LANE`);
   - a register's words (`words`, `regs`);
   - the offsets of consecutive loads and stores.

   A width below a register's lanes is refused: 8 lanes on AVX-512 would be half a zmm. NEON's text is unchanged,
   byte for byte. The checked-in `delta` is what the generator writes now.
2. **The vocabulary.** The generator's operations keep NEON's names (`vaddq_u32`, `vgetq_lane_u32::<K>`,
   `vld2q_u32`, …): they are its vocabulary. On x86-64 each is rerail-ukl-rust's (`x86::avx2`, `x86::avx512`), with
   the same lanes' meaning at the target's width:
   - The element-wise operations are the target's intrinsics.
   - Unsigned orders are AVX2's signed compares with the top bits flipped, and AVX-512's unsigned mask compares
     widened to lane masks.
   - A shift by each lane's signed count (`vshlq`) is the left shift and the right shift by the negated count. A count
     past 31 gives 0, as on NEON.
   - The operations that take lanes one at a time or move them are written once, over a register's lanes as an array:
     a lane's get and set, the reductions, the unzips, the pair loads and stores, the leading zeros.

   Where NEON's text depends on its register shape, the generator writes the target's form:
   - `any` and `all` (NEON's as a `u128`);
   - a mask's bits (`vmaskq_u32`, the target's move-mask);
   - the zero register;
   - the 8-bit consecutive loads (NEON's pairs of halves, x86's `vldw_u8`);
   - `vmulhiq_u32`, NEON's of its widening products, which x86 defines itself.

   In the text written for x86, the registers' types take the module's names: `Reg`, `RegI` and `Reg2` (`rs::for_target`).
3. **Features.** rustc refuses `#[inline(always)]` together with `#[target_feature]`. So the vocabulary and the always-
   inlined prelude carry no feature: they are compiled as the function they are inlined into. Every other function
   of the text (a kernel, a shared instance, a function the compiler may call) carries its target's features:
   - AVX2: `avx2,bmi1,bmi2,lzcnt,popcnt`;
   - AVX-512: those and `avx512f,avx512bw,avx512dq,avx512vl`.

   An instruction of a set is run only where the processor has it (point 4).
4. **Three sets, chosen at run time.** rerail-ukl-rust holds three sets of the programs' Rust:
   - `delta` (aarch64, 8 lanes);
   - `delta_avx2` (x86-64, 8 lanes);
   - `delta_avx512` (x86-64, 16 lanes).

   Each set is checked in and held to the programs by rerail-delta-device's test (`the_cpu_programs_rust_is_the_checked_in_one`, now of
   all three; `ukl-delta-rust SOURCES OUT TARGET`).

   `rerail_ukl_rust::cpu_group` is the CPU device's group: 16 on a processor with AVX-512's features (its run-time
   check, `x86::avx512`), else 8. `kernels` takes the set of the processor's features. A processor with none of them
   (an x86-64 without AVX2) has no delta Rust, and the device refuses a CPU delta program there, as it does on aarch64
   for a program without its Rust. Before, an x86-64 build had no delta Rust and no such check.

## Testing

- `x86::tests` holds every operation of each module to its lanes' meaning, lane by lane, on values across every edge:
  0, the top bit, all ones, and shift counts from -40 to 40.
- rerail-delta-device's tests run on the CPU device (`RERAIL_GPU=cpu`). On the farm's x86-64 Linux host (AVX2,
  without AVX-512) they ran the AVX2 set and passed, 14 of 14; on arm64 they ran NEON's and passed. Their check of the
  checked-in Rust holds all three sets on either processor.
- On the farm's Zen 5 host (avx512f, bw, dq, vl, 2026-11-29), `cpu_group` is 16 and the device runs the AVX-512
  set: the vocabulary test of both modules and rerail-ukl-rust's 11 tests passed, and rerail-delta-device's 14.
- Two lints that failed only on x86-64 were fixed on the way: an unused `mut` in rerail-vector's `probe::site`, and
  the x86 `fiber::switch`'s missing `# Safety` docs.

## The preludes in the library (the user's, 2026-12-02)

"The AVX-512 and AVX2 code doesn't seem to have incorporated the same improvements as the Neon code": NEON's kernels
read their prelude from rerail-ukl-lanes (`neon::w{w}`), each x86 kernel wrote its own (45 KB of a 50 KB module). Now:

- the x86 operations (`avx2`, `avx512`) are rerail-ukl-lanes' `x86` (rerail-ukl-rust re-exports it), and the preludes
  `x86::avx2_w{8,16,32}` and `x86::avx512_w{16,32}` are written by `rs::prelude` and checked in, as NEON's;
- a kernel's module at those widths reads them (`use rerail_ukl_lanes::x86::avx2_w32::*`);
- the calls at 8 lanes of a shared kernel are NEON's two registers only: an x86 module at 32 lanes defined `R<4>`'s
  operators twice (its 32-bit lanes' and 8 lanes' 64-bit ones), and did not compile.

On the farm's x86-64 Linux host: rerail-ukl-lanes' 20 tests passed (the vocabulary's and the preludes'), and the
explorer's 18 x86 kernels compiled against them. A branch with x86 kernels checked in (rerail-delta-device's) writes
them again when it merges.

## Prior work

No index in `prior-work/` covers vector code generation. Decision 0567 (UKL as Rust) is the generator's record, and
decision 0739 its widths; this record adds the targets.
