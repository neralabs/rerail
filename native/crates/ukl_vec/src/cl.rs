//! The SSA compiled by Cranelift (decision 0567, step 3): each function at a width, its values in registers.
//!
//! - **A width** `w` (1, 2, 4, 8, 16 or 32 lanes) is how many of the SIMD group's lanes a function's code runs at
//!   once; the SIMD group's 32 run as `32 / w` chunks, one after another. At 1 the code is scalar, its varying
//!   branches real branches (the coroutines' code); wider, a lane's value is `w * bits / 128` vector registers (4 lanes
//!   of 32 bits, 2 of 64), a mask its lanes all ones or zeros.
//! - **A value is in registers**: a uniform one is a scalar (an integer normalized to 64 bits, as `ops` does; a float
//!   its own), a lanes one its parts, a mask its parts; the SSA's values are Cranelift's, blocks' parameters theirs.
//!   Memory is read and written only where the kernel does: its frame's addressed variables, its buffers.
//! - **A function is a function**: its frame pointer, its first lane, its entry's lanes and its arguments in, its result
//!   out, in registers; a call is a call.
//! - **A SIMD group is a fiber** (`fiber`): a barrier and a poll are calls of the runtime that switch to the next.
//! - What the target has no vector instruction for (a division, a shift by a varying count, a float's conversion to an
//!   integer, a gather) is done a lane at a time, each lane's the uniform code's (`u_bin` and the rest), so a value's
//!   result is the same whichever way it is made.

use std::collections::{HashMap, HashSet};

use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::types::{
    F32, F32X4, F32X8, F32X16, F64, F64X2, F64X4, F64X8, I8, I8X16, I8X32, I8X64, I16, I16X8, I16X16, I16X32, I32, I32X4, I32X8, I32X16, I64, I64X2, I64X4, I64X8,
};
use cranelift_codegen::ir::{self, AbiParam, BlockArg, ConstantData, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, Type, Value};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};

use crate::Error;
use crate::k::{Builtin, M, Op};
use crate::ssa::{Func, Inst, NONE, O, Shape, Ssa, V};

pub use crate::cl_tile as tile;

type R<T> = Result<T, Error>;

/// The values an `or` of loads is the bytes of, each with its bytes' places (`Cg::byte_src`, `or_bytes`).
type ByteSrcs = Vec<(Value, [u8; 16])>;
/// A function's code ranges by source location (start, end, location), for `RERAIL_UKL_VEC_CL_MAP`.
type SrcSpans = Vec<(u32, u32, u32)>;
/// A value a region holds in place of another's, with what it held (its form, steps and raw parts), put back by
/// `Cg::undo`.
type Applied = (V, Rp, Option<Steps>, Option<Vec<Value>>);

/// Where the compiled code finds what it reads of the runtime's state (`exec`): offsets in a SIMD group's state and
/// in the launch's environment. The code holds no address of its process.
#[derive(Clone, Copy, Debug)]
pub struct Places {
    /// The SIMD group's: its environment's address, its frame's, its lanes (a `u32`), its arguments' (`u64`s), its
    /// lanes' ids in the group (`[[u32; 32]; 3]`).
    pub env: i32,
    pub frame: i32,
    pub live: i32,
    pub args: i32,
    pub lid: i32,
    /// Whether the code failed (`u32`, `fail`'s: the code returns from each function to the runtime).
    pub failed: i32,
    /// A SIMD group run as chunks of its lanes (a cross-lane kernel below 32 lanes): its exchange area's address
    /// (`u64`, two halves of `XHALF` bytes: the lanes' values, 8 bytes a lane, then their bits, a `u32` at `XWORD`),
    /// and the half its next exchange writes (`u32`; the chunks read the other after it).
    pub xbuf: i32,
    pub xpar: i32,
    /// Its frame's copy for each chunk (`u64`, the bytes from one chunk's copy to the next): each chunk's lanes'
    /// variables in a copy of their own, so a chunk's run of a region writes none of another chunk's (variables
    /// apart in time share the frame's bytes, each lane's at its own stride, and the chunks run a region in turn).
    pub cframe: i32,
    /// The environment's: the constant memory's address, the threadgroup memory's, the grid's, group's and group
    /// id's sizes (`[u32; 3]` each), a scratch area's address (64 bytes, what a lane that does not run reads and
    /// writes), and the helpers' addresses (`H_*`).
    pub data: i32,
    pub shared: i32,
    pub grid: i32,
    pub block: i32,
    pub group: i32,
    pub scratch: i32,
    pub helpers: i32,
}

/// The runtime's helpers, by their place in the environment's table: `bar(sg, site)`, `poll(sg)`, `agree(sg, node,
/// decision, site)`, `fail(sg, what)`, `copy(to, from, bytes)`, `zero(to, bytes)`. `fail` and a failed `agree` set
/// the SIMD group's `failed`, and the code returns.
pub const H_BAR: i32 = 0;
pub const H_YIELD: i32 = 1;
pub const H_AGREE: i32 = 2;
pub const H_FAIL: i32 = 3;
pub const H_COPY: i32 = 4;
pub const H_ZERO: i32 = 5;
pub const H_CLOCK: i32 = 6;
pub const H_GEMM_TILE: i32 = 7;
pub const H_SG_MMA: i32 = 8;
pub const H_SG_MMA_PUT: i32 = 9;
pub const H_SG_MMA_RUN: i32 = 10;
/// A development hook's (`exec::gather_stats`): a gather's lanes' addresses counted.
pub const H_GSTAT: i32 = 11;
pub const HELPERS: usize = 12;

/// An exchange area's half: the lanes' values (8 bytes a lane), then their bits at `XWORD`.
pub const XHALF: i32 = 512;
const XWORD: i32 = 256;

/// `fail`'s reasons.
pub const FAIL_DIV: i64 = 1;
pub const FAIL_REM: i64 = 2;
/// A SIMD group's chunks at different places of its code (a decision of a chunk's own that reaches an exchange).
pub const FAIL_PLACES: i64 = 3;

/// What a SIMD group does once its chunks are all at a place between two of the code's regions (`Cg::split`), by
/// the low byte: nothing, the exchange area's halves swapped, a barrier (its site above), a poll.
const ACT_NONE: i64 = 0;
const ACT_X: i64 = 1;
const ACT_BAR: i64 = 2;
const ACT_YIELD: i64 = 3;
const ACT_MMA: i64 = 4;
/// A region's number where no chunk has said which runs next, and the code's end.
const NEXT_NONE: i64 = -1;
const NEXT_END: i64 = -2;

/// The kernel's entry: a SIMD group's state; it runs the group's lanes.
pub type Entry = unsafe extern "C" fn(sg: *mut u8);

/// A kernel compiled.
pub struct Compiled {
    _module: cranelift_jit::JITModule,
    pub entry: Entry,
    pub width: u32,
    /// The SIMD group width (`1, 2, 4, 8, 16, 32`) this specialization was compiled for: launches with
    /// `threads <= sg_lanes` run without dead lanes past `sg_lanes` and without chunking when `width == sg_lanes`.
    pub sg_lanes: u32,
    /// Whether the kernel's entry reads any frame-addressed slot (`O::FrameAddr`): false means all parameters are
    /// read directly from `sg.args` (`argv`), so the runtime skips per-workgroup 32-lane `fill()` into `sg.frame`.
    pub needs_frame_params: bool,
    /// Whether its SIMD groups run as chunks of `width` lanes (a cross-lane kernel below `sg_lanes` lanes): the
    /// kernel's code a loop over the chunks in each region between its exchanges (`Cg::split`).
    pub chunked: bool,
    /// Whether its SIMD groups wait for each other (a barrier, a poll): the runtime runs them as fibers then, and
    /// else calls each SIMD group's code in turn.
    pub waits: bool,
    /// Whether the kernel polls another threadgroup's progress (`Yield`): only yielding kernels require co-scheduled
    /// resident groups; barrier-only kernels have independent threadgroups and fan out across CPU cores.
    pub yields: bool,
    /// Each function's machine code as text (`compile_listed`; the kernel's for a chunk whose lanes all run last),
    /// else none.
    pub listing: Vec<String>,
}

// SAFETY: the module's code is finalized and never written again.
unsafe impl Send for Compiled {}
// SAFETY: the same.
unsafe impl Sync for Compiled {}

/// A value's registers.
#[derive(Clone, Debug)]
enum Rp {
    None,
    U(Value),
    L(Vec<Value>),
    K(Vec<Value>),
    /// Each lane's 64-bit integer `base + idx * scale` (an address of an element, a 32-bit integer widened): a
    /// uniform `I64` base, the lanes' 32-bit integers (`idx`, of `from`, extended as it is signed) and a constant
    /// scale, all wrapping as 64-bit arithmetic does; `iota` where lane `j`'s integer is `j`. Its 64-bit lanes are
    /// made only where a reader needs them (`lanes`): a lane's address is a scalar's sum, as written by hand.
    At(At),
}

/// `Rp::At`'s parts.
#[derive(Clone, Debug)]
struct At {
    base: Value,
    idx: Vec<Value>,
    from: M,
    scale: u64,
    iota: bool,
}

/// The vector register width in bits for a kernel at `w` lanes:
/// - 512 bits on x86-64 with AVX-512F + AVX-512BW when `w >= 16` (unless `RERAIL_UKL_VEC_128` or `RERAIL_UKL_VEC_256` is set)
/// - 256 bits on x86-64 with AVX2 when `w >= 8` (decision 0755; unless `RERAIL_UKL_VEC_128` is set)
/// - 128 bits otherwise (NEON / SSE / narrower `w`).
pub(crate) fn wide_bits(w: u32) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        static MAX_BITS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        let cap = *MAX_BITS.get_or_init(|| {
            if !WIDE || std::env::var_os("RERAIL_UKL_VEC_128").is_some() {
                128
            } else if std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512bw")
                && std::env::var_os("RERAIL_UKL_VEC_256").is_none()
            {
                512
            } else if std::arch::is_x86_feature_detected!("avx2") {
                256
            } else {
                128
            }
        });
        if cap >= 512 && w >= 16 {
            512
        } else if cap >= 256 && w >= 8 {
            256
        } else {
            128
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = w;
        128
    }
}

/// Returns the host's SME2 streaming vector length in bytes (64 on Apple M4/M5), or 0 when SME2 is unavailable.
#[allow(dead_code)]
pub(crate) fn sme2_svl_bytes() -> usize {
    #[cfg(target_arch = "aarch64")]
    {
        static SVL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *SVL.get_or_init(|| {
            if !rerail_ukl_lanes::matrix::sme2_available() {
                return 0;
            }
            let Ok(isa_obj) = isa(false, 128) else { return 0 };
            let mut m = cranelift_jit::JITModule::new(cranelift_jit::JITBuilder::with_isa(isa_obj, cranelift_module::default_libcall_names()));
            let mut sig = Signature::new(m.isa().default_call_conv());
            sig.returns.push(AbiParam::new(I64));
            let Ok(id) = m.declare_function("ukl_sme_rdsvl", Linkage::Local, &sig) else { return 0 };
            let mut ctx = m.make_context();
            ctx.func.signature = sig;
            ctx.func.name = ir::UserFuncName::user(0, 0);
            let mut fbc = FunctionBuilderContext::new();
            {
                let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
                let e = b.create_block();
                b.switch_to_block(e);
                let svl = b.ins().sme_rdsvl();
                b.ins().return_(&[svl]);
                b.seal_all_blocks();
                b.finalize();
            }
            if m.define_function(id, &mut ctx).is_err() || m.finalize_definitions().is_err() {
                return 0;
            }
            let ptr = m.get_finalized_function(id);
            // SAFETY: finalized function returns `i64` SVL in bytes.
            let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn() -> i64>(ptr) };
            f().max(0) as usize
        })
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        0
    }
}

const SME_FALLBACK: &str = "__sme_fallback__";

/// Whether `ssa.full` can execute its full 16-lane chunks in ARM64 SME2 512-bit streaming-SVE2 mode
/// (`smstart sm` -> `sme_ld1w`/`sme_*_z32`/`sme_st1w` -> `smstop sm`), with zero NEON instructions
/// or vector register spills inside the streaming region.
fn sme_streaming_eligible(ssa: &Ssa, w: u32, chunked: bool, waits: bool) -> bool {
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = (ssa, w, chunked, waits);
        false
    }
    #[cfg(target_arch = "aarch64")]
    {
        if w != 16
            || chunked
            || waits
            || ssa.funcs.len() != 1
            || std::env::var_os("RERAIL_UKL_VEC_NO_SME2").is_some()
            || sme2_svl_bytes() != 64
        {
            return false;
        }
        let f = &ssa.full;
        if f.cross || f.ret.1 != Shape::None {
            return false;
        }
        // Propagate static per-lane stride so we know every lane Load/Store is contiguous 32-bit (`step == 4`).
        // If `Cg::bound` cannot prove a 32-bit index non-wrapping at codegen time, `Cg` returns `SME_FALLBACK`
        // and `compile_inner` retries `full` cleanly in standard NEON mode.
        let mut step: HashMap<V, i64> = HashMap::new();
        let mut at_vals: HashSet<V> = HashSet::new();
        let konst = |x: V| -> Option<u64> {
            let i = f.inst(x);
            (i.op == O::Const).then(|| crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32))
        };
        let is_z32 = |m: M| matches!(m, M::U32 | M::I32 | M::F32);
        let is_z32_or_b = |m: M| matches!(m, M::U32 | M::I32 | M::F32 | M::B);

        let mut saw_lane_mem = false;
        for &bk in &crate::ssa::rpo(f) {
            let blk = &f.blocks[bk];
            for &p in &blk.params {
                let pi = f.inst(p);
                match pi.shape {
                    Shape::Uniform if pi.m != M::F64 => {}
                    Shape::Lanes if is_z32_or_b(pi.m) => {}
                    Shape::Mask => {}
                    _ => return false,
                }
            }
            for &x in &blk.insts {
                let i = *f.inst(x);
                match i.op {
                    O::Const
                    | O::Arg
                    | O::Entry
                    | O::AllLanes
                    | O::NoLanes
                    | O::Param
                    | O::Global
                    | O::Shared
                    | O::GroupInfo
                    | O::Jump
                    | O::Br
                    | O::Switch
                    | O::Ret
                    | O::Halt => {
                        if i.m == M::F64 {
                            return false;
                        }
                    }
                    O::Undef => {
                        if i.m == M::F64 {
                            return false;
                        }
                    }
                    O::Lid | O::Gid if i.shape == Shape::Lanes => {
                        if konst(i.a) != Some(0) || i.m.bytes() != 4 {
                            return false;
                        }
                        step.insert(x, 1);
                    }
                    O::Lid | O::Gid if i.shape == Shape::Uniform => {}
                    O::Cast if i.shape == Shape::Lanes => {
                        let from = M(i.b);
                        if wide(i.m) && !i.m.float() && !from.float() && matches!(from.bytes(), 4 | 8) {
                            let Some(&st) = step.get(&i.a) else { return false };
                            step.insert(x, st);
                            at_vals.insert(x);
                        } else if matches!(from, M::U32 | M::I32 | M::B) && matches!(i.m, M::U32 | M::I32 | M::B) {
                            // 32-bit int/bool lane cast (no 64-bit `Rp::At` materialization).
                        } else {
                            return false;
                        }
                    }
                    O::Cast if i.shape == Shape::Uniform => {
                        if i.m.float() || M(i.b).float() {
                            return false;
                        }
                    }
                    O::Bin if i.shape == Shape::Lanes => {
                        let op = Op::of(u32::from(i.sub));
                        let om = M(i.d);
                        let sa = step.get(&i.a).copied();
                        let sb = step.get(&i.b).copied();
                        let ua = f.inst(i.a).shape == Shape::Uniform;
                        let ub = f.inst(i.b).shape == Shape::Uniform;
                        let stepped_out = match op {
                            Op::Add if sa.is_some() && ub => sa,
                            Op::Add if sb.is_some() && ua => sb,
                            Op::Mul if sa.is_some() => konst(i.b).and_then(|k| sa.unwrap().checked_mul(k as i64)),
                            Op::Mul if sb.is_some() => konst(i.a).and_then(|k| sb.unwrap().checked_mul(k as i64)),
                            Op::Shl if sa.is_some() => konst(i.b).and_then(|k| (k < 63).then(|| sa.unwrap().wrapping_shl(k as u32))),
                            _ => None,
                        };
                        if let Some(st) = stepped_out {
                            step.insert(x, st);
                        }
                        if wide(om) && !om.float() && stepped_out.is_some() {
                            // Pure Rp::At 64-bit pointer/offset step: emits zero vector instructions.
                            at_vals.insert(x);
                            continue;
                        }
                        let ok = match om {
                            M::U32 | M::I32 => matches!(
                                op,
                                Op::Add
                                    | Op::Sub
                                    | Op::Mul
                                    | Op::And
                                    | Op::Or
                                    | Op::Xor
                                    | Op::Shl
                                    | Op::Shr
                                    | Op::Eq
                                    | Op::Ne
                                    | Op::Lt
                                    | Op::Le
                                    | Op::Gt
                                    | Op::Ge
                            ),
                            M::F32 => matches!(op, Op::Add | Op::Sub | Op::Mul | Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge),
                            M::B => matches!(op, Op::And | Op::Or | Op::Xor | Op::Eq | Op::Ne),
                            _ => false,
                        };
                        if !ok {
                            return false;
                        }
                    }
                    O::Bin if i.shape == Shape::Uniform => {
                        let om = M(i.d);
                        let op = Op::of(u32::from(i.sub));
                        if om == M::F64 || (om == M::F32 && op == Op::Rem) {
                            return false;
                        }
                    }
                    O::Un if i.shape == Shape::Lanes => {
                        let op = Op::of(u32::from(i.sub));
                        let om = M(i.d);
                        let ok = match (om, op) {
                            (M::U32 | M::I32, Op::Not | Op::Neg | Op::LNot) => true,
                            (M::F32, Op::Neg) => true,
                            (M::B, Op::LNot) => true,
                            _ => false,
                        };
                        if !ok {
                            return false;
                        }
                    }
                    O::Un if i.shape == Shape::Uniform => {
                        let op = Op::of(u32::from(i.sub));
                        let om = M(i.d);
                        if om == M::F64 || (om == M::F32 && op != Op::Neg) {
                            return false;
                        }
                    }
                    O::Select if i.shape == Shape::Uniform => {
                        if i.m == M::F64 {
                            return false;
                        }
                    }
                    O::Select if i.shape == Shape::Lanes => {
                        if !is_z32_or_b(i.m) {
                            return false;
                        }
                    }
                    O::MaskOf => {
                        let ai = f.inst(i.a);
                        if ai.shape != Shape::Uniform && !matches!(ai.m, M::B | M::U32 | M::I32) {
                            return false;
                        }
                    }
                    O::MAnd | O::MOr | O::MAndNot | O::Any => {}
                    O::LaneOp if i.shape == Shape::Lanes => {
                        let bi = Builtin::of(u32::from(i.sub));
                        let from = M(i.c);
                        let ok = match bi {
                            Builtin::Popcount => matches!(i.m, M::U32 | M::I32),
                            Builtin::Min | Builtin::Max => is_z32(i.m) && i.b != NONE,
                            Builtin::Fma => i.m == M::F32,
                            Builtin::As => is_z32(i.m) && is_z32(from),
                            _ => false,
                        };
                        if !ok {
                            return false;
                        }
                    }
                    O::LaneOp if i.shape == Shape::Uniform => {
                        let bi = Builtin::of(u32::from(i.sub));
                        // Exclude scalar `Popcount`: Cranelift AArch64 lowers scalar `popcnt` via NEON `cnt`/`addv`.
                        let ok = match bi {
                            Builtin::Fma => i.m == M::F32,
                            Builtin::Min | Builtin::Max => i.m != M::F64 && i.b != NONE,
                            Builtin::Clz | Builtin::MulHi => !i.m.float(),
                            _ => false,
                        };
                        if !ok {
                            return false;
                        }
                    }
                    O::Load if i.shape == Shape::Lanes => {
                        if !is_z32(i.m) || step.get(&i.a) != Some(&4) {
                            return false;
                        }
                        saw_lane_mem = true;
                    }
                    O::Load if i.shape == Shape::Uniform => {
                        if i.m == M::F64 {
                            return false;
                        }
                    }
                    O::Store if f.inst(i.a).shape == Shape::Lanes || f.inst(i.b).shape == Shape::Lanes => {
                        if !is_z32(i.m) || step.get(&i.a) != Some(&4) {
                            return false;
                        }
                        saw_lane_mem = true;
                    }
                    O::Store => {
                        if i.m == M::F64 {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
        }
        if !saw_lane_mem {
            return false;
        }
        // Bound peak live Z/FP register pressure well below AArch64's 32 Z-registers so Cranelift
        // regalloc never spills a 512-bit Z-register to a 16-byte NEON stack slot.
        let uses_z = |v: V| -> bool {
            let vi = f.inst(v);
            match vi.shape {
                Shape::Lanes => !at_vals.contains(&v),
                Shape::Mask => true,
                Shape::Uniform => vi.m == M::F32,
                Shape::None => false,
            }
        };
        let live_out = crate::ssa::live_out(f);
        let mut peak_live_z = 0usize;
        for (bk, blk) in f.blocks.iter().enumerate() {
            let mut live = live_out[bk].clone();
            let mut cur_z = live.iter().enumerate().filter(|&(v, &on)| on && uses_z(v as V)).count();
            peak_live_z = peak_live_z.max(cur_z);
            for &x in blk.insts.iter().rev() {
                if live[x as usize] {
                    live[x as usize] = false;
                    if uses_z(x) {
                        cur_z = cur_z.saturating_sub(1);
                    }
                }
                for u in crate::ssa::reads(f, x) {
                    if !live[u as usize] {
                        live[u as usize] = true;
                        if uses_z(u) {
                            cur_z += 1;
                            peak_live_z = peak_live_z.max(cur_z);
                        }
                    }
                }
            }
        }
        peak_live_z <= 18
    }
}

/// Whether 256-/512-bit registers are used where they can be (`wide_bits`).
#[cfg(target_arch = "x86_64")]
const WIDE: bool = true;

/// The target, its vector constants made again in each loop that uses them where `remat` (`pressure::
/// loops_short_of_vectors`), else hoisted out of loops into registers; its vector registers `bits` (128, 256, or 512) wide.
fn isa(remat: bool, bits: u32) -> R<cranelift_codegen::isa::OwnedTargetIsa> {
    use cranelift_codegen::settings::Configurable;
    let mut flags = cranelift_codegen::settings::builder();
    // The verifier in a debug build: a value read where it is not made (a region's, `Cg::split`) fails the compile.
    let verify = if cfg!(debug_assertions) { "true" } else { "false" };
    let remat = if remat { "true" } else { "false" };
    let wide256 = if bits >= 256 { "true" } else { "false" };
    let wide512 = if bits == 512 { "true" } else { "false" };
    for (k, v) in [
        ("opt_level", "speed"),
        ("enable_verifier", verify),
        ("enable_multi_ret_implicit_sret", "true"),
        ("enable_probestack", "false"),
        // No speculation barrier in a jump table (AArch64's `csdb`): the code is the kernel's own, and the barrier at
        // each chunk's resumption was a third of a chunked kernel's time on an M3.
        ("enable_table_access_spectre_mitigation", "false"),
        ("remat_vector_constants", remat),
        ("wide_vectors", wide256),
        ("wide_vectors_512", wide512),
    ] {
        flags.set(k, v).map_err(|e| Error(format!("the compiler's flags: {e}")))?;
    }
    cranelift_native::builder()
        .map_err(|e| Error(format!("the compiler's target: {e}")))?
        .finish(cranelift_codegen::settings::Flags::new(flags))
        .map_err(|e| Error(format!("the compiler's target: {e}")))
}

/// Whether the target shifts each lane of `m`'s by its own count (`ishl_lanes` and the right shifts): NEON's
/// `ushl`/`sshl` at every lane size; AVX-512F has all 32- and 64-bit variable shifts (including `vpsravq`);
/// AVX2 has 32- and 64-bit except signed 64-bit right shift.
fn lane_shifts(m: M, op: Op) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") {
            return true;
        }
        std::arch::is_x86_feature_detected!("avx2") && !(wide(m) && op == Op::Shr && m.signed())
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (m, op);
        true
    }
}

fn mf() -> MemFlags {
    MemFlags::new().with_notrap()
}

fn le() -> MemFlags {
    MemFlags::new().with_endianness(ir::Endianness::Little)
}

/// Whether type `m`'s lanes are 64 bits.
fn wide(m: M) -> bool {
    m.bytes() == 8 && !m.is_agg()
}

/// A uniform value's type.
fn uty(m: M) -> Type {
    match m {
        M::F32 => F32,
        M::F64 => F64,
        _ => I64,
    }
}

/// `x` as type `m` holds it (`ops::norm`), a uniform integer.
fn norm_u(b: &mut FunctionBuilder, m: M, x: Value) -> Value {
    match m {
        M::B => {
            let c = b.ins().icmp_imm(IntCC::NotEqual, x, 0);
            b.ins().uextend(I64, c)
        }
        M::I8 => {
            let t = b.ins().ireduce(I8, x);
            b.ins().sextend(I64, t)
        }
        M::U8 => b.ins().band_imm(x, 0xff),
        M::I16 => {
            let t = b.ins().ireduce(I16, x);
            b.ins().sextend(I64, t)
        }
        M::U16 => b.ins().band_imm(x, 0xffff),
        M::I32 => {
            let t = b.ins().ireduce(I32, x);
            b.ins().sextend(I64, t)
        }
        M::U32 => {
            let t = b.ins().ireduce(I32, x);
            b.ins().uextend(I64, t)
        }
        _ => x,
    }
}

/// The bits of `m`'s width, as a mask.
fn width_mask(m: M) -> i64 {
    if m.bits() >= 64 { -1 } else { ((1u64 << m.bits()) - 1) as i64 }
}

/// Compiles kernel `ssa` (named `name`) at width `w`, or for `w` 0 the width its register pressure chooses
/// (`pressure`): the code, and its kept form (`load`), if its relocations are ones it can hold. For launches that
/// fill a SIMD group's 32 lanes (`compile_sg` for fewer). A kernel with a cross-lane operation below 32 lanes runs
/// its SIMD groups as chunks (`Compiled::chunked`); one that calls a function with one runs at 32 lanes only.
pub fn compile(ssa: &Ssa, name: &str, w: u32, places: &Places) -> R<(Compiled, Option<Vec<u8>>)> {
    compile_with(ssa, name, w, 32, places, false)
}

/// `compile`, specialized for a SIMD group of at most `sg_lanes` lanes (`1, 2, 4, 8, 16, 32`):
/// launches with `threads <= sg_lanes` never compile wider than `sg_lanes`, and cross-lane kernels with
/// `w == sg_lanes` run directly in registers with `chunked = false`.
pub fn compile_sg(ssa: &Ssa, name: &str, w: u32, sg_lanes: u32, places: &Places) -> R<(Compiled, Option<Vec<u8>>)> {
    compile_with(ssa, name, w, sg_lanes, places, false)
}

/// `compile`, with each function's machine code as text (`Compiled::listing`): for tests of the code's shape.
#[cfg(feature = "test-hooks")]
pub fn compile_listed(ssa: &Ssa, name: &str, w: u32, places: &Places) -> R<(Compiled, Option<Vec<u8>>)> {
    compile_with(ssa, name, w, 32, places, true)
}

fn compile_with(ssa: &Ssa, name: &str, w: u32, sg_lanes: u32, places: &Places, listed: bool) -> R<(Compiled, Option<Vec<u8>>)> {
    let sg_lanes = sg_lanes.clamp(1, 32).next_power_of_two();
    let w = if w == 0 {
        let ps = crate::pressure::of(ssa);
        let files = crate::pressure::Files::host();
        let w = crate::pressure::width_for(&ps, files, sg_lanes);
        if std::env::var("RERAIL_UKL_VEC_TIMES").is_ok() {
            let row: Vec<String> = crate::pressure::WIDTHS
                .iter()
                .enumerate()
                .filter(|&(_, &ww)| ww <= sg_lanes)
                .map(|(k, &w)| {
                    let (v, i) = ps.iter().fold((0, 0), |(v, i), p| (v.max(p.at[k].vec + p.at[k].float), i.max(p.at[k].int)));
                    format!("w{w} {v}v {i}i {:.1}", crate::pressure::lane_cost_for(&ps, k, files, sg_lanes))
                })
                .collect();
            let ops: Vec<String> = ps.iter().map(|p| format!("{:.0} lanes {:.0} each {:.0} bytes {:.0} other", p.lanes, p.scalar, p.bytes, p.other)).collect();
            eprintln!("PRESSURE {name} (sg={sg_lanes}): {} -> w{w} ({})", row.join(", "), ops.join("; "));
        }
        // The chunks of a SIMD group take turns at the kernel's own exchanges, not at its callees'.
        if ssa.funcs[1..].iter().any(|f| f.cross) {
            sg_lanes
        } else if sg_lanes >= 16 && sme_streaming_eligible(ssa, 16, false, false) {
            16
        } else {
            w
        }
    } else {
        w.min(sg_lanes)
    };
    if !matches!(w, 1 | 2 | 4 | 8 | 16 | 32) {
        return Err(Error(format!("{name}: a width of {w} lanes")));
    }
    let chunked = ssa.funcs[0].cross && w < sg_lanes;
    let r = Regs { w, bits: wide_bits(w) };
    if chunked && let Some(f) = ssa.funcs[1..].iter().find(|f| f.cross) {
        return Err(Error(format!("{name}: {} has a cross-lane operation: the kernel runs at {sg_lanes} lanes, not {w}", f.name)));
    }
    let needs_frame_params = ssa.funcs[0].insts.iter().any(|i| i.op == O::FrameAddr);
    let waits = ssa.funcs.iter().any(|f| f.insts.iter().any(|i| matches!(i.op, O::Bar | O::Yield)));
    let yields = ssa.funcs.iter().any(|f| f.insts.iter().any(|i| matches!(i.op, O::Yield)));
    let sme_full = sme_streaming_eligible(ssa, w, chunked, waits);
    // Which functions may fail the SIMD group (integer div/rem by 0, `Agree`, or transitively calling one that may):
    // calls to non-faulting callees skip `check_failed` and avoid splitting basic blocks at every helper call.
    let mut can_fail: Vec<bool> = ssa
        .funcs
        .iter()
        .map(|f| {
            f.insts.iter().any(|i| {
                i.op == O::Agree
                    || (i.op == O::Bin && !i.m.float() && matches!(Op::of(u32::from(i.sub)), Op::Div | Op::Rem))
            })
        })
        .collect();
    loop {
        let mut changed = false;
        for (k, f) in ssa.funcs.iter().enumerate() {
            if !can_fail[k] && f.insts.iter().any(|i| i.op == O::Call && can_fail[i.a as usize]) {
                can_fail[k] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let wk = crate::pressure::WIDTHS.iter().position(|&x| x == w).expect("a width");
    let ps = crate::pressure::of(ssa);
    let mut module = module(crate::pressure::loops_short_of_vectors(&ps, wk, crate::pressure::Files::host()), r.bits)?;
    let cc = module.isa().default_call_conv();
    // Each function's convention: the platform's (its callers save what they keep), or one that keeps its callers'
    // registers (it saves what it writes), whichever saves fewer (`pressure::keeps_callers`).
    let keeps = crate::pressure::keeps_callers(&ps, wk);
    let sigs: Vec<Signature> = ssa
        .funcs
        .iter()
        .enumerate()
        .map(|(k, f)| signature(f, k == 0, r, if keeps[k] { cranelift_codegen::isa::CallConv::PreserveAll } else { cc }))
        .collect();
    let ids: Vec<FuncId> = sigs.iter().enumerate().map(|(k, s)| module.declare_function(&format!("f{k}"), Linkage::Local, s).map_err(|e| Error(format!("{name}: {e}")))).collect::<Result<_, _>>()?;
    let mut fbc = FunctionBuilderContext::new();
    let mut ctx = module.make_context();
    // The kernel's function again for a chunk whose lanes all run (`Cg::full`), after the SSA's functions.
    let full_id = module.declare_function("full", Linkage::Local, &sigs[0]).map_err(|e| Error(format!("{name}: {e}")))?;
    let wc = w
        | u32::from(chunked) << 16
        | u32::from(waits) << 17
        | u32::from(yields) << 18
        | u32::from(needs_frame_params) << 19
        | (sg_lanes & 0x3f) << 20;
    let mut kept = Some(Kept::new(wc, ssa.funcs.len() + 2));
    // A development hook: each machine instruction's SSA value, to the file `RERAIL_UKL_VEC_CL_MAP` names (appended),
    // for a profile of the compiled code: `start end kernel function value operation`.
    let map = std::env::var("RERAIL_UKL_VEC_CL_MAP").ok();
    let mut spans: Vec<(usize, SrcSpans)> = Vec::new();
    let mut listing = Vec::new();
    let asm = std::env::var("RERAIL_UKL_VEC_ASM").ok();
    let jobs: Vec<(usize, bool)> = (0..ssa.funcs.len()).map(|k| (k, false)).chain(std::iter::once((0, true))).collect();
    let total_insts: usize = ssa.funcs.iter().map(|f| f.insts.len()).sum::<usize>() + ssa.full.insts.len();
    if jobs.len() > 1 && total_insts >= 1000 {
        let mut work: Vec<(usize, bool, FuncId, cranelift_codegen::Context, Vec<ir::FuncRef>)> = jobs
            .into_iter()
            .map(|(k, full)| {
                let fid = if full { full_id } else { ids[k] };
                let mut c = module.make_context();
                c.func.signature = sigs[k].clone();
                c.func.name = ir::UserFuncName::user(0, fid.as_u32());
                let callees = ids.iter().map(|&id| module.declare_func_in_func(id, &mut c.func)).collect();
                (k, full, fid, c, callees)
            })
            .collect();
        let isa_ref = module.isa();
        let compiled: Vec<R<()>> = crate::par_map(&mut work, |(k, full, _, c, callees)| {
            let f = if *full { &ssa.full } else { &ssa.funcs[*k] };
            let mut local_fbc = FunctionBuilderContext::new();
            let mut use_sme = *full && sme_full;
            let saved_callees = callees.clone();
            loop {
                let res = {
                    let b = FunctionBuilder::new(&mut c.func, &mut local_fbc);
                    let mut g = Cg::new(b, ssa, f, *k == 0, r, sg_lanes, places, cc, Vec::new(), &can_fail);
                    g.full = *full;
                    g.sme = use_sme;
                    if chunked && *k == 0 {
                        g.chunked = true;
                        g.group_dec = crate::ssa::group_decisions(ssa, f);
                    }
                    g.callees = saved_callees.clone();
                    let r = g.function();
                    if r.is_ok() {
                        g.b.seal_all_blocks();
                        g.b.finalize();
                    }
                    r
                };
                match res {
                    Ok(()) => break,
                    Err(e) if use_sme && e.0 == SME_FALLBACK => {
                        let sig = c.func.signature.clone();
                        let fname = c.func.name.clone();
                        let ext_funcs = c.func.dfg.ext_funcs.clone();
                        c.func.clear();
                        c.func.signature = sig;
                        c.func.name = fname;
                        c.func.dfg.ext_funcs = ext_funcs;
                        local_fbc = FunctionBuilderContext::new();
                        use_sme = false;
                    }
                    Err(e) => return Err(Error(format!("{name}: {}: {e}", f.name))),
                }
            }
            c.set_disasm(asm.is_some() || listed);
            if let Some(dir) = &asm {
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.clif", if *full { ".full" } else { "" }), c.func.display().to_string());
            }
            c.compile(isa_ref, &mut cranelift_codegen::control::ControlPlane::default()).map_err(|e| Error(format!("{name}: {}: {e:?}", f.name)))?;
            Ok(())
        });
        for res in compiled {
            res?;
        }
        for (k, full, fid, c, _) in work {
            let f = if full { &ssa.full } else { &ssa.funcs[k] };
            let cc = c.compiled_code().ok_or_else(|| Error(format!("{name}: {}: no compiled code", f.name)))?;
            let mut mrelocs = Vec::with_capacity(cc.buffer.relocs().len());
            for rel in cc.buffer.relocs() {
                let target = match &rel.target {
                    cranelift_codegen::FinalizedRelocTarget::ExternalName(ir::ExternalName::User(reff)) => {
                        let u = &c.func.params.user_named_funcs()[*reff];
                        cranelift_module::ModuleRelocTarget::user(u.namespace, u.index)
                    }
                    cranelift_codegen::FinalizedRelocTarget::ExternalName(ir::ExternalName::LibCall(lc)) => cranelift_module::ModuleRelocTarget::LibCall(*lc),
                    cranelift_codegen::FinalizedRelocTarget::Func(func_id) => cranelift_module::ModuleRelocTarget::user(0, *func_id),
                    other => return Err(Error(format!("{name}: {}: unsupported reloc target {other:?}", f.name))),
                };
                mrelocs.push(cranelift_module::ModuleReloc { offset: rel.offset, kind: rel.kind, name: target, addend: rel.addend });
            }
            module.define_function_bytes(fid, u64::from(cc.buffer.alignment), cc.buffer.data(), &mrelocs).map_err(|e| Error(format!("{name}: {}: {e:?}", f.name)))?;
            if let (Some(dir), Some(v)) = (&asm, cc.vcode.clone()) {
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.s", if full { ".full" } else { "" }), format!("; {}\n{v}", f.name));
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.opt.clif", if full { ".full" } else { "" }), c.func.display().to_string());
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.bin", if full { ".full" } else { "" }), cc.code_buffer());
            }
            if listed {
                listing.push(cc.vcode.clone().unwrap_or_default());
            }
            kept = kept.and_then(|kp| kp.add(&c));
            if map.is_some() {
                let mut ls: SrcSpans = cc.buffer.get_srclocs_sorted().iter().map(|l| (l.start, l.end, l.loc.bits())).collect();
                ls.push((0, cc.code_buffer().len() as u32, u32::MAX));
                spans.push((k | usize::from(full) << 31, ls));
            }
        }
    } else {
        for (k, full) in jobs {
            let f = if full { &ssa.full } else { &ssa.funcs[k] };
            let fid = if full { full_id } else { ids[k] };
            let mut use_sme = full && sme_full;
            loop {
                ctx.func.signature = sigs[k].clone();
                ctx.func.name = ir::UserFuncName::user(0, fid.as_u32());
                let res = {
                    let b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
                    let refs = Vec::new();
                    let mut g = Cg::new(b, ssa, f, k == 0, r, sg_lanes, places, cc, refs, &can_fail);
                    g.full = full;
                    g.sme = use_sme;
                    if chunked && k == 0 {
                        g.chunked = true;
                        g.group_dec = crate::ssa::group_decisions(ssa, f);
                    }
                    g.callees = ids.iter().map(|&id| module.declare_func_in_func(id, g.b.func)).collect();
                    let r = g.function();
                    if r.is_ok() {
                        g.b.seal_all_blocks();
                        g.b.finalize();
                    }
                    r
                };
                match res {
                    Ok(()) => break,
                    Err(e) if use_sme && e.0 == SME_FALLBACK => {
                        module.clear_context(&mut ctx);
                        fbc = FunctionBuilderContext::new();
                        use_sme = false;
                    }
                    Err(e) => return Err(Error(format!("{name}: {}: {e}", f.name))),
                }
            }
            ctx.set_disasm(asm.is_some() || listed);
            if let Some(dir) = &asm {
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.clif", if full { ".full" } else { "" }), ctx.func.display().to_string());
            }
            module.define_function(fid, &mut ctx).map_err(|e| Error(format!("{name}: {}: {e:?}", f.name)))?;
            if let (Some(dir), Some(v)) = (&asm, ctx.compiled_code().and_then(|c| c.vcode.clone())) {
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.s", if full { ".full" } else { "" }), format!("; {}\n{v}", f.name));
                let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.opt.clif", if full { ".full" } else { "" }), ctx.func.display().to_string());
                if let Some(cc) = ctx.compiled_code() {
                    let _ = std::fs::write(format!("{dir}/{name}.w{w}.{k}{}.bin", if full { ".full" } else { "" }), cc.code_buffer());
                }
            }
            if listed {
                listing.push(ctx.compiled_code().and_then(|c| c.vcode.clone()).unwrap_or_default());
            }
            kept = kept.and_then(|kp| kp.add(&ctx));
            if map.is_some() && let Some(cc) = ctx.compiled_code() {
                let mut ls: SrcSpans = cc.buffer.get_srclocs_sorted().iter().map(|l| (l.start, l.end, l.loc.bits())).collect();
                // The whole function, after its instructions' (an address in none of them is its own code's).
                ls.push((0, cc.code_buffer().len() as u32, u32::MAX));
                spans.push((k | usize::from(full) << 31, ls));
            }
            module.clear_context(&mut ctx);
        }
    }
    // The entry: each chunk of the SIMD group's lanes that has a lane, its kernel's function.
    let mut esig = Signature::new(cc);
    esig.params.push(AbiParam::new(I64));
    let eid = module.declare_function("entry", Linkage::Local, &esig).map_err(|e| Error(format!("{name}: {e}")))?;
    ctx.func.signature = esig;
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let kernel = module.declare_func_in_func(ids[0], b.func);
        let full = module.declare_func_in_func(full_id, b.func);
        entry(&mut b, kernel, full, r, sg_lanes, chunked, places);
        b.seal_all_blocks();
        b.finalize();
    }
    module.define_function(eid, &mut ctx).map_err(|e| Error(format!("{name}: the entry: {e:?}")))?;
    kept = kept.and_then(|kp| kp.add(&ctx));
    module.clear_context(&mut ctx);
    module.finalize_definitions().map_err(|e| Error(format!("{name}: {e}")))?;
    // SAFETY: a finalized function of `Entry`'s signature.
    let entry = unsafe { std::mem::transmute::<*const u8, Entry>(module.get_finalized_function(eid)) };
    if let Some(path) = &map {
        use std::fmt::Write as _;
        let mut out = String::new();
        for (kf, ls) in &spans {
            let (k, full) = (kf & !(1 << 31), kf >> 31 == 1);
            let base = module.get_finalized_function(if full { full_id } else { ids[k] }) as u64;
            let f = if full { &ssa.full } else { &ssa.funcs[k] };
            let fname = if full { format!("{}.full", f.name) } else { f.name.clone() };
            for &(a, b, v) in ls {
                let op = if v == u32::MAX {
                    "fn".to_string()
                } else if (v as usize) < f.insts.len() {
                    // A memory operation's address from a frame variable (a lane's at its stride): `@frame`.
                    let i = &f.insts[v as usize];
                    let from_frame = |mut x: u32| {
                        for _ in 0..4 {
                            let Some(d) = f.insts.get(x as usize) else { return false };
                            match d.op {
                                O::FrameAddr => return true,
                                O::Bin | O::Cast => x = d.a,
                                _ => return false,
                            }
                        }
                        false
                    };
                    let frame = matches!(i.op, O::Load | O::Store | O::Copy | O::Zero) && (from_frame(i.a) || (i.op == O::Copy && from_frame(i.b)));
                    format!("{:?}/{}{}:{:?}", i.op, i.sub, if frame { "@frame" } else { "" }, i.shape)
                } else {
                    "-".into()
                };
                let _ = writeln!(out, "{:x} {:x} {name} {fname} {v} {op}", base + u64::from(a), base + u64::from(b));
            }
        }
        let base = module.get_finalized_function(eid) as u64;
        let _ = writeln!(out, "{base:x} {:x} {name} entry 0 fn", base + 4096);
        if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            use std::io::Write as _;
            let _ = fh.write_all(out.as_bytes());
        }
    }
    Ok((Compiled { _module: module, entry, width: w, sg_lanes, needs_frame_params, chunked, waits, yields, listing }, kept.map(|k| k.out)))
}

/// What the compiled code is: the host's target and features, and the compiler's own source (the SSA's, its
/// simplifier's, the calls it chooses (`rsa::library`), this back end's, the runtime's state it reads), so a kept form
/// is loaded only by the compiler that made it.
pub fn host() -> String {
    // FNV-1a over the sources.
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for src in [include_str!("ssa.rs"), include_str!("simplify.rs"), include_str!("rsa.rs"), include_str!("cl.rs"), include_str!("exec.rs"), include_str!("fiber.rs"), include_str!("pressure.rs"), include_str!("weave.rs"), include_str!("copies.rs")] {
        for &b in src.as_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    match isa(false, 128) {
        Ok(isa) => format!("{} {} {h:016x}", isa.triple(), isa.isa_flags().iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")),
        Err(e) => e.0,
    }
}

/// The kept form's first bytes, and its version.
const KEPT: &[u8; 8] = b"UKLCL009";

/// The relocations a kept form holds: a call of another of its functions, each target's.
const RELOCS: [cranelift_codegen::binemit::Reloc; 10] = {
    use cranelift_codegen::binemit::Reloc::*;
    [Arm64Call, X86CallPCRel4, X86CallPLTRel4, X86PCRel4, Abs8, Abs4, X86GOTPCRel4, Aarch64AdrGotPage21, Aarch64Ld64GotLo12Nc, Aarch64AdrPrelPgHi21]
};

/// A kept form being written: its width, its functions' count, then each function's alignment, bytes and
/// relocations (offset, kind, the function it names, addend), little-endian; the entry last.
struct Kept {
    out: Vec<u8>,
}

impl Kept {
    fn new(w: u32, funcs: usize) -> Kept {
        let mut out = KEPT.to_vec();
        out.extend(w.to_le_bytes());
        out.extend((funcs as u32).to_le_bytes());
        Kept { out }
    }

    /// The function `ctx` compiled, added; none if a relocation is not one it holds.
    fn add(mut self, ctx: &cranelift_codegen::Context) -> Option<Kept> {
        let cc = ctx.compiled_code()?;
        let code = cc.buffer.data();
        self.out.extend(cc.buffer.alignment.to_le_bytes());
        self.out.extend((code.len() as u64).to_le_bytes());
        self.out.extend(code);
        let relocs = cc.buffer.relocs();
        self.out.extend((relocs.len() as u32).to_le_bytes());
        for r in relocs {
            let kind = RELOCS.iter().position(|&k| k == r.kind)? as u8;
            let index = match r.target {
                cranelift_codegen::FinalizedRelocTarget::ExternalName(ir::ExternalName::User(reff)) => ctx.func.params.user_named_funcs()[reff].index,
                _ => return None,
            };
            self.out.extend(r.offset.to_le_bytes());
            self.out.push(kind);
            self.out.extend(index.to_le_bytes());
            self.out.extend(r.addend.to_le_bytes());
        }
        Some(self)
    }
}

/// A kept form (`compile`'s) loaded: its code, linked; none if it is not one.
pub fn load(bytes: &[u8]) -> Option<Compiled> {
    let mut at = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let b = bytes.get(at..at + n)?;
        at += n;
        Some(b)
    };
    if take(8)? != KEPT {
        return None;
    }
    let u32_of = |b: &[u8]| u32::from_le_bytes(b.try_into().expect("4 bytes"));
    let wc = u32_of(take(4)?);
    let (w, chunked, waits, yields, needs_frame_params, sg_lanes) = (
        wc & 0xffff,
        wc >> 16 & 1 == 1,
        wc >> 17 & 1 == 1,
        wc >> 18 & 1 == 1,
        wc >> 19 & 1 == 1,
        ((wc >> 20) & 0x3f).clamp(1, 32),
    );
    let n = u32_of(take(4)?) as usize;
    if n == 0 {
        return None;
    }
    // Machine code: the flag of its compile is past.
    let mut module = module(false, 128).ok()?;
    let sig = Signature::new(module.isa().default_call_conv());
    let ids: Vec<FuncId> = (0..n).map(|k| module.declare_function(&format!("f{k}"), Linkage::Local, &sig).ok()).collect::<Option<_>>()?;
    for &id in &ids {
        let align = u32_of(take(4)?);
        let len = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
        let code = take(len)?.to_vec();
        let nr = u32_of(take(4)?) as usize;
        let mut relocs = Vec::with_capacity(nr);
        for _ in 0..nr {
            let offset = u32_of(take(4)?);
            let kind = *RELOCS.get(take(1)?[0] as usize)?;
            let index = u32_of(take(4)?);
            let addend = i64::from_le_bytes(take(8)?.try_into().ok()?);
            if index as usize >= n {
                return None;
            }
            relocs.push(cranelift_module::ModuleReloc { offset, kind, name: cranelift_module::ModuleRelocTarget::user(0, index), addend });
        }
        module.define_function_bytes(id, u64::from(align), &code, &relocs).ok()?;
    }
    if take(1).is_some() {
        return None;
    }
    module.finalize_definitions().ok()?;
    // SAFETY: the kept form's last function is its entry, of `Entry`'s signature.
    let entry = unsafe { std::mem::transmute::<*const u8, Entry>(module.get_finalized_function(*ids.last()?)) };
    Some(Compiled { _module: module, entry, width: w, sg_lanes, needs_frame_params, chunked, waits, yields, listing: Vec::new() })
}

/// The address space a kernel's code is in: one arena, so a call of one of its functions by another is in a direct
/// call's reach (AArch64's `bl`, 128 MB; x86-64's `call`, 2 GB). Each allocation in a place of its own (the system
/// provider's, `mmap`s) put them anywhere, and a call out of reach went elsewhere.
const ARENA: usize = 64 << 20;

fn module(remat: bool, bits: u32) -> R<cranelift_jit::JITModule> {
    let mut b = cranelift_jit::JITBuilder::with_isa(isa(remat, bits)?, cranelift_module::default_libcall_names());
    let arena = cranelift_jit::ArenaMemoryProvider::new_with_size(ARENA).map_err(|e| Error(format!("the compiled code's arena: {e}")))?;
    b.memory_provider(Box::new(arena));
    Ok(cranelift_jit::JITModule::new(b))
}

/// A lanes value's registers: `w` lanes, in vector registers of `bits` bits (128; 256 where the target has AVX2
/// and `w` is 8 or more, decision 0755).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Regs {
    w: u32,
    bits: u32,
}

impl Regs {
    /// One lane: scalars.
    const ONE: Regs = Regs { w: 1, bits: 128 };

    /// The 32-bit lanes a register holds.
    fn per(self) -> u32 {
        self.bits / 32
    }

    /// The lanes of `m` a register holds.
    fn lanes_of(self, m: M) -> u32 {
        if wide(m) { self.bits / 64 } else { self.bits / 32 }
    }

    /// The same lanes in 128-bit registers: for the operations written for them alone (byte shuffles), with
    /// `Cg::narrow_parts` and `Cg::widen_parts` of their operands and results.
    fn narrow(self) -> Regs {
        Regs { w: self.w, bits: 128 }
    }

    /// The bytes of a register.
    fn bytes(self) -> i32 {
        (self.bits / 8) as i32
    }

    /// A mask's parts: one `I32` (0 or all ones) at 1 lane, else registers of 32-bit lanes.
    fn mask_parts(self) -> usize {
        if self.w == 1 { 1 } else { (self.w / self.per()).max(1) as usize }
    }

    fn mask_ty(self) -> Type {
        if self.w == 1 { I32 } else { self.i32s() }
    }

    /// A register of 32- or 64-bit integer lanes, or 32- or 64-bit floats.
    fn i32s(self) -> Type {
        match self.bits { 512 => I32X16, 256 => I32X8, _ => I32X4 }
    }
    fn i64s(self) -> Type {
        match self.bits { 512 => I64X8, 256 => I64X4, _ => I64X2 }
    }
    #[allow(dead_code)]
    fn i8s(self) -> Type {
        match self.bits { 512 => I8X64, 256 => I8X32, _ => I8X16 }
    }
    #[allow(dead_code)]
    fn i16s(self) -> Type {
        match self.bits { 512 => I16X32, 256 => I16X16, _ => I16X8 }
    }
    fn f32s(self) -> Type {
        match self.bits { 512 => F32X16, 256 => F32X8, _ => F32X4 }
    }
    fn f64s(self) -> Type {
        match self.bits { 512 => F64X8, 256 => F64X4, _ => F64X2 }
    }

    /// A lanes value of `m`'s parts and their type.
    fn parts(self, m: M) -> (usize, Type) {
        let lane = if wide(m) { 64 } else { 32 };
        if self.w == 1 {
            return (
                1,
                match m {
                    M::F32 => F32,
                    M::F64 => F64,
                    _ if wide(m) => I64,
                    _ => I32,
                },
            );
        }
        let t = match m {
            M::F32 => self.f32s(),
            M::F64 => self.f64s(),
            _ if wide(m) => self.i64s(),
            _ => self.i32s(),
        };
        (((self.w * lane) / self.bits).max(1) as usize, t)
    }
}

/// A function's signature at width `w`: the SIMD group's state, the frame, the first lane, the entry's lanes, its
/// arguments (none for the kernel's, which reads them from the state); its result.
fn signature(f: &Func, kernel: bool, r: Regs, cc: cranelift_codegen::isa::CallConv) -> Signature {
    let mut s = Signature::new(cc);
    for _ in 0..3 {
        s.params.push(AbiParam::new(I64));
    }
    for _ in 0..r.mask_parts() {
        s.params.push(AbiParam::new(r.mask_ty()));
    }
    if !kernel {
        for &(m, sh) in &f.args {
            push_shape(&mut s.params, m, sh, r);
        }
    }
    let (m, sh) = f.ret;
    push_shape(&mut s.returns, m, sh, r);
    s
}

fn push_shape(to: &mut Vec<AbiParam>, m: M, sh: Shape, r: Regs) {
    match sh {
        Shape::Uniform => to.push(AbiParam::new(uty(m))),
        Shape::Lanes => {
            let (n, t) = r.parts(m);
            to.extend(std::iter::repeat_n(AbiParam::new(t), n));
        }
        Shape::Mask => to.extend(std::iter::repeat_n(AbiParam::new(r.mask_ty()), r.mask_parts())),
        Shape::None => {}
    }
}

/// The entry's body: for each chunk of `w` lanes, its lanes of the SIMD group's (`live`), the kernel's function
/// called if it has one; `chunked`, the kernel's function once, which runs the chunks itself (`Cg::split`): the full
/// one where every lane of the SIMD group runs.
fn entry(b: &mut FunctionBuilder, kernel: ir::FuncRef, full: ir::FuncRef, r: Regs, sg_lanes: u32, chunked: bool, pl: &Places) {
    let w = r.w;
    let e = b.create_block();
    b.append_block_params_for_function_params(e);
    b.switch_to_block(e);
    let sg = b.block_params(e)[0];
    let live = b.ins().uload32(mf(), sg, pl.live);
    let fp = b.ins().load(I64, mf(), sg, pl.frame);
    if chunked {
        // Its first lane and its mask parameters unread: each chunk's are the function's own.
        let zero = b.ins().iconst(I64, 0);
        let all_sg = if sg_lanes == 32 { 0xffff_ffff } else { (1i64 << sg_lanes) - 1 };
        let is_full = b.ins().icmp_imm(IntCC::Equal, live, all_sg);
        let (fb, pb, join) = (b.create_block(), b.create_block(), b.create_block());
        b.ins().brif(is_full, fb, &[], pb, &[]);
        for (blk, f) in [(fb, full), (pb, kernel)] {
            b.switch_to_block(blk);
            let bits32 = b.ins().ireduce(I32, live);
            let mut args = vec![sg, fp, zero];
            args.extend(mask_of_bits(b, bits32, r));
            b.ins().call(f, &args);
            b.ins().jump(join, &[]);
        }
        b.switch_to_block(join);
        b.ins().return_(&[]);
        return;
    }
    if w == sg_lanes {
        // Single chunk covering the entire SIMD group: zero loop overhead.
        let zero = b.ins().iconst(I64, 0);
        let bits = if w == 32 { live } else { b.ins().band_imm(live, (1i64 << w) - 1) };
        let (body, done) = (b.create_block(), b.create_block());
        b.ins().brif(bits, body, &[], done, &[]);
        b.switch_to_block(body);
        call_kernel(b, kernel, full, bits, r, sg, fp, zero);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        return;
    }
    let head = b.create_block();
    let body = b.create_block();
    let next = b.create_block();
    let done = b.create_block();
    b.append_block_param(head, I64);
    let zero = b.ins().iconst(I64, 0);
    b.ins().jump(head, &[BlockArg::Value(zero)]);
    b.switch_to_block(head);
    let lane0 = b.block_params(head)[0];
    let shifted = b.ins().ushr(live, lane0);
    let bits = if w == 32 { shifted } else { b.ins().band_imm(shifted, (1i64 << w) - 1) };
    b.ins().brif(bits, body, &[], next, &[]);
    b.switch_to_block(body);
    call_kernel(b, kernel, full, bits, r, sg, fp, lane0);
    b.ins().jump(next, &[]);
    b.switch_to_block(next);
    let l = b.ins().iadd_imm(lane0, i64::from(w));
    let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, l, i64::from(sg_lanes));
    b.ins().brif(more, head, &[BlockArg::Value(l)], done, &[]);
    b.switch_to_block(done);
    b.ins().return_(&[]);
}

/// A chunk's call of the kernel's function, its lanes `bits` (an `I64`, not 0): the full one (`Cg::full`) when every
/// lane of the chunk runs, else the one of its mask.
#[allow(clippy::too_many_arguments)]
fn call_kernel(b: &mut FunctionBuilder, kernel: ir::FuncRef, full: ir::FuncRef, bits: Value, r: Regs, sg: Value, fp: Value, lane0: Value) {
    let w = r.w;
    let all = if w == 32 { 0xffff_ffff } else { (1i64 << w) - 1 };
    let is_full = b.ins().icmp_imm(IntCC::Equal, bits, all);
    let (fb, pb, join) = (b.create_block(), b.create_block(), b.create_block());
    b.ins().brif(is_full, fb, &[], pb, &[]);
    for (blk, f) in [(fb, full), (pb, kernel)] {
        b.switch_to_block(blk);
        let bits32 = b.ins().ireduce(I32, bits);
        let mask = mask_of_bits(b, bits32, r);
        let mut args = vec![sg, fp, lane0];
        args.extend(mask);
        b.ins().call(f, &args);
        b.ins().jump(join, &[]);
    }
    b.switch_to_block(join);
}

/// A mask's parts from its lanes' bits (`I32`, bit `j` lane `j` of the chunk).
fn mask_of_bits(b: &mut FunctionBuilder, bits: Value, r: Regs) -> Vec<Value> {
    if r.w == 1 {
        let one = b.ins().band_imm(bits, 1);
        return vec![b.ins().ineg(one)];
    }
    let v = b.ins().splat(r.i32s(), bits);
    (0..r.mask_parts())
        .map(|p| {
            let l = r.per() * p as u32;
            let sel: Vec<u32> = (0..r.per()).map(|j| 1 << (l + j)).collect();
            let sel = vconst32(b, &sel);
            let x = b.ins().band(v, sel);
            b.ins().icmp(IntCC::Equal, x, sel)
        })
        .collect()
}

/// A lanes value whose lane `j` is `first + j * step` (`first` a 64-bit sum, `Lin`): in its type's bits, or
/// (`exact`) as an integer, so a cast that widens it keeps it. `group`, where known: its value at the SIMD group's
/// lane 0, so the SIMD group's lane `l` (0 to 31) is `group + l * step` (the first dimension's thread id: its group
/// lane 0's a multiple of 32, `exec::run`'s).
#[derive(Clone)]
struct Steps {
    first: Lin,
    step: i64,
    exact: bool,
    group: Option<Lin>,
}

/// Loads of 1- or 2-byte lanes of one block, each `step` bytes from the last, whose spans overlap: their bytes from
/// the first one's lane 0 (`at`) on, `lo` to `hi`, in windows of 16 (each loaded where a load first needs it, one
/// value for every load that reads it), or, where the span is under 16 bytes, in one window of two loads of 8, 4 or
/// 2 bytes at its ends. `wide`: each window's halves widened to 16-bit lanes.
struct ByteGroup {
    at: Value,
    step: i64,
    lo: i64,
    hi: i64,
    windows: Vec<(i64, Value)>,
    wide: HashMap<(Value, bool), Value>,
}

/// A 64-bit integer as a sum: of `I64` values each times a constant, each with the loop depth of the block that makes
/// it, and a constant. Made (`Cg::sum`) in order of depth, so the part a loop does not change is one value its loop
/// can be left with (Cranelift hoists it), and the loop adds only what changes (an address: a pointer and its
/// counter's multiple, not the counter's sum with the invariant terms, widened and scaled each time round).
#[derive(Clone, Debug, Default)]
struct Lin {
    terms: Vec<(Value, i64, u32)>,
    k: i64,
}

impl Lin {
    fn leaf(v: Value, depth: u32) -> Lin {
        Lin { terms: vec![(v, 1, depth)], k: 0 }
    }

    fn konst(k: i64) -> Lin {
        Lin { terms: Vec::new(), k }
    }

    fn plus(mut self, o: Lin) -> Lin {
        for t in o.terms {
            match self.terms.iter_mut().find(|x| x.0 == t.0) {
                Some(x) => x.1 = x.1.wrapping_add(t.1),
                None => self.terms.push(t),
            }
        }
        self.k = self.k.wrapping_add(o.k);
        self.terms.retain(|t| t.1 != 0);
        self
    }

    fn times(mut self, c: i64) -> Lin {
        for t in &mut self.terms {
            t.1 = t.1.wrapping_mul(c);
        }
        self.k = self.k.wrapping_mul(c);
        self.terms.retain(|t| t.1 != 0);
        self
    }

    /// The power of two every value of the sum is a multiple of (its log): its constants' least.
    fn align(&self) -> u32 {
        self.terms.iter().map(|t| t.1.trailing_zeros()).chain([self.k.trailing_zeros()]).min().unwrap_or(64)
    }

    /// The sum over `2^k`, where `align` is at least `k`.
    fn over(mut self, k: u32) -> Lin {
        for t in &mut self.terms {
            t.1 >>= k;
        }
        self.k >>= k;
        self
    }
}

/// A register of 32-bit lanes `x`: 4 (`I32X4`), 8 (`I32X8`), or 16 (`I32X16`).
fn vconst32(b: &mut FunctionBuilder, x: &[u32]) -> Value {
    let bytes: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
    let c = b.func.dfg.constants.insert(ConstantData::from(bytes));
    let t = match x.len() {
        16 => I32X16,
        8 => I32X8,
        _ => I32X4,
    };
    b.ins().vconst(t, c)
}

/// A register of 64-bit lanes `x`: 2 (`I64X2`), 4 (`I64X4`), or 8 (`I64X8`).
fn vconst64(b: &mut FunctionBuilder, x: &[u64]) -> Value {
    let bytes: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
    let c = b.func.dfg.constants.insert(ConstantData::from(bytes));
    let t = match x.len() {
        8 => I64X8,
        4 => I64X4,
        _ => I64X2,
    };
    b.ins().vconst(t, c)
}

/// A function's code generator.
struct Cg<'a, 'b> {
    b: FunctionBuilder<'b>,
    ssa: &'a Ssa,
    f: &'a Func,
    kernel: bool,
    w: u32,
    sg_lanes: u32,
    /// Its registers (`w`, and their bits).
    r: Regs,
    pl: &'a Places,
    cc: cranelift_codegen::isa::CallConv,
    callees: Vec<ir::FuncRef>,
    can_fail: &'a [bool],
    blocks: Vec<ir::Block>,
    vals: Vec<Rp>,
    sg: Value,
    fp: Value,
    lane0: Value,
    env: Value,
    /// The function's entry's lanes (its `Entry` value), whose stores need no blend.
    entry_v: V,
    /// A scratch slot: a lanes value stored to read one lane by a dynamic index.
    slot: Option<ir::StackSlot>,
    /// A comparison's mask, before it is made a `bool`'s lanes (`MaskOf` of it takes it).
    raw: HashMap<V, Vec<Value>>,
    /// The frame variables' addresses (`FrameAddr`): base and stride.
    frame_of: HashMap<V, (u32, u32)>,
    /// The lanes values that are their chunk's first lane's value and a constant step per lane (`Steps`): a thread's
    /// id in its group's first dimension, and the sums, products and casts of it, to the addresses made of them.
    steps: HashMap<V, Steps>,
    /// Stores of 1- or 2-byte lanes some bytes apart, held until their bytes are whole elements (`hold_bytes`).
    held: Vec<(M, V, V, V)>,
    /// Loads of 1- or 2-byte lanes of one block whose spans overlap (`load_bytes`): each group's windows, and each
    /// load's group and its first byte from the group's first load's.
    bgroups: Vec<ByteGroup>,
    bmember: HashMap<V, (usize, i64)>,
    /// An unsigned such load's lanes as each register's window and the window's byte each byte of its lanes is (0xff:
    /// 0), with the block it is in: an `or` of them is one swizzle of their bytes (`or_bytes`).
    byte_src: HashMap<V, (usize, ByteSrcs)>,
    /// Each value's readers (`ssa::reads`): how many, and which.
    nuse: Vec<u32>,
    users: Vec<Vec<V>>,
    /// The uniform 32-bit values held with their bits past 32 not made (`low_only`): every reader reads only their
    /// low 32 bits.
    dirty: std::collections::HashSet<V>,
    /// The blocks' immediate dominators, and the bounds the branches give: a value at most the bound in the blocks
    /// the branch's side dominates (`bound`).
    idom: Vec<usize>,
    below: HashMap<V, Vec<(u64, usize)>>,
    /// A counted loop's counter `k` (a header's parameter, from a constant up by 1 while `k + 1 < N`): its block
    /// parameter is `k - N` (`counted`: it and `N`), so the loop runs while that is not 0 (`count_tests`: the test
    /// of `k + 1 < N`, the counter's).
    counted: HashMap<V, (Value, i64)>,
    count_tests: HashMap<V, V>,
    /// Each value's block, and each block's loop depth (the natural loops it is in), for `Lin`'s order.
    block_of: Vec<u32>,
    depth: Vec<u32>,
    preds: Vec<Vec<usize>>,
    /// Splats and 64-bit masks made in the block being made.
    splats: HashMap<(V, u32), Vec<Value>>,
    masks64: HashMap<V, Vec<Value>>,
    /// The function's entry's lanes as bits (`mask_bits`).
    entry_bits: Value,
    helper_sigs: HashMap<usize, ir::SigRef>,
    /// Whether the function runs a chunk of its SIMD group's lanes, as a fiber of its own (`Compiled::chunked`), and
    /// then which blocks' branches are the group's (`ssa::group_decisions`); the block being made.
    chunked: bool,
    group_dec: Vec<bool>,
    /// A masked load of lanes evenly apart being made for a chunk not all of whose lanes run (`load_lanes`).
    strided_off: bool,
    /// A development hook (`exec::gather_stats`): each gather's lanes' addresses counted (`gstat`), and the value
    /// being made, its site's name.
    gstat: bool,
    at_x: V,
    cur_block: usize,
    /// The kernel's function for a chunk whose lanes all run: its entry's mask all lanes, a constant.
    full: bool,
    /// ARM64 SME2 512-bit streaming-SVE2 mode (`smstart sm` .. `smstop sm`, 16 × 32-bit lanes per Z register).
    sme: bool,
    /// The masks known to have every lane of the chunk (`all`): the entry's, where the function is `full`, and the
    /// masks made of them.
    ones: std::collections::HashSet<V>,
    /// Every lane's mask, made in the function's entry block (`AllLanes`'s, which every region reads).
    all_k: Vec<Value>,
    /// A chunked kernel's regions (`split`): each block's at its start (`regions`), the blocks a region starts at
    /// (a join of different ones), and the values live at each block's end.
    lab: Vec<Option<crate::ssa::Lab>>,
    resume: Vec<bool>,
    live_out: Vec<Vec<bool>>,
    /// The regions made: their numbers, their first blocks, the values each reads again (or makes again) at its
    /// start, and those now in place of the values they were where the region being made is not their first.
    reg_ids: HashMap<crate::ssa::Lab, usize>,
    reg_blocks: Vec<ir::Block>,
    over: Vec<Vec<(V, Rp, Option<Steps>)>>,
    /// The values each region reads again (not made again): their own values are this region's, their operands' not
    /// (an operand not live at the region's start is another region's), so a pattern of operands (`based`) skips them.
    reloaded: HashSet<(usize, V)>,
    /// The values this region holds in place of others' (`begin`), put back at its end (`undo`).
    applied: Vec<Applied>,
    region: usize,
    /// The values kept across regions: each one's place in the save area (a chunk's at `16 * parts * chunk` past
    /// it), its form (`Rp`'s: 0 uniform, 1 lanes, 2 a mask) and its parts' types; the area's bytes, its slot and
    /// address; the slot of the region to run, the next, and what is done between (`ACT_*`).
    saved: HashMap<V, (i32, u8, Vec<ir::Type>)>,
    /// A value kept as `Rp::At` (form 3): its integers' type, its scale and whether they are the lanes'.
    saved_at: HashMap<V, (M, u64, bool)>,
    save_size: u32,
    save_slot: Option<ir::StackSlot>,
    save_base: Value,
    st: Option<ir::StackSlot>,
    /// The chunk being run (`I64`), and the block that runs the next.
    chunk: Value,
    next: Option<ir::Block>,
    /// The instruction being made, and the regions it has ended (an atomic two).
    cur_inst: V,
    split_n: u8,
    err: Option<Error>,
}

impl<'a, 'b> Cg<'a, 'b> {
    #[allow(clippy::too_many_arguments)]
    fn new(b: FunctionBuilder<'b>, ssa: &'a Ssa, f: &'a Func, kernel: bool, r: Regs, sg_lanes: u32, pl: &'a Places, cc: cranelift_codegen::isa::CallConv, callees: Vec<ir::FuncRef>, can_fail: &'a [bool]) -> Self {
        let w = r.w;
        // The lanes it runs under: its entry's, or every lane (the kernel's all-lanes function, `Ssa::full`).
        let entry_v = (0..f.insts.len() as V).find(|&x| f.inst(x).op == O::Entry).or_else(|| (0..f.insts.len() as V).find(|&x| f.inst(x).op == O::AllLanes)).unwrap_or(NONE);
        let dummy = Value::from_u32(0);
        Cg {
            b,
            ssa,
            f,
            kernel,
            w,
            sg_lanes,
            r,
            pl,
            cc,
            callees,
            can_fail,
            blocks: Vec::new(),
            vals: vec![Rp::None; f.insts.len()],
            sg: dummy,
            fp: dummy,
            lane0: dummy,
            env: dummy,
            entry_v,
            slot: None,
            raw: HashMap::new(),
            frame_of: HashMap::new(),
            steps: HashMap::new(),
            held: Vec::new(),
            bgroups: Vec::new(),
            bmember: HashMap::new(),
            byte_src: HashMap::new(),
            nuse: Vec::new(),
            users: Vec::new(),
            dirty: Default::default(),
            idom: Vec::new(),
            below: HashMap::new(),
            counted: HashMap::new(),
            count_tests: HashMap::new(),
            block_of: Vec::new(),
            depth: Vec::new(),
            preds: Vec::new(),
            splats: HashMap::new(),
            masks64: HashMap::new(),
            entry_bits: dummy,
            helper_sigs: HashMap::new(),
            chunked: false,
            group_dec: Vec::new(),
            strided_off: false,
            gstat: crate::exec::gather_stats(),
            at_x: 0,
            cur_block: 0,
            full: false,
            sme: false,
            ones: std::collections::HashSet::new(),
            all_k: Vec::new(),
            lab: Vec::new(),
            resume: Vec::new(),
            live_out: Vec::new(),
            reg_ids: HashMap::new(),
            reg_blocks: Vec::new(),
            over: Vec::new(),
            reloaded: HashSet::new(),
            applied: Vec::new(),
            region: 0,
            saved: HashMap::new(),
            saved_at: HashMap::new(),
            save_size: 0,
            save_slot: None,
            save_base: dummy,
            st: None,
            chunk: dummy,
            next: None,
            cur_inst: NONE,
            split_n: 0,
            err: None,
        }
    }

    fn function(&mut self) -> R<()> {
        let f = self.f;
        let w = self.w;
        self.blocks = f.blocks.iter().map(|_| self.b.create_block()).collect();
        // A chunked kernel's entry is its chunk loop's (`chunk_loop`), and its first region its first block.
        let e = if self.chunked { self.b.create_block() } else { self.blocks[0] };
        self.b.append_block_params_for_function_params(e);
        // Each block's parameters, by their shapes.
        for (k, blk) in f.blocks.iter().enumerate() {
            for &p in &blk.params {
                let i = f.inst(p);
                let r = match i.shape {
                    Shape::Uniform => Rp::U(self.b.append_block_param(self.blocks[k], uty(i.m))),
                    Shape::Lanes if self.sme => Rp::L(vec![self.b.append_block_param(self.blocks[k], I32X4)]),
                    Shape::Lanes => {
                        let (n, t) = self.r.parts(i.m);
                        Rp::L((0..n).map(|_| self.b.append_block_param(self.blocks[k], t)).collect())
                    }
                    Shape::Mask if self.sme => Rp::K(vec![self.b.append_block_param(self.blocks[k], I32X4)]),
                    Shape::Mask => Rp::K((0..self.r.mask_parts()).map(|_| self.b.append_block_param(self.blocks[k], self.r.mask_ty())).collect()),
                    Shape::None => Rp::None,
                };
                self.vals[p as usize] = r;
            }
        }
        self.b.switch_to_block(e);
        let ps: Vec<Value> = self.b.block_params(e).to_vec();
        self.sg = ps[0];
        self.fp = ps[1];
        self.env = self.b.ins().load(I64, mf(), self.sg, self.pl.env);
        // A SIMD group of 32 lanes at 32 is one chunk, its first lane 0.
        self.lane0 = if w == self.sg_lanes && !self.chunked { self.b.ins().iconst(I64, 0) } else { ps[2] };
        let mp = self.r.mask_parts();
        if self.full {
            // Every lane of the chunk: as `mask_of_bits` of all its lanes' bits.
            self.ones.insert(self.entry_v);
        }
        let mut dispatch = None;
        let entry_mask: Vec<Value> = if self.sme {
            self.b.ins().sme_smstart(1); // smstart sm (512-bit streaming SVE2)
            self.b.ins().sme_ptrue_s();
            self.all_k = self.all_mask();
            self.all_k.clone()
        } else {
            self.all_k = self.all_mask();
            let mask = if self.chunked {
                let (mask, d) = self.chunk_loop();
                dispatch = Some(d);
                mask
            } else if self.full {
                self.all_mask()
            } else {
                ps[3..3 + mp].to_vec()
            };
            if !self.chunked {
                self.entry_bits = self.mask_bits(&mask);
            }
            mask
        };
        let mut at = 3 + mp;
        let mut args = Vec::new();
        if !self.kernel {
            for &(m, sh) in &f.args {
                let r = match sh {
                    Shape::Uniform => {
                        at += 1;
                        Rp::U(ps[at - 1])
                    }
                    Shape::Lanes => {
                        let (n, _) = self.r.parts(m);
                        at += n;
                        Rp::L(ps[at - n..at].to_vec())
                    }
                    _ => Rp::None,
                };
                args.push(r);
            }
        }
        self.idom = crate::ssa::idoms(f);
        self.bounds_of_branches();
        self.loops();
        self.nuse = vec![0; self.f.insts.len()];
        self.users = vec![Vec::new(); self.f.insts.len()];
        for b in &self.f.blocks {
            for &y in &b.insts {
                for u in crate::ssa::reads(self.f, y) {
                    self.nuse[u as usize] += 1;
                    self.users[u as usize].push(y);
                }
            }
        }
        if self.chunked {
            self.regions();
            let b0 = self.blocks[0];
            self.reg_blocks.push(b0);
            self.over.push(Vec::new());
            self.reg_ids.insert(crate::ssa::Lab::Start, 0);
        } else {
            self.resume = vec![false; f.blocks.len()];
        }
        self.counted_loops();
        let order = crate::ssa::rpo(f);
        for &bk in &order {
            if self.chunked {
                self.start_block(bk);
            } else if bk != 0 {
                self.b.switch_to_block(self.blocks[bk]);
            }
            for &p in &f.blocks[bk].params {
                if let Some(&(n, k)) = self.counted.get(&p) {
                    self.vals[p as usize] = Rp::U(self.b.ins().iadd_imm(n, k));
                }
            }
            self.splats.clear();
            self.masks64.clear();
            self.cur_block = bk;
            let blk = &f.blocks[bk];
            for &x in &blk.insts {
                let i = *f.inst(x);
                (self.cur_inst, self.split_n) = (x, 0);
                self.b.set_srcloc(ir::SourceLoc::new(x));
                // Held stores go before anything that reads or writes memory, or leaves the block.
                let pure = matches!(
                    i.op,
                    O::Const | O::Arg | O::Entry | O::AllLanes | O::NoLanes | O::Undef | O::Param | O::Bin | O::Un | O::Cast | O::Select
                        | O::First | O::LanesAllEqual | O::MaskOf | O::MAnd | O::MOr | O::MAndNot | O::Any | O::Global | O::Shared
                        | O::FrameAddr | O::Lid | O::Gid | O::Lane | O::GroupInfo | O::LaneOp
                );
                if !pure && i.op != O::Store {
                    self.release_held();
                }
                let r = match i.op {
                    O::Entry => Rp::K(entry_mask.clone()),
                    O::Arg if !self.kernel => args[i.a as usize].clone(),
                    _ => self.inst(x, &i)?,
                };
                self.vals[x as usize] = r;
            }
        }
        if let Some(d) = dispatch {
            // The region every chunk runs next: the regions' first blocks by their numbers.
            self.b.switch_to_block(d);
            let rs = self.b.ins().stack_load(I32, self.st.expect("a chunked kernel's state"), 0);
            let mut sw = cranelift_frontend::Switch::new();
            for (k, &blk) in self.reg_blocks.iter().enumerate().skip(1) {
                sw.set_entry(k as u128, blk);
            }
            sw.emit(&mut self.b, rs, self.reg_blocks[0]);
            let slot = self.save_slot.expect("a chunked kernel's save area");
            self.b.func.sized_stack_slots[slot].size = self.save_size.max(16);
        }
        match self.err.take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    // Values.

    fn u(&self, x: V) -> Value {
        match &self.vals[x as usize] {
            Rp::U(v) => *v,
            r => panic!("value {x} ({:?}) is not uniform: {r:?}", self.f.inst(x).op),
        }
    }

    fn m_of(&self, x: V) -> M {
        self.f.inst(x).m
    }

    /// `x`'s lanes as type `m`'s parts (a uniform value splatted).
    fn lanes(&mut self, x: V, m: M) -> Vec<Value> {
        match self.vals[x as usize].clone() {
            Rp::L(p) => p,
            Rp::U(u) => {
                let key = (x, m.0);
                if let Some(p) = self.splats.get(&key) {
                    return p.clone();
                }
                let p = self.splat(u, m);
                self.splats.insert(key, p.clone());
                p
            }
            Rp::K(k) => k,
            Rp::At(a) => {
                let key = (x, m.0);
                if let Some(p) = self.splats.get(&key) {
                    return p.clone();
                }
                let p = self.at_lanes(&a, m);
                self.splats.insert(key, p.clone());
                p
            }
            Rp::None => panic!("value {x} ({:?}) has no registers", self.f.inst(x).op),
        }
    }

    /// `Rp::At`'s lanes as `m`'s: of 64 bits, each lane's base plus its extended integer times the scale; of 32 or
    /// fewer, their low halves, which 32-bit arithmetic makes.
    fn at_lanes(&mut self, a: &At, m: M) -> Vec<Value> {
        if self.w == 1 {
            let x = self.at_lane(a, 0);
            return vec![if wide(m) { x } else { let t = self.b.ins().ireduce(I32, x); self.norm32(m, t) }];
        }
        if !wide(m) {
            let (_, t) = self.r.parts(M::U32);
            let zero = self.is_zero(a.base);
            let b = self.b.ins().ireduce(I32, a.base);
            let b = self.b.ins().splat(t, b);
            let s = a.scale as u32;
            return a
                .idx
                .clone()
                .into_iter()
                .map(|i| {
                    let o = if s == 1 {
                        i
                    } else if s.is_power_of_two() {
                        self.b.ins().ishl_imm(i, i64::from(s.trailing_zeros()))
                    } else {
                        let k = self.b.ins().iconst(I32, i64::from(s));
                        let k = self.b.ins().splat(t, k);
                        self.b.ins().imul(i, k)
                    };
                    let v = if zero { o } else { self.b.ins().iadd(b, o) };
                    self.norm32(m, v)
                })
                .collect();
        }
        let (n, t) = self.r.parts(m);
        let zero = self.is_zero(a.base);
        let b = self.b.ins().splat(t, a.base);
        let signed = a.from.signed();
        (0..n)
            .map(|j| {
                let h = a.idx[j / 2];
                let o = match (j % 2 == 0, signed) {
                    (true, true) => self.b.ins().swiden_low(h),
                    (true, false) => self.b.ins().uwiden_low(h),
                    (false, true) => self.b.ins().swiden_high(h),
                    (false, false) => self.b.ins().uwiden_high(h),
                };
                let o = if a.scale == 1 {
                    o
                } else if a.scale.is_power_of_two() {
                    self.b.ins().ishl_imm(o, i64::from(a.scale.trailing_zeros()))
                } else {
                    let k = self.b.ins().iconst(I64, a.scale as i64);
                    let k = self.b.ins().splat(t, k);
                    self.b.ins().imul(o, k)
                };
                if zero { o } else { self.b.ins().iadd(b, o) }
            })
            .collect()
    }

    /// Whether `v` is the constant 0 (an `At`'s base of a widened integer, nothing to add).
    fn is_zero(&self, v: Value) -> bool {
        let dfg = &self.b.func.dfg;
        matches!(dfg.value_def(v), ir::ValueDef::Result(i, _) if matches!(dfg.insts[i], ir::InstructionData::UnaryImm { opcode: ir::Opcode::Iconst, imm } if imm.bits() == 0))
    }

    /// Lane `j`'s integer of `Rp::At` `a`: its base plus its integer extended, times the scale (a scalar's).
    fn at_lane(&mut self, a: &At, j: u32) -> Value {
        if a.iota {
            return self.b.ins().iadd_imm(a.base, u64::from(j).wrapping_mul(a.scale) as i64);
        }
        let o = self.extract(&a.idx.clone(), a.from, j);
        let o = if a.from.signed() { self.b.ins().sextend(I64, o) } else { self.b.ins().uextend(I64, o) };
        let o = self.times(o, a.scale);
        self.b.ins().iadd(a.base, o)
    }

    /// `I64` `o` times constant `k` (wrapping): a shift where `k` is a power of two.
    fn times(&mut self, o: Value, k: u64) -> Value {
        if k == 1 {
            o
        } else if k.is_power_of_two() {
            self.b.ins().ishl_imm(o, i64::from(k.trailing_zeros()))
        } else {
            self.b.ins().imul_imm(o, k as i64)
        }
    }

    /// Value `x`'s registers, an `Rp::At` made as lanes of its type (for the readers that know no other form).
    fn rp(&mut self, x: V) -> Rp {
        match self.vals[x as usize].clone() {
            Rp::At(_) => Rp::L(self.lanes(x, self.m_of(x))),
            r => r,
        }
    }

    /// Uniform `u` (of `m`) in every lane.
    fn splat(&mut self, u: Value, m: M) -> Vec<Value> {
        if self.sme {
            let s = if m == M::F32 {
                if let ir::ValueDef::Result(inst, 0) = self.b.func.dfg.value_def(u) {
                    if let ir::InstructionData::UnaryIeee32 { imm, .. } = self.b.func.dfg.insts[inst] {
                        self.b.ins().iconst(I32, i64::from(imm.bits() as i32))
                    } else if self.b.func.dfg.insts[inst].opcode() == ir::Opcode::Bitcast {
                        let arg = self.b.func.dfg.inst_args(inst)[0];
                        if self.b.func.dfg.value_type(arg) == I32 {
                            // Unwrap `load_u`'s `load(I32) -> bitcast(F32)` so the pure bitcast is DCE'd
                            // and no scalar FP load/fmov (`~120 ns` SME2 stall on M4/M5!) is emitted.
                            arg
                        } else {
                            self.b.ins().bitcast(I32, le(), u)
                        }
                    } else {
                        self.b.ins().bitcast(I32, le(), u)
                    }
                } else {
                    self.b.ins().bitcast(I32, le(), u)
                }
            } else if self.b.func.dfg.value_type(u) == I64 {
                self.b.ins().ireduce(I32, u)
            } else {
                u
            };
            return vec![self.b.ins().sme_dup_z32(s)];
        }
        let (n, t) = self.r.parts(m);
        let s = self.lane_scalar(u, m);
        let v = if self.w == 1 { s } else { self.b.ins().splat(t, s) };
        vec![v; n]
    }

    /// A uniform value as a lane's scalar (an integer of 32 bits or fewer truncated to 32).
    fn lane_scalar(&mut self, u: Value, m: M) -> Value {
        if m.float() || wide(m) || m.is_agg() { u } else { self.b.ins().ireduce(I32, u) }
    }

    /// A lane's scalar as a uniform value.
    fn uniform_of(&mut self, s: Value, m: M) -> Value {
        if m.float() || wide(m) {
            return s;
        }
        if m.signed() { self.b.ins().sextend(I64, s) } else { self.b.ins().uextend(I64, s) }
    }

    /// Whether mask `x` has every lane of the chunk (`ones`).
    fn all(&self, x: V) -> bool {
        x != NONE && self.ones.contains(&x)
    }

    /// If mask `x` is `lane == u`'s under every lane (`Func::lane_is`), `u` uniform: `u`.
    fn lane_test(&self, x: V) -> Option<V> {
        if self.reloaded.contains(&(self.region, x)) {
            return None;
        }
        let i = *self.f.inst(x);
        match i.op {
            O::MaskOf if !self.reloaded.contains(&(self.region, i.a)) => self.f.lane_is(i.a),
            O::MAnd if self.all(i.a) => self.lane_test(i.b),
            O::MAnd if self.all(i.b) => self.lane_test(i.a),
            _ => None,
        }
    }

    fn mask(&self, x: V) -> Vec<Value> {
        match &self.vals[x as usize] {
            Rp::K(k) => k.clone(),
            r => panic!("value {x} ({:?}) is not a mask: {r:?}", self.f.inst(x).op),
        }
    }

    /// Mask `x` for type `m`'s lanes: its parts, widened to 64-bit lanes for a 64-bit type.
    fn mask_for(&mut self, x: V, m: M) -> Vec<Value> {
        let k = self.mask(x);
        if !wide(m) || self.w == 1 {
            if self.w == 1 && wide(m) {
                return vec![self.b.ins().sextend(I64, k[0])];
            }
            return k;
        }
        if let Some(p) = self.masks64.get(&x) {
            return p.clone();
        }
        let (n, _) = self.r.parts(m);
        let p: Vec<Value> = (0..n).map(|j| if j % 2 == 0 { self.b.ins().swiden_low(k[j / 2]) } else { self.b.ins().swiden_high(k[j / 2]) }).collect();
        self.masks64.insert(x, p.clone());
        p
    }

    /// Balanced binary tree fold of `bor` / `band` over mask parts (cuts critical-path depth in half at w=16/32).
    fn fold_bits(&mut self, parts: &[Value], and: bool) -> Value {
        let mut cur: Vec<Value> = parts.to_vec();
        while cur.len() > 1 {
            let mut next = Vec::with_capacity(cur.len().div_ceil(2));
            let mut i = 0;
            while i + 1 < cur.len() {
                let v = if and { self.b.ins().band(cur[i], cur[i + 1]) } else { self.b.ins().bor(cur[i], cur[i + 1]) };
                next.push(v);
                i += 2;
            }
            if i < cur.len() {
                next.push(cur[i]);
            }
            cur = next;
        }
        cur[0]
    }

    /// A mask's lanes as bits of an `I32` (bit `j`: lane `j` of the chunk).
    fn mask_bits(&mut self, k: &[Value]) -> Value {
        if self.w == 1 {
            return self.b.ins().band_imm(k[0], 1);
        }
        // On 128-bit vectors (`I32X4`), narrow 2->1 (`I16X8`) or 4->1 (`I8X16`) via `snarrow` before
        // `vhigh_bits` so w=8 and w=16 emit ONE horizontal ballot + GPR move instead of 2 or 4!
        if self.r.bits == 128 {
            if k.len() == 2 {
                let h = self.b.ins().snarrow(k[0], k[1]);
                return self.b.ins().vhigh_bits(I32, h);
            }
            if k.len() == 4 {
                let h0 = self.b.ins().snarrow(k[0], k[1]);
                let h1 = self.b.ins().snarrow(k[2], k[3]);
                let b = self.b.ins().snarrow(h0, h1);
                return self.b.ins().vhigh_bits(I32, b);
            }
            if k.len() == 8 {
                let h0 = self.b.ins().snarrow(k[0], k[1]);
                let h1 = self.b.ins().snarrow(k[2], k[3]);
                let b0 = self.b.ins().snarrow(h0, h1);
                let lo = self.b.ins().vhigh_bits(I32, b0);
                let h2 = self.b.ins().snarrow(k[4], k[5]);
                let h3 = self.b.ins().snarrow(k[6], k[7]);
                let b1 = self.b.ins().snarrow(h2, h3);
                let hi = self.b.ins().vhigh_bits(I32, b1);
                let hi = self.b.ins().ishl_imm(hi, 16);
                return self.b.ins().bor(lo, hi);
            }
        }
        let mut acc = None;
        for (p, &x) in k.iter().enumerate() {
            let h = self.b.ins().vhigh_bits(I32, x);
            let h = if p == 0 { h } else { self.b.ins().ishl_imm(h, i64::from(self.r.per()) * p as i64) };
            acc = Some(match acc {
                None => h,
                Some(a) => self.b.ins().bor(a, h),
            });
        }
        let a = acc.expect("a mask's parts");
        if self.w < 4 { self.b.ins().band_imm(a, (1i64 << self.w) - 1) } else { a }
    }

    /// Whether mask `k` has a lane, a uniform `bool`.
    fn any(&mut self, k: &[Value]) -> Value {
        if self.sme {
            return self.b.ins().sme_any_z32(k[0]);
        }
        let c = if self.w == 1 {
            self.b.ins().icmp_imm(IntCC::NotEqual, k[0], 0)
        } else if self.w < 4 {
            let bits = self.mask_bits(k);
            self.b.ins().icmp_imm(IntCC::NotEqual, bits, 0)
        } else {
            let a = self.fold_bits(k, false);
            self.b.ins().vany_true(a)
        };
        self.b.ins().uextend(I64, c)
    }

    /// The lanes where bool `x` is true, as a mask, where it is known: a compare's (`raw`), a uniform's.
    fn bool_mask(&mut self, x: V) -> Option<Vec<Value>> {
        if let Some(k) = self.raw.get(&x) {
            return Some(k.clone());
        }
        match self.vals[x as usize].clone() {
            Rp::U(u) => {
                let t = self.b.ins().icmp_imm(IntCC::NotEqual, u, 0);
                let s = self.b.ins().bmask(I32, t);
                if self.sme {
                    return Some(vec![self.b.ins().sme_dup_z32(s)]);
                }
                Some(if self.w == 1 { vec![s] } else { vec![self.b.ins().splat(self.r.i32s(), s); self.r.mask_parts()] })
            }
            _ => None,
        }
    }

    /// Nonzero where a lane of `mask` is on (a branch's test, at 4 lanes or more): its lanes (each 0 or all ones,
    /// so no two sum to 0) added pairwise, the low 64 bits: `addp`, `fmov`, as written by hand.
    fn any_nonzero(&mut self, mask: V) -> Value {
        let k = self.mask(mask);
        if self.sme {
            return self.b.ins().sme_any_z32(k[0]);
        }
        let a = self.fold_bits(&k, false);
        if self.r.bits >= 256 {
            // x86's: `vptest`, its flag to a register (512-bit splits via `bor(vlow, vhigh)` -> `vptest`).
            let t = self.b.ins().vany_true(a);
            return self.b.ins().uextend(I64, t);
        }
        let p = self.b.ins().iadd_pairwise(a, a);
        let d = self.b.ins().bitcast(I64X2, le(), p);
        self.b.ins().extractlane(d, 0)
    }

    fn konst_u(&mut self, m: M, x: u64) -> Value {
        match m {
            M::F32 => self.b.ins().f32const(f32::from_bits(x as u32)),
            M::F64 => self.b.ins().f64const(f64::from_bits(x)),
            _ => self.b.ins().iconst(I64, crate::ops::norm(m, x) as i64),
        }
    }

    fn zero_lanes(&mut self, m: M) -> Vec<Value> {
        let z = self.konst_u(m, 0);
        self.splat(z, m)
    }

    fn zero_mask(&mut self) -> Vec<Value> {
        if self.sme {
            let z = self.b.ins().iconst(I32, 0);
            return vec![self.b.ins().sme_dup_z32(z)];
        }
        let w = self.w;
        if w == 1 {
            return vec![self.b.ins().iconst(I32, 0)];
        }
        let z = vconst32(&mut self.b, &vec![0; self.r.per() as usize]);
        vec![z; self.r.mask_parts()]
    }

    /// A 128-bit register's 8 16-bit lanes (`I16X8`) widened to a 256-bit register's 8 32-bit lanes (`I32X8`): x64's
    /// `vpmovsxwd`/`vpmovzxwd` from it (the pair's high half unread, a rule of rerail's patch).
    fn widen_low(&mut self, h: Value, signed: bool) -> Value {
        let v = self.b.ins().vconcat(h, h);
        if signed { self.b.ins().swiden_low(v) } else { self.b.ins().uwiden_low(v) }
    }

    /// 256-/512-bit parts split recursively into 128-bit parts, in order (`Regs::narrow`): for operations written for 128 bits.
    fn narrow_parts(&mut self, p: &[Value]) -> Vec<Value> {
        let mut cur = p.to_vec();
        let mut bits = self.r.bits;
        while bits > 128 {
            cur = cur.iter().flat_map(|&v| [self.b.ins().vlow(v), self.b.ins().vhigh(v)]).collect();
            bits /= 2;
        }
        cur
    }

    /// 128-bit parts paired recursively into `self.r.bits`-bit ones (the inverse of `narrow_parts`).
    fn widen_parts(&mut self, p: &[Value]) -> Vec<Value> {
        let mut cur = p.to_vec();
        let mut bits = 128;
        while bits < self.r.bits {
            cur = cur.chunks(2).map(|h| self.b.ins().vconcat(h[0], h[1])).collect();
            bits *= 2;
        }
        cur
    }

    /// Lane `j` of parts `p` (of `m`).
    fn extract(&mut self, p: &[Value], m: M, j: u32) -> Value {
        if self.w == 1 {
            return p[0];
        }
        let per = self.r.lanes_of(m);
        self.b.ins().extractlane(p[(j / per) as usize], (j % per) as u8)
    }

    /// Parts of `m` with lane `j` of each set to `xs[j]` (lane scalars).
    /// On 256-/512-bit targets, builds independent 128-bit sub-vectors and combines them via `widen_parts`
    /// to avoid `split_wide`'s per-lane `vlow`/`vhigh`/`vconcat` churn and shorten the dependency chain.
    fn assemble(&mut self, m: M, xs: &[Value]) -> Vec<Value> {
        if self.w == 1 {
            return vec![xs[0]];
        }
        let (_, t) = self.r.parts(m);
        if self.r.bits > 128 && self.w >= self.r.lanes_of(m) {
            let t128 = match t.lane_type() {
                I32 => I32X4,
                I64 => I64X2,
                F32 => F32X4,
                F64 => F64X2,
                _ => t,
            };
            let per128 = t128.lane_count();
            let n128 = (self.w / per128) as usize;
            let mut parts128 = Vec::with_capacity(n128);
            for p in 0..n128 {
                let first = xs[(p as u32 * per128) as usize];
                let mut v = self.b.ins().splat(t128, first);
                for l in 1..per128 {
                    let j = p as u32 * per128 + l;
                    if (j as usize) < xs.len() {
                        v = self.b.ins().insertlane(v, xs[j as usize], l as u8);
                    }
                }
                parts128.push(v);
            }
            return self.widen_parts(&parts128);
        }
        let (n, _) = self.r.parts(m);
        let per = self.r.lanes_of(m);
        let mut out = Vec::with_capacity(n);
        // For 4-lane 32-bit vectors (`I32X4`/`F32X4`), pack pairs of lanes into two `I64`s and
        // build `I64X2` (halves GPR->vector transfers and breaks the 4-deep serial `insertlane` chain).
        if per == 4 && t.lane_bits() == 32 && xs.len() >= 4 {
            for p in 0..n {
                let base = p * 4;
                if base + 4 <= xs.len() {
                    let to_u64 = |b: &mut FunctionBuilder, x: Value| {
                        let i = if t == F32X4 { b.ins().bitcast(I32, MemFlags::new(), x) } else { x };
                        b.ins().uextend(I64, i)
                    };
                    let a0 = to_u64(&mut self.b, xs[base]);
                    let a1 = to_u64(&mut self.b, xs[base + 1]);
                    let a2 = to_u64(&mut self.b, xs[base + 2]);
                    let a3 = to_u64(&mut self.b, xs[base + 3]);
                    let s1 = self.b.ins().ishl_imm(a1, 32);
                    let p01 = self.b.ins().bor(a0, s1);
                    let s3 = self.b.ins().ishl_imm(a3, 32);
                    let p23 = self.b.ins().bor(a2, s3);
                    let v = self.b.ins().splat(I64X2, p01);
                    let v = self.b.ins().insertlane(v, p23, 1);
                    out.push(self.b.ins().bitcast(t, le(), v));
                    continue;
                }
                let first = xs[base];
                let mut v = self.b.ins().splat(t, first);
                for l in 1..4 {
                    if base + l < xs.len() {
                        v = self.b.ins().insertlane(v, xs[base + l], l as u8);
                    }
                }
                out.push(v);
            }
            return out;
        }
        for p in 0..n {
            let first = xs[(p as u32 * per) as usize];
            let mut v = self.b.ins().splat(t, first);
            for l in 1..per {
                let j = p as u32 * per + l;
                if (j as usize) < xs.len() {
                    v = self.b.ins().insertlane(v, xs[j as usize], l as u8);
                }
            }
            out.push(v);
        }
        out
    }

    /// Mask lane `j` as a `bool` (`I8`).
    /// A uniform address `a` that the lanes of `mask` read or write: the scratch area's if none of them is in this
    /// chunk (another chunk's are), so a chunk with no lane touches nothing.
    fn guarded(&mut self, a: Value, mask: V) -> Value {
        if mask == NONE || (mask == self.entry_v && self.kernel) || self.all(mask) {
            return a;
        }
        let k = self.mask(mask);
        let any = self.any(&k);
        let any = self.cond(any);
        let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
        self.b.ins().select(any, a, scratch)
    }

    /// The scratch slot (32 lanes of 8 bytes), made at its first use.
    fn slot(&mut self) -> ir::StackSlot {
        *self.slot.get_or_insert_with(|| self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 32 * 8, 4)))
    }

    fn mask_lane(&mut self, k: &[Value], j: u32) -> Value {
        let per = self.r.per();
        let x = if self.w == 1 { k[0] } else { self.b.ins().extractlane(k[(j / per) as usize], (j % per) as u8) };
        self.b.ins().icmp_imm(IntCC::NotEqual, x, 0)
    }

    /// The number of lanes a value has at this width.
    fn n_lanes(&self) -> u32 {
        self.w
    }

    // The runtime.

    fn helper(&mut self, h: i32, params: usize, rets: usize, args: &[Value]) -> Vec<Value> {
        let sig = *self.helper_sigs.entry(params * 8 + rets).or_insert_with(|| {
            let mut s = Signature::new(self.cc);
            for _ in 0..params {
                s.params.push(AbiParam::new(I64));
            }
            for _ in 0..rets {
                s.returns.push(AbiParam::new(I64));
            }
            self.b.import_signature(s)
        });
        let at = self.b.ins().load(I64, mf(), self.env, self.pl.helpers + 8 * h);
        let call = self.b.ins().call_indirect(sig, at, args);
        self.b.inst_results(call).to_vec()
    }


    // A chunk's exchanges with its SIMD group's other chunks (`chunked`): it writes its lanes' part of the
    // exchange area's half, its region ends (`x_wait`), and once every chunk has written its part, the SIMD group
    // swaps the halves and each chunk reads the whole SIMD group's in the next region.

    /// The exchange area's half the chunks write.
    fn x_half(&mut self) -> Value {
        let par = self.b.ins().uload32(mf(), self.sg, self.pl.xpar);
        self.x_at(par)
    }

    /// The half the chunks wrote, after `x_wait`.
    fn x_read(&mut self) -> Value {
        let par = self.b.ins().uload32(mf(), self.sg, self.pl.xpar);
        let was = self.b.ins().bxor_imm(par, 1);
        self.x_at(was)
    }

    fn x_at(&mut self, par: Value) -> Value {
        let buf = self.b.ins().load(I64, mf(), self.sg, self.pl.xbuf);
        let off = self.b.ins().imul_imm(par, i64::from(XHALF));
        self.b.ins().iadd(buf, off)
    }

    fn x_wait(&mut self) {
        self.split(ACT_X);
    }

    // A chunked kernel's regions (decision 0567, step 3). The kernel's function runs its SIMD group's chunks
    // itself: a region of its code (from its start, from an exchange or barrier, from a join of different regions)
    // runs for each chunk in turn, up to the next region's start, where the chunk keeps the values live there in the
    // save area (its slot of each); once every chunk is there, the SIMD group does what is done between (`ACT_*`), and
    // runs the next region for each chunk, which reads them back. No chunk runs on a stack of its own.

    /// The chunk loop around the regions, at the function's entry: its state, each chunk's first lane and lanes,
    /// and between the regions' turns what the SIMD group does. Its mask of the chunk's lanes, and the block that
    /// goes to the region to run (`dispatch`, made last).
    fn chunk_loop(&mut self) -> (Vec<Value>, ir::Block) {
        let w = self.w;
        let st = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 16, 3));
        let save = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 16, 4));
        (self.st, self.save_slot) = (Some(st), Some(save));
        self.save_base = self.b.ins().stack_addr(I64, save, 0);
        let fp0 = self.fp;
        let (zero, none, zero64) = (self.b.ins().iconst(I32, 0), self.b.ins().iconst(I32, NEXT_NONE), self.b.ins().iconst(I64, 0));
        self.b.ins().stack_store(zero, st, 0);
        self.b.ins().stack_store(none, st, 4);
        self.b.ins().stack_store(zero64, st, 8);
        let [round, each, body, disp, next, end] = std::array::from_fn(|_| self.b.create_block());
        self.b.append_block_param(each, I64);
        self.b.append_block_param(next, I64);
        self.b.ins().jump(round, &[]);
        self.b.switch_to_block(round);
        let c0 = self.b.ins().iconst(I64, 0);
        self.b.ins().jump(each, &[BlockArg::Value(c0)]);
        self.b.switch_to_block(each);
        let c = self.b.block_params(each)[0];
        self.chunk = c;
        self.lane0 = self.b.ins().ishl_imm(c, i64::from(w.trailing_zeros()));
        // The chunk's copy of the frame (`Places::cframe`).
        let cframe = self.b.ins().load(I64, mf(), self.sg, self.pl.cframe);
        let at = self.b.ins().imul(c, cframe);
        self.fp = self.b.ins().iadd(fp0, at);
        let bits = if self.full {
            self.b.ins().jump(body, &[]);
            None
        } else {
            // A chunk with no lane of the SIMD group's has nothing to run, and nothing to give an exchange.
            let live = self.b.ins().uload32(mf(), self.sg, self.pl.live);
            let sh = self.b.ins().ushr(live, self.lane0);
            let bits = self.b.ins().band_imm(sh, (1i64 << w) - 1);
            self.b.ins().brif(bits, body, &[], next, &[BlockArg::Value(c)]);
            Some(bits)
        };
        self.b.switch_to_block(body);
        let mask = match bits {
            None => self.all_mask(),
            Some(bits) => {
                let b32 = self.b.ins().ireduce(I32, bits);
                mask_of_bits(&mut self.b, b32, self.r)
            }
        };
        self.entry_bits = self.mask_bits(&mask);
        self.b.ins().jump(disp, &[]);
        self.b.switch_to_block(next);
        let c = self.b.block_params(next)[0];
        let c1 = self.b.ins().iadd_imm(c, 1);
        let more = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, c1, i64::from(self.sg_lanes / w));
        self.b.ins().brif(more, each, &[BlockArg::Value(c1)], end, &[]);
        self.b.switch_to_block(end);
        let nx = self.b.ins().stack_load(I32, st, 4);
        let act = self.b.ins().stack_load(I64, st, 8);
        let a = self.b.ins().band_imm(act, 0xff);
        let [swap, not_x, bar, not_bar, poll, fin, ret, again] = std::array::from_fn(|_| self.b.create_block());
        let is = self.b.ins().icmp_imm(IntCC::Equal, a, ACT_X);
        self.b.ins().brif(is, swap, &[], not_x, &[]);
        self.b.switch_to_block(swap);
        let par = self.b.ins().uload32(mf(), self.sg, self.pl.xpar);
        let par = self.b.ins().bxor_imm(par, 1);
        self.b.ins().istore32(mf(), par, self.sg, self.pl.xpar);
        self.b.ins().jump(fin, &[]);
        self.b.switch_to_block(not_x);
        let is = self.b.ins().icmp_imm(IntCC::Equal, a, ACT_BAR);
        self.b.ins().brif(is, bar, &[], not_bar, &[]);
        self.b.switch_to_block(bar);
        let site = self.b.ins().ushr_imm(act, 8);
        let sg = self.sg;
        self.helper(H_BAR, 2, 0, &[sg, site]);
        self.b.ins().jump(fin, &[]);
        self.b.switch_to_block(not_bar);
        let is = self.b.ins().icmp_imm(IntCC::Equal, a, ACT_YIELD);
        let (not_yield, mma_blk) = (self.b.create_block(), self.b.create_block());
        self.b.ins().brif(is, poll, &[], not_yield, &[]);
        self.b.switch_to_block(poll);
        self.helper(H_YIELD, 1, 0, &[sg]);
        self.b.ins().jump(fin, &[]);
        self.b.switch_to_block(not_yield);
        let is = self.b.ins().icmp_imm(IntCC::Equal, a, ACT_MMA);
        self.b.ins().brif(is, mma_blk, &[], fin, &[]);
        self.b.switch_to_block(mma_blk);
        let kind = self.b.ins().ushr_imm(act, 8);
        let w_sg = self.b.ins().iconst(I64, i64::from(self.sg_lanes));
        self.helper(H_SG_MMA_RUN, 3, 0, &[sg, kind, w_sg]);
        self.b.ins().jump(fin, &[]);
        self.b.switch_to_block(fin);
        let done = self.b.ins().icmp_imm(IntCC::Equal, nx, NEXT_END);
        self.b.ins().brif(done, ret, &[], again, &[]);
        self.b.switch_to_block(ret);
        self.b.ins().return_(&[]);
        self.b.switch_to_block(again);
        self.b.ins().stack_store(nx, st, 0);
        self.b.ins().stack_store(none, st, 4);
        self.b.ins().stack_store(zero64, st, 8);
        self.b.ins().jump(round, &[]);
        self.next = Some(next);
        (mask, disp)
    }

    /// The mask of every lane of the chunk, a constant.
    fn all_mask(&mut self) -> Vec<Value> {
        if self.sme {
            let neg1 = self.b.ins().iconst(I32, -1);
            return vec![self.b.ins().sme_dup_z32(neg1)];
        }
        if self.w == 1 {
            vec![self.b.ins().iconst(I32, -1)]
        } else {
            let lanes: Vec<u8> = (0..self.r.per()).flat_map(|j| if j < self.w { [0xffu8; 4] } else { [0u8; 4] }).collect();
            let c = self.b.func.dfg.constants.insert(lanes.into());
            let v = self.b.ins().vconst(self.r.i32s(), c);
            vec![v; self.r.mask_parts()]
        }
    }

    /// Each block's region at its start, the blocks that start one (`ssa::regions`), and the values live at each
    /// block's end.
    fn regions(&mut self) {
        (self.lab, self.resume) = crate::ssa::regions(self.f, &self.group_dec);
        self.live_out = crate::ssa::live_out(self.f);
    }

    fn remade(&self, x: V) -> bool {
        crate::ssa::remade(self.f, x)
    }

    /// The values live before instruction `at` of block `b` (its end for `at` past the last).
    fn live_before(&self, b: usize, at: usize) -> Vec<bool> {
        let mut l = self.live_out[b].clone();
        for &y in self.f.blocks[b].insts[at..].iter().rev() {
            l[y as usize] = false;
            for u in crate::ssa::reads(self.f, y) {
                l[u as usize] = true;
            }
        }
        l
    }

    /// The values a region kept: those of `live` with registers (the function's lanes are the chunk loop's).
    fn kept(&self, live: &[bool]) -> Vec<V> {
        (0..live.len() as V)
            .filter(|&v| live[v as usize] && v != self.entry_v && self.f.inst(v).shape != Shape::None && !matches!(self.vals[v as usize], Rp::None))
            .collect()
    }

    /// The values a region starting at block `b` keeps: those live at its start but its parameters.
    fn live_in(&self, b: usize) -> Vec<V> {
        let mut l = self.live_before(b, 0);
        for &p in &self.f.blocks[b].params {
            l[p as usize] = false;
        }
        self.kept(&l)
    }

    /// The values a region starting after instruction `x` keeps: those live after it, and its operands (its part
    /// after the region's start reads them).
    fn live_after(&self, x: V) -> Vec<V> {
        let b = self.block_of[x as usize] as usize;
        let at = self.f.blocks[b].insts.iter().position(|&y| y == x).expect("in its block");
        let mut l = self.live_before(b, at + 1);
        for u in crate::ssa::reads(self.f, x) {
            l[u as usize] = true;
        }
        l[x as usize] = false;
        self.kept(&l)
    }

    /// Region `lab`'s number, made at its first use (its first block, its values).
    fn reg(&mut self, lab: crate::ssa::Lab) -> usize {
        if let Some(&k) = self.reg_ids.get(&lab) {
            return k;
        }
        let k = self.reg_blocks.len();
        let blk = self.b.create_block();
        self.reg_blocks.push(blk);
        self.over.push(Vec::new());
        self.reg_ids.insert(lab, k);
        k
    }

    /// The chunk's region ends: region `k` runs next (or none, `NEXT_END`), after what the SIMD group does then
    /// (`act`). Every chunk names the same one.
    fn leave(&mut self, k: i64, act: i64) {
        let st = self.st.expect("a chunked kernel's state");
        let kv = self.b.ins().iconst(I32, k);
        let prev = self.b.ins().stack_load(I32, st, 4);
        let named = self.b.ins().icmp_imm(IntCC::NotEqual, prev, NEXT_NONE);
        let other = self.b.ins().icmp(IntCC::NotEqual, prev, kv);
        let bad = self.b.ins().band(named, other);
        self.fail_if(bad, FAIL_PLACES);
        self.b.ins().stack_store(kv, st, 4);
        let a = self.b.ins().iconst(I64, act);
        self.b.ins().stack_store(a, st, 8);
        let (next, c) = (self.next.expect("the chunk loop"), self.chunk);
        self.b.ins().jump(next, &[BlockArg::Value(c)]);
    }

    /// The region ends at the instruction being made, and the next starts after it (its part after the exchange,
    /// what follows): `act` done between.
    fn split(&mut self, act: i64) {
        let x = self.cur_inst;
        let lab = crate::ssa::Lab::Split(x, self.split_n);
        self.split_n += 1;
        let live = self.live_after(x);
        let k = self.reg(lab);
        self.save(&live);
        self.leave(k as i64, act);
        self.b.switch_to_block(self.reg_blocks[k]);
        self.begin(k, &live);
    }

    /// The values `live` kept in the save area, the chunk's slot of each.
    fn save(&mut self, live: &[V]) {
        for &v in live {
            if self.remade(v) {
                continue;
            }
            let (kind, vs) = match &self.vals[v as usize] {
                Rp::U(x) => (0, vec![*x]),
                Rp::L(p) => (1, p.clone()),
                Rp::K(p) => (2, p.clone()),
                Rp::At(a) => {
                    self.saved_at.insert(v, (a.from, a.scale, a.iota));
                    (3, std::iter::once(a.base).chain(a.idx.iter().copied()).collect())
                }
                Rp::None => continue,
            };
            self.save_parts(v, kind, &vs);
        }
    }

    fn save_parts(&mut self, v: V, kind: u8, vs: &[Value]) {
        let tys: Vec<ir::Type> = vs.iter().map(|&x| self.b.func.dfg.value_type(x)).collect();
        let n = vs.len() as u32;
        let off = match self.saved.get(&v) {
            Some((o, k, t)) => {
                if *k != kind || *t != tys {
                    self.err.get_or_insert(Error(format!("value {v} kept as {kind} {tys:?}, and before as {k} {t:?}")));
                }
                *o
            }
            None => {
                let o = self.save_size as i32;
                self.save_size += self.r.bytes() as u32 * n * (self.sg_lanes / self.w);
                self.saved.insert(v, (o, kind, tys));
                o
            }
        };
        let base = self.save_at(n);
        for (j, &x) in vs.iter().enumerate() {
            self.b.ins().store(mf(), x, base, off + self.r.bytes() * j as i32);
        }
    }

    /// The chunk's place in the save area of a value of `n` parts.
    fn save_at(&mut self, n: u32) -> Value {
        let o = self.b.ins().imul_imm(self.chunk, i64::from(self.r.bytes() as u32 * n));
        self.b.ins().iadd(self.save_base, o)
    }

    /// Value `v` read back from the save area.
    fn reload(&mut self, v: V) -> Option<Rp> {
        let Some((off, kind, tys)) = self.saved.get(&v).cloned() else {
            self.err.get_or_insert(Error(format!("value {v} ({:?}) is read in a region no region kept it for", self.f.inst(v).op)));
            return None;
        };
        let base = self.save_at(tys.len() as u32);
        let vs: Vec<Value> = tys.iter().enumerate().map(|(j, &t)| self.b.ins().load(t, mf(), base, off + self.r.bytes() * j as i32)).collect();
        Some(match kind {
            0 => Rp::U(vs[0]),
            1 => Rp::L(vs),
            3 => {
                let (from, scale, iota) = self.saved_at[&v];
                Rp::At(At { base: vs[0], idx: vs[1..].to_vec(), from, scale, iota })
            }
            _ => Rp::K(vs),
        })
    }

    /// Region `k` starts (in its first block): the values `live` read back, or made again.
    fn begin(&mut self, k: usize, live: &[V]) {
        self.undo();
        self.region = k;
        self.splats.clear();
        self.masks64.clear();
        self.byte_src.clear();
        for &v in live {
            if self.remade(v) {
                self.remake(v);
            } else if let Some(rp) = self.reload(v) {
                let old_st = self.steps.remove(&v);
                let old_raw = self.raw.remove(&v);
                let old = std::mem::replace(&mut self.vals[v as usize], rp.clone());
                self.applied.push((v, old, old_st, old_raw));
                self.over[k].push((v, rp, None));
                self.reloaded.insert((k, v));
            }
        }
    }

    /// Value `v` made again in the region starting (`remade`), its operands first.
    fn remake(&mut self, v: V) {
        let k = self.region;
        if self.over[k].iter().any(|(x, ..)| *x == v) {
            return;
        }
        for u in crate::ssa::reads(self.f, v) {
            self.remake(u);
        }
        let i = *self.f.inst(v);
        let old_st = self.steps.remove(&v);
        let old_raw = self.raw.remove(&v);
        match self.inst(v, &i) {
            Ok(rp) => {
                let old = std::mem::replace(&mut self.vals[v as usize], rp.clone());
                self.applied.push((v, old, old_st, old_raw));
                let st = self.steps.get(&v).cloned();
                self.over[k].push((v, rp, st));
            }
            Err(e) => {
                self.err.get_or_insert(e);
            }
        }
    }

    /// The values the region being made holds in place of others' put back.
    fn undo(&mut self) {
        while let Some((v, old, st, raw)) = self.applied.pop() {
            self.vals[v as usize] = old;
            match st {
                Some(s) => self.steps.insert(v, s),
                None => self.steps.remove(&v),
            };
            match raw {
                Some(r) => self.raw.insert(v, r),
                None => self.raw.remove(&v),
            };
        }
    }

    /// Region `k`'s values in place, to make another of its blocks.
    fn enter(&mut self, k: usize) {
        if self.region == k {
            return;
        }
        self.undo();
        self.region = k;
        self.splats.clear();
        self.masks64.clear();
        self.byte_src.clear();
        for (v, rp, st) in self.over[k].clone() {
            let old_st = self.steps.remove(&v);
            let old_raw = self.raw.remove(&v);
            if let Some(st) = st {
                self.steps.insert(v, st);
            }
            let old = std::mem::replace(&mut self.vals[v as usize], rp);
            self.applied.push((v, old, old_st, old_raw));
        }
    }

    /// Block `b` begins: in its region's values, or as a region of its own, which reads back its values and its
    /// parameters.
    fn start_block(&mut self, b: usize) {
        if self.resume[b] {
            let k = self.reg(crate::ssa::Lab::Join(b));
            self.b.switch_to_block(self.reg_blocks[k]);
            let live = self.live_in(b);
            self.begin(k, &live);
            let mut args = Vec::new();
            for &p in &self.f.blocks[b].params.clone() {
                match self.reload(p) {
                    Some(Rp::U(x)) => args.push(x),
                    Some(Rp::L(xs) | Rp::K(xs)) => args.extend(xs),
                    _ => {}
                }
            }
            let ba: Vec<BlockArg> = args.into_iter().map(BlockArg::Value).collect();
            self.b.ins().jump(self.blocks[b], &ba);
        } else {
            let lab = self.lab[b].expect("a reached block's region");
            // A region `ssa::regions` names that the code made no region for: `ssa::splits` and the code disagree
            // on an instruction's regions (an error, not a panic, naming it).
            let Some(&k) = self.reg_ids.get(&lab) else {
                let what = match lab {
                    crate::ssa::Lab::Split(x, n) => format!("after {:?} {x}'s split {n}", self.f.inst(x).op),
                    l => format!("{l:?}"),
                };
                self.err.get_or_insert(Error(format!("block {b}: its region ({what}) is one the code made none for")));
                let k = self.reg(lab);
                self.enter(k);
                self.b.switch_to_block(self.blocks[b]);
                return;
            };
            self.enter(k);
        }
        self.b.switch_to_block(self.blocks[b]);
    }

    /// The function's return where its SIMD group failed (`fail`): its results 0.
    fn ret_failed(&mut self) {
        let rets: Vec<ir::Type> = self.b.func.signature.returns.iter().map(|a| a.value_type).collect();
        let vs: Vec<Value> = rets
            .into_iter()
            .map(|t| {
                if t.is_vector() {
                    let c = self.b.func.dfg.constants.insert(vec![0u8; t.bytes() as usize].into());
                    self.b.ins().vconst(t, c)
                } else if t == F32 {
                    self.b.ins().f32const(0.0)
                } else if t == F64 {
                    self.b.ins().f64const(0.0)
                } else {
                    self.b.ins().iconst(t, 0)
                }
            })
            .collect();
        self.b.ins().return_(&vs);
    }

    /// A return where a helper or a function called failed the SIMD group.
    fn check_failed(&mut self) {
        let failed = self.b.ins().uload32(mf(), self.sg, self.pl.failed);
        let (bad, go) = (self.b.create_block(), self.b.create_block());
        self.b.ins().brif(failed, bad, &[], go, &[]);
        self.b.switch_to_block(bad);
        self.ret_failed();
        self.b.switch_to_block(go);
        self.splats.clear();
        self.masks64.clear();
    }

    /// The chunk's lanes of mask `k` as its lanes' bits of the half's word.
    fn x_put_bits(&mut self, at: Value, k: &[Value]) {
        let bits = self.mask_bits(k);
        let word = self.b.ins().load(I32, mf(), at, XWORD);
        let l0 = self.b.ins().ireduce(I32, self.lane0);
        let ours = self.b.ins().iconst(I32, ((1u64 << self.w) - 1) as i64);
        let ours = self.b.ins().ishl(ours, l0);
        let keep = self.b.ins().band_not(word, ours);
        let mine = self.b.ins().ishl(bits, l0);
        let word = self.b.ins().bor(keep, mine);
        self.b.ins().store(mf(), word, at, XWORD);
    }

    /// The chunk's lanes of a value of `m` (parts `p`) at their lanes' places of the half (4 or 8 bytes a lane).
    fn x_put_lanes(&mut self, at: Value, p: &[Value], m: M) {
        let size: i64 = if wide(m) { 8 } else { 4 };
        let off = self.b.ins().imul_imm(self.lane0, size);
        let base = self.b.ins().iadd(at, off);
        let per = self.r.lanes_of(m);
        if self.w >= per {
            for (k, &v) in p.iter().enumerate() {
                self.b.ins().store(mf(), v, base, self.r.bytes() * k as i32);
            }
        } else {
            for j in 0..self.w {
                let v = self.extract(p, m, j);
                self.b.ins().store(mf(), v, base, (j as i64 * size) as i32);
            }
        }
    }

    /// The SIMD group's decision `v` (uniform) under mask `mask`: the value of the chunk that has the group's first
    /// lane of the mask (none in any chunk: the first chunk's), so every chunk takes it.
    fn x_leader(&mut self, v: Value, mask: V) -> Value {
        let k = if mask == NONE { self.mask(self.entry_v) } else { self.mask(mask) };
        let at = self.x_half();
        let t = self.b.func.dfg.value_type(v);
        let v64 = if t == I64 { v } else if t.is_float() { self.b.ins().bitcast(if t == F32 { I32 } else { I64 }, MemFlags::new(), v) } else { self.b.ins().uextend(I64, v) };
        let v64 = if self.b.func.dfg.value_type(v64) == I32 { self.b.ins().uextend(I64, v64) } else { v64 };
        let off = self.b.ins().imul_imm(self.lane0, 8);
        let mine = self.b.ins().iadd(at, off);
        self.b.ins().store(mf(), v64, mine, 0);
        self.x_put_bits(at, &k);
        self.x_wait();
        let at = self.x_read();
        let word = self.b.ins().load(I32, mf(), at, XWORD);
        let lead = self.x_lead(word);
        let off = self.b.ins().imul_imm(lead, 8);
        let theirs = self.b.ins().iadd(at, off);
        let r = self.b.ins().load(I64, mf(), theirs, 0);
        if t == I64 {
            r
        } else if t.is_float() {
            let r = if t == F32 { self.b.ins().ireduce(I32, r) } else { r };
            self.b.ins().bitcast(t, MemFlags::new(), r)
        } else {
            self.b.ins().ireduce(t, r)
        }
    }

    /// The first lane of the chunk that has the group's first lane of `word`'s (0 for none), an `I64`.
    fn x_lead(&mut self, word: Value) -> Value {
        let none = self.b.ins().icmp_imm(IntCC::Equal, word, 0);
        let first = self.b.ins().ctz(word);
        let first = self.b.ins().band_imm(first, !(i64::from(self.w) - 1) & 31);
        let zero = self.b.ins().iconst(I32, 0);
        let first = self.b.ins().select(none, zero, first);
        self.b.ins().uextend(I64, first)
    }

    /// Whether the SIMD group has a lane of mask `mask` (each chunk's lanes of it), a uniform `bool`.
    fn x_any(&mut self, mask: V) -> Value {
        let k = self.mask(mask);
        let at = self.x_half();
        self.x_put_bits(at, &k);
        self.x_wait();
        let at = self.x_read();
        let word = self.b.ins().load(I32, mf(), at, XWORD);
        let c = self.b.ins().icmp_imm(IntCC::NotEqual, word, 0);
        self.b.ins().uextend(I64, c)
    }

    /// The SIMD group's lanes of mask `mask`, their bits (each chunk's lanes of it), an `I32`.
    fn x_bits(&mut self, mask: V) -> Value {
        let k = self.mask(mask);
        let at = self.x_half();
        self.x_put_bits(at, &k);
        self.x_wait();
        let at = self.x_read();
        self.b.ins().load(I32, mf(), at, XWORD)
    }

    /// Whether any chunk has a non-zero uniform boolean `v` (used when an `O::Any` was reloaded across a region).
    fn x_any_bool(&mut self, v: Value) -> Value {
        let bit = self.b.ins().icmp_imm(IntCC::NotEqual, v, 0);
        let bit = self.b.ins().uextend(I32, bit);
        let at = self.x_half();
        let word = self.b.ins().load(I32, mf(), at, XWORD);
        let l0 = self.b.ins().ireduce(I32, self.lane0);
        let ours = self.b.ins().iconst(I32, ((1u64 << self.w) - 1) as i64);
        let ours = self.b.ins().ishl(ours, l0);
        let keep = self.b.ins().band_not(word, ours);
        let mine = self.b.ins().ishl(bit, l0);
        let word = self.b.ins().bor(keep, mine);
        self.b.ins().store(mf(), word, at, XWORD);
        self.x_wait();
        let at = self.x_read();
        let word = self.b.ins().load(I32, mf(), at, XWORD);
        let c = self.b.ins().icmp_imm(IntCC::NotEqual, word, 0);
        self.b.ins().uextend(I64, c)
    }

    /// A branch's decision `c` (of block `cur_block`'s `Br` or `Switch`, its mask `mask`), the SIMD group's where
    /// the function runs a chunk and what it branches to reaches the group's operations: a lane of a mask any of the
    /// group's chunks has; an agreed one or a constant as it is; any other value the leading chunk's.
    fn decided(&mut self, c: V, mask: V) -> Value {
        let v = self.u(c);
        if !self.chunked || !self.group_dec[self.cur_block] {
            return v;
        }
        let i = *self.f.inst(c);
        match i.op {
            O::Any => {
                if !self.reloaded.contains(&(self.region, c)) && !matches!(self.vals[i.a as usize], Rp::None) {
                    self.x_any(i.a)
                } else {
                    self.x_any_bool(v)
                }
            }
            O::Agree | O::Const | O::AnyGroup => v,
            _ => {
                let mut cur = c;
                let mut neg = false;
                while !self.reloaded.contains(&(self.region, cur)) {
                    let ci = *self.f.inst(cur);
                    if ci.op == O::Cast && ci.shape == Shape::Uniform {
                        cur = ci.a;
                    } else if ci.op == O::Un && ci.shape == Shape::Uniform && Op::of(u32::from(ci.sub)) == Op::Not {
                        neg = !neg;
                        cur = ci.a;
                    } else {
                        break;
                    }
                }
                if self.f.inst(cur).op == O::Any {
                    let a = self.f.inst(cur).a;
                    let any = if !self.reloaded.contains(&(self.region, cur)) && !matches!(self.vals[a as usize], Rp::None) {
                        self.x_any(a)
                    } else {
                        let cv = self.u(cur);
                        self.x_any_bool(cv)
                    };
                    if neg {
                        self.b.ins().bxor_imm(any, 1)
                    } else {
                        any
                    }
                } else {
                    self.x_leader(v, mask)
                }
            }
        }
    }

    /// A SIMD group reduction (`bi`: a sum, a minimum or a maximum) of `n` lanes of `m`, each lane's `(runs, value)`
    /// from `lane`: the running lanes' sum, or their least or greatest from the first running lane's (0 for none).
    fn fold(&mut self, bi: Builtin, m: M, n: u32, lane: &mut dyn FnMut(&mut Self, u32) -> (Value, Value)) -> Value {
        if bi == Builtin::SubGroupReduceAdd {
            let mut acc = self.konst_u(m, 0);
            for l in 0..n {
                let (on, v) = lane(self, l);
                let sum = self.u_bin(Op::Add, m, acc, v);
                acc = self.b.ins().select(on, sum, acc);
            }
            return acc;
        }
        let mut have = self.b.ins().iconst(I8, 0);
        let mut best = self.konst_u(m, 0);
        for l in 0..n {
            let (on, v) = lane(self, l);
            let less = self.u_bin(Op::Lt, m, v, best);
            let better = if bi == Builtin::SubGroupReduceMin { less } else { self.b.ins().bxor_imm(less, 1) };
            let better = self.b.ins().icmp_imm(IntCC::NotEqual, better, 0);
            let none = self.b.ins().icmp_imm(IntCC::Equal, have, 0);
            let take = self.b.ins().bor(none, better);
            let take = self.b.ins().band(take, on);
            best = self.b.ins().select(take, v, best);
            // `on` an `I8` (a comparison's).
            have = self.b.ins().bor(have, on);
        }
        best
    }

    /// An integer SIMD group reduction (`bi`) of lanes `px` (of `m`) under mask `mask`, as vector operations: the
    /// lanes that do not run made the operation's identity (0 for a sum, the type's greatest for a minimum, its least
    /// for a maximum), the parts combined pairwise, then the last part's lanes across (`horizontal`); 0 for no lane.
    fn reduce_lanes(&mut self, bi: Builtin, m: M, mask: V, px: Vec<Value>) -> Value {
        let t = self.b.func.dfg.value_type(px[0]);
        let (min, max) = (bi == Builtin::SubGroupReduceMin, bi == Builtin::SubGroupReduceMax);
        let parts: Vec<Value> = if self.all(mask) {
            px
        } else {
            let k = self.mask_for(mask, m);
            if !(min || max) {
                px.iter().zip(&k).map(|(&p, &c)| self.b.ins().band(p, c)).collect()
            } else {
                let lane_bits = if wide(m) { 64 } else { 32 };
                let id: i64 = match (min, m.signed()) {
                    (true, false) => if lane_bits == 64 { -1 } else { 0xffff_ffff },
                    (true, true) => if lane_bits == 64 { i64::MAX } else { i64::from(i32::MAX) },
                    (false, false) => 0,
                    (false, true) => if lane_bits == 64 { i64::MIN } else { i64::from(i32::MIN) },
                };
                let s = self.b.ins().iconst(if lane_bits == 64 { I64 } else { I32 }, if lane_bits == 64 { id } else { id as i32 as i64 });
                let id = self.b.ins().splat(t, s);
                px.iter().zip(&k).map(|(&p, &c)| self.b.ins().bitselect(c, p, id)).collect()
            }
        };
        let op = |g: &mut Self, a: Value, b: Value| match (min, max, m.signed()) {
            (true, _, true) => g.b.ins().smin(a, b),
            (true, _, false) => g.b.ins().umin(a, b),
            (_, true, true) => g.b.ins().smax(a, b),
            (_, true, false) => g.b.ins().umax(a, b),
            _ => g.b.ins().iadd(a, b),
        };
        let mut level = parts;
        while level.len() > 1 {
            level = level.chunks(2).map(|c| if c.len() == 2 { op(self, c[0], c[1]) } else { c[0] }).collect();
        }
        while self.b.func.dfg.value_type(level[0]).bits() > 128 {
            // A 512-/256-bit register's halves combined down to 128 bits, then reduced horizontally.
            let (lo, hi) = (self.b.ins().vlow(level[0]), self.b.ins().vhigh(level[0]));
            level[0] = op(self, lo, hi);
        }
        let t = self.b.func.dfg.value_type(level[0]);
        let v = if min || max {
            self.horizontal(level[0], &op)
        } else {
            // A sum's: pairwise sums (AArch64's `addp`, x86-64's `phaddd`), two for 32-bit lanes, one for 64-bit ones.
            let mut v = level[0];
            for _ in 0..if t == I64X2 { 1 } else { 2 } {
                v = self.b.ins().iadd_pairwise(v, v);
            }
            v
        };
        let lane = self.b.ins().extractlane(v, 0);
        let r = if t == I64X2 { lane } else if m.signed() { self.b.ins().sextend(I64, lane) } else { self.b.ins().uextend(I64, lane) };
        let r = norm_u(&mut self.b, m, r);
        if (min || max) && !self.all(mask) {
            // No lane running: 0.
            let k = self.mask(mask);
            let any = self.any(&k);
            let any = self.cond(any);
            let zero = self.b.ins().iconst(I64, 0);
            return self.b.ins().select(any, r, zero);
        }
        r
    }

    /// Vector `v`'s lanes combined by `op` into its lane 0: its halves, then (32-bit lanes) its quarters, each a
    /// shuffle of the vector by itself (AArch64's `ext`, x86-64's `pshufd`).
    fn horizontal(&mut self, v: Value, op: &dyn Fn(&mut Self, Value, Value) -> Value) -> Value {
        let t = self.b.func.dfg.value_type(v);
        let as_bytes = |g: &mut Self, x: Value| g.b.ins().bitcast(I8X16, le(), x);
        let mut v = v;
        let steps: &[[u8; 16]] = if t == I64X2 {
            &[[8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]]
        } else {
            &[[8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7], [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11]]
        };
        for s in steps {
            let bv = as_bytes(self, v);
            let imm = self.b.func.dfg.immediates.push(ConstantData::from(s.to_vec()));
            let sh = self.b.ins().shuffle(bv, bv, imm);
            let sh = self.b.ins().bitcast(t, le(), sh);
            v = op(self, v, sh);
        }
        v
    }

    /// A branch to the kernel's failure (`fail(sg, what)`, then a return) if `c` is true.
    fn fail_if(&mut self, c: Value, what: i64) {
        let fail = self.b.create_block();
        let go = self.b.create_block();
        let c = self.cond(c);
        self.b.ins().brif(c, fail, &[], go, &[]);
        self.b.switch_to_block(fail);
        let wv = self.b.ins().iconst(I64, what);
        let sg = self.sg;
        self.helper(H_FAIL, 2, 0, &[sg, wv]);
        self.ret_failed();
        self.b.switch_to_block(go);
        self.splats.clear();
        self.masks64.clear();
    }

    /// A uniform `bool` as a branch's condition: the comparison it was made from, if it was.
    fn cond(&self, v: Value) -> Value {
        let dfg = &self.b.func.dfg;
        if let ir::ValueDef::Result(inst, 0) = dfg.value_def(v) && let ir::InstructionData::Unary { opcode: ir::Opcode::Uextend, arg } = dfg.insts[inst] && dfg.value_type(arg) == I8 {
            return arg;
        }
        v
    }

    // Uniform operations (and a lane's, a lane at a time).

    fn truth_u(&mut self, m: M, a: Value) -> Value {
        let c = match m {
            M::F32 => {
                let z = self.b.ins().f32const(0.0);
                self.b.ins().fcmp(FloatCC::NotEqual, a, z)
            }
            M::F64 => {
                let z = self.b.ins().f64const(0.0);
                self.b.ins().fcmp(FloatCC::NotEqual, a, z)
            }
            _ => self.b.ins().icmp_imm(IntCC::NotEqual, a, 0),
        };
        self.b.ins().uextend(I64, c)
    }

    /// `a / x` or `a % x` (uniform values of `m`), the kernel failed on a divisor of 0 if `check` (else it is not 0).
    fn u_div(&mut self, op: Op, m: M, a: Value, x: Value, check: bool) -> Value {
        // A constant divisor not 0: no check (a branch the optimizer cannot take away).
        let nonzero = matches!(self.b.func.dfg.value_def(x), ir::ValueDef::Result(i, 0)
            if matches!(self.b.func.dfg.insts[i], ir::InstructionData::UnaryImm { opcode: ir::Opcode::Iconst, imm } if imm.bits() != 0));
        if check && !nonzero {
            let z = self.b.ins().icmp_imm(IntCC::Equal, x, 0);
            self.fail_if(z, if op == Op::Div { FAIL_DIV } else { FAIL_REM });
        }
        let b = &mut self.b;
        let r = if m.signed() {
            let neg1 = b.ins().icmp_imm(IntCC::Equal, x, -1);
            let one = b.ins().iconst(I64, 1);
            let safe = b.ins().select(neg1, one, x);
            if op == Op::Div {
                let q = b.ins().sdiv(a, safe);
                let n = b.ins().ineg(a);
                b.ins().select(neg1, n, q)
            } else {
                let r = b.ins().srem(a, safe);
                let z = b.ins().iconst(I64, 0);
                b.ins().select(neg1, z, r)
            }
        } else if op == Op::Div {
            b.ins().udiv(a, x)
        } else {
            b.ins().urem(a, x)
        };
        norm_u(&mut self.b, m, r)
    }

    fn u_bin(&mut self, op: Op, m: M, a: Value, x: Value) -> Value {
        let b = &mut self.b;
        if m.float() {
            let r = match op {
                Op::Add => b.ins().fadd(a, x),
                Op::Sub => b.ins().fsub(a, x),
                Op::Mul => b.ins().fmul(a, x),
                Op::Div => b.ins().fdiv(a, x),
                _ => {
                    let cc = match op {
                        Op::Eq => FloatCC::Equal,
                        Op::Ne => FloatCC::NotEqual,
                        Op::Lt => FloatCC::LessThan,
                        Op::Le => FloatCC::LessThanOrEqual,
                        Op::Gt => FloatCC::GreaterThan,
                        _ => FloatCC::GreaterThanOrEqual,
                    };
                    let c = b.ins().fcmp(cc, a, x);
                    return b.ins().uextend(I64, c);
                }
            };
            return r;
        }
        let bits = i64::from(m.bits().max(1));
        let signed = m.signed();
        let r = match op {
            Op::Add => b.ins().iadd(a, x),
            Op::Sub => b.ins().isub(a, x),
            Op::Mul => b.ins().imul(a, x),
            Op::Div | Op::Rem => return self.u_div(op, m, a, x, true),
            Op::Shl => {
                let s = b.ins().band_imm(x, bits - 1);
                b.ins().ishl(a, s)
            }
            Op::Shr => {
                let s = b.ins().band_imm(x, bits - 1);
                if signed { b.ins().sshr(a, s) } else { b.ins().ushr(a, s) }
            }
            // Of two normalized values: normalized (zero- or sign-extended bits, either way).
            Op::And => return b.ins().band(a, x),
            Op::Or => return b.ins().bor(a, x),
            Op::Xor => return b.ins().bxor(a, x),
            _ => {
                let cc = match (op, signed) {
                    (Op::Eq, _) => IntCC::Equal,
                    (Op::Ne, _) => IntCC::NotEqual,
                    (Op::Lt, true) => IntCC::SignedLessThan,
                    (Op::Lt, false) => IntCC::UnsignedLessThan,
                    (Op::Le, true) => IntCC::SignedLessThanOrEqual,
                    (Op::Le, false) => IntCC::UnsignedLessThanOrEqual,
                    (Op::Gt, true) => IntCC::SignedGreaterThan,
                    (Op::Gt, false) => IntCC::UnsignedGreaterThan,
                    (Op::Ge, true) => IntCC::SignedGreaterThanOrEqual,
                    _ => IntCC::UnsignedGreaterThanOrEqual,
                };
                let c = b.ins().icmp(cc, a, x);
                return b.ins().uextend(I64, c);
            }
        };
        norm_u(&mut self.b, m, r)
    }

    fn u_un(&mut self, op: Op, m: M, a: Value) -> Value {
        match op {
            Op::Neg if m.float() => self.b.ins().fneg(a),
            Op::Neg => {
                let r = self.b.ins().ineg(a);
                norm_u(&mut self.b, m, r)
            }
            Op::Not => {
                let r = self.b.ins().bnot(a);
                norm_u(&mut self.b, m, r)
            }
            Op::LNot => {
                let t = self.truth_u(m, a);
                self.b.ins().bxor_imm(t, 1)
            }
            _ => a,
        }
    }

    fn u_cast(&mut self, from: M, to: M, a: Value) -> Value {
        if from == to {
            return a;
        }
        if to == M::B {
            return self.truth_u(from, a);
        }
        let b = &mut self.b;
        match (from.float(), to.float()) {
            (false, false) => norm_u(b, to, a),
            (true, true) => {
                if to == M::F32 {
                    b.ins().fdemote(F32, a)
                } else {
                    b.ins().fpromote(F64, a)
                }
            }
            (false, true) => {
                let f = if from.signed() { b.ins().fcvt_from_sint(F64, a) } else { b.ins().fcvt_from_uint(F64, a) };
                if to == M::F32 { b.ins().fdemote(F32, f) } else { f }
            }
            (true, false) => {
                let f = if from == M::F32 { b.ins().fpromote(F64, a) } else { a };
                let i = if to.signed() { b.ins().fcvt_to_sint_sat(I64, f) } else { b.ins().fcvt_to_uint_sat(I64, f) };
                norm_u(b, to, i)
            }
        }
    }

    /// A value's bits as a uniform integer (a float's), of `m`'s width.
    fn bits_u(&mut self, m: M, a: Value) -> Value {
        match m {
            M::F32 => {
                let i = self.b.ins().bitcast(I32, MemFlags::new(), a);
                self.b.ins().uextend(I64, i)
            }
            M::F64 => self.b.ins().bitcast(I64, MemFlags::new(), a),
            _ => a,
        }
    }

    fn u_laneop(&mut self, bi: Builtin, m: M, from: M, a: Value, x: Value) -> Value {
        match bi {
            Builtin::Popcount => {
                let v = self.b.ins().band_imm(a, width_mask(m));
                self.b.ins().popcnt(v)
            }
            Builtin::Clz => {
                let v = self.b.ins().band_imm(a, width_mask(m));
                let c = self.b.ins().clz(v);
                self.b.ins().iadd_imm(c, -(64 - i64::from(m.bits())))
            }
            Builtin::MulHi => {
                if m.bits() == 64 {
                    if m.signed() { self.b.ins().smulhi(a, x) } else { self.b.ins().umulhi(a, x) }
                } else {
                    let p = self.b.ins().imul(a, x);
                    let s = i64::from(m.bits());
                    let r = if m.signed() { self.b.ins().sshr_imm(p, s) } else { self.b.ins().ushr_imm(p, s) };
                    norm_u(&mut self.b, m, r)
                }
            }
            Builtin::As => {
                let bits = self.bits_u(from, a);
                let v = self.b.ins().band_imm(bits, width_mask(from));
                match m {
                    M::F32 => {
                        let i = self.b.ins().ireduce(I32, v);
                        self.b.ins().bitcast(F32, MemFlags::new(), i)
                    }
                    M::F64 => self.b.ins().bitcast(F64, MemFlags::new(), v),
                    _ => norm_u(&mut self.b, m, v),
                }
            }
            Builtin::Min | Builtin::Max => {
                let less = self.u_bin(Op::Lt, m, a, x);
                let (p, q) = if bi == Builtin::Min { (a, x) } else { (x, a) };
                self.b.ins().select(less, p, q)
            }
            _ => a,
        }
    }

    /// Each lane's `f` of its operands' lanes (uniform values, as the uniform code takes them): the result's lanes of
    /// `rm`.
    fn per_lane(&mut self, ops: &[(Vec<Value>, M)], rm: M, f: &mut dyn FnMut(&mut Self, &[Value]) -> Value) -> Vec<Value> {
        let mut out = Vec::new();
        for j in 0..self.n_lanes() {
            let mut xs = Vec::with_capacity(ops.len());
            for (p, m) in ops {
                let s = self.extract(p, *m, j);
                xs.push(self.uniform_of(s, *m));
            }
            let r = f(self, &xs);
            out.push(self.lane_scalar(r, rm));
        }
        self.assemble(rm, &out)
    }

    // Lanes' operations.

    /// Lanes of an integer type of 32 bits or fewer made as `m` holds them.
    fn norm32(&mut self, m: M, v: Value) -> Value {
        let b = &mut self.b;
        let t = b.func.dfg.value_type(v);
        let k = |b: &mut FunctionBuilder, x: i64| if t.is_vector() { let c = b.ins().iconst(I32, x); b.ins().splat(t, c) } else { b.ins().iconst(t, x) };
        match m {
            M::I8 => {
                let s = b.ins().ishl_imm(v, 24);
                b.ins().sshr_imm(s, 24)
            }
            M::U8 => {
                let c = k(b, 0xff);
                b.ins().band(v, c)
            }
            M::I16 => {
                let s = b.ins().ishl_imm(v, 16);
                b.ins().sshr_imm(s, 16)
            }
            M::U16 => {
                let c = k(b, 0xffff);
                b.ins().band(v, c)
            }
            M::B => {
                let z = k(b, 0);
                let c = b.ins().icmp(IntCC::NotEqual, v, z);
                let one = k(b, 1);
                if t.is_vector() { b.ins().band(c, one) } else { b.ins().uextend(t, c) }
            }
            _ => v,
        }
    }

    /// A comparison's 32-bit lanes' mask as `bool` lanes (0 or 1).
    fn bools_of(&mut self, k: &[Value]) -> Vec<Value> {
        if self.sme {
            let one = self.b.ins().iconst(I32, 1);
            let v1 = self.b.ins().sme_dup_z32(one);
            return vec![self.b.ins().sme_and_z(k[0], v1)];
        }
        if self.w == 1 {
            return vec![self.b.ins().band_imm(k[0], 1)];
        }
        k.iter().map(|&x| self.b.ins().ushr_imm(x, 31)).collect()
    }

    /// 64-bit lanes' masks (`I64X2`s, or an `I64` at width 1) as 32-bit lanes' (`mask_parts`): each lane's low half.
    fn narrow_mask(&mut self, p: &[Value]) -> Vec<Value> {
        self.low_halves(p)
    }

    /// 64-bit lanes (`I64X2`s, or an `I64` at width 1) as their low 32 bits' (`I32X4`s, or an `I32`), in order.
    fn low_halves(&mut self, p: &[Value]) -> Vec<Value> {
        if self.w == 1 {
            return vec![self.b.ins().ireduce(I32, p[0])];
        }
        let imm = self.b.func.dfg.immediates.push(ConstantData::from(vec![0u8, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27]));
        let p = &self.narrow_parts(p);
        let out: Vec<Value> = (0..self.r.narrow().mask_parts())
            .map(|k| {
                let lo = p[(2 * k).min(p.len() - 1)];
                let hi = p[(2 * k + 1).min(p.len() - 1)];
                let lo = self.b.ins().bitcast(I8X16, le(), lo);
                let hi = self.b.ins().bitcast(I8X16, le(), hi);
                let s = self.b.ins().shuffle(lo, hi, imm);
                self.b.ins().bitcast(I32X4, le(), s)
            })
            .collect();
        self.widen_parts(&out)
    }

    /// A comparison of lanes: its 32-bit lanes' mask.
    fn cmp_lanes(&mut self, op: Op, m: M, a: &[Value], x: &[Value]) -> Vec<Value> {
        if self.sme {
            let cc: u8 = if m.float() {
                match op {
                    Op::Eq => 10,
                    Op::Ne => 11,
                    Op::Lt => 12,
                    Op::Le => 13,
                    Op::Gt => 14,
                    _ => 15,
                }
            } else {
                let signed = m.signed();
                match (op, signed) {
                    (Op::Eq, _) => 0,
                    (Op::Ne, _) => 1,
                    (Op::Lt, true) => 2,
                    (Op::Le, true) => 3,
                    (Op::Gt, true) => 4,
                    (Op::Ge, true) => 5,
                    (Op::Lt, false) => 6,
                    (Op::Le, false) => 7,
                    (Op::Gt, false) => 8,
                    _ => 9,
                }
            };
            return vec![self.b.ins().sme_cmp_z32(a[0], x[0], cc)];
        }
        let w1 = self.w == 1;
        let mut out = Vec::new();
        for (&p, &q) in a.iter().zip(x) {
            let r = if m.float() {
                let cc = match op {
                    Op::Eq => FloatCC::Equal,
                    Op::Ne => FloatCC::NotEqual,
                    Op::Lt => FloatCC::LessThan,
                    Op::Le => FloatCC::LessThanOrEqual,
                    Op::Gt => FloatCC::GreaterThan,
                    _ => FloatCC::GreaterThanOrEqual,
                };
                self.b.ins().fcmp(cc, p, q)
            } else {
                let signed = m.signed();
                let cc = match (op, signed) {
                    (Op::Eq, _) => IntCC::Equal,
                    (Op::Ne, _) => IntCC::NotEqual,
                    (Op::Lt, true) => IntCC::SignedLessThan,
                    (Op::Lt, false) => IntCC::UnsignedLessThan,
                    (Op::Le, true) => IntCC::SignedLessThanOrEqual,
                    (Op::Le, false) => IntCC::UnsignedLessThanOrEqual,
                    (Op::Gt, true) => IntCC::SignedGreaterThan,
                    (Op::Gt, false) => IntCC::UnsignedGreaterThan,
                    (Op::Ge, true) => IntCC::SignedGreaterThanOrEqual,
                    _ => IntCC::UnsignedGreaterThanOrEqual,
                };
                self.b.ins().icmp(cc, p, q)
            };
            let r = if w1 {
                let t = if wide(m) { I64 } else { I32 };
                self.b.ins().bmask(t, r)
            } else if m.float() {
                // A float comparison's lanes are its type's integers.
                r
            } else {
                r
            };
            out.push(r);
        }
        if wide(m) { self.narrow_mask(&out) } else { out }
    }

    /// The bounds each branch on an unsigned comparison with a constant gives the value compared, in the blocks its
    /// sides dominate (`below`).
    fn bounds_of_branches(&mut self) {
        let f = self.f;
        for blk in &f.blocks {
            let t = *f.inst(*blk.insts.last().expect("a terminator"));
            if t.op != O::Br {
                continue;
            }
            let mut c = t.a;
            while f.inst(c).op == O::Cast && f.inst(c).shape == Shape::Uniform {
                c = f.inst(c).a;
            }
            let i = *f.inst(c);
            if i.op != O::Bin || i.shape != Shape::Uniform {
                continue;
            }
            let om = M(i.d);
            if om.float() || om.signed() || om.is_agg() {
                continue;
            }
            let (a, b) = (self.konst(i.a), self.konst(i.b));
            // `x < k` (`k > x`) where true, `x >= k` (`k <= x`) where false: `x` at most `k - 1`; with `<=`, `k`.
            let fact = match (Op::of(u32::from(i.sub)), a, b) {
                (Op::Lt, None, Some(k)) => k.checked_sub(1).map(|k| (i.a, k, t.b)),
                (Op::Le, None, Some(k)) => Some((i.a, k, t.b)),
                (Op::Gt, Some(k), None) => k.checked_sub(1).map(|k| (i.b, k, t.b)),
                (Op::Ge, Some(k), None) => Some((i.b, k, t.b)),
                (Op::Ge, None, Some(k)) => k.checked_sub(1).map(|k| (i.a, k, t.c)),
                (Op::Gt, None, Some(k)) => Some((i.a, k, t.c)),
                (Op::Le, Some(k), None) => k.checked_sub(1).map(|k| (i.b, k, t.c)),
                (Op::Lt, Some(k), None) => Some((i.b, k, t.c)),
                _ => None,
            };
            if let Some((x, k, side)) = fact {
                self.below.entry(x).or_default().push((k, side as usize));
            }
        }
    }

    /// `counted` and `count_tests`: each loop header's parameter `k` that its loop's one entry passes a constant
    /// `k0`, its one latch `k + 1`, where the latch is the side of a branch on `k + 1 < N` that runs again, `N` a
    /// constant over `k0`: in the loop `k < N`, so `k + 1 < N` is `k + 1 != N`, `(k - N) + 1 != 0`.
    fn counted_loops(&mut self) {
        let f = self.f;
        let int = |m: M| !m.float() && !m.is_agg() && !m.signed() && m.bytes() >= 4;
        let through = |mut c: V| {
            while f.inst(c).op == O::Cast && f.inst(c).shape == Shape::Uniform && int(f.inst(c).m) && int(M(f.inst(c).b)) {
                c = f.inst(c).a;
            }
            c
        };
        for h in 0..f.blocks.len() {
            let ps = &self.preds[h];
            // A loop whose body ends a chunked kernel's region starts one at its header: its counter is read back.
            if ps.len() != 2 || self.resume[h] {
                continue;
            }
            let (pre, latch) = if self.dominates(h, ps[1]) && !self.dominates(h, ps[0]) { (ps[0], ps[1]) } else if self.dominates(h, ps[0]) && !self.dominates(h, ps[1]) { (ps[1], ps[0]) } else { continue };
            let (tp, tl) = (*f.inst(*f.blocks[pre].insts.last().expect("a terminator")), *f.inst(*f.blocks[latch].insts.last().expect("a terminator")));
            if tp.op != O::Jump || tl.op != O::Jump || self.preds[latch].len() != 1 {
                continue;
            }
            let tb = *f.inst(*f.blocks[self.preds[latch][0]].insts.last().expect("a terminator"));
            if tb.op != O::Br || tb.b as usize != latch {
                continue;
            }
            // The test's 0 or 1, through casts (each keeps 0 and 1).
            let mut test = tb.a;
            while f.inst(test).op == O::Cast && f.inst(test).shape == Shape::Uniform {
                test = f.inst(test).a;
            }
            let ti = *f.inst(test);
            if ti.op != O::Bin || ti.shape != Shape::Uniform || !int(M(ti.d)) || Op::of(u32::from(ti.sub)) != Op::Lt {
                continue;
            }
            let Some(n) = self.konst(ti.b).and_then(|n| i64::try_from(n).ok()) else { continue };
            for (j, &p) in f.blocks[h].params.iter().enumerate() {
                let pi = f.inst(p);
                if pi.shape != Shape::Uniform || !int(pi.m) {
                    continue;
                }
                let (a0, a1) = (f.args_of(&tp)[j], f.args_of(&tl)[j]);
                let Some(k0) = self.konst(a0).and_then(|k| i64::try_from(k).ok()) else { continue };
                let xi = *f.inst(a1);
                let one = |v: V| self.konst(v) == Some(1);
                let next = xi.op == O::Bin && xi.shape == Shape::Uniform && Op::of(u32::from(xi.sub)) == Op::Add && M(xi.d) == pi.m
                    && ((xi.a == p && one(xi.b)) || (xi.b == p && one(xi.a)));
                if next && through(ti.a) == a1 && k0 < n {
                    let Rp::U(v) = self.vals[p as usize] else { continue };
                    self.counted.insert(p, (v, n));
                    self.count_tests.insert(test, p);
                }
            }
        }
    }

    /// `block_of` and `depth`: for each back edge (a jump to a block that dominates it), its natural loop's blocks
    /// one deeper.
    fn loops(&mut self) {
        let f = self.f;
        let nb = f.blocks.len();
        self.block_of = vec![0; f.insts.len()];
        let mut preds = vec![Vec::new(); nb];
        for (b, blk) in f.blocks.iter().enumerate() {
            for &x in blk.params.iter().chain(&blk.insts) {
                self.block_of[x as usize] = b as u32;
            }
            for s in f.succs(b) {
                preds[s as usize].push(b);
            }
        }
        self.depth = vec![0; nb];
        for b in 0..nb {
            for h in f.succs(b) {
                let h = h as usize;
                if !self.dominates(h, b) {
                    continue;
                }
                let mut body = vec![false; nb];
                body[h] = true;
                let mut work = vec![b];
                while let Some(x) = work.pop() {
                    if !body[x] {
                        body[x] = true;
                        work.extend(&preds[x]);
                    }
                }
                for (x, &inside) in body.iter().enumerate() {
                    self.depth[x] += u32::from(inside);
                }
            }
        }
        self.preds = preds;
    }

    /// Uniform integer `x` as a sum (`Lin`): through sums, products and shifts by constants, and casts that keep its
    /// integer, of 64 bits (whose sums wrap as the addresses made of them) or of 32 that cannot wrap (`bound`).
    fn lin(&mut self, x: V) -> Lin {
        self.lin_at(x, 16)
    }

    fn lin_at(&mut self, x: V, depth: u32) -> Lin {
        if self.reloaded.contains(&(self.region, x)) {
            let depth = self.depth[self.block_of[x as usize] as usize];
            return Lin::leaf(self.u(x), depth);
        }
        let i = *self.f.inst(x);
        if let Some(&(n, k)) = self.counted.get(&x) {
            return Lin::leaf(n, self.depth[self.block_of[x as usize] as usize]).plus(Lin::konst(k));
        }
        let unsigned = |m: M| !m.float() && !m.is_agg() && !m.signed() && m.bytes() >= 4;
        let whole = |g: &Self, m: M| m.bytes() == 8 || g.bound(x).is_some();
        if depth > 0 && i.shape == Shape::Uniform {
            let d = depth - 1;
            match i.op {
                O::Const if unsigned(i.m) => return Lin::konst(self.konst(x).unwrap_or(0) as i64),
                O::Bin if unsigned(M(i.d)) && whole(self, M(i.d)) => {
                    let ka = self.konst(i.a).map(|k| k as i64);
                    let kb = self.konst(i.b).map(|k| k as i64);
                    match Op::of(u32::from(i.sub)) {
                        Op::Add => return self.lin_at(i.a, d).plus(self.lin_at(i.b, d)),
                        Op::Mul if kb.is_some() => return self.lin_at(i.a, d).times(kb.unwrap_or(0)),
                        Op::Mul if ka.is_some() => return self.lin_at(i.b, d).times(ka.unwrap_or(0)),
                        Op::Shl if kb.is_some_and(|k| (0..63).contains(&k)) => return self.lin_at(i.a, d).times(1i64 << kb.unwrap_or(0)),
                        _ => {}
                    }
                }
                O::Cast if unsigned(i.m) && unsigned(M(i.b)) && (i.m.bytes() >= M(i.b).bytes() || self.fits_in(i.a, i.m)) => {
                    return self.lin_at(i.a, d);
                }
                _ => {}
            }
        }
        let depth = self.depth[self.block_of[x as usize] as usize];
        Lin::leaf(self.u(x), depth)
    }

    /// The sum's value: its terms in order of depth, the constant after the outermost ones.
    fn sum(&mut self, l: &Lin) -> Value {
        let mut terms = l.terms.clone();
        terms.sort_by_key(|t| t.2);
        let mut acc: Option<Value> = None;
        let mut k_done = l.k == 0;
        let outer = terms.first().map_or(0, |t| t.2);
        for (v, c, d) in terms {
            if !k_done && d > outer {
                acc = Some(self.plus_imm(acc, l.k));
                k_done = true;
            }
            let t = if c == 1 { v } else if c > 0 && (c as u64).is_power_of_two() { self.b.ins().ishl_imm(v, i64::from(c.trailing_zeros())) } else { self.b.ins().imul_imm(v, c) };
            acc = Some(match acc {
                Some(a) => self.b.ins().iadd(a, t),
                None => t,
            });
        }
        if !k_done {
            acc = Some(self.plus_imm(acc, l.k));
        }
        acc.unwrap_or_else(|| self.b.ins().iconst(I64, 0))
    }

    fn plus_imm(&mut self, acc: Option<Value>, k: i64) -> Value {
        match acc {
            Some(a) => self.b.ins().iadd_imm(a, k),
            None => self.b.ins().iconst(I64, k),
        }
    }

    /// A uniform address under mask `mask` (`guarded`) as a sum and the access's offset: its constant, where no lane
    /// of the mask is missing (else the scratch area's address takes the sum's place, and the offset 0), so the
    /// accesses at a few bytes from one place share its sum.
    fn addr_u_at(&mut self, a: V, mask: V) -> (Value, i32) {
        let mut l = self.lin(a);
        let whole = mask == NONE || (mask == self.entry_v && self.kernel) || self.all(mask);
        match i32::try_from(l.k) {
            Ok(k) if whole && !l.terms.is_empty() => {
                l.k = 0;
                (self.sum(&l), k)
            }
            _ => {
                let at = self.sum(&l);
                (self.guarded(at, mask), 0)
            }
        }
    }

    /// Address `a` (of `M::PTR`) as a sum of other values times constants and a constant, by the SSA's operations:
    /// its sums, differences, products and shifts by constants, and the casts that widen an unsigned integer no
    /// operation of can wrap (`bound`). Two addresses of equal terms are a constant apart.
    fn ssa_lin(&self, a: V, depth: u32) -> (std::collections::BTreeMap<V, i64>, i64) {
        let leaf = || (std::collections::BTreeMap::from([(a, 1)]), 0);
        let i = *self.f.inst(a);
        if depth == 0 {
            return leaf();
        }
        let int = |m: M| !m.float() && !m.is_agg() && m.bytes() > 0 && m != M::B;
        let scale = |(t, k): (std::collections::BTreeMap<V, i64>, i64), c: i64| (t.into_iter().map(|(v, x)| (v, x.wrapping_mul(c))).collect(), k.wrapping_mul(c));
        match i.op {
            O::Const => (std::collections::BTreeMap::new(), self.konst(a).map_or(0, |k| k as i64)),
            O::Bin if int(M(i.d)) => {
                let (x, y) = (i.a, i.b);
                match Op::of(u32::from(i.sub)) {
                    Op::Add | Op::Sub => {
                        let (mut t, k) = self.ssa_lin(x, depth - 1);
                        let (u, j) = self.ssa_lin(y, depth - 1);
                        let sign = if Op::of(u32::from(i.sub)) == Op::Add { 1 } else { -1 };
                        for (v, c) in u {
                            let e = t.entry(v).or_insert(0);
                            *e = e.wrapping_add(sign * c);
                        }
                        t.retain(|_, c| *c != 0);
                        (t, k.wrapping_add(sign * j))
                    }
                    Op::Mul => match (self.konst(x), self.konst(y)) {
                        (_, Some(c)) => scale(self.ssa_lin(x, depth - 1), c as i64),
                        (Some(c), _) => scale(self.ssa_lin(y, depth - 1), c as i64),
                        _ => leaf(),
                    },
                    Op::Shl => match self.konst(y).filter(|&c| c < 32) {
                        Some(c) => scale(self.ssa_lin(x, depth - 1), 1 << c),
                        None => leaf(),
                    },
                    _ => leaf(),
                }
            }
            O::Cast => {
                let from = M(i.b);
                let widens = int(from) && int(i.m) && !from.signed() && i.m.bytes() > from.bytes() && self.bound(i.a).is_some();
                if widens || (int(from) && int(i.m) && i.m.bytes() == from.bytes()) { self.ssa_lin(i.a, depth - 1) } else { leaf() }
            }
            _ => leaf(),
        }
    }

    /// The loads after load `x` in its block, before anything that writes memory or leaves it, of `x`'s type and
    /// mask whose addresses are `x`'s and a constant (`ssa_lin`), each with the constant: their spans overlap `x`'s
    /// where it is less than the span.
    fn byte_group(&self, x: V) -> Vec<(V, i64)> {
        let f = self.f;
        let ix = *f.inst(x);
        let insts = &f.blocks[self.cur_block].insts;
        let Some(at) = insts.iter().position(|&y| y == x) else { return Vec::new() };
        let (tx, kx) = self.ssa_lin(ix.a, 16);
        let mut out = Vec::new();
        for &y in &insts[at + 1..] {
            let iy = f.inst(y);
            if iy.op == O::Load && iy.shape == Shape::Lanes && iy.m == ix.m && iy.b == ix.b {
                let (ty, ky) = self.ssa_lin(iy.a, 16);
                if ty == tx && (ky - kx).abs() < 16 {
                    out.push((y, ky - kx));
                }
                continue;
            }
            let pure = matches!(
                iy.op,
                O::Const | O::Arg | O::Entry | O::AllLanes | O::NoLanes | O::Undef | O::Param | O::Bin | O::Un | O::Cast | O::Select
                    | O::First | O::LanesAllEqual | O::MaskOf | O::MAnd | O::MOr | O::MAndNot | O::Any | O::Global | O::Shared
                    | O::FrameAddr | O::Lid | O::Gid | O::Lane | O::GroupInfo | O::LaneOp | O::Load
            );
            if !pure {
                break;
            }
        }
        out
    }

    fn dominates(&self, a: usize, mut b: usize) -> bool {
        loop {
            if a == b {
                return true;
            }
            if b == 0 || self.idom[b] == usize::MAX {
                return false;
            }
            b = self.idom[b];
        }
    }

    /// Whether every reader of uniform `x` (of 32 bits) reads only its low 32 bits, so it may be held with its bits
    /// past 32 not made: a uniform `+ - * & | ^` of 32 bits, a `<<` of 32 bits of it (not by it), a store of 4 bytes
    /// or fewer of it, a narrowing of it, its bits as another type (`as_*`, which masks them).
    fn low_only(&self, x: V) -> bool {
        let f = self.f;
        let m = f.inst(x).m;
        let int32 = |m: M| !m.float() && !m.is_agg() && m != M::B && m.bits() == 32;
        int32(m)
            && !self.users[x as usize].is_empty()
            && self.users[x as usize].iter().all(|&y| {
                let i = f.inst(y);
                // A store of it at a uniform address: `store_u`'s.
                if i.op == O::Store {
                    return i.b == x && i.a != x && f.inst(i.a).shape == Shape::Uniform && i.m.bytes() <= 4;
                }
                if i.shape != Shape::Uniform {
                    return false;
                }
                match i.op {
                    O::Bin => {
                        let op = Op::of(u32::from(i.sub));
                        int32(M(i.d))
                            && (matches!(op, Op::Add | Op::Sub | Op::Mul | Op::And | Op::Or | Op::Xor) || (op == Op::Shl && i.a == x && i.b != x))
                    }
                    O::Cast => M(i.b) == m && !i.m.float() && !i.m.is_agg() && i.m != M::B && i.m.bytes() < 4,
                    O::LaneOp => Builtin::of(u32::from(i.sub)) == Builtin::As && i.b == NONE,
                    _ => false,
                }
            })
    }

    /// Whether unsigned `x`'s values all fit in `m`.
    fn fits_in(&self, x: V, m: M) -> bool {
        m.bytes() >= 8 || self.bound(x).is_some_and(|b| b >> (8 * m.bytes()) == 0)
    }

    /// The most an unsigned integer value `x` can be, in the block being made (every lane's, for lanes): `None` where
    /// its operations may wrap, or nothing bounds it.
    fn bound(&self, x: V) -> Option<u64> {
        self.bound_at(x, 12, self.cur_block)
    }

    /// The same at the end of block `at`; a block's parameter's, the most its jumps pass it (a loop's counter: its
    /// start, and its next value where the loop's test of it branches back).
    fn bound_at(&self, x: V, depth: u32, at: usize) -> Option<u64> {
        let i = *self.f.inst(x);
        let max = |m: M| if m.bytes() >= 8 { u64::MAX } else { (1u64 << (8 * m.bytes())) - 1 };
        let int = |m: M| !m.float() && !m.is_agg() && !m.signed() && m.bytes() > 0;
        let fact = self.below.get(&x).and_then(|fs| fs.iter().filter(|&&(_, b)| self.dominates(b, at)).map(|&(k, _)| k).min());
        if depth == 0 || !int(i.m) || fact.is_some() {
            return fact;
        }
        if i.op == O::Param {
            let b = self.block_of[x as usize] as usize;
            let k = self.f.blocks[b].params.iter().position(|&p| p == x)?;
            let mut most = 0;
            for &p in &self.preds[b] {
                let t = self.f.inst(*self.f.blocks[p].insts.last()?);
                if t.op != O::Jump {
                    return None;
                }
                most = most.max(self.bound_at(*self.f.args_of(t).get(k)?, depth - 1, p)?);
            }
            return Some(most);
        }
        let d = depth - 1;
        let fits = |v: u128, m: M| (v <= u128::from(max(m))).then_some(v as u64);
        let of = match i.op {
            O::Const => self.konst(x),
            O::Cast => {
                let from = M(i.b);
                if int(from) {
                    self.bound_at(i.a, d, at).and_then(|a| fits(u128::from(a), i.m))
                } else {
                    // A signed constant: its value, where the target holds it.
                    self.konst(i.a).and_then(|k| fits(u128::from(k), i.m))
                }
            }
            O::Bin => {
                let om = M(i.d);
                let (a, b) = (self.bound_at(i.a, d, at), self.bound_at(i.b, d, at));
                match Op::of(u32::from(i.sub)) {
                    _ if !int(om) => None,
                    Op::Add => fits(u128::from(a?) + u128::from(b?), om),
                    Op::Mul => fits(u128::from(a?) * u128::from(b?), om),
                    Op::Shl => self.konst(i.b).filter(|&k| k < 64).and_then(|k| fits(u128::from(a?) << k, om)),
                    Op::Shr => self.konst(i.b).filter(|&k| k < 64).map(|k| a.unwrap_or(max(om)) >> k),
                    Op::Div => self.konst(i.b).filter(|&k| k > 0).map(|k| a.unwrap_or(max(om)) / k),
                    Op::Rem => self.konst(i.b).filter(|&k| k > 0).map(|k| k - 1),
                    Op::And => Some(a.unwrap_or(max(om)).min(b.unwrap_or(max(om)))),
                    // Every bit up to the larger's top one.
                    Op::Or | Op::Xor => Some(u64::MAX.checked_shr(a?.max(b?).leading_zeros()).unwrap_or(0)),
                    Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => Some(1),
                    _ => None,
                }
            }
            // A thread's id in its group: under its dimension's threads (`exec::run`: at most `MAX_DIM`).
            O::Lid => Some(u64::from(crate::exec::MAX_DIM) - 1),
            // A load: its type's most.
            O::Load => Some(max(i.m)),
            _ => None,
        };
        match (of, fact) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// `a op x`'s steps, when `a` or `x` has them and the other is uniform (a sum) or a constant (a product, a shift).
    fn stepped(&mut self, op: Op, m: M, a: V, x: V, r: V) -> Option<Steps> {
        if m.float() || m.bytes() < 4 {
            return None;
        }
        let konst = |g: &Self, v: V| g.konst(v).map(|k| k as i64);
        // A 64-bit value's bits are its integer's, mod 2^64 as the addresses made of it; a 32-bit one's where no lane
        // can wrap (`bound`).
        let exact = m.bytes() == 8 || self.bound(r).is_some();
        match op {
            Op::Add => {
                for (s, u) in [(a, x), (x, a)] {
                    if let (Some(st), Rp::U(_)) = (self.steps.get(&s).cloned(), &self.vals[u as usize]) {
                        let lu = self.lin(u);
                        let first = st.first.plus(lu.clone());
                        let group = st.group.map(|g| g.plus(lu));
                        return Some(Steps { first, step: st.step, exact: exact && st.exact, group });
                    }
                }
                None
            }
            Op::Mul | Op::Shl => {
                for (s, c) in [(a, x), (x, a)] {
                    if op == Op::Shl && s != a {
                        break;
                    }
                    if let (Some(st), Some(k)) = (self.steps.get(&s).cloned(), konst(self, c)) {
                        let k = if op == Op::Shl { 1i64.checked_shl(k as u32)? } else { k };
                        let group = st.group.map(|g| g.times(k));
                        return Some(Steps { first: st.first.times(k), step: st.step.wrapping_mul(k), exact: exact && st.exact, group });
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// A lanes operation the SIMD group's lanes' steps answer, or one by such a value (`Steps`'s `group`):
    /// - `v >> k`, where `v`'s group lane 0 is a multiple of `2^k` and its lanes' steps add under `2^k`: the group's
    ///   one value, `group >> k` (a row's word of bits, at its lanes' index over 32);
    /// - `v & (2^k - 1)`, the same `v`: each lane's own steps, `l * step` (a lane's bit in that word);
    /// - of 32-bit lanes, a shift by such a stepped `s` (its first lane's `u`, its steps `t`), under the lanes' bits:
    ///   `x << s` as `(x << u)` times each lane's `2^(j t)`; `(x >> s) << K` (`s` at most `K`) as `(x >> u)` times
    ///   `2^(K - j t)`, its bits under `K` cleared; `(x >> s) & 1` as `(x >> u)` times `2^(31 - j t)`, over `2^31`.
    ///   (Cranelift's vectors shift by one count; a multiply is one instruction.)
    fn group_bin(&mut self, op: Op, m: M, a: V, b: V, x: V) -> Option<Vec<Value>> {
        if m.float() || m.signed() || m.is_agg() || m.bytes() < 4 || self.w == 1 {
            return None;
        }
        let kb = self.konst(b);
        let bits = m.bits();
        // `v`'s group, where its lanes' steps stay under `2^k` and its lane 0 is a multiple of it.
        let grouped = |g: &Self, v: V, k: u32| {
            let st = g.steps.get(&v)?;
            let gr = st.group.clone()?;
            (st.exact && st.step >= 0 && k < 63 && (st.step as i128) * 31 < (1i128 << k) && gr.align() >= k).then_some((gr, st.step))
        };
        // A lanes shift count with steps, all under `limit`: its first lane's count (an `I64`) and its steps.
        let counts = |g: &mut Self, s: V, limit: u64| -> Option<(Value, i64)> {
            let st = g.steps.get(&s)?.clone();
            if !st.exact || st.step < 0 || g.bound(s)? >= limit {
                return None;
            }
            Some((g.sum(&st.first), st.step))
        };
        let (n, _) = self.r.parts(m);
        // Each register's lanes' `f(j)`, `j` the lane in the chunk.
        let per = self.r.per();
        let lanes_of = |g: &mut Self, f: &dyn Fn(u32) -> u32| -> Vec<Value> {
            (0..n as u32).map(|p| vconst32(&mut g.b, &(0..per).map(|j| f(per * p + j)).collect::<Vec<_>>())).collect()
        };
        // One register's lanes' `f(l)`, `l` the lane in the register: a constant every register shares.
        let lane_of = |g: &mut Self, f: &dyn Fn(u32) -> u32| -> Value { vconst32(&mut g.b, &(0..per).map(f).collect::<Vec<_>>()) };
        let per64 = i64::from(per);
        match (op, kb) {
            (Op::Shr, Some(k)) if k > 0 && k < 32 && bits == 32 => {
                let (gr, _) = grouped(self, a, k as u32)?;
                let r = gr.over(k as u32);
                // The sum's terms over `2^k` agree with the value under `2^(64 - k)`: its 32 bits are the value.
                let u = self.sum(&r);
                let u = self.b.ins().band_imm(u, 0xffff_ffff);
                self.steps.insert(x, Steps { first: r.clone(), step: 0, exact: true, group: Some(r) });
                Some(self.splat(u, m))
            }
            (Op::And, Some(mask)) if mask > 0 && (mask + 1).is_power_of_two() && mask < u64::from(u32::MAX) => {
                let k = (mask + 1).trailing_zeros();
                let (_, step) = grouped(self, a, k)?;
                if bits != 32 {
                    return None;
                }
                let lane0 = self.lane0;
                let f = self.b.ins().imul_imm(lane0, step);
                let first = Lin::leaf(lane0, 0).times(step);
                self.steps.insert(x, Steps { first, step, exact: true, group: Some(Lin::konst(0)) });
                let s = self.splat(f, m);
                let c = lanes_of(self, &|j| (j as i64 * step) as u32);
                Some(s.iter().zip(&c).map(|(&s, &c)| self.b.ins().iadd(s, c)).collect())
            }
            (Op::Shl, None) if bits == 32 => {
                let (u, t) = counts(self, b, 32)?;
                if (self.w as i64 - 1) * t >= 32 {
                    return None;
                }
                // Lane `np + l`'s count is `u + npt + lt` (`n` lanes a register): register `p`'s shift by `u + npt`
                // (an immediate past the first), then a product by one constant, `2^(lt)`.
                let c = lane_of(self, &|l| 1u32 << (l as i64 * t));
                let u = self.b.ins().ireduce(I32, u);
                Some(self.shifted_parts(a, m, u, per64 * t, false, c))
            }
            (Op::Shl | Op::And, Some(kk)) if bits == 32 && (op == Op::Shl && kk < 32 || op == Op::And && kk == 1) => {
                if self.reloaded.contains(&(self.region, a)) {
                    return None;
                }
                let ai = *self.f.inst(a);
                if ai.op != O::Bin || ai.shape != Shape::Lanes || Op::of(u32::from(ai.sub)) != Op::Shr || M(ai.d) != m {
                    return None;
                }
                let top = if op == Op::Shl { kk as i64 } else { 31 };
                let (u, t) = counts(self, ai.b, top as u64 + 1)?;
                if (self.w as i64 - 1) * t > top {
                    return None;
                }
                // Lane `np + l`'s bit `u + npt + lt` to bit `top` (`n` lanes a register): register `p`'s shift right
                // by `u + npt` (an immediate past the first), then a product by one constant, `2^(top - lt)`.
                let c = lane_of(self, &|l| 1u32 << (top - l as i64 * t));
                let u = self.b.ins().ireduce(I32, u);
                let ys = self.shifted_parts(ai.a, m, u, per64 * t, true, c);
                Some(if op == Op::Shl {
                    let hi = self.b.ins().iconst(I32, i64::from(u32::MAX << top));
                    let hv = self.b.ins().splat(self.r.i32s(), hi);
                    ys.into_iter().map(|y| self.b.ins().band(y, hv)).collect()
                } else {
                    ys.into_iter().map(|y| self.b.ins().ushr_imm(y, 31)).collect()
                })
            }
            _ => None,
        }
    }

    /// Each register of 32-bit lanes `a` shifted (`right`, else left) by `u` (an `I32`) and `p * step` more for
    /// register `p` (an immediate), then times `c`: of a uniform `a` (or lanes all one splat of a scalar), its
    /// shifts scalar and each register one splat.
    fn shifted_parts(&mut self, a: V, m: M, u: Value, step: i64, right: bool, c: Value) -> Vec<Value> {
        let (n, _) = self.r.parts(m);
        let scalar = match self.vals[a as usize].clone() {
            Rp::U(x) => Some(x),
            Rp::L(p) if p.iter().all(|&v| v == p[0]) => self.splat_of(p[0]),
            _ => None,
        };
        if let Some(x) = scalar {
            let x = if self.b.func.dfg.value_type(x) == I32 { x } else { self.b.ins().ireduce(I32, x) };
            let y0 = if right { self.b.ins().ushr(x, u) } else { self.b.ins().ishl(x, u) };
            return (0..n as i64)
                .map(|p| {
                    let y = match (p, right) {
                        (0, _) => y0,
                        (_, true) => self.b.ins().ushr_imm(y0, p * step),
                        (_, false) => self.b.ins().ishl_imm(y0, p * step),
                    };
                    let v = self.b.ins().splat(self.r.i32s(), y);
                    self.b.ins().imul(v, c)
                })
                .collect();
        }
        let pa = self.lanes(a, m);
        pa.iter()
            .enumerate()
            .map(|(p, &v)| {
                let y = if right { self.b.ins().ushr(v, u) } else { self.b.ins().ishl(v, u) };
                let y = match (p, right) {
                    (0, _) => y,
                    (_, true) => self.b.ins().ushr_imm(y, p as i64 * step),
                    (_, false) => self.b.ins().ishl_imm(y, p as i64 * step),
                };
                self.b.ins().imul(y, c)
            })
            .collect()
    }

    /// The scalar a Cranelift vector `v` is a `splat` of, if it is one.
    fn splat_of(&self, v: Value) -> Option<Value> {
        let dfg = &self.b.func.dfg;
        let ir::ValueDef::Result(inst, _) = dfg.value_def(v) else { return None };
        match dfg.insts[inst] {
            ir::InstructionData::Unary { opcode: ir::Opcode::Splat, arg } => Some(arg),
            _ => None,
        }
    }

    /// The constant Cranelift value `c` is (an `iconst`, through extensions), if it is one.
    fn known(&self, c: Value) -> Option<i64> {
        let dfg = &self.b.func.dfg;
        let ir::ValueDef::Result(inst, _) = dfg.value_def(c) else { return None };
        match dfg.insts[inst] {
            ir::InstructionData::UnaryImm { opcode: ir::Opcode::Iconst, imm } => Some(imm.bits()),
            ir::InstructionData::Unary { opcode: ir::Opcode::Uextend | ir::Opcode::Sextend, arg } => self.known(arg),
            // A narrowing that keeps the constant.
            ir::InstructionData::Unary { opcode: ir::Opcode::Ireduce, arg } => {
                let k = self.known(arg)?;
                (k >= 0 && (k as u64) >> (dfg.value_type(c).bits() - 1) == 0).then_some(k)
            }
            ir::InstructionData::IntCompareImm { opcode: ir::Opcode::IcmpImm, cond, arg, imm } => {
                let k = self.known(arg)?;
                use ir::condcodes::IntCC::*;
                match cond {
                    Equal => Some(i64::from(k == imm.bits())),
                    NotEqual => Some(i64::from(k != imm.bits())),
                    _ => None,
                }
            }
            // A test of two constants (both at least 0, where its signed and unsigned answers agree).
            ir::InstructionData::IntCompare { opcode: ir::Opcode::Icmp, cond, args } => {
                let (a, b) = (self.known(args[0])?, self.known(args[1])?);
                if a < 0 || b < 0 {
                    return None;
                }
                use ir::condcodes::IntCC::*;
                Some(i64::from(match cond {
                    Equal => a == b,
                    NotEqual => a != b,
                    SignedLessThan | UnsignedLessThan => a < b,
                    SignedLessThanOrEqual | UnsignedLessThanOrEqual => a <= b,
                    SignedGreaterThan | UnsignedGreaterThan => a > b,
                    SignedGreaterThanOrEqual | UnsignedGreaterThanOrEqual => a >= b,
                }))
            }
            _ => None,
        }
    }

    /// The integer constant `x` is, through uniform integer casts that keep it.
    fn konst(&self, x: V) -> Option<u64> {
        let i = self.f.inst(x);
        match i.op {
            O::Const => Some(crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32)),
            O::Cast if i.shape == Shape::Uniform && !i.m.float() && !M(i.b).float() => {
                let k = self.konst(i.a)?;
                (crate::ops::norm(i.m, k) == k).then_some(k)
            }
            _ => None,
        }
    }

    /// Lanes of `m` (an integer of 4 or 8 bytes) whose lane `j` is `first + j` (`first` an `I64`).
    fn iota(&mut self, first: Value, m: M) -> Vec<Value> {
        let w = self.w;
        if w == 1 {
            return vec![if wide(m) { first } else { self.b.ins().ireduce(I32, first) }];
        }
        let (n, t) = self.r.parts(m);
        let f = if wide(m) { first } else { self.b.ins().ireduce(I32, first) };
        let s = self.b.ins().splat(t, f);
        (0..n as u32)
            .map(|p| {
                let per = self.r.per();
                let o = if wide(m) {
                    vconst64(&mut self.b, &(0..per / 2).map(|j| u64::from(per / 2 * p + j)).collect::<Vec<_>>())
                } else {
                    vconst32(&mut self.b, &(0..per).map(|j| per * p + j).collect::<Vec<_>>())
                };
                self.b.ins().iadd(s, o)
            })
            .collect()
    }

    /// Lanes of 4 or 8 bytes in memory from `at` on, lane `j` at `at + j * bytes`, read as whole registers (a width
    /// under a register's lanes: lane by lane, so nothing past the chunk's is read).
    fn load_contiguous(&mut self, m: M, at: Value) -> Vec<Value> {
        let w = self.w;
        let (n, t) = self.r.parts(m);
        let per = self.r.lanes_of(m);
        if w < per {
            let xs: Vec<Value> = (0..w)
                .map(|j| {
                    let u = self.load_u(m, at, (j * m.bytes()) as i32);
                    self.lane_scalar(u, m)
                })
                .collect();
            return if w == 1 { xs } else { self.assemble(m, &xs) };
        }
        (0..n).map(|p| self.b.ins().load(t, mf(), at, self.r.bytes() * p as i32)).collect()
    }

    /// Lanes of 1 or 2 bytes (`m`) at `addr`'s steps, `st` bytes apart (a register's lanes within 16 bytes), every lane's read, at 2 lanes
    /// or more: the bytes of the loads of its block a few bytes from it (another byte of each lane's record,
    /// `byte_group`) are one span, read in windows (`ByteGroup`) so nothing past the lanes' is read. Each 4 lanes'
    /// bytes are a `swizzle` (AArch64's `tbl`) of their window into their 32-bit lanes, the others 0; or, where
    /// they are the window's 4 next bytes or 16-bit lanes, its widening (no pattern).
    fn load_bytes(&mut self, m: M, addr: V) -> Option<Vec<Value>> {
        let w = self.w;
        let eb = i64::from(m.bytes());
        if !matches!(eb, 1 | 2) || m.float() || m.is_agg() || m == M::B || w < 2 {
            return None;
        }
        let x = self.cur_inst;
        let (g, d) = match self.bmember.get(&x) {
            Some(&gd) => gd,
            None => {
                let st = self.steps.get(&addr)?.clone();
                let s = st.step;
                // A register's lanes' bytes (4, or the chunk's fewer) within one 16-byte window, which their swizzle
                // reads: lanes further apart are a gather's (a byte past the window would read as 0).
                if s < eb || (i64::from(w.min(4)) - 1) * s + eb > 16 {
                    return None;
                }
                let mut group = vec![(x, 0i64)];
                group.extend(self.byte_group(x));
                let span = (i64::from(w) - 1) * s + eb;
                let lo = group.iter().map(|g| g.1).min().unwrap_or(0);
                let hi = group.iter().map(|g| g.1).max().unwrap_or(0) + span;
                let at = self.sum(&st.first);
                let gi = self.bgroups.len();
                self.bgroups.push(ByteGroup { at, step: s, lo, hi, windows: Vec::new(), wide: HashMap::new() });
                for &(y, d) in &group {
                    self.bmember.insert(y, (gi, d));
                }
                (gi, 0)
            }
        };
        let (s, lo_u, hi_u, at) = { let g = &self.bgroups[g]; (g.step, g.lo, g.hi, g.at) };
        let little = MemFlags::new().with_endianness(ir::Endianness::Little);
        // In 128-bit registers (4 lanes each), paired at the end where they are 256 bits.
        let (n, _) = self.r.narrow().parts(m);
        let mut out = Vec::with_capacity(n);
        let mut src = Vec::with_capacity(n);
        for p in 0..n as i64 {
            let (lo, hi) = (d + 4 * p * s, d + (4 * p + 3) * s + eb);
            // The window: the one loaded that holds the 4 lanes' bytes, else one from the span's 16-byte step under
            // `lo` (or `lo`, where that one ends before `hi`), within the span.
            let (v, place): (Value, Box<dyn Fn(i64) -> i64>) = if hi_u - lo_u >= 16 {
                // The window of these 4 lanes' bytes of every load of the group, where they fit in one: so an `or` of
                // the loads is one swizzle of it (`or_bytes`).
                let last = hi_u - ((i64::from(w) - 1) * s + eb);
                let (ul, uh) = (lo_u + 4 * p * s, last + (4 * p + 3) * s + eb);
                let (lo, hi) = if uh - ul <= 16 { (ul, uh) } else { (lo, hi) };
                let o = match self.bgroups[g].windows.iter().find(|w| w.0 <= lo && hi <= w.0 + 16) {
                    Some(&(o, _)) => o,
                    None => {
                        let mut o = lo_u + (lo - lo_u) / 16 * 16;
                        if hi > o + 16 {
                            o = lo;
                        }
                        o.min(hi_u - 16)
                    }
                };
                let v = match self.bgroups[g].windows.iter().find(|w| w.0 == o) {
                    Some(&(_, v)) => v,
                    None => {
                        let v = self.b.ins().load(I8X16, mf(), at, o as i32);
                        self.bgroups[g].windows.push((o, v));
                        v
                    }
                };
                (v, Box::new(move |b| b - o))
            } else {
                // Loaded to the vector registers (a float's load), but for 2 bytes.
                let (h, ty, vt) = match hi_u - lo_u {
                    8.. => (8, F64, F64X2),
                    4.. => (4, F32, F32X4),
                    _ => (2, I16, I16X8),
                };
                let a1 = hi_u - h;
                let v = match self.bgroups[g].windows.first() {
                    Some(&(_, v)) => v,
                    None => {
                        let x0 = self.b.ins().load(ty, mf(), at, lo_u as i32);
                        let mut v = self.b.ins().scalar_to_vector(vt, x0);
                        if a1 > lo_u {
                            let x1 = self.b.ins().load(ty, mf(), at, a1 as i32);
                            v = self.b.ins().insertlane(v, x1, 1);
                        }
                        let v = self.b.ins().bitcast(I8X16, little, v);
                        self.bgroups[g].windows.push((lo_u, v));
                        v
                    }
                };
                (v, Box::new(move |b| if b < lo_u + h { b - lo_u } else { b - a1 + h }))
            };
            let mut idx = [0xffu8; 16];
            for i in 0..4i64 {
                for c in 0..eb {
                    idx[(4 * i + c) as usize] = place(lo + i * s + c) as u8;
                }
            }
            // The 4 lanes the window's bytes (or 16-bit lanes) from a multiple of 4 of them: its widening, in a window
            // of 16 (one instruction more than a swizzle, where the swizzle's pattern would take a register).
            let first = place(lo);
            let widens = w >= 4 && hi_u - lo_u >= 16 && s == eb && first % (4 * eb) == 0;
            let r = if widens {
                let signed = m.signed();
                let h16 = if eb == 1 {
                    let high = first >= 8;
                    let key = (v, high);
                    match self.bgroups[g].wide.get(&key) {
                        Some(&h) => h,
                        None => {
                            let h = match (high, signed) {
                                (false, false) => self.b.ins().uwiden_low(v),
                                (true, false) => self.b.ins().uwiden_high(v),
                                (false, true) => self.b.ins().swiden_low(v),
                                (true, true) => self.b.ins().swiden_high(v),
                            };
                            self.bgroups[g].wide.insert(key, h);
                            h
                        }
                    }
                } else {
                    self.b.ins().bitcast(I16X8, little, v)
                };
                let high = if eb == 1 { first % 8 != 0 } else { first >= 8 };
                match (high, signed) {
                    (false, false) => self.b.ins().uwiden_low(h16),
                    (true, false) => self.b.ins().uwiden_high(h16),
                    (false, true) => self.b.ins().swiden_low(h16),
                    (true, true) => self.b.ins().swiden_high(h16),
                }
            } else {
                let ic = self.b.func.dfg.constants.insert(ConstantData::from(idx.to_vec()));
                let iv = self.b.ins().vconst(I8X16, ic);
                let r = self.b.ins().swizzle(v, iv);
                let r = self.b.ins().bitcast(I32X4, little, r);
                if m.signed() {
                    let k = 32 - 8 * eb;
                    let r = self.b.ins().ishl_imm(r, k);
                    self.b.ins().sshr_imm(r, k)
                } else {
                    r
                }
            };
            out.push(r);
            src.push((v, idx));
        }
        if !m.signed() {
            self.byte_src.insert(x, (self.cur_block, src));
        }
        Some(self.widen_parts(&out))
    }

    /// An `or` (`x`, of 32-bit integer lanes) of a record's bytes, each an unsigned load of 1 or 2 bytes of this
    /// block's (`byte_src`), widened and shifted to its place by a multiple of 8: each register's one swizzle of its
    /// window, the bytes in their places, `or`ed with the tree's other terms. The tree: the `or`s under `x` no other
    /// value reads, so `x`'s is their only use (Cranelift drops their code and the bytes' own swizzles).
    fn or_bytes(&mut self, m: M, x: V) -> Option<Vec<Value>> {
        let f = self.f;
        let is_or = |v: V| {
            let i = f.inst(v);
            i.op == O::Bin && i.shape == Shape::Lanes && Op::of(u32::from(i.sub)) == Op::Or && M(i.d) == m
        };
        if m.float() || m.is_agg() || m.bits() != 32 || self.w < 4 {
            return None;
        }
        let mut terms = Vec::new();
        let mut todo = vec![f.inst(x).a, f.inst(x).b];
        while let Some(v) = todo.pop() {
            if is_or(v) && self.nuse[v as usize] == 1 && terms.len() + todo.len() < 16 {
                todo.extend([f.inst(v).a, f.inst(v).b]);
            } else {
                terms.push(v);
            }
        }
        // A term that is a placed load's bytes: the load, its bytes, the bytes it is shifted by.
        let placed = |g: &Self, v: V| -> Option<(V, usize, usize)> {
            let i = f.inst(v);
            let (c, k) = if i.op == O::Bin && i.shape == Shape::Lanes && Op::of(u32::from(i.sub)) == Op::Shl && M(i.d) == m {
                let k = g.konst(i.b)?;
                (k % 8 == 0 && k < 32).then_some((i.a, k as usize / 8))?
            } else {
                (v, 0)
            };
            let ic = f.inst(c);
            let from = M(ic.b);
            if ic.op != O::Cast || ic.shape != Shape::Lanes || ic.m != m || from.signed() || !matches!(from.bytes(), 1 | 2) || from.float() || from == M::B {
                return None;
            }
            let eb = from.bytes() as usize;
            let (b, _) = g.byte_src.get(&ic.a)?;
            (*b == g.cur_block && eb + k <= 4).then_some((ic.a, eb, k))
        };
        // The windows' 128-bit registers (`load_bytes`').
        let (n, _) = self.r.narrow().parts(m);
        // Each register's window and the bytes placed so far; the terms left.
        let mut merged: Vec<(ByteSrcs, Vec<V>)> = Vec::new();
        let mut rest = Vec::new();
        'term: for &t in &terms {
            if let Some((ld, eb, k)) = placed(self, t) {
                let src = self.byte_src[&ld].1.clone();
                if src.len() == n {
                    let place = |into: &mut [u8; 16], from: &[u8; 16]| -> bool {
                        for i in 0..4 {
                            for c in 0..eb {
                                let (to, b) = (4 * i + c + k, from[4 * i + c]);
                                if into[to] != 0xff {
                                    return false;
                                }
                                into[to] = b;
                            }
                        }
                        true
                    };
                    for (parts_of, of) in merged.iter_mut() {
                        if parts_of.iter().zip(&src).all(|(a, b)| a.0 == b.0) {
                            let mut next = parts_of.clone();
                            if next.iter_mut().zip(&src).all(|(a, b)| place(&mut a.1, &b.1)) {
                                *parts_of = next;
                                of.push(t);
                                continue 'term;
                            }
                        }
                    }
                    let mut first: Vec<(Value, [u8; 16])> = src.iter().map(|&(v, _)| (v, [0xffu8; 16])).collect();
                    if first.iter_mut().zip(&src).all(|(a, b)| place(&mut a.1, &b.1)) {
                        merged.push((first, vec![t]));
                        continue;
                    }
                }
            }
            rest.push(t);
        }
        // A term alone in its swizzle: its own lanes.
        for (_, of) in merged.iter().filter(|g| g.1.len() == 1) {
            rest.push(of[0]);
        }
        merged.retain(|g| g.1.len() >= 2);
        if merged.is_empty() {
            return None;
        }
        let little = MemFlags::new().with_endianness(ir::Endianness::Little);
        let mut acc: Option<Vec<Value>> = None;
        let mut or_in = |g: &mut Self, p: Vec<Value>| {
            acc = Some(match acc.take() {
                None => p,
                Some(a) => a.iter().zip(&p).map(|(&a, &b)| g.b.ins().bor(a, b)).collect(),
            });
        };
        for (parts_of, _) in merged {
            let p: Vec<Value> = parts_of
                .iter()
                .map(|(v, idx)| {
                    let ic = self.b.func.dfg.constants.insert(ConstantData::from(idx.to_vec()));
                    let iv = self.b.ins().vconst(I8X16, ic);
                    let r = self.b.ins().swizzle(*v, iv);
                    self.b.ins().bitcast(I32X4, little, r)
                })
                .collect();
            let p = self.widen_parts(&p);
            or_in(self, p);
        }
        for t in rest {
            let p = self.lanes(t, m);
            or_in(self, p);
        }
        acc
    }

    /// The address of lane 0 when `addr`'s lanes are `bytes` apart: its steps'.
    fn consecutive(&mut self, addr: V, bytes: u32) -> Option<Value> {
        let st = self.steps.get(&addr)?.clone();
        (st.step == i64::from(bytes) && (bytes == 4 || bytes == 8)).then(|| self.sum(&st.first))
    }

    /// The address of lane 0 and the bytes from each lane's address to the next's when `addr`'s lanes are evenly
    /// apart (its steps', a stride a 32-bit offset reaches at every lane): each lane's place a constant past lane 0's,
    /// as the AOT's Rust reads and writes a strided row (no lane's index out of its vector).
    fn strided(&mut self, addr: V) -> Option<(Value, i64)> {
        let st = self.steps.get(&addr)?.clone();
        let far = st.step.checked_mul(i64::from(self.w))?;
        (self.w > 1 && st.step != 0 && i32::try_from(far).is_ok()).then(|| (self.sum(&st.first), st.step))
    }

    fn bin_lanes(&mut self, op: Op, m: M, a: V, x: V, mask: V) -> (Vec<Value>, Option<Vec<Value>>) {
        if self.sme {
            let za = self.lanes(a, m)[0];
            if op.compares() {
                let zb = self.lanes(x, m)[0];
                let k = self.cmp_lanes(op, m, &[za], &[zb]);
                return (self.bools_of(&k), Some(k));
            }
            if matches!(op, Op::Shl | Op::Shr) {
                let zb = if let Rp::U(c) = self.vals[x as usize] {
                    let c32 = self.b.ins().ireduce(I32, c);
                    let c32 = if self.konst(x).is_some_and(|k| k < 32) { c32 } else { self.b.ins().band_imm(c32, 31) };
                    self.b.ins().sme_dup_z32(c32)
                } else {
                    let raw = self.lanes(x, m)[0];
                    let k31 = self.b.ins().iconst(I32, 31);
                    let m31 = self.b.ins().sme_dup_z32(k31);
                    self.b.ins().sme_and_z(raw, m31)
                };
                let sub: u8 = match (op, m.signed()) {
                    (Op::Shl, _) => 6,
                    (_, false) => 7,
                    (_, true) => 8,
                };
                return (vec![self.b.ins().sme_bin_m_z32(za, zb, sub)], None);
            }
            let zb = self.lanes(x, m)[0];
            let r = match (m, op) {
                (M::F32, Op::Add) => self.b.ins().sme_fadd_z32(za, zb),
                (M::F32, Op::Sub) => self.b.ins().sme_fsub_z32(za, zb),
                (M::F32, Op::Mul) => self.b.ins().sme_fmul_z32(za, zb),
                (_, Op::Add) => self.b.ins().sme_add_z32(za, zb),
                (_, Op::Sub) => self.b.ins().sme_sub_z32(za, zb),
                (_, Op::Mul) => self.b.ins().sme_mul_z32(za, zb),
                (_, Op::And) => self.b.ins().sme_and_z(za, zb),
                (_, Op::Or) => self.b.ins().sme_orr_z(za, zb),
                (_, Op::Xor) => self.b.ins().sme_eor_z(za, zb),
                _ => unreachable!("sme_streaming_eligible filtered ({m:?}, {op:?})"),
            };
            return (vec![r], None);
        }
        let pa = self.lanes(a, m);
        if matches!(op, Op::Div | Op::Rem) && !m.float() {
            return (self.div_lanes(op, m, pa, x, mask), None);
        }
        if op.compares() {
            let px = self.lanes(x, m);
            let k = self.cmp_lanes(op, m, &pa, &px);
            return (self.bools_of(&k), Some(k));
        }
        // A shift by a uniform count: the vector's.
        if matches!(op, Op::Shl | Op::Shr) && !m.float() && let Rp::U(c) = self.vals[x as usize] {
            let bits = i64::from(m.bits().max(1));
            let s = self.b.ins().band_imm(c, bits - 1);
            let s = if wide(m) { s } else { self.b.ins().ireduce(I32, s) };
            let r: Vec<Value> = pa
                .iter()
                .map(|&p| match (op, m.signed()) {
                    (Op::Shl, _) => self.b.ins().ishl(p, s),
                    (_, true) => self.b.ins().sshr(p, s),
                    _ => self.b.ins().ushr(p, s),
                })
                .collect();
            let r = if wide(m) { r } else { r.into_iter().map(|v| self.norm32(m, v)).collect() };
            return (r, None);
        }
        // A product by a constant power of two (an index scaled to its element's bytes): a shift. AArch64 has no
        // 64-bit lanes' multiply, so Cranelift's is nine instructions.
        if op == Op::Mul && !m.float() {
            let ci = *self.f.inst(x);
            let k = (ci.op == O::Const).then(|| u64::from(ci.a) | u64::from(ci.b) << 32);
            if let Some(k) = k.filter(|k| k.is_power_of_two()) {
                let sh = k.trailing_zeros();
                let r: Vec<Value> = pa.iter().map(|&p| self.b.ins().ishl_imm(p, i64::from(sh))).collect();
                let r = if wide(m) { r } else { r.into_iter().map(|v| self.norm32(m, v)).collect() };
                return (r, None);
            }
        }
        let native = match op {
            Op::Add | Op::Sub | Op::Mul | Op::And | Op::Or | Op::Xor => true,
            Op::Div => m.float(),
            _ => false,
        };
        if native {
            let px = self.lanes(x, m);
            let r: Vec<Value> = pa
                .iter()
                .zip(&px)
                .map(|(&p, &q)| match (op, m.float()) {
                    (Op::Add, true) => self.b.ins().fadd(p, q),
                    (Op::Sub, true) => self.b.ins().fsub(p, q),
                    (Op::Mul, true) => self.b.ins().fmul(p, q),
                    (Op::Div, true) => self.b.ins().fdiv(p, q),
                    (Op::Add, _) => self.b.ins().iadd(p, q),
                    (Op::Sub, _) => self.b.ins().isub(p, q),
                    (Op::Mul, _) => self.b.ins().imul(p, q),
                    (Op::And, _) => self.b.ins().band(p, q),
                    (Op::Or, _) => self.b.ins().bor(p, q),
                    _ => self.b.ins().bxor(p, q),
                })
                .collect();
            let r = if wide(m) || m.float() { r } else { r.into_iter().map(|v| self.norm32(m, v)).collect() };
            return (r, None);
        }
        let px = self.lanes(x, m);
        // At one lane, a shift of a 32- or 64-bit lane (a scalar of its bits) by its count: Cranelift's, which takes
        // the count modulo the bits as the kernel's language does.
        if self.w == 1 && matches!(op, Op::Shl | Op::Shr) && !m.float() && matches!(m.bits(), 32 | 64) {
            let r = match (op, m.signed()) {
                (Op::Shl, _) => self.b.ins().ishl(pa[0], px[0]),
                (_, true) => self.b.ins().sshr(pa[0], px[0]),
                _ => self.b.ins().ushr(pa[0], px[0]),
            };
            return (vec![r], None);
        }
        // A shift by each lane's own count: the vector's shift of each lane by its count's lane (decision 0757), the
        // count masked to the value's bits as the kernel's language does.
        if matches!(op, Op::Shl | Op::Shr) && !m.float() && !m.is_agg() && lane_shifts(m, op) {
            let (_, t) = self.r.parts(m);
            let k = self.b.ins().iconst(t.lane_type(), i64::from(m.bits().max(1) - 1));
            let k = self.b.ins().splat(t, k);
            let r: Vec<Value> = pa
                .iter()
                .zip(&px)
                .map(|(&p, &q)| {
                    let q = self.b.ins().band(q, k);
                    match (op, m.signed()) {
                        (Op::Shl, _) => self.b.ins().ishl_lanes(p, q),
                        (_, true) => self.b.ins().sshr_lanes(p, q),
                        _ => self.b.ins().ushr_lanes(p, q),
                    }
                })
                .collect();
            let r = if wide(m) { r } else { r.into_iter().map(|v| self.norm32(m, v)).collect() };
            return (r, None);
        }
        let r = self.per_lane(&[(pa, m), (px, m)], m, &mut |g, xs| g.u_bin(op, m, xs[0], xs[1]));
        (r, None)
    }

    /// An integer division's lanes (`pa` by `x`): the kernel failed if a lane of `mask` divides by 0, each lane's
    /// quotient or remainder the uniform code's, a lane that does not run dividing by 1.
    fn div_lanes(&mut self, op: Op, m: M, pa: Vec<Value>, x: V, mask: V) -> Vec<Value> {
        let what = if op == Op::Div { FAIL_DIV } else { FAIL_REM };
        let km = self.mask(mask);
        let any = self.any(&km);
        if let Rp::U(d) = self.vals[x as usize] {
            // One divisor: one check, none for a constant not 0.
            let i = *self.f.inst(x);
            let k = (i.op == O::Const).then(|| u64::from(i.a) | u64::from(i.b) << 32);
            if k.is_none_or(|k| m.bits() < 64 && k & ((1 << m.bits()) - 1) == 0 || k == 0) {
                let z = self.b.ins().icmp_imm(IntCC::Equal, d, 0);
                let z = self.b.ins().uextend(I64, z);
                let bad = self.b.ins().band(z, any);
                self.fail_if(bad, what);
            }
            // A constant power of two: a mask or a shift of the lanes, unsigned.
            if let Some(k) = k.filter(|&k| k.is_power_of_two() && !m.signed() && !wide(m) && !m.float() && self.w > 1) {
                let r: Vec<Value> = pa
                    .iter()
                    .map(|&p| {
                        if op == Op::Rem {
                            let c = self.b.ins().iconst(I32, (k - 1) as i64);
                            let c = self.b.ins().splat(self.r.i32s(), c);
                            self.b.ins().band(p, c)
                        } else {
                            let c = self.b.ins().iconst(I32, i64::from(k.trailing_zeros()));
                            self.b.ins().ushr(p, c)
                        }
                    })
                    .collect();
                return r;
            }
            let one = self.b.ins().iconst(I64, 1);
            let zc = self.b.ins().icmp_imm(IntCC::Equal, d, 0);
            let safe = self.b.ins().select(zc, one, d);
            if self.vec_div(m) {
                let q = self.splat(safe, m);
                return self.div_f64(op, m, &pa, &q);
            }
            let r = self.per_lane(&[(pa, m)], m, &mut |g, xs| g.u_div(op, m, xs[0], safe, false));
            return r;
        }
        let px = self.lanes(x, m);
        let z = self.zero_lanes(m);
        let eq = self.cmp_lanes(Op::Eq, m, &px, &z);
        let bad: Vec<Value> = eq.iter().zip(&km).map(|(&e, &k)| self.b.ins().band(e, k)).collect();
        let anybad = self.any(&bad);
        self.fail_if(anybad, what);
        let one = self.b.ins().iconst(I64, 1);
        let ones = self.splat(one, m);
        let px = self.select_lanes(mask, m, px, ones);
        if self.vec_div(m) {
            return self.div_f64(op, m, &pa, &px);
        }
        self.per_lane(&[(pa, m), (px, m)], m, &mut |g, xs| g.u_div(op, m, xs[0], xs[1], false))
    }

    /// Whether lanes of `m` divide as vectors (`div_f64`): integers of 32 bits or fewer, on AArch64 (whose vector
    /// conversions of 64-bit lanes Cranelift has), at a width of two lanes or more.
    fn vec_div(&self, m: M) -> bool {
        cfg!(target_arch = "aarch64") && self.w > 1 && !wide(m) && !m.float() && !m.is_agg()
    }

    /// Lanes `pa` divided by `px` (no lane by 0), integers of 32 bits or fewer: each pair of lanes as 64-bit floats,
    /// whose quotient, truncated, is the integer's (an operand below 2^32 is exact, and the quotient's rounding error
    /// below 2^-21 / divisor, less than its distance to the next integer); the remainder `a - q * x`. The quotient's
    /// low 32 bits wrap as the integer's (`i32::MIN / -1`).
    fn div_f64(&mut self, op: Op, m: M, pa: &[Value], px: &[Value]) -> Vec<Value> {
        let signed = m.signed();
        let mut out = Vec::new();
        for (&a, &x) in pa.iter().zip(px) {
            let mut q64 = Vec::new();
            for high in [false, true] {
                let widen = |b: &mut FunctionBuilder, v: Value| match (signed, high) {
                    (true, false) => b.ins().swiden_low(v),
                    (true, true) => b.ins().swiden_high(v),
                    (false, false) => b.ins().uwiden_low(v),
                    (false, true) => b.ins().uwiden_high(v),
                };
                let fa = widen(&mut self.b, a);
                let fa = self.b.ins().fcvt_from_sint(F64X2, fa);
                let fx = widen(&mut self.b, x);
                let fx = self.b.ins().fcvt_from_sint(F64X2, fx);
                let fq = self.b.ins().fdiv(fa, fx);
                q64.push(self.b.ins().fcvt_to_sint_sat(I64X2, fq));
            }
            let imm = self.b.func.dfg.immediates.push(ConstantData::from(vec![0u8, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27]));
            let lo = self.b.ins().bitcast(I8X16, le(), q64[0]);
            let hi = self.b.ins().bitcast(I8X16, le(), q64[1]);
            let q = self.b.ins().shuffle(lo, hi, imm);
            let q = self.b.ins().bitcast(I32X4, le(), q);
            let r = if op == Op::Div {
                q
            } else {
                let p = self.b.ins().imul(q, x);
                self.b.ins().isub(a, p)
            };
            out.push(self.norm32(m, r));
        }
        out
    }

    fn cast_lanes(&mut self, from: M, to: M, a: V) -> Vec<Value> {
        let p = self.lanes(a, from);
        if from == to {
            return p;
        }
        let int = !from.float() && !to.float();
        let w = self.w;
        if int && to != M::B {
            match (wide(from), wide(to)) {
                (false, false) => return p.into_iter().map(|v| self.norm32(to, v)).collect(),
                (true, true) => return p,
                (false, true) => {
                    if w == 1 {
                        return vec![if from.signed() { self.b.ins().sextend(I64, p[0]) } else { self.b.ins().uextend(I64, p[0]) }];
                    }
                    let (n, _) = self.r.parts(to);
                    return (0..n)
                        .map(|j| {
                            let s = p[j / 2];
                            match (j % 2 == 0, from.signed()) {
                                (true, true) => self.b.ins().swiden_low(s),
                                (true, false) => self.b.ins().uwiden_low(s),
                                (false, true) => self.b.ins().swiden_high(s),
                                (false, false) => self.b.ins().uwiden_high(s),
                            }
                        })
                        .collect();
                }
                (true, false) => {
                    let t = self.low_halves(&p);
                    return t.into_iter().map(|v| self.norm32(to, v)).collect();
                }
            }
        }
        if to == M::B && !from.float() {
            // Where it is not 0: known already (a compare's mask, carried by its casts), or made.
            if let Some(k) = self.raw.get(&a).cloned() {
                return self.bools_of(&k);
            }
            let z = self.zero_lanes(from);
            let k = self.cmp_lanes(Op::Ne, from, &p, &z);
            self.raw.insert(a, k.clone());
            return self.bools_of(&k);
        }
        self.per_lane(&[(p, from)], to, &mut |g, xs| g.u_cast(from, to, xs[0]))
    }

    /// Lanes `a` in mask `k`'s lanes, `x` elsewhere.
    fn select_lanes(&mut self, k: V, m: M, a: Vec<Value>, x: Vec<Value>) -> Vec<Value> {
        if self.all(k) {
            return a;
        }
        if self.sme {
            let mk = self.mask(k);
            return vec![self.b.ins().sme_sel_z32(mk[0], a[0], x[0])];
        }
        let mk = self.mask_for(k, m);
        let w1 = self.w == 1;
        a.iter()
            .zip(&x)
            .zip(&mk)
            .map(|((&p, &q), &c)| {
                if w1 {
                    let t = self.b.ins().icmp_imm(IntCC::NotEqual, c, 0);
                    self.b.ins().select(t, p, q)
                } else if m.float() {
                    let t = self.b.func.dfg.value_type(p);
                    let c = self.b.ins().bitcast(t, le(), c);
                    self.b.ins().bitselect(c, p, q)
                } else {
                    self.b.ins().bitselect(c, p, q)
                }
            })
            .collect()
    }

    /// The lanes value `x`'s lane at dynamic index `idx` (an `I32`), as a uniform value.
    fn lane_at(&mut self, x: &[Value], m: M, idx: Value) -> Value {
        if self.w == 1 {
            return self.uniform_of(x[0], m);
        }
        for (k, &p) in x.iter().enumerate() {
            let sl = self.slot();
            self.b.ins().stack_store(p, sl, self.r.bytes() * k as i32);
        }
        let sl = self.slot();
        let base = self.b.ins().stack_addr(I64, sl, 0);
        let size = if wide(m) { 8 } else { 4 };
        let i = self.b.ins().uextend(I64, idx);
        let off = self.b.ins().imul_imm(i, size);
        let at = self.b.ins().iadd(base, off);
        let (_, t) = Regs::ONE.parts(m);
        let s = self.b.ins().load(t, mf(), at, 0);
        self.uniform_of(s, m)
    }

    // Memory.

    /// The value of `m` at uniform address `a`, uniform.
    fn load_u(&mut self, m: M, a: Value, off: i32) -> Value {
        let b = &mut self.b;
        match m {
            M::B => {
                let x = b.ins().uload8(I64, mf(), a, off);
                norm_u(b, M::B, x)
            }
            M::I8 => b.ins().sload8(I64, mf(), a, off),
            M::U8 => b.ins().uload8(I64, mf(), a, off),
            M::I16 => b.ins().sload16(I64, mf(), a, off),
            M::U16 => b.ins().uload16(I64, mf(), a, off),
            M::I32 => b.ins().sload32(mf(), a, off),
            M::U32 => b.ins().uload32(mf(), a, off),
            M::F32 if self.sme => {
                // Avoid scalar `ldr s` inside SME2 streaming mode (~120 ns stall on Apple M4/M5):
                // load 32-bit bits into a GPR and pure-bitcast so `splat` can unwrap `bits` and DCE the bitcast.
                let bits = b.ins().load(I32, mf(), a, off);
                b.ins().bitcast(F32, le(), bits)
            }
            M::F32 => b.ins().load(F32, mf(), a, off),
            M::F64 => b.ins().load(F64, mf(), a, off),
            _ => b.ins().load(I64, mf(), a, off),
        }
    }

    fn store_u(&mut self, m: M, a: Value, x: Value, off: i32) {
        let b = &mut self.b;
        match m.bytes() {
            1 => {
                b.ins().istore8(mf(), x, a, off);
            }
            2 => {
                b.ins().istore16(mf(), x, a, off);
            }
            4 if m == M::F32 => {
                b.ins().store(mf(), x, a, off);
            }
            4 => {
                b.ins().istore32(mf(), x, a, off);
            }
            _ => {
                b.ins().store(mf(), x, a, off);
            }
        }
    }

    /// The first lane's address of a frame variable (`FrameAddr`'s `base`, `stride`) in this chunk.
    fn frame_start(&mut self, base: u32, stride: u32) -> Value {
        let o = self.b.ins().imul_imm(self.lane0, i64::from(stride));
        let a = self.b.ins().iadd(self.fp, o);
        self.b.ins().iadd_imm(a, i64::from(base))
    }

    fn load_lanes(&mut self, m: M, addr: V, mask: V) -> Vec<Value> {
        if self.sme {
            let Some(at) = self.consecutive(addr, 4) else {
                self.err = Some(Error(SME_FALLBACK.into()));
                let z = self.b.ins().iconst(I32, 0);
                return vec![self.b.ins().sme_dup_z32(z)];
            };
            if mask == NONE || self.all(mask) {
                return vec![self.b.ins().sme_ld1w(at)];
            }
            let km = self.mask(mask);
            return vec![self.b.ins().sme_ld1w_m(at, km[0])];
        }
        let w = self.w;
        if let Some(&(base, stride)) = self.frame_of.get(&addr) {
            if stride == m.bytes() {
                let at = self.frame_start(base, stride);
                let (n, t) = self.r.parts(m);
                if w == 1 {
                    let u = self.load_u(m, at, 0);
                    return vec![self.lane_scalar(u, m)];
                }
                return (0..n)
                    .map(|p| match m.bytes() {
                        4 | 8 => self.b.ins().load(t, mf(), at, self.r.bytes() * p as i32),
                        2 if self.r.bits == 512 => {
                            let h = self.b.ins().load(I16X16, mf(), at, 32 * p as i32);
                            self.widen_low(h, m.signed())
                        }
                        2 if self.r.bits == 256 => {
                            let h = self.b.ins().load(I16X8, mf(), at, 16 * p as i32);
                            self.widen_low(h, m.signed())
                        }
                        2 => {
                            if m.signed() { self.b.ins().sload16x4(mf(), at, 8 * p as i32) } else { self.b.ins().uload16x4(mf(), at, 8 * p as i32) }
                        }
                        _ if self.r.bits == 512 => {
                            let h = self.b.ins().load(I8X16, mf(), at, 16 * p as i32);
                            let mid = self.widen_low(h, m.signed());
                            let v = self.widen_low(mid, m.signed());
                            if m == M::B { self.norm32(M::B, v) } else { v }
                        }
                        _ if self.r.bits == 256 => {
                            let h = if m.signed() { self.b.ins().sload8x8(mf(), at, 8 * p as i32) } else { self.b.ins().uload8x8(mf(), at, 8 * p as i32) };
                            let v = self.widen_low(h, m.signed());
                            if m == M::B { self.norm32(M::B, v) } else { v }
                        }
                        _ => {
                            let h = if m.signed() { self.b.ins().sload8x8(mf(), at, 4 * p as i32) } else { self.b.ins().uload8x8(mf(), at, 4 * p as i32) };
                            let v = if m.signed() { self.b.ins().swiden_low(h) } else { self.b.ins().uwiden_low(h) };
                            if m == M::B { self.norm32(M::B, v) } else { v }
                        }
                    })
                    .collect();
            }
            // A field of each lane's variable: in the frame, every lane's readable.
            let at = self.frame_start(base, stride);
            let mut xs = Vec::new();
            for j in 0..w {
                let u = self.load_u(m, at, (j * stride) as i32);
                xs.push(self.lane_scalar(u, m));
            }
            return self.assemble(m, &xs);
        }
        // An indexed woven frame address (`FrameAddr + uniform_offset`, `a.iota == true`): every lane lies
        // consecutively in frame memory, unconditionally readable as direct vector load(s) with no mask branch.
        if w > 1
            && matches!(m.bytes(), 4 | 8)
            && m != M::B
            && !m.is_agg()
            && let Some(a) = self.based(addr)
            && a.iota
            && a.scale == u64::from(m.bytes())
        {
            return self.load_contiguous(m, a.base);
        }
        let k = self.mask(mask);
        let full = self.all(mask) || (self.w == 1 && mask == self.entry_v && self.kernel);
        if full {
            // One lane's address of steps: the lane's load, its constant the load's offset.
            if let Some((at, off)) = self.one_lane_at(addr) {
                let u = self.load_u(m, at, off);
                return vec![self.lane_scalar(u, m)];
            }
            if let Some(at) = self.consecutive(addr, m.bytes()) {
                return self.load_contiguous(m, at);
            }
            if let Some(r) = self.load_bytes(m, addr) {
                return r;
            }
            // Evenly apart: each lane's load a constant past lane 0's address.
            if let Some((at, step)) = self.strided(addr) {
                return self.gather(m, &mut |g, j| g.b.ins().iadd_imm(at, step * i64::from(j)));
            }
            // Every lane's address one: its value, in every lane.
            if let Some(st) = self.steps.get(&addr).filter(|st| st.step == 0).cloned() {
                let at = self.sum(&st.first);
                let u = self.load_u(m, at, 0);
                return self.splat(u, m);
            }
        }
        // Evenly apart where some lanes may not run (a bound's test): where every lane of the chunk runs, a
        // contiguous vector load (when `step == elem_bytes`) or constant-offset gather; else as below.
        let parts_full = w >= self.r.lanes_of(M::U32) && matches!(m.bytes(), 4 | 8) && m != M::B && !m.is_agg();
        if !full && !self.strided_off && parts_full && let Some((at, step)) = self.strided(addr) {
            let all = k[1..].iter().fold(k[0], |a, &x| self.b.ins().band(a, x));
            let all = self.b.ins().vall_true(all);
            let (yes, no, join) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
            let (n, t) = self.r.parts(m);
            let ps: Vec<Value> = (0..n).map(|_| self.b.append_block_param(join, t)).collect();
            self.b.ins().brif(all, yes, &[], no, &[]);
            self.b.switch_to_block(yes);
            self.splats.clear();
            self.masks64.clear();
            let r = if step == i64::from(m.bytes()) {
                self.load_contiguous(m, at)
            } else {
                self.gather(m, &mut |g, j| g.b.ins().iadd_imm(at, step * i64::from(j)))
            };
            let args: Vec<BlockArg> = r.iter().map(|&x| BlockArg::Value(x)).collect();
            self.b.ins().jump(join, &args);
            self.b.switch_to_block(no);
            self.splats.clear();
            self.masks64.clear();
            self.strided_off = true;
            let r = self.load_lanes(m, addr, mask);
            self.strided_off = false;
            let args: Vec<BlockArg> = r.iter().map(|&x| BlockArg::Value(x)).collect();
            self.b.ins().jump(join, &args);
            self.b.switch_to_block(join);
            self.splats.clear();
            self.masks64.clear();
            return ps;
        }
        if w > 1 && let Some(a) = self.based(addr) {
            // A uniform base and each lane's 32-bit index: a lane's load of base and the index, extended and
            // scaled (`ldr w, [x, w, uxtw #2]`), the index out of its vector; a lane that does not run reads an
            // active lane's place (none running: the scratch area's), computed in registers without stack spills.
            let (base, po, from) = (a.base, a.idx.clone(), a.from);
            let (base, po) = if full || a.iota {
                (base, po)
            } else if w >= 4 {
                let first = self.reduce_lanes(Builtin::SubGroupReduceMax, from, mask, po.clone());
                let first = self.b.ins().ireduce(I32, first);
                let any_v = k[1..].iter().fold(k[0], |acc, &x| self.b.ins().bor(acc, x));
                let any = self.b.ins().vany_true(any_v);
                let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
                let base = self.b.ins().select(any, base, scratch);
                let sp = self.b.ins().splat(self.r.i32s(), first);
                let po: Vec<Value> = po.iter().zip(&k).map(|(&o, &km)| self.b.ins().bitselect(km, o, sp)).collect();
                (base, po)
            } else {
                let bits = self.mask_bits(&k);
                let none = self.b.ins().icmp_imm(IntCC::Equal, bits, 0);
                let idx = self.b.ins().ctz(bits);
                let idx = self.b.ins().band_imm(idx, i64::from(w - 1));
                let first = self.lane_at(&po, from, idx);
                let first = self.b.ins().ireduce(I32, first);
                let zero = self.b.ins().iconst(I32, 0);
                let first = self.b.ins().select(none, zero, first);
                let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
                let base = self.b.ins().select(none, scratch, base);
                let sp = self.b.ins().splat(self.r.i32s(), first);
                let po: Vec<Value> = po.iter().zip(&k).map(|(&o, &km)| self.b.ins().bitselect(km, o, sp)).collect();
                (base, po)
            };
            // Pre-narrow 256-/512-bit index vectors to 128-bit parts once so `extractlane` doesn't split per lane.
            let idx128 = if !a.iota && self.r.bits > 128 { Some(self.narrow_parts(&po)) } else { None };
            let scale = a.scale;
            let iota = a.iota;
            let signed = from.signed();
            let mut at = |g: &mut Self, j: u32| {
                if iota {
                    return g.b.ins().iadd_imm(base, u64::from(j).wrapping_mul(scale) as i64);
                }
                let o = if let Some(ref p128) = idx128 {
                    g.b.ins().extractlane(p128[(j / 4) as usize], (j % 4) as u8)
                } else {
                    g.extract(&po, from, j)
                };
                let o = if signed { g.b.ins().sextend(I64, o) } else { g.b.ins().uextend(I64, o) };
                let o = g.times(o, scale);
                g.b.ins().iadd(base, o)
            };
            if self.gstat {
                let k = (!full).then(|| k.clone());
                self.gstat(m, if iota { "based-iota" } else { "based" }, k.as_deref(), &mut at);
            }
            return self.gather(m, &mut at);
        }
        let pa = self.lanes(addr, M::PTR);
        // Runtime uniform-address fast path for indirect pointer vectors (mirrors AOT's `all_eq_w`):
        // when all lanes hold the same pointer, issue one scalar load and splat instead of W gathers.
        if w >= 4 && !m.is_agg() {
            let pa128 = if self.r.bits > 128 { self.narrow_parts(&pa) } else { pa.clone() };
            if self.gstat {
                let k = (!full).then(|| k.clone());
                let lanes = pa128.clone();
                self.gstat(m, "ptrs", k.as_deref(), &mut |g, j| g.b.ins().extractlane(lanes[(j / 2) as usize], (j % 2) as u8));
            }
            let p0 = self.b.ins().extractlane(pa128[0], 0);
            let sp = self.b.ins().splat(self.r.i64s(), p0);
            let mut diff = self.b.ins().bxor(pa[0], sp);
            for &v in &pa[1..] {
                let d = self.b.ins().bxor(v, sp);
                diff = self.b.ins().bor(diff, d);
            }
            let any = self.b.ins().vany_true(diff);
            let eq = self.b.ins().icmp_imm(IntCC::Equal, any, 0);
            let (yes, no, join) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
            let (n, t) = self.r.parts(m);
            let ps: Vec<Value> = (0..n).map(|_| self.b.append_block_param(join, t)).collect();
            self.b.ins().brif(eq, yes, &[], no, &[]);
            self.b.switch_to_block(yes);
            self.splats.clear();
            self.masks64.clear();
            let p0_safe = if full { p0 } else { self.guarded(p0, mask) };
            let u = self.load_u(m, p0_safe, 0);
            let r = self.splat(u, m);
            let args: Vec<BlockArg> = r.iter().map(|&x| BlockArg::Value(x)).collect();
            self.b.ins().jump(join, &args);
            self.b.switch_to_block(no);
            self.splats.clear();
            self.masks64.clear();
            let pa_safe = if full {
                pa128
            } else {
                let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
                let ss = self.b.ins().splat(self.r.i64s(), scratch);
                let masked: Vec<Value> = pa
                    .iter()
                    .enumerate()
                    .map(|(p, &a)| {
                        let km = k[p / 2];
                        let wide_m = if p % 2 == 0 { self.b.ins().swiden_low(km) } else { self.b.ins().swiden_high(km) };
                        self.b.ins().bitselect(wide_m, a, ss)
                    })
                    .collect();
                if self.r.bits > 128 { self.narrow_parts(&masked) } else { masked }
            };
            let r = self.gather(m, &mut |g, j| g.b.ins().extractlane(pa_safe[(j / 2) as usize], (j % 2) as u8));
            let args: Vec<BlockArg> = r.iter().map(|&x| BlockArg::Value(x)).collect();
            self.b.ins().jump(join, &args);
            self.b.switch_to_block(join);
            self.splats.clear();
            self.masks64.clear();
            return ps;
        }
        let pa = if full || w == 1 {
            pa
        } else {
            // A lane that does not run reads the scratch area: the addresses selected as vectors, two lanes a part.
            let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
            let ss = self.b.ins().splat(self.r.i64s(), scratch);
            pa.iter()
                .enumerate()
                .map(|(p, &a)| {
                    let km = k[p / 2];
                    let wide_m = if p % 2 == 0 { self.b.ins().swiden_low(km) } else { self.b.ins().swiden_high(km) };
                    self.b.ins().bitselect(wide_m, a, ss)
                })
                .collect()
        };
        if w == 1 && !full {
            let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
            let on = self.mask_lane(&k, 0);
            let a = self.b.ins().select(on, pa[0], scratch);
            let u = self.load_u(m, a, 0);
            return vec![self.lane_scalar(u, m)];
        }
        self.gather(m, &mut |g, j| g.extract(&pa, M::PTR, j))
    }

    /// `a op b` of 64-bit lanes where one is `Rp::At` and the result one too: plus or minus a uniform value (the
    /// base's), times or shifted up by a constant (the base's and the scale's).
    fn at_bin(&mut self, op: Op, a: V, b: V) -> Option<At> {
        let (va, vb) = (self.vals[a as usize].clone(), self.vals[b as usize].clone());
        Some(match (op, va, vb) {
            (Op::Add, Rp::At(x), Rp::U(u)) | (Op::Add, Rp::U(u), Rp::At(x)) => At { base: self.b.ins().iadd(x.base, u), ..x },
            (Op::Sub, Rp::At(x), Rp::U(u)) => At { base: self.b.ins().isub(x.base, u), ..x },
            (Op::Mul, Rp::At(x), Rp::U(_)) | (Op::Mul, Rp::U(_), Rp::At(x)) => {
                let c = self.konst(if matches!(self.vals[a as usize], Rp::At(_)) { b } else { a })?;
                At { base: self.b.ins().imul_imm(x.base, c as i64), scale: x.scale.wrapping_mul(c), ..x }
            }
            (Op::Shl, Rp::At(x), Rp::U(_)) => {
                let c = self.konst(b).filter(|&c| c < 64)?;
                At { base: self.b.ins().ishl_imm(x.base, c as i64), scale: x.scale << c, ..x }
            }
            _ => return None,
        })
    }

    /// Lanes address `addr` as a uniform base plus each lane's 32-bit integer, extended and scaled (`Rp::At`).
    fn based(&self, addr: V) -> Option<At> {
        match &self.vals[addr as usize] {
            Rp::At(a) => Some(a.clone()),
            _ => None,
        }
    }

    /// The parts of `m` whose lane `j` is the value of `m` at the address `addr(j)` gives.
    /// On x86-64 (256-/512-bit or 128-bit), issues independent scalar loads per 128-bit sub-vector, packs 32-bit
    /// integer pairs into 64-bit GPRs (`vmovq` + `vpinsrq`, half the GPR->XMM transfers), and joins sub-vectors via
    /// `widen_parts` (avoiding `split_wide`'s per-lane `vlow`/`vhigh`/`vconcat` churn and serial `load_lane` chains).
    /// A development hook (`exec::gather_stats`): a gather's lanes' addresses (`addr`'s for lane `j`) and the lanes
    /// that run (`k`'s, else every lane) to `exec`'s count of its site (`path` the way `load_lanes` made it).
    fn gstat(&mut self, m: M, path: &str, k: Option<&[Value]>, addr: &mut dyn FnMut(&mut Self, u32) -> Value) {
        let w = self.w;
        let site = crate::exec::gather_site(format!("{}:v{}:{m:?}:{path}", self.f.name, self.at_x));
        let sl = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8 * w, 3));
        for j in 0..w {
            let a = addr(self, j);
            self.b.ins().stack_store(a, sl, (8 * j) as i32);
        }
        let at = self.b.ins().stack_addr(I64, sl, 0);
        let bits = match k {
            Some(k) => {
                let b = self.mask_bits(k);
                self.b.ins().uextend(I64, b)
            }
            None => self.b.ins().iconst(I64, ((1u64 << w) - 1) as i64),
        };
        let site = self.b.ins().iconst(I64, i64::from(site));
        let wsz = self.b.ins().iconst(I64, i64::from(w) | i64::from(m.bytes()) << 8);
        self.helper(H_GSTAT, 4, 0, &[site, at, wsz, bits]);
    }

    fn gather(&mut self, m: M, addr: &mut dyn FnMut(&mut Self, u32) -> Value) -> Vec<Value> {
        if self.w == 1 {
            let a = addr(self, 0);
            let u = self.load_u(m, a, 0);
            return vec![self.lane_scalar(u, m)];
        }
        let (n, t) = self.r.parts(m);
        let per = self.r.lanes_of(m);
        // On x86-64: issue scalar loads independently per 128-bit sub-vector and pack 32-bit ints in 64-bit pairs
        // (`I64X2` + bitcast to `I32X4`) before joining via `widen_parts` — halves cross-domain GPR->XMM transfers
        // and completely avoids `split_wide` churning 512/256-bit vectors on every lane.
        #[cfg(target_arch = "x86_64")]
        if self.w >= 4 && self.w >= per && matches!(m.bytes(), 4 | 8) && m != M::B && !m.is_agg() && !m.float() && t.lane_bits() == 8 * m.bytes() {
            if m.bytes() == 4 {
                let n128 = (self.w / 4) as usize;
                let mut parts128 = Vec::with_capacity(n128);
                for p in 0..n128 as u32 {
                    let a0 = addr(self, p * 4);
                    let a1 = addr(self, p * 4 + 1);
                    let a2 = addr(self, p * 4 + 2);
                    let a3 = addr(self, p * 4 + 3);
                    let x0 = self.b.ins().uload32(mf(), a0, 0);
                    let x1 = self.b.ins().uload32(mf(), a1, 0);
                    let x2 = self.b.ins().uload32(mf(), a2, 0);
                    let x3 = self.b.ins().uload32(mf(), a3, 0);
                    let s1 = self.b.ins().ishl_imm(x1, 32);
                    let lo = self.b.ins().bor(x0, s1);
                    let s3 = self.b.ins().ishl_imm(x3, 32);
                    let hi = self.b.ins().bor(x2, s3);
                    let v = self.b.ins().scalar_to_vector(I64X2, lo);
                    let v = self.b.ins().insertlane(v, hi, 1);
                    parts128.push(self.b.ins().bitcast(I32X4, le(), v));
                }
                return self.widen_parts(&parts128);
            } else {
                let n128 = (self.w / 2) as usize;
                let mut parts128 = Vec::with_capacity(n128);
                for p in 0..n128 as u32 {
                    let a0 = addr(self, p * 2);
                    let a1 = addr(self, p * 2 + 1);
                    let x0 = self.b.ins().load(I64, mf(), a0, 0);
                    let x1 = self.b.ins().load(I64, mf(), a1, 0);
                    let v = self.b.ins().scalar_to_vector(I64X2, x0);
                    let v = self.b.ins().insertlane(v, x1, 1);
                    parts128.push(v);
                }
                return self.widen_parts(&parts128);
            }
        }
        // A lane of the register's lane type: loaded into its vector (`load_lane`), in order with the other loads,
        // its first lane's splat (`ld1r`); no lane's value held apart from the vector (decision 0756).
        // On wide targets (`self.r.bits > 128`), build independent 128-bit parts and join once via `widen_parts`.
        if matches!(m.bytes(), 4 | 8) && m != M::B && !m.is_agg() && (!m.float() || cfg!(target_arch = "aarch64")) && t.lane_bits() == 8 * m.bytes() {
            let lt = t.lane_type();
            if self.r.bits > 128 && self.w >= per {
                let t128 = match lt {
                    I32 => I32X4,
                    I64 => I64X2,
                    F32 => F32X4,
                    F64 => F64X2,
                    _ => t,
                };
                let per128 = t128.lane_count();
                let n128 = (self.w / per128) as usize;
                let parts128: Vec<Value> = (0..n128 as u32)
                    .map(|p| {
                        let a = addr(self, p * per128);
                        let x = self.b.ins().load(lt, mf(), a, 0);
                        let mut v = self.b.ins().splat(t128, x);
                        for l in 1..per128 {
                            let a = addr(self, p * per128 + l);
                            v = self.b.ins().load_lane(v, a, l as u8);
                        }
                        v
                    })
                    .collect();
                return self.widen_parts(&parts128);
            }
            return (0..n as u32)
                .map(|p| {
                    let a = addr(self, p * per);
                    let x = self.b.ins().load(lt, mf(), a, 0);
                    let mut v = self.b.ins().splat(t, x);
                    for l in 1..per {
                        let j = p * per + l;
                        if j >= self.w {
                            break;
                        }
                        let a = addr(self, j);
                        v = self.b.ins().load_lane(v, a, l as u8);
                    }
                    v
                })
                .collect();
        }
        // Narrow/float gathers on wide targets: issue scalar loads into 128-bit parts and join with `widen_parts`.
        if self.r.bits > 128 && self.w >= per {
            let t128 = match t.lane_type() {
                I32 => I32X4,
                I64 => I64X2,
                F32 => F32X4,
                F64 => F64X2,
                _ => t,
            };
            let per128 = t128.lane_count();
            let n128 = (self.w / per128) as usize;
            let mut parts128 = Vec::with_capacity(n128);
            for p in 0..n128 as u32 {
                let mut xs = Vec::with_capacity(per128 as usize);
                for l in 0..per128 {
                    let a = addr(self, p * per128 + l);
                    let u = self.load_u(m, a, 0);
                    xs.push(self.lane_scalar(u, m));
                }
                let mut v = self.b.ins().splat(t128, xs[0]);
                for l in 1..per128 {
                    v = self.b.ins().insertlane(v, xs[l as usize], l as u8);
                }
                parts128.push(v);
            }
            return self.widen_parts(&parts128);
        }
        let mut out = Vec::with_capacity(n);
        // For 4-lane 32-bit gathers (1B/2B integers on all targets, or f32 on x86-64 where `load_lane`
        // doesn't apply), pack pairs of lanes into `I64` -> `I64X2` -> bitcast to halve GPR->vector moves.
        if per == 4 && t.lane_bits() == 32 && self.w >= 4 {
            for p in 0..n as u32 {
                let base = p * 4;
                if base + 4 <= self.w {
                    let mut ls = [Value::from_u32(0); 4];
                    for l in 0..4u32 {
                        let a = addr(self, base + l);
                        let u = self.load_u(m, a, 0);
                        let x = self.lane_scalar(u, m);
                        let i = if t == F32X4 { self.b.ins().bitcast(I32, MemFlags::new(), x) } else { x };
                        ls[l as usize] = self.b.ins().uextend(I64, i);
                    }
                    let s1 = self.b.ins().ishl_imm(ls[1], 32);
                    let p01 = self.b.ins().bor(ls[0], s1);
                    let s3 = self.b.ins().ishl_imm(ls[3], 32);
                    let p23 = self.b.ins().bor(ls[2], s3);
                    let v = self.b.ins().splat(I64X2, p01);
                    let v = self.b.ins().insertlane(v, p23, 1);
                    out.push(self.b.ins().bitcast(t, le(), v));
                    continue;
                }
                let mut v = None;
                for l in 0..4u32 {
                    let j = base + l;
                    if j >= self.w {
                        break;
                    }
                    let a = addr(self, j);
                    let u = self.load_u(m, a, 0);
                    let x = self.lane_scalar(u, m);
                    v = Some(match v {
                        None => self.b.ins().splat(t, x),
                        Some(v) => self.b.ins().insertlane(v, x, l as u8),
                    });
                }
                out.push(v.expect("a part's lanes"));
            }
            return out;
        }
        for p in 0..n as u32 {
            let mut v = None;
            for l in 0..per {
                let j = p * per + l;
                if j >= self.w {
                    break;
                }
                let a = addr(self, j);
                let u = self.load_u(m, a, 0);
                let x = self.lane_scalar(u, m);
                v = Some(match v {
                    None => self.b.ins().splat(t, x),
                    Some(v) => self.b.ins().insertlane(v, x, l as u8),
                });
            }
            out.push(v.expect("a part's lanes"));
        }
        out
    }

    /// Lanes of 1 or 2 bytes (`m`) stored at `addr`'s steps, `st` bytes apart (`st` 1 to 16), every lane's, at 4
    /// lanes or more: as their bytes. At `st` the bytes' (contiguous), the span's bytes at once; else held, with
    /// the stores before it at the same lanes' addresses but their constant (other bytes of the same elements),
    /// until the held ones' bytes are whole elements (a 3-byte field's 3 stores), then the span's bytes at once;
    /// a store that is not one of them lets the held ones go as they are.
    fn hold_bytes(&mut self, m: M, addr: V, x: V, mask: V) -> bool {
        let eb = i64::from(m.bytes());
        let full = self.all(mask);
        if !matches!(eb, 1 | 2) || m.float() || m.is_agg() || m == M::B || self.w < 2 || !full {
            return false;
        }
        let Some(st) = self.steps.get(&addr).cloned() else { return false };
        if st.step < eb || st.step > 16 {
            return false;
        }
        let key = |l: &Lin| {
            let mut t: Vec<(u32, i64)> = l.terms.iter().map(|t| (t.0.as_u32(), t.1)).collect();
            t.sort_unstable();
            t
        };
        let joins = self.held.first().is_some_and(|&(hm, ha, _, hk)| {
            let h = &self.steps[&ha];
            hm.bytes() == m.bytes() && hk == mask && h.step == st.step && key(&h.first) == key(&st.first)
        });
        if !joins {
            self.release_held();
        }
        self.held.push((m, addr, x, mask));
        // Each held store's bytes from the least's: whole elements when they are `0..step` once each.
        let ks: Vec<i64> = self.held.iter().map(|h| self.steps[&h.1].first.k).collect();
        let k0 = *ks.iter().min().expect("one held");
        let mut cover = vec![0u32; st.step as usize];
        for &k in &ks {
            for c in 0..eb {
                match cover.get_mut((k - k0 + c) as usize) {
                    Some(n) => *n += 1,
                    None => return true,
                }
            }
        }
        if cover.iter().all(|&n| n == 1) {
            let held = std::mem::take(&mut self.held);
            let first = Lin { k: k0, ..st.first.clone() };
            let at = self.sum(&first);
            let items: Vec<(i64, Vec<Value>)> = held.iter().map(|h| (self.steps[&h.1].first.k - k0, self.lanes(h.2, h.0))).collect();
            self.store_span(at, st.step, eb, &items);
        }
        true
    }

    /// The held stores, each as it is.
    fn release_held(&mut self) {
        for (m, a, x, k) in std::mem::take(&mut self.held) {
            self.store_lanes_each(m, a, x, k);
        }
    }

    /// The bytes of lanes `s` bytes apart from `at`: lane `j`'s `eb` bytes of item `(off, parts)` at
    /// `at + j * s + off`, the items' bytes every byte of the `w * s`; stored 16 at a time (the last 16 at the
    /// span's end, again the bytes before them; under 16 bytes, pieces of 8, 4, 2, 1), each 16 a shuffle of the
    /// registers holding them.
    fn store_span(&mut self, at: Value, s: i64, eb: i64, items: &[(i64, Vec<Value>)]) {
        let w = i64::from(self.w);
        let span = w * s;
        let little = MemFlags::new().with_endianness(ir::Endianness::Little);
        // Each byte of the span: its register (an item's part) and its byte there.
        let mut srcs: Vec<Value> = Vec::new();
        let mut src_of: Vec<(usize, u8)> = vec![(usize::MAX, 0); span as usize];
        for (off, ps) in items {
            // In 128-bit registers, 4 lanes each.
            let ps = self.narrow_parts(ps);
            let base = srcs.len();
            srcs.extend(ps.iter().map(|&p| self.b.ins().bitcast(I8X16, little, p)));
            for j in 0..w {
                for c in 0..eb {
                    src_of[(j * s + off + c) as usize] = (base + (j / 4) as usize, (4 * (j % 4) + c) as u8);
                }
            }
        }
        let chunk = |g: &mut Self, from: i64| -> Value {
            let want: Vec<(usize, u8)> = (0..16).map(|b| src_of.get((from + b) as usize).copied().unwrap_or((usize::MAX, 0))).collect();
            let mut order: Vec<usize> = Vec::new();
            for &(r, _) in &want {
                if r != usize::MAX && !order.contains(&r) {
                    order.push(r);
                }
            }
            // The first two registers' bytes, then each next one's into what is made so far.
            let pick = |want: &[(usize, u8)], a: Option<usize>, b: usize| -> [u8; 16] {
                let mut idx = [0u8; 16];
                for (n, &(r, x)) in want.iter().enumerate() {
                    idx[n] = if Some(r) == a { x } else if r == b { 16 + x } else { n as u8 };
                }
                idx
            };
            let shuf = |g: &mut Self, x: Value, y: Value, idx: [u8; 16]| {
                let im = g.b.func.dfg.immediates.push(ConstantData::from(idx.to_vec()));
                g.b.ins().shuffle(x, y, im)
            };
            let mut acc = {
                let a = order[0];
                let b = *order.get(1).unwrap_or(&a);
                let mut idx = pick(&want, Some(a), b);
                for (n, &(r, x)) in want.iter().enumerate() {
                    if r == a {
                        idx[n] = x;
                    } else if r != b {
                        idx[n] = 0;
                    }
                }
                shuf(g, srcs[a], srcs[b], idx)
            };
            for &r in order.iter().skip(2) {
                let idx = pick(&want, None, r);
                acc = shuf(g, acc, srcs[r], idx);
            }
            acc
        };
        if span >= 16 {
            let mut from = 0;
            while from < span {
                let o = from.min(span - 16);
                let v = chunk(self, o);
                self.b.ins().store(mf(), v, at, o as i32);
                from += 16;
            }
        } else {
            let v = chunk(self, 0);
            let mut done = 0;
            for (size, vt) in [(8, I64X2), (4, I32X4), (2, I16X8), (1, I8X16)] {
                if span - done >= size {
                    let lanes = self.b.ins().bitcast(vt, little, v);
                    let e = self.b.ins().extractlane(lanes, (done / size) as u8);
                    self.b.ins().store(mf(), e, at, done as i32);
                    done += size;
                }
            }
            debug_assert_eq!(done, span);
        }
    }

    fn store_lanes(&mut self, m: M, addr: V, x: V, mask: V) {
        if self.sme {
            let Some(at) = self.consecutive(addr, 4) else {
                self.err = Some(Error(SME_FALLBACK.into()));
                return;
            };
            let v = self.lanes(x, m)[0];
            if mask == NONE || self.all(mask) {
                self.b.ins().sme_st1w(at, v);
            } else {
                let km = self.mask(mask);
                self.b.ins().sme_st1w_m(at, v, km[0]);
            }
            return;
        }
        if ((mask == self.entry_v && self.kernel) || self.all(mask)) && let Some((at, off)) = self.one_lane_at(addr) {
            let px = self.lanes(x, m);
            let v = self.uniform_of(px[0], m);
            self.store_u(m, at, v, off);
            return;
        }
        if self.hold_bytes(m, addr, x, mask) {
            return;
        }
        self.store_lanes_each(m, addr, x, mask);
    }

    /// At one lane, an address of steps (not a frame variable's): its sum but its constant, and the constant, an
    /// access's offset (so the accesses a few bytes apart share the sum).
    fn one_lane_at(&mut self, addr: V) -> Option<(Value, i32)> {
        if self.w != 1 || self.frame_of.contains_key(&addr) {
            return None;
        }
        let mut first = self.steps.get(&addr)?.first.clone();
        let k = i32::try_from(first.k).ok()?;
        first.k = 0;
        Some((self.sum(&first), k))
    }

    fn store_lanes_each(&mut self, m: M, addr: V, x: V, mask: V) {
        let w = self.w;
        // Direct or indexed woven frame address (`FrameAddr` or `FrameAddr + uniform_offset`): contiguous in frame
        // memory, so emit vector store(s) (or vector load+bitselect+store when masked) with no scalar scatter loop.
        let (frame_base, local_frame) = if let Some(&(base, stride)) = self.frame_of.get(&addr)
            && stride == m.bytes()
            && (m.bytes() == 4 || m.bytes() == 8)
            && w > 1
        {
            (Some(self.frame_start(base, stride)), true)
        } else if w > 1
            && (m.bytes() == 4 || m.bytes() == 8)
            && !m.is_agg()
            && let Some(a) = self.based(addr)
            && a.iota
            && a.scale == u64::from(m.bytes())
        {
            (Some(a.base), false)
        } else {
            (None, false)
        };
        if let Some(at) = frame_base {
            let px = self.lanes(x, m);
            let (_, t) = self.r.parts(m);
            // A callee's derived `FrameAddr + offset` may point into a caller's woven variable (`weave.rs`),
            // so `mask == self.entry_v` is only unconditionally writable in the kernel or for direct local `frame_of`.
            let full = self.all(mask) || (mask == self.entry_v && (self.kernel || local_frame));
            let px = if full {
                px
            } else {
                let old: Vec<Value> = (0..px.len()).map(|p| self.b.ins().load(t, mf(), at, self.r.bytes() * p as i32)).collect();
                self.select_lanes(mask, m, px, old)
            };
            // At a width under a register's lanes, its lanes past the chunk's are the next chunk's: kept.
            let lanes_per = self.r.lanes_of(m);
            if w < lanes_per {
                for j in 0..w {
                    let s = self.extract(&px, m, j);
                    self.b.ins().store(mf(), s, at, (j * m.bytes()) as i32);
                }
            } else {
                for (p, v) in px.iter().enumerate() {
                    self.b.ins().store(mf(), *v, at, self.r.bytes() * p as i32);
                }
            }
            return;
        }
        if (self.all(mask) || (self.w == 1 && mask == self.entry_v && self.kernel)) && let Some(at) = self.consecutive(addr, m.bytes()) {
            let px = self.lanes(x, m);
            if w == 1 || w < self.r.lanes_of(m) {
                for j in 0..w {
                    let s = self.extract(&px, m, j);
                    self.b.ins().store(mf(), s, at, (j * m.bytes()) as i32);
                }
            } else {
                for (p, v) in px.iter().enumerate() {
                    self.b.ins().store(mf(), *v, at, self.r.bytes() * p as i32);
                }
            }
            return;
        }
        // Consecutive store under a dynamic mask: take contiguous vector store(s) when all lanes are active.
        let k = self.mask(mask);
        let full = self.all(mask) || (self.w == 1 && mask == self.entry_v && self.kernel);
        if !full
            && w >= self.r.lanes_of(m)
            && matches!(m.bytes(), 4 | 8)
            && !m.is_agg()
            && let Some(at) = self.consecutive(addr, m.bytes())
        {
            let px = self.lanes(x, m);
            let all = k[1..].iter().fold(k[0], |a, &x| self.b.ins().band(a, x));
            let all = self.b.ins().vall_true(all);
            let (yes, no, join) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
            self.b.ins().brif(all, yes, &[], no, &[]);
            self.b.switch_to_block(yes);
            self.splats.clear();
            self.masks64.clear();
            for (p, v) in px.iter().enumerate() {
                self.b.ins().store(mf(), *v, at, self.r.bytes() * p as i32);
            }
            self.b.ins().jump(join, &[]);
            self.b.switch_to_block(no);
            self.splats.clear();
            self.masks64.clear();
            let scratch = self.b.ins().load(I64, mf(), self.env, self.pl.scratch);
            for j in 0..w {
                let a = self.b.ins().iadd_imm(at, i64::from(j * m.bytes()));
                let on = self.mask_lane(&k, j);
                let a = self.b.ins().select(on, a, scratch);
                let s = self.extract(&px, m, j);
                let u = self.uniform_of(s, m);
                self.store_u(m, a, u, 0);
            }
            self.b.ins().jump(join, &[]);
            self.b.switch_to_block(join);
            self.splats.clear();
            self.masks64.clear();
            return;
        }
        // Each lane's address as written by hand: the first lane's plus the lane's place (consecutive), a uniform
        // base plus the lane's 32-bit index scaled (`str w, [x, w, uxtw #2]`), else the lane's of the addresses.
        enum Each {
            Next(Value),
            Strided(Value, i64),
            Based(At),
            Lanes(Vec<Value>),
        }
        let at = if let Some(a) = self.consecutive(addr, m.bytes()) {
            Each::Next(a)
        } else if let Some((a, step)) = self.strided(addr) {
            Each::Strided(a, step)
        } else if let Some(a) = self.based(addr).filter(|_| w > 1) {
            Each::Based(a)
        } else {
            Each::Lanes(self.lanes(addr, M::PTR))
        };
        let u_val = match self.rp(x) {
            Rp::U(u) => Some(u),
            _ => None,
        };
        let px = if u_val.is_some() { Vec::new() } else { self.lanes(x, m) };
        let scratch = if full { None } else { Some(self.b.ins().load(I64, mf(), self.env, self.pl.scratch)) };
        for j in 0..w {
            let u = if let Some(u) = u_val {
                u
            } else {
                let s = self.extract(&px, m, j);
                self.uniform_of(s, m)
            };
            if full && let Each::Strided(a, step) = at {
                self.store_u(m, a, u, (step * i64::from(j)) as i32);
                continue;
            }
            let a = match &at {
                Each::Next(a) => self.b.ins().iadd_imm(*a, i64::from(j * m.bytes())),
                Each::Strided(a, step) => self.b.ins().iadd_imm(*a, step * i64::from(j)),
                Each::Based(a) => self.at_lane(a, j),
                Each::Lanes(pa) => self.extract(pa, M::PTR, j),
            };
            let a = if let Some(scratch) = scratch {
                let on = self.mask_lane(&k, j);
                self.b.ins().select(on, a, scratch)
            } else {
                a
            };
            self.store_u(m, a, u, 0);
        }
    }

    /// Lanes addresses `x`, to read each lane's (`lane_addr`): its `Rp::At`, else its 64-bit lanes.
    fn lane_addrs(&mut self, x: V) -> Result<At, Vec<Value>> {
        match self.based(x).filter(|_| self.w > 1) {
            Some(a) => Ok(a),
            None => Err(self.lanes(x, M::PTR)),
        }
    }

    fn lane_addr(&mut self, a: &Result<At, Vec<Value>>, j: u32) -> Value {
        match a {
            Ok(a) => self.at_lane(a, j),
            Err(p) => self.extract(p, M::PTR, j),
        }
    }

    /// `body(j)` for each lane `j` of mask `k` that runs, in order.
    fn each_lane(&mut self, k: &[Value], body: &mut dyn FnMut(&mut Self, u32)) {
        if self.w == 1 {
            let on = self.mask_lane(k, 0);
            let go = self.b.create_block();
            let next = self.b.create_block();
            self.b.ins().brif(on, go, &[], next, &[]);
            self.b.switch_to_block(go);
            self.splats.clear();
            self.masks64.clear();
            body(self, 0);
            self.b.ins().jump(next, &[]);
            self.b.switch_to_block(next);
            self.splats.clear();
            self.masks64.clear();
            return;
        }
        // Single SIMD ballot into a GPR bitmask: skip all `w` lanes in 1 branch when empty,
        // and test bit `j` in GPR instead of `w` cross-domain vector `extractlane`s.
        let bits = self.mask_bits(k);
        let any_go = self.b.create_block();
        let done = self.b.create_block();
        self.b.ins().brif(bits, any_go, &[], done, &[]);
        self.b.switch_to_block(any_go);
        self.splats.clear();
        self.masks64.clear();
        for j in 0..self.w {
            let bit = self.b.ins().band_imm(bits, (1u32 << j) as i32 as i64);
            let go = self.b.create_block();
            let next = self.b.create_block();
            self.b.ins().brif(bit, go, &[], next, &[]);
            self.b.switch_to_block(go);
            self.splats.clear();
            self.masks64.clear();
            body(self, j);
            self.b.ins().jump(next, &[]);
            self.b.switch_to_block(next);
            self.splats.clear();
            self.masks64.clear();
        }
        self.b.ins().jump(done, &[]);
        self.b.switch_to_block(done);
        self.splats.clear();
        self.masks64.clear();
    }

    /// `n` bytes of each lane of `mask` from woven `from` to woven `to` (`weave`), or cleared (`from` none): word `k`
    /// of a lane `k` runs (`weave::RUN`) past its first. Where both are the lanes' consecutive words (a frame
    /// variable's, a woven argument's) and the words whole, each word's run a vector's load and store, the lanes not in
    /// the mask keeping theirs; else each lane's words.
    fn woven_copy(&mut self, n: u32, to: V, from: Option<V>, mask: V) {
        let per = self.r.lanes_of(M::U32);
        if self.w >= per && n.is_multiple_of(4) {
            let t0 = self.consecutive(to, 4);
            let f0 = match from {
                Some(f) => self.consecutive(f, 4).map(Some),
                None => Some(None),
            };
            if let (Some(t0), Some(f0)) = (t0, f0) {
                if (mask == self.entry_v && self.kernel) || self.all(mask) {
                    self.woven_runs(n, t0, f0, mask, true);
                    return;
                }
                // Some lanes: the runs move every lane's words (a load of both, a select, a store a register), each
                // lane's copy only its own. The runs where half the lanes or more run, else each lane's.
                let k = self.mask(mask);
                let bits = self.mask_bits(&k);
                let cnt = self.b.ins().popcnt(bits);
                let few = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, cnt, i64::from(self.w / 2));
                let (lanes, runs, join) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
                self.b.ins().brif(few, lanes, &[], runs, &[]);
                self.b.switch_to_block(runs);
                self.splats.clear();
                self.masks64.clear();
                self.woven_runs(n, t0, f0, mask, false);
                self.b.ins().jump(join, &[]);
                self.b.switch_to_block(lanes);
                self.splats.clear();
                self.masks64.clear();
                self.woven_lanes(n, to, from, mask);
                self.b.ins().jump(join, &[]);
                self.b.switch_to_block(join);
                self.splats.clear();
                self.masks64.clear();
                return;
            }
        }
        self.woven_lanes(n, to, from, mask);
    }

    /// `woven_copy`'s runs: word `k`'s lanes from `f0` (none: 0) to `t0`, each `k` runs on, a vector's load and store,
    /// the lanes not in `mask` keeping theirs unless `full`.
    fn woven_runs(&mut self, n: u32, t0: Value, f0: Option<Value>, mask: V, full: bool) {
        let run = crate::weave::RUN as i64;
        let (parts, _) = self.r.parts(M::U32);
        for k in 0..i64::from(n / 4) {
            let ta = self.b.ins().iadd_imm(t0, k * run);
            let new: Vec<Value> = match f0 {
                Some(f0) => {
                    let fa = self.b.ins().iadd_imm(f0, k * run);
                    self.load_contiguous(M::U32, fa)
                }
                None => self.zero_lanes(M::U32),
            };
            let v = if full {
                new
            } else {
                let old = self.load_contiguous(M::U32, ta);
                self.select_lanes(mask, M::U32, new, old)
            };
            for (p, x) in v.iter().enumerate().take(parts) {
                self.b.ins().store(mf(), *x, ta, self.r.bytes() * p as i32);
            }
        }
    }

    /// `woven_copy`'s lane by lane: each running lane's words, `weave::RUN` apart.
    fn woven_lanes(&mut self, n: u32, to: V, from: Option<V>, mask: V) {
        let run = crate::weave::RUN as i64;
        let words = n.div_ceil(4);
        let k = self.mask(mask);
        let to = self.lane_addrs(to);
        let from = from.map(|f| self.lane_addrs(f));
        self.each_lane(&k, &mut |g, j| {
            let t = g.lane_addr(&to, j);
            let f = from.as_ref().map(|f| g.lane_addr(f, j));
            for w in 0..words {
                let b = (n - 4 * w).min(4);
                let ta = g.b.ins().iadd_imm(t, i64::from(w) * run);
                match f {
                    Some(f) => {
                        let fa = g.b.ins().iadd_imm(f, i64::from(w) * run);
                        g.copy_bytes(ta, fa, b);
                    }
                    None => g.zero_bytes(ta, b),
                }
            }
        });
    }

    /// `n` bytes from `from` to `to` (at most 64 inline, else the runtime's).
    fn copy_bytes(&mut self, to: Value, from: Value, n: u32) {
        if n > 160 {
            let nv = self.b.ins().iconst(I64, i64::from(n));
            self.helper(H_COPY, 3, 0, &[to, from, nv]);
            return;
        }
        let mut parts = Vec::new();
        let mut at = 0u32;
        for (size, t) in [(16u32, I8X16), (8, I64), (4, I32), (2, I16), (1, I8)] {
            while n - at >= size {
                parts.push((at as i32, self.b.ins().load(t, mf(), from, at as i32)));
                at += size;
            }
        }
        for (o, x) in parts {
            self.b.ins().store(mf(), x, to, o);
        }
    }

    fn zero_bytes(&mut self, to: Value, n: u32) {
        if n > 160 {
            let nv = self.b.ins().iconst(I64, i64::from(n));
            self.helper(H_ZERO, 2, 0, &[to, nv]);
            return;
        }
        let mut at = 0u32;
        if n >= 16 {
            let c = self.b.func.dfg.constants.insert(vec![0u8; 16].into());
            let zv = self.b.ins().vconst(I8X16, c);
            while n - at >= 16 {
                self.b.ins().store(mf(), zv, to, at as i32);
                at += 16;
            }
        }
        if at < n {
            let z = self.b.ins().iconst(I64, 0);
            while n - at >= 8 {
                self.b.ins().store(mf(), z, to, at as i32);
                at += 8;
            }
            if n - at >= 4 {
                self.b.ins().istore32(mf(), z, to, at as i32);
                at += 4;
            }
            if n - at >= 2 {
                self.b.ins().istore16(mf(), z, to, at as i32);
                at += 2;
            }
            if at < n {
                self.b.ins().istore8(mf(), z, to, at as i32);
            }
        }
    }

    /// Whether atomic `bi` of operand `x` leaves its word as it is (a poll: `atomic_or(p, 0)`, ...).
    fn leaves_word(&self, bi: Builtin, x: V) -> bool {
        crate::ssa::leaves_word(self.f, bi, x)
    }

    /// The lanes of `mask` of `x` folded by SIMD-group reduction `bi` (add, minimum, maximum), this chunk's alone.
    fn reduce_here(&mut self, bi: Builtin, m: M, mask: V, x: V) -> Value {
        if bi == Builtin::SubGroupReduceAdd && !m.float() && matches!(self.vals[x as usize], Rp::U(_)) {
            let u = self.u(x);
            let full = self.all(mask);
            let cnt = if full {
                self.b.ins().iconst(I64, i64::from(self.w))
            } else {
                let k = self.mask(mask);
                let bits = self.mask_bits(&k);
                let pc = self.b.ins().popcnt(bits);
                self.b.ins().uextend(I64, pc)
            };
            let prod = self.b.ins().imul(u, cnt);
            return norm_u(&mut self.b, m, prod);
        }
        let px = self.lanes(x, m);
        if self.w >= 4 && !m.float() && (bi == Builtin::SubGroupReduceAdd || !wide(m)) {
            self.reduce_lanes(bi, m, mask, px)
        } else {
            let k = self.mask(mask);
            let w = self.w;
            self.fold(bi, m, w, &mut |g, l| {
                let on = g.mask_lane(&k, l);
                let s = g.extract(&px, m, l);
                (on, g.uniform_of(s, m))
            })
        }
    }

    /// A store of `x` (`m`) at `a` by the lanes of `mask`.
    fn store_of(&mut self, m: M, a: V, x: V, mask: V) {
        let xr = self.rp(x);
        match (self.vals[a as usize].clone(), xr) {
            (Rp::U(_), Rp::U(v)) => {
                let (at, off) = self.addr_u_at(a, mask);
                self.store_u(m, at, v, off)
            }
            (Rp::U(at), Rp::L(p)) => {
                // Each running lane's in order: the last one's stays.
                let at = self.guarded(at, mask);
                let k = self.mask(mask);
                let bits = self.mask_bits(&k);
                let c = self.b.ins().clz(bits);
                let idx = self.b.ins().irsub_imm(c, 31);
                let idx = self.b.ins().band_imm(idx, i64::from(self.w - 1));
                let v = self.lane_at(&p, m, idx);
                self.store_u(m, at, v, 0);
            }
            _ => self.store_lanes(m, a, x, mask),
        }
    }

    /// One lane's atomic at `ptr` (uniform values): the old value.
    fn atomic_u(&mut self, bi: Builtin, m: M, ptr: Value, x: Value, y: Value) -> Value {
        let ty = match m.bytes() {
            1 => I8,
            2 => I16,
            4 => I32,
            _ => I64,
        };
        let to_ty = |b: &mut FunctionBuilder, v: Value| {
            let vt = b.func.dfg.value_type(v);
            if vt == ty {
                v
            } else if vt.bits() > ty.bits() {
                b.ins().ireduce(ty, v)
            } else if m.signed() {
                b.ins().sextend(ty, v)
            } else {
                b.ins().uextend(ty, v)
            }
        };
        let from_ty = |b: &mut FunctionBuilder, v: Value| {
            if ty == I64 {
                v
            } else if m.signed() {
                b.ins().sextend(I64, v)
            } else {
                b.ins().uextend(I64, v)
            }
        };
        // UKL atomics have Relaxed ordering (matching rsa.rs `Ordering::Relaxed`). Setting
        // `can_move` on atomic_rmw/atomic_cas tells our vendored AArch64 LSE emitter to emit
        // relaxed `ldadd`/`cas` instead of SeqCst `ldaddal`/`casal` (ignored by GVN on writes).
        let af = MemFlags::new();
        let raf = MemFlags::new().with_can_move();
        let old = match bi {
            Builtin::AtomicLoad => self.b.ins().atomic_load(ty, af, ptr),
            Builtin::AtomicStore => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_store(af, xv, ptr);
                xv
            }
            Builtin::AtomicAdd => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Add, ptr, xv)
            }
            Builtin::AtomicSub => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Sub, ptr, xv)
            }
            Builtin::AtomicAnd => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::And, ptr, xv)
            }
            Builtin::AtomicOr => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Or, ptr, xv)
            }
            Builtin::AtomicXor => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Xor, ptr, xv)
            }
            Builtin::AtomicXchg => {
                let xv = to_ty(&mut self.b, x);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Xchg, ptr, xv)
            }
            Builtin::AtomicInc => {
                let one = self.b.ins().iconst(ty, 1);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Add, ptr, one)
            }
            Builtin::AtomicDec => {
                let one = self.b.ins().iconst(ty, 1);
                self.b.ins().atomic_rmw(ty, raf, ir::AtomicRmwOp::Sub, ptr, one)
            }
            Builtin::LocalAtomicAdd => {
                let xv = to_ty(&mut self.b, x);
                let o = self.b.ins().load(ty, af, ptr, 0);
                let n = self.b.ins().iadd(o, xv);
                self.b.ins().store(af, n, ptr, 0);
                o
            }
            Builtin::LocalAtomicSub => {
                let xv = to_ty(&mut self.b, x);
                let o = self.b.ins().load(ty, af, ptr, 0);
                let n = self.b.ins().isub(o, xv);
                self.b.ins().store(af, n, ptr, 0);
                o
            }
            Builtin::LocalAtomicInc => {
                let o = self.b.ins().load(ty, af, ptr, 0);
                let n = self.b.ins().iadd_imm(o, 1);
                self.b.ins().store(af, n, ptr, 0);
                o
            }
            Builtin::LocalAtomicDec => {
                let o = self.b.ins().load(ty, af, ptr, 0);
                let n = self.b.ins().iadd_imm(o, -1);
                self.b.ins().store(af, n, ptr, 0);
                o
            }
            Builtin::AtomicMin => {
                let xv = to_ty(&mut self.b, x);
                let op = if m.signed() { ir::AtomicRmwOp::Smin } else { ir::AtomicRmwOp::Umin };
                self.b.ins().atomic_rmw(ty, raf, op, ptr, xv)
            }
            Builtin::AtomicMax => {
                let xv = to_ty(&mut self.b, x);
                let op = if m.signed() { ir::AtomicRmwOp::Smax } else { ir::AtomicRmwOp::Umax };
                self.b.ins().atomic_rmw(ty, raf, op, ptr, xv)
            }
            _ => {
                let xv = to_ty(&mut self.b, x);
                let yv = to_ty(&mut self.b, y);
                self.b.ins().atomic_cas(raf, ptr, xv, yv)
            }
        };
        from_ty(&mut self.b, old)
    }

    // The instructions.

    fn inst(&mut self, x: V, i: &Inst) -> R<Rp> {
        let w = self.w;
        let m = i.m;
        self.at_x = x;
        Ok(match i.op {
            O::Const => Rp::U(self.konst_u(m, u64::from(i.a) | u64::from(i.b) << 32)),
            O::Arg => {
                // The kernel's: its arguments, normalized `u64`s in the state.
                let at = self.b.ins().load(I64, mf(), self.sg, self.pl.args);
                let v = self.b.ins().load(I64, mf(), at, 8 * i.a as i32);
                Rp::U(match m {
                    M::F32 => {
                        let t = self.b.ins().ireduce(I32, v);
                        self.b.ins().bitcast(F32, MemFlags::new(), t)
                    }
                    M::F64 => self.b.ins().bitcast(F64, MemFlags::new(), v),
                    _ => v,
                })
            }
            O::Entry => unreachable!("the entry's lanes are the function's"),
            O::NoLanes => Rp::K(self.zero_mask()),
            O::AllLanes => {
                self.ones.insert(x);
                Rp::K(self.all_k.clone())
            }
            O::Undef => Rp::U(self.konst_u(m, 0)),
            O::Param => unreachable!("a parameter is its block's"),
            O::Bin => {
                let op = Op::of(u32::from(i.sub));
                let om = M(i.d);
                if i.shape == Shape::Uniform {
                    let (a, b) = (self.u(i.a), self.u(i.b));
                    // Of 32 bits, whose readers read only its low 32 bits (`low_only`), or of an operand held so: the
                    // 64-bit operation, its bits past 32 left (or made, for other readers: `norm_u`).
                    let low = matches!(op, Op::Add | Op::Sub | Op::Mul | Op::And | Op::Or | Op::Xor | Op::Shl);
                    if low && !om.float() && !om.is_agg() && om.bits() == 32 {
                        // Normalized at no cost: an unsigned sum, product or left shift its bound keeps in 32 bits
                        // (made in 64), a bitwise operation of normalized operands.
                        let dirty_in = self.dirty.contains(&i.a) || self.dirty.contains(&i.b);
                        let free = !dirty_in
                            && (matches!(op, Op::And | Op::Or | Op::Xor) || (!om.signed() && matches!(op, Op::Add | Op::Mul | Op::Shl) && self.bound(x).is_some()));
                        let keep = !free && self.low_only(x);
                        if keep || dirty_in {
                            let r = match op {
                                Op::Add => self.b.ins().iadd(a, b),
                                Op::Sub => self.b.ins().isub(a, b),
                                Op::Mul => self.b.ins().imul(a, b),
                                Op::And => self.b.ins().band(a, b),
                                Op::Or => self.b.ins().bor(a, b),
                                Op::Xor => self.b.ins().bxor(a, b),
                                _ => {
                                    let c = if self.bound(i.b).is_some_and(|c| c < 32) { b } else { self.b.ins().band_imm(b, 31) };
                                    self.b.ins().ishl(a, c)
                                }
                            };
                            if keep {
                                self.dirty.insert(x);
                                return Ok(Rp::U(r));
                            }
                            return Ok(Rp::U(norm_u(&mut self.b, om, r)));
                        }
                    }
                    // A 32-bit unsigned sum or product no value can wrap (`bound`): the 64-bit one, already its
                    // normalized value.
                    let whole = matches!(op, Op::Add | Op::Mul) && !om.float() && !om.signed() && om.bytes() == 4 && self.bound(x).is_some();
                    if whole {
                        return Ok(Rp::U(if op == Op::Add { self.b.ins().iadd(a, b) } else { self.b.ins().imul(a, b) }));
                    }
                    // A shift by a count under its type's bits (`bound`): no mask of the count; a right shift of a
                    // normalized value is one.
                    if matches!(op, Op::Shl | Op::Shr) && !om.float() && om.bits() > 0 && self.bound(i.b).is_some_and(|c| c < u64::from(om.bits())) {
                        let r = match (op, om.signed()) {
                            (Op::Shl, _) => self.b.ins().ishl(a, b),
                            (_, true) => self.b.ins().sshr(a, b),
                            _ => self.b.ins().ushr(a, b),
                        };
                        // A left shift its bound keeps in the type (`bound`): normalized already.
                        let held = op == Op::Shr || (!om.signed() && self.bound(x).is_some());
                        return Ok(Rp::U(if held { r } else { norm_u(&mut self.b, om, r) }));
                    }
                    if matches!(op, Op::Div | Op::Rem) && !om.float() && i.c != NONE && !self.all(i.c) {
                        let nonzero = matches!(self.b.func.dfg.value_def(b), ir::ValueDef::Result(di, 0)
                            if matches!(self.b.func.dfg.insts[di], ir::InstructionData::UnaryImm { opcode: ir::Opcode::Iconst, imm } if imm.bits() != 0));
                        if nonzero {
                            return Ok(Rp::U(self.u_div(op, om, a, b, false)));
                        }
                        let km = self.mask(i.c);
                        let any = self.any(&km);
                        let z = self.b.ins().icmp_imm(IntCC::Equal, b, 0);
                        let z64 = self.b.ins().uextend(I64, z);
                        let bad = self.b.ins().band(z64, any);
                        self.fail_if(bad, if op == Op::Div { FAIL_DIV } else { FAIL_REM });
                        let one = self.b.ins().iconst(I64, 1);
                        let safe = self.b.ins().select(z, one, b);
                        return Ok(Rp::U(self.u_div(op, om, a, safe, false)));
                    }
                    Rp::U(self.u_bin(op, om, a, b))
                } else {
                    if let Some(st) = self.stepped(op, om, i.a, i.b, x) {
                        self.steps.insert(x, st);
                    }
                    if wide(om) && !om.float() && let Some(a) = self.at_bin(op, i.a, i.b) {
                        return Ok(Rp::At(a));
                    }
                    if !self.sme && op == Op::Or && let Some(r) = self.or_bytes(om, x) {
                        return Ok(Rp::L(r));
                    }
                    if !self.sme && let Some(r) = self.group_bin(op, om, i.a, i.b, x) {
                        return Ok(Rp::L(r));
                    }
                    if matches!(op, Op::And | Op::Or) && om == M::B {
                        // Of bools whose masks are known (a compare's, a uniform's): the masks combined.
                        if let (Some(ka), Some(kb)) = (self.bool_mask(i.a), self.bool_mask(i.b)) {
                            let k: Vec<Value> = if self.sme {
                                vec![if op == Op::And { self.b.ins().sme_and_z(ka[0], kb[0]) } else { self.b.ins().sme_orr_z(ka[0], kb[0]) }]
                            } else {
                                ka.iter().zip(&kb).map(|(&a, &b)| if op == Op::And { self.b.ins().band(a, b) } else { self.b.ins().bor(a, b) }).collect()
                            };
                            self.raw.insert(x, k.clone());
                            return Ok(Rp::L(self.bools_of(&k)));
                        }
                    }
                    let (r, k) = self.bin_lanes(op, om, i.a, i.b, i.c);
                    if let Some(k) = k {
                        self.raw.insert(x, k);
                    }
                    Rp::L(r)
                }
            }
            O::Un => {
                let op = Op::of(u32::from(i.sub));
                let om = M(i.d);
                if i.shape == Shape::Uniform {
                    let a = self.u(i.a);
                    Rp::U(self.u_un(op, om, a))
                } else if self.sme {
                    let z = self.lanes(i.a, om)[0];
                    let r = match (op, om.float()) {
                        (Op::Not, false) => vec![self.b.ins().sme_un_z32(z, 0)],
                        (Op::Neg, false) => vec![self.b.ins().sme_un_z32(z, 1)],
                        (Op::Neg, true) => vec![self.b.ins().sme_un_z32(z, 2)],
                        (Op::LNot, false) => {
                            let zero = self.b.ins().iconst(I32, 0);
                            let vz = self.b.ins().sme_dup_z32(zero);
                            let k = vec![self.b.ins().sme_cmp_z32(z, vz, 0)];
                            self.raw.insert(x, k.clone());
                            self.bools_of(&k)
                        }
                        _ => unreachable!("sme_streaming_eligible filtered O::Un ({om:?}, {op:?})"),
                    };
                    Rp::L(r)
                } else {
                    let p = self.lanes(i.a, om);
                    let r = match (op, om.float()) {
                        (Op::Neg, true) => p.iter().map(|&v| self.b.ins().fneg(v)).collect(),
                        (Op::Neg, false) => p.iter().map(|&v| self.b.ins().ineg(v)).collect::<Vec<_>>().into_iter().map(|v| self.norm32_if(om, v)).collect(),
                        (Op::Not, false) => p.iter().map(|&v| self.b.ins().bnot(v)).collect::<Vec<_>>().into_iter().map(|v| self.norm32_if(om, v)).collect(),
                        (Op::LNot, false) => {
                            let z = self.zero_lanes(om);
                            let k = self.cmp_lanes(Op::Eq, om, &p, &z);
                            self.raw.insert(x, k.clone());
                            self.bools_of(&k)
                        }
                        _ => self.per_lane(&[(p, om)], m, &mut |g, xs| g.u_un(op, om, xs[0])),
                    };
                    Rp::L(r)
                }
            }
            O::Cast => {
                let from = M(i.b);
                if i.shape == Shape::Uniform {
                    let a = self.u(i.a);
                    let int = |t: M| !t.float() && !t.is_agg() && !t.signed() && t != M::B && t.bytes() > 0;
                    let any = |t: M| !t.float() && !t.is_agg() && t != M::B && t.bytes() > 0;
                    // Its normalized `I64` already: a widening of an unsigned integer, or of a signed one to a signed
                    // type; a narrowing of an unsigned integer the target holds.
                    let same = any(from)
                        && any(m)
                        && ((!from.signed() && m.bytes() > from.bytes()) || (from.signed() == m.signed() && m.bytes() >= from.bytes()));
                    if !self.dirty.contains(&i.a) && (same || (int(from) && int(m) && self.fits_in(i.a, m))) {
                        Rp::U(a)
                    } else {
                        Rp::U(self.u_cast(from, m, a))
                    }
                } else {
                    if let Some(st) = self.steps.get(&i.a).cloned() {
                        let int = |t: M| !t.float() && !t.is_agg() && t != M::B && t.bytes() >= 4;
                        if int(from) && int(m) && (m.bytes() <= from.bytes() || st.exact || from.bytes() == 8) {
                            // A narrowing keeps the bits, a widening the integer (when it is one).
                            let exact = st.exact && (m.bytes() >= from.bytes() || self.f.inst(i.a).op == O::Lid);
                            self.steps.insert(x, Steps { exact, ..st });
                        }
                    }
                    // A 32-bit integer (or a narrower one, held so) widened to 64 bits: its lanes as `Rp::At`'s, of
                    // 64 bits only where read so. Of one: the same as another 64-bit integer; its low halves narrowed.
                    let int = |t: M| !t.float() && !t.is_agg() && t != M::B && t.bytes() > 0;
                    match self.vals[i.a as usize].clone() {
                        Rp::L(p) if int(from) && !wide(from) && int(m) && wide(m) => {
                            let base = self.b.ins().iconst(I64, 0);
                            return Ok(Rp::At(At { base, idx: p, from, scale: 1, iota: false }));
                        }
                        Rp::At(a) if int(m) && wide(m) => return Ok(Rp::At(a)),
                        Rp::At(a) if int(m) => return Ok(Rp::L(self.at_lanes(&a, m))),
                        _ => {}
                    }
                    let r = self.cast_lanes(from, m, i.a);
                    // Its mask (where it is not 0) its operand's: of a value to a bool, or of a bool to an integer (its
                    // 0 or 1).
                    let keeps = (m == M::B && from != M::B) || (from == M::B && !m.float() && !m.is_agg());
                    if let Some(k) = self.raw.get(&i.a).cloned().filter(|_| keeps) {
                        self.raw.insert(x, k);
                    }
                    Rp::L(r)
                }
            }
            O::Select if i.shape == Shape::Uniform => {
                // Of uniform values by a uniform truth, or a mask whole for the running lanes (`ssa`'s `finish`).
                let c = if self.f.inst(i.a).shape == Shape::Uniform {
                    self.u(i.a)
                } else {
                    let k = self.mask(i.a);
                    self.any(&k)
                };
                let t = self.b.ins().icmp_imm(IntCC::NotEqual, c, 0);
                let (a, b) = (self.u(i.b), self.u(i.c));
                Rp::U(self.b.ins().select(t, a, b))
            }
            O::Select => {
                let a = self.lanes(i.b, m);
                let b = self.lanes(i.c, m);
                Rp::L(self.select_lanes(i.a, m, a, b))
            }
            O::First => {
                let mk = self.mask(i.b);
                match self.rp(i.a) {
                    Rp::U(u) => Rp::U(u),
                    Rp::L(p) if w >= 4 && !m.float() && !wide(m) => {
                        // The mask's lanes' maximum: a lane's value (each lane's the same, or the code takes any one),
                        // in registers. With no lane of the mask, no lane uses it.
                        Rp::U(self.reduce_lanes(Builtin::SubGroupReduceMax, m, i.b, p))
                    }
                    Rp::L(p) => {
                        // A chunk whose mask has no lane (another chunk's has): its entry's first lane, whose value
                        // the code computed; no lane uses it.
                        let bits = self.mask_bits(&mk);
                        let eb = self.entry_bits;
                        let some = self.b.ins().icmp_imm(IntCC::NotEqual, bits, 0);
                        let bits = self.b.ins().select(some, bits, eb);
                        let idx = self.b.ins().ctz(bits);
                        let idx = self.b.ins().band_imm(idx, i64::from(w - 1));
                        Rp::U(self.lane_at(&p, m, idx))
                    }
                    r => return Err(Error(format!("a first lane of {r:?}"))),
                }
            }
            O::MaskOf => {
                if let Some(k) = self.raw.get(&i.a) {
                    return Ok(Rp::K(k.clone()));
                }
                match self.rp(i.a) {
                    Rp::U(u) => {
                        let t = self.b.ins().icmp_imm(IntCC::NotEqual, u, 0);
                        let s = self.b.ins().bmask(I32, t);
                        if self.sme {
                            return Ok(Rp::K(vec![self.b.ins().sme_dup_z32(s)]));
                        }
                        Rp::K(if w == 1 { vec![s] } else { vec![self.b.ins().splat(self.r.i32s(), s); self.r.mask_parts()] })
                    }
                    Rp::L(p) => {
                        let am = self.m_of(i.a);
                        let z = self.zero_lanes(am);
                        Rp::K(self.cmp_lanes(Op::Ne, am, &p, &z))
                    }
                    r => return Err(Error(format!("a mask of {r:?}"))),
                }
            }
            O::MAnd if self.all(i.a) || self.all(i.b) => {
                let o = if self.all(i.a) { i.b } else { i.a };
                if self.all(o) {
                    self.ones.insert(x);
                }
                self.vals[o as usize].clone()
            }
            O::MOr if self.all(i.a) || self.all(i.b) => {
                self.ones.insert(x);
                self.vals[if self.all(i.a) { i.a } else { i.b } as usize].clone()
            }
            O::MAnd | O::MOr | O::MAndNot => {
                let (a, b) = (self.mask(i.a), self.mask(i.b));
                if self.sme {
                    let r = match i.op {
                        O::MAnd => self.b.ins().sme_and_z(a[0], b[0]),
                        O::MOr => self.b.ins().sme_orr_z(a[0], b[0]),
                        _ => self.b.ins().sme_bin_m_z32(a[0], b[0], 9),
                    };
                    return Ok(Rp::K(vec![r]));
                }
                Rp::K(
                    a.iter()
                        .zip(&b)
                        .map(|(&p, &q)| match i.op {
                            O::MAnd => self.b.ins().band(p, q),
                            O::MOr => self.b.ins().bor(p, q),
                            _ => self.b.ins().band_not(p, q),
                        })
                        .collect(),
                )
            }
            O::AnyGroup if self.chunked => Rp::U(self.x_any(i.a)),
            O::Any | O::AnyGroup if self.all(i.a) => Rp::U(self.b.ins().iconst(I64, 1)),
            O::Any if self.lane_test(i.a).is_some() => {
                // Whether lane `u` is in the chunk: `u - lane0 < w`.
                let uv = self.lane_test(i.a).expect("a lane's test");
                if self.w == self.sg_lanes && !self.chunked {
                    // A SIMD group's one chunk: a lane under `sg_lanes` runs.
                    if let Some(k) = self.konst(uv) {
                        return Ok(Rp::U(self.b.ins().iconst(I64, i64::from(k < u64::from(self.sg_lanes)))));
                    }
                }
                let u = self.u(uv);
                let j = self.b.ins().isub(u, self.lane0);
                let c = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, j, i64::from(self.w));
                Rp::U(self.b.ins().uextend(I64, c))
            }
            O::Any | O::AnyGroup => {
                let k = self.mask(i.a);
                Rp::U(self.any(&k))
            }
            O::Bits if self.chunked => {
                let bits = self.x_bits(i.a);
                Rp::U(self.b.ins().uextend(I64, bits))
            }
            O::Bits => {
                let k = self.mask(i.a);
                let bits = self.mask_bits(&k);
                Rp::U(self.b.ins().uextend(I64, bits))
            }
            O::Global | O::Shared => {
                let base = self.b.ins().load(I64, mf(), self.env, if i.op == O::Global { self.pl.data } else { self.pl.shared });
                Rp::U(self.b.ins().iadd_imm(base, i64::from(i.a)))
            }
            O::FrameAddr if i.shape == Shape::Uniform => {
                // A variable one for the lanes (`ssa`'s `Fb::ones`): the chunk's first lane's place.
                Rp::U(self.frame_start(i.a, i.b))
            }
            O::FrameAddr => {
                // Lane `j`'s variable at the chunk's first one's plus `j` strides.
                self.frame_of.insert(x, (i.a, i.b));
                let base = self.frame_start(i.a, i.b);
                // Its lanes evenly apart, a stride (a woven variable's a word: its words' runs consecutive).
                let d = self.depth[self.cur_block];
                self.steps.insert(x, Steps { first: Lin::leaf(base, d), step: i64::from(i.b), exact: true, group: None });
                let zero = self.b.ins().iconst(I64, 0);
                let idx = self.iota(zero, M::U32);
                Rp::At(At { base, idx, from: M::U32, scale: u64::from(i.b), iota: true })
            }
            O::Load => match self.vals[i.a as usize].clone() {
                Rp::U(_) => {
                    let (a, off) = self.addr_u_at(i.a, i.b);
                    Rp::U(self.load_u(m, a, off))
                }
                _ => Rp::L(self.load_lanes(m, i.a, i.b)),
            },
            O::Store => {
                self.store_of(m, i.a, i.b, i.c);
                Rp::None
            }
            O::Copy | O::Zero if i.d == crate::weave::WOVEN => {
                self.woven_copy(m.0, i.a, if i.op == O::Copy { Some(i.b) } else { None }, if i.op == O::Copy { i.c } else { i.b });
                Rp::None
            }
            O::Copy | O::Zero => {
                let n = m.0;
                let copy = i.op == O::Copy;
                let mask_v = if copy { i.c } else { i.b };
                let full = self.all(mask_v) || (self.w == 1 && mask_v == self.entry_v && self.kernel);
                // Uniform destination (and uniform source when copying): execute a single copy/zero
                // (guarded once by `any(mask)` if partial) rather than repeating it `w` times.
                if let Rp::U(t) = self.rp(i.a) {
                    let uniform_src = if copy {
                        match self.rp(i.b) {
                            Rp::U(f) => Some(Some(f)),
                            _ => None,
                        }
                    } else {
                        Some(None)
                    };
                    if let Some(src) = uniform_src {
                        if full {
                            match src {
                                Some(f) => self.copy_bytes(t, f, n),
                                None => self.zero_bytes(t, n),
                            }
                        } else {
                            let k = self.mask(mask_v);
                            let any = self.any(&k);
                            let c = self.cond(any);
                            let (go, done) = (self.b.create_block(), self.b.create_block());
                            self.b.ins().brif(c, go, &[], done, &[]);
                            self.b.switch_to_block(go);
                            self.splats.clear();
                            self.masks64.clear();
                            match src {
                                Some(f) => self.copy_bytes(t, f, n),
                                None => self.zero_bytes(t, n),
                            }
                            self.b.ins().jump(done, &[]);
                            self.b.switch_to_block(done);
                            self.splats.clear();
                            self.masks64.clear();
                        }
                        return Ok(Rp::None);
                    }
                }
                // Contiguous full-width zero: ONE bulk zero_bytes(base, w * n).
                if !copy && full {
                    if let Some(&(base, stride)) = self.frame_of.get(&i.a)
                        && stride == n
                    {
                        let at = self.frame_start(base, stride);
                        self.zero_bytes(at, n * w);
                        return Ok(Rp::None);
                    }
                    if let Some(at) = self.consecutive(i.a, n) {
                        self.zero_bytes(at, n * w);
                        return Ok(Rp::None);
                    }
                }
                let to = self.lane_addrs(i.a);
                let from_u = if copy && matches!(self.vals[i.b as usize], Rp::U(_)) { Some(self.u(i.b)) } else { None };
                let from = if copy && from_u.is_none() { self.lane_addrs(i.b) } else { Err(Vec::new()) };
                if full {
                    if copy && n <= 160 && let Some(f) = from_u {
                        // Uniform source into per-lane destinations under full mask: preload source chunks once.
                        let mut parts = Vec::new();
                        let mut at = 0u32;
                        for (size, ty) in [(16u32, I8X16), (8, I64), (4, I32), (2, I16), (1, I8)] {
                            while n - at >= size {
                                parts.push((at as i32, self.b.ins().load(ty, mf(), f, at as i32)));
                                at += size;
                            }
                        }
                        for j in 0..w {
                            let t = self.lane_addr(&to, j);
                            for &(o, v) in &parts {
                                self.b.ins().store(mf(), v, t, o);
                            }
                        }
                    } else {
                        for j in 0..w {
                            let t = self.lane_addr(&to, j);
                            if copy {
                                let f = from_u.unwrap_or_else(|| self.lane_addr(&from, j));
                                self.copy_bytes(t, f, n);
                            } else {
                                self.zero_bytes(t, n);
                            }
                        }
                    }
                } else {
                    let k = self.mask(mask_v);
                    self.each_lane(&k, &mut |g, j| {
                        let t = g.lane_addr(&to, j);
                        if copy {
                            let f = from_u.unwrap_or_else(|| g.lane_addr(&from, j));
                            g.copy_bytes(t, f, n);
                        } else {
                            g.zero_bytes(t, n);
                        }
                    });
                }
                Rp::None
            }
            O::Lid | O::Gid if i.shape == Shape::Uniform => {
                // The SIMD group's (a dimension past the first): its first lane's.
                let dim = self.u(i.a);
                let off = self.b.ins().imul_imm(dim, 4 * 32);
                let row = self.b.ins().iadd(self.sg, off);
                let l4 = self.b.ins().imul_imm(self.lane0, 4);
                let at = self.b.ins().iadd(row, l4);
                let mut x = self.b.ins().uload32(mf(), at, self.pl.lid);
                if i.op == O::Gid {
                    let d4 = self.b.ins().imul_imm(dim, 4);
                    let e = self.b.ins().iadd(self.env, d4);
                    let g = self.b.ins().uload32(mf(), e, self.pl.group);
                    let bl = self.b.ins().uload32(mf(), e, self.pl.block);
                    let gb = self.b.ins().imul(g, bl);
                    x = self.b.ins().iadd(x, gb);
                }
                Rp::U(norm_u(&mut self.b, m, x))
            }
            O::Lid | O::Gid => {
                // The first dimension's: the chunk's first lane's and the lane (`exec::run` takes only groups whose
                // SIMD groups' threads are consecutive in it).
                if self.konst(i.a) == Some(0) {
                    let l4 = self.b.ins().imul_imm(self.lane0, 4);
                    let at = self.b.ins().iadd(self.sg, l4);
                    let mut first = self.b.ins().uload32(mf(), at, self.pl.lid);
                    if i.op == O::Gid {
                        let g = self.b.ins().uload32(mf(), self.env, self.pl.group);
                        let bl = self.b.ins().uload32(mf(), self.env, self.pl.block);
                        let gb = self.b.ins().imul(g, bl);
                        first = self.b.ins().iadd(first, gb);
                    }
                    let d = self.depth[self.cur_block];
                    // The SIMD group's lane 0's: a multiple of 32 (its lanes are 32 consecutive threads from one).
                    let group = (i.op == O::Lid).then(|| {
                        let l0 = self.b.ins().uload32(mf(), self.sg, self.pl.lid);
                        let q = self.b.ins().ushr_imm(l0, 5);
                        Lin::leaf(q, 0).times(32)
                    });
                    self.steps.insert(x, Steps { first: Lin::leaf(first, d), step: 1, exact: true, group });
                    if self.sme {
                        let lid_ptr = self.b.ins().iadd_imm(at, i64::from(self.pl.lid));
                        let mut vz = self.b.ins().sme_ld1w(lid_ptr);
                        if i.op == O::Gid {
                            let g = self.b.ins().uload32(mf(), self.env, self.pl.group);
                            let bl = self.b.ins().uload32(mf(), self.env, self.pl.block);
                            let gb = self.b.ins().imul(g, bl);
                            let gb32 = self.b.ins().ireduce(I32, gb);
                            let vgb = self.b.ins().sme_dup_z32(gb32);
                            vz = self.b.ins().sme_add_z32(vz, vgb);
                        }
                        return Ok(Rp::L(vec![vz]));
                    }
                    return Ok(Rp::L(self.iota(first, m)));
                }
                let dim = self.u(i.a);
                let lt3 = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, dim, 3);
                let zero = self.b.ins().iconst(I64, 0);
                let d = self.b.ins().select(lt3, dim, zero);
                let off = self.b.ins().imul_imm(d, 4 * 32);
                let row = self.b.ins().iadd(self.sg, off);
                let l4 = self.b.ins().imul_imm(self.lane0, 4);
                let at = self.b.ins().iadd(row, l4);
                let base = if i.op == O::Gid {
                    let d4 = self.b.ins().imul_imm(d, 4);
                    let e = self.b.ins().iadd(self.env, d4);
                    let g = self.b.ins().uload32(mf(), e, self.pl.group);
                    let bl = self.b.ins().uload32(mf(), e, self.pl.block);
                    Some(self.b.ins().imul(g, bl))
                } else {
                    None
                };
                let mut xs: Vec<Value> = if w == 1 {
                    vec![self.b.ins().load(I32, mf(), at, self.pl.lid)]
                } else {
                    (0..self.r.mask_parts()).map(|p| self.b.ins().load(self.r.i32s(), mf(), at, self.pl.lid + self.r.bytes() * p as i32)).collect()
                };
                // Past the third dimension: 0.
                let lt = self.b.ins().bmask(I32, lt3);
                let ltv = if w == 1 { lt } else { self.b.ins().splat(self.r.i32s(), lt) };
                xs = xs.into_iter().map(|v| self.b.ins().band(v, ltv)).collect();
                let wide_m = wide(m);
                let mut r = if wide_m {
                    if w == 1 {
                        vec![self.b.ins().uextend(I64, xs[0])]
                    } else {
                        let (n, _) = self.r.parts(m);
                        (0..n).map(|j| if j % 2 == 0 { self.b.ins().uwiden_low(xs[j / 2]) } else { self.b.ins().uwiden_high(xs[j / 2]) }).collect()
                    }
                } else {
                    xs
                };
                if let Some(base) = base {
                    let base = self.b.ins().select(lt3, base, zero);
                    let sp = self.splat(base, if wide_m { M::U64 } else { M::U32 });
                    r = r.iter().zip(&sp).map(|(&a, &b)| self.b.ins().iadd(a, b)).collect();
                }
                Rp::L(r)
            }
            O::Lane => {
                let l = self.b.ins().ireduce(I32, self.lane0);
                if w == 1 {
                    Rp::L(vec![l])
                } else {
                    let s = self.b.ins().splat(self.r.i32s(), l);
                    let per = self.r.per();
                    Rp::L(
                        (0..self.r.mask_parts())
                            .map(|p| {
                                let b0 = per * p as u32;
                                let o = vconst32(&mut self.b, &(0..per).map(|j| b0 + j).collect::<Vec<_>>());
                                self.b.ins().iadd(s, o)
                            })
                            .collect(),
                    )
                }
            }
            O::GroupInfo => {
                let bi = Builtin::of(u32::from(i.sub));
                let dim = self.u(i.a);
                let lt3 = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, dim, 3);
                let zero = self.b.ins().iconst(I64, 0);
                let d = self.b.ins().select(lt3, dim, zero);
                let d4 = self.b.ins().imul_imm(d, 4);
                let e = self.b.ins().iadd(self.env, d4);
                let (off, or) = match bi {
                    Builtin::LocalSize => (self.pl.block, 1),
                    Builtin::GroupId => (self.pl.group, 0),
                    _ => (self.pl.grid, 1),
                };
                let v = self.b.ins().uload32(mf(), e, off);
                let v = if bi == Builtin::GlobalSize {
                    let bl = self.b.ins().uload32(mf(), e, self.pl.block);
                    self.b.ins().imul(v, bl)
                } else {
                    v
                };
                let orv = self.b.ins().iconst(I64, or);
                let r = self.b.ins().select(lt3, v, orv);
                Rp::U(norm_u(&mut self.b, m, r))
            }
            O::LaneOp if Builtin::of(u32::from(i.sub)) == Builtin::Fma => {
                // `a * b + c` rounded once: Cranelift's `fma` (AArch64's `fmla`, by an element where an operand is
                // uniform).
                if i.shape == Shape::Uniform {
                    let (a, b, c) = (self.u(i.a), self.u(i.b), self.u(i.d));
                    Rp::U(self.b.ins().fma(a, b, c))
                } else if self.sme {
                    let (za, zb, zc) = (self.lanes(i.a, m)[0], self.lanes(i.b, m)[0], self.lanes(i.d, m)[0]);
                    Rp::L(vec![self.b.ins().sme_fmla_z32(zc, za, zb)])
                } else {
                    let (pa, pb, pc) = (self.lanes(i.a, m), self.lanes(i.b, m), self.lanes(i.d, m));
                    Rp::L((0..pa.len()).map(|p| self.b.ins().fma(pa[p], pb[p], pc[p])).collect())
                }
            }
            O::LaneOp if Builtin::of(u32::from(i.sub)) == Builtin::Sqrt => {
                if i.shape == Shape::Uniform {
                    let a = self.u(i.a);
                    Rp::U(self.b.ins().sqrt(a))
                } else {
                    let pa = self.lanes(i.a, m);
                    Rp::L((0..pa.len()).map(|p| self.b.ins().sqrt(pa[p])).collect())
                }
            }
            O::LaneOp => {
                let bi = Builtin::of(u32::from(i.sub));
                let from = M(i.c);
                let second = if i.b != NONE { self.m_of(i.b) } else { from };
                if i.shape == Shape::Uniform {
                    let a = self.u(i.a);
                    let b = if i.b != NONE { self.u(i.b) } else { a };
                    Rp::U(self.u_laneop(bi, m, from, a, b))
                } else {
                    let pa = self.lanes(i.a, from);
                    if self.sme {
                        return Ok(Rp::L(match bi {
                            Builtin::Popcount => vec![self.b.ins().sme_cnt_z32(pa[0])],
                            Builtin::As => pa,
                            Builtin::Min | Builtin::Max => {
                                let pb = self.lanes(i.b, m)[0];
                                let sub: u8 = match (bi, m) {
                                    (Builtin::Min, M::I32) => 0,
                                    (Builtin::Max, M::I32) => 1,
                                    (Builtin::Min, M::U32) => 2,
                                    (Builtin::Max, M::U32) => 3,
                                    (Builtin::Min, M::F32) => 4,
                                    _ => 5,
                                };
                                vec![self.b.ins().sme_bin_m_z32(pa[0], pb, sub)]
                            }
                            _ => unreachable!("sme_streaming_eligible filtered LaneOp {bi:?}"),
                        }));
                    }
                    let native = matches!((bi, m), (Builtin::Min | Builtin::Max, M::I32 | M::U32)) && i.b != NONE && w > 1;
                    let same = |x: M| !x.is_agg() && (x.float() || x.bytes() >= 4) && x.bytes() == from.bytes();
                    if bi == Builtin::As && same(m) && same(from) && matches!(from.bytes(), 4 | 8) {
                        // The bits as another type of their width: each register's bits, as they are.
                        let (_, t) = self.r.parts(m);
                        let flags = MemFlags::new().with_endianness(ir::Endianness::Little);
                        Rp::L(pa.iter().map(|&p| self.b.ins().bitcast(t, flags, p)).collect())
                    } else if native {
                        let pb = self.lanes(i.b, m);
                        Rp::L(
                            pa.iter()
                                .zip(&pb)
                                .map(|(&p, &q)| match (bi, m) {
                                    (Builtin::Min, M::I32) => self.b.ins().smin(p, q),
                                    (Builtin::Min, _) => self.b.ins().umin(p, q),
                                    (Builtin::Max, M::I32) => self.b.ins().smax(p, q),
                                    _ => self.b.ins().umax(p, q),
                                })
                                .collect(),
                        )
                    } else {
                        let mut ops = vec![(pa, from)];
                        if i.b != NONE {
                            let pb = self.lanes(i.b, second);
                            ops.push((pb, second));
                        }
                        Rp::L(self.per_lane(&ops, m, &mut |g, xs| {
                            let b = if xs.len() > 1 { xs[1] } else { xs[0] };
                            g.u_laneop(bi, m, from, xs[0], b)
                        }))
                    }
                }
            }
            O::Shuffle => {
                let bi = Builtin::of(u32::from(i.sub));
                let k = self.mask(i.c);
                let px = self.lanes(i.a, m);
                let (bits, base) = if self.chunked {
                    // The SIMD group's lanes, from the exchange area.
                    let at = self.x_half();
                    self.x_put_lanes(at, &px, m);
                    self.x_put_bits(at, &k);
                    self.x_wait();
                    let at = self.x_read();
                    (self.b.ins().load(I32, mf(), at, XWORD), at)
                } else {
                    let bits = self.mask_bits(&k);
                    for (p, &v) in px.iter().enumerate() {
                        let sl = self.slot();
                        self.b.ins().stack_store(v, sl, self.r.bytes() * p as i32);
                    }
                    let sl = self.slot();
                    (bits, self.b.ins().stack_addr(I64, sl, 0))
                };
                // The operands as the region after the exchange has them.
                let (px, pl) = (self.lanes(i.a, m), self.lanes(i.b, M::U32));
                let l0 = if self.chunked { Some(self.b.ins().ireduce(I32, self.lane0)) } else { None };
                let size = if wide(m) { 8 } else { 4 };
                let (_, lt) = Regs::ONE.parts(m);
                let lim = if self.chunked { self.sg_lanes } else { w };
                let lim_mask = i64::from(lim - 1);
                let mut out = Vec::new();
                for l in 0..w {
                    let idx = self.extract(&pl, M::U32, l);
                    let own = self.extract(&px, m, l);
                    let lv = match l0 {
                        Some(l0) => self.b.ins().iadd_imm(l0, i64::from(l)),
                        None => self.b.ins().iconst(I32, i64::from(l)),
                    };
                    let (src, inrange, keep) = match bi {
                        Builtin::SubGroupShuffle => {
                            let ok = (lim < 32).then(|| self.b.ins().icmp_imm(IntCC::UnsignedLessThan, idx, i64::from(lim)));
                            (self.b.ins().band_imm(idx, lim_mask), ok, false)
                        }
                        Builtin::SubGroupShuffleXor => {
                            let s = self.b.ins().bxor(lv, idx);
                            let ok = (lim < 32).then(|| self.b.ins().icmp_imm(IntCC::UnsignedLessThan, s, i64::from(lim)));
                            (self.b.ins().band_imm(s, lim_mask), ok, false)
                        }
                        Builtin::SubGroupShuffleUp => {
                            let ok = self.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, idx, lv);
                            let s = self.b.ins().isub(lv, idx);
                            let s = self.b.ins().band_imm(s, lim_mask);
                            (s, Some(ok), true)
                        }
                        _ => {
                            let s = self.b.ins().iadd(lv, idx);
                            let ok = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, s, i64::from(lim));
                            let s = self.b.ins().band_imm(s, lim_mask);
                            (s, Some(ok), true)
                        }
                    };
                    let on = self.b.ins().ushr(bits, src);
                    let on = self.b.ins().band_imm(on, 1);
                    let on = self.b.ins().icmp_imm(IntCC::NotEqual, on, 0);
                    let ok = match inrange {
                        Some(r) => self.b.ins().band(r, on),
                        None => on,
                    };
                    let s64 = self.b.ins().uextend(I64, src);
                    let off = self.b.ins().imul_imm(s64, size);
                    let at = self.b.ins().iadd(base, off);
                    let v = self.b.ins().load(lt, mf(), at, 0);
                    let other = if keep {
                        own
                    } else if lt.is_float() {
                        if lt == F32 { self.b.ins().f32const(0.0) } else { self.b.ins().f64const(0.0) }
                    } else {
                        self.b.ins().iconst(lt, 0)
                    };
                    out.push(self.b.ins().select(ok, v, other));
                }
                Rp::L(self.assemble(m, &out))
            }
            O::Reduce => {
                let bi = Builtin::of(u32::from(i.sub));
                let k = self.mask(i.b);
                let px = self.lanes(i.a, m);
                if self.chunked {
                    // The SIMD group's lanes, from the exchange area, folded in each chunk alike.
                    let at = self.x_half();
                    self.x_put_lanes(at, &px, m);
                    self.x_put_bits(at, &k);
                    self.x_wait();
                    let at = self.x_read();
                    let word = self.b.ins().load(I32, mf(), at, XWORD);
                    let size = if wide(m) { 8 } else { 4 };
                    let (_, lt) = Regs::ONE.parts(m);
                    Rp::U(self.fold(bi, m, self.sg_lanes, &mut |g, l| {
                        let on = g.b.ins().ushr_imm(word, i64::from(l));
                        let on = g.b.ins().band_imm(on, 1);
                        let on = g.b.ins().icmp_imm(IntCC::NotEqual, on, 0);
                        let s = g.b.ins().load(lt, mf(), at, (l * size) as i32);
                        (on, g.uniform_of(s, m))
                    }))
                } else {
                    Rp::U(self.reduce_here(bi, m, i.b, i.a))
                }
            }
            O::Atomic => {
                let bi = Builtin::of(u32::from(i.sub));
                // Its old value read by no one: an exchange is a store, and an atomic whose lanes combine (a sum, a
                // minimum, a maximum) at one address the lanes' combination and one atomic, as written by hand.
                let unread = self.nuse[x as usize] == 0;
                let combined = match bi {
                    Builtin::AtomicAdd | Builtin::LocalAtomicAdd | Builtin::AtomicSub | Builtin::LocalAtomicSub => Some(Builtin::SubGroupReduceAdd),
                    Builtin::AtomicMin => Some(Builtin::SubGroupReduceMin),
                    Builtin::AtomicMax => Some(Builtin::SubGroupReduceMax),
                    _ => None,
                }
                .filter(|_| unread && i.shape == Shape::Lanes && !m.float() && matches!(self.vals[i.a as usize], Rp::U(_)));
                let combined_inc = unread
                    && i.shape == Shape::Lanes
                    && !m.float()
                    && matches!(self.vals[i.a as usize], Rp::U(_))
                    && matches!(bi, Builtin::AtomicInc | Builtin::LocalAtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicDec);
                let coalesced_add = !unread
                    && w > 1
                    && i.shape == Shape::Lanes
                    && !m.float()
                    && matches!(self.vals[i.a as usize], Rp::U(_))
                    && matches!(bi, Builtin::AtomicAdd | Builtin::LocalAtomicAdd | Builtin::AtomicInc | Builtin::LocalAtomicInc)
                    && (matches!(bi, Builtin::AtomicInc | Builtin::LocalAtomicInc) || matches!(self.vals[i.b as usize], Rp::U(_)));
                if bi == Builtin::AtomicLoad || self.leaves_word(bi, i.b) {
                    // A load, or an atomic that leaves its word (`or 0`): a load, each lane's.
                    match self.vals[i.a as usize].clone() {
                        Rp::U(a) => {
                            let a = if i.shape == Shape::Uniform { a } else { self.guarded(a, i.d) };
                            Rp::U(self.load_u(m, a, 0))
                        }
                        _ => Rp::L(self.load_lanes(m, i.a, i.d)),
                    }
                } else if unread && matches!(bi, Builtin::AtomicXchg | Builtin::AtomicStore) {
                    self.store_of(m, i.a, i.b, i.d);
                    Rp::None
                } else if let Some(rb) = combined {
                    // This chunk's lanes combined (each chunk's atomic its own), to the scratch area with no lane.
                    let r = self.reduce_here(rb, m, i.d, i.b);
                    let a = self.u(i.a);
                    let a = self.guarded(a, i.d);
                    let y = self.konst_u(m, 0);
                    self.atomic_u(bi, m, a, r, y);
                    Rp::None
                } else if combined_inc {
                    let full = self.all(i.d);
                    let cnt = if full {
                        self.b.ins().iconst(I64, i64::from(w))
                    } else {
                        let k = self.mask(i.d);
                        let bits = self.mask_bits(&k);
                        let pc = self.b.ins().popcnt(bits);
                        self.b.ins().uextend(I64, pc)
                    };
                    let add_bi = match bi {
                        Builtin::AtomicInc => Builtin::AtomicAdd,
                        Builtin::LocalAtomicInc => Builtin::LocalAtomicAdd,
                        Builtin::AtomicDec => Builtin::AtomicSub,
                        _ => Builtin::LocalAtomicSub,
                    };
                    let a = self.u(i.a);
                    let a = self.guarded(a, i.d);
                    let y = self.konst_u(m, 0);
                    self.atomic_u(add_bi, m, a, cnt, y);
                    Rp::None
                } else if coalesced_add {
                    // Coalesce `w` uniform-address uniform-delta `atomic_add`/`atomic_inc` lanes with return value
                    // into ONE atomic `fetch_add(x * popcnt(mask))` + per-lane prefix offset (matching AOT Rust).
                    let add_bi = if matches!(bi, Builtin::LocalAtomicAdd | Builtin::LocalAtomicInc) {
                        Builtin::LocalAtomicAdd
                    } else {
                        Builtin::AtomicAdd
                    };
                    let ptr = self.u(i.a);
                    let xv = if matches!(bi, Builtin::AtomicInc | Builtin::LocalAtomicInc) {
                        self.konst_u(m, 1)
                    } else {
                        self.u(i.b)
                    };
                    let full = self.all(i.d);
                    if full {
                        let wv = self.b.ins().iconst(I64, i64::from(w));
                        let total = self.b.ins().imul(xv, wv);
                        let y = self.konst_u(m, 0);
                        let o = self.atomic_u(add_bi, m, ptr, total, y);
                        let mut xs = Vec::with_capacity(w as usize);
                        for j in 0..w {
                            let oj = if j == 0 {
                                o
                            } else {
                                let dj = self.b.ins().imul_imm(xv, i64::from(j));
                                self.b.ins().iadd(o, dj)
                            };
                            let oj = norm_u(&mut self.b, m, oj);
                            xs.push(self.lane_scalar(oj, m));
                        }
                        Rp::L(self.assemble(m, &xs))
                    } else {
                        let k = self.mask(i.d);
                        let bits = self.mask_bits(&k);
                        let pc = self.b.ins().popcnt(bits);
                        let cnt = self.b.ins().uextend(I64, pc);
                        let total = self.b.ins().imul(xv, cnt);
                        let go = self.b.create_block();
                        let skip = self.b.create_block();
                        let join = self.b.create_block();
                        let o_param = self.b.append_block_param(join, I64);
                        self.b.ins().brif(bits, go, &[], skip, &[]);
                        self.b.switch_to_block(go);
                        self.splats.clear();
                        self.masks64.clear();
                        let y = self.konst_u(m, 0);
                        let o_val = self.atomic_u(add_bi, m, ptr, total, y);
                        self.b.ins().jump(join, &[BlockArg::Value(o_val)]);
                        self.b.switch_to_block(skip);
                        self.splats.clear();
                        self.masks64.clear();
                        let z = self.b.ins().iconst(I64, 0);
                        self.b.ins().jump(join, &[BlockArg::Value(z)]);
                        self.b.switch_to_block(join);
                        self.splats.clear();
                        self.masks64.clear();
                        let mut xs = Vec::with_capacity(w as usize);
                        for j in 0..w {
                            let oj = if j == 0 {
                                o_param
                            } else {
                                let pre = self.b.ins().band_imm(bits, ((1u32 << j) - 1) as i32 as i64);
                                let c = self.b.ins().popcnt(pre);
                                let c64 = self.b.ins().uextend(I64, c);
                                let dj = self.b.ins().imul(xv, c64);
                                self.b.ins().iadd(o_param, dj)
                            };
                            let oj = norm_u(&mut self.b, m, oj);
                            xs.push(self.lane_scalar(oj, m));
                        }
                        let res = self.assemble(m, &xs);
                        let km = self.mask_for(i.d, m);
                        let masked: Vec<Value> = res.into_iter().zip(km).map(|(v, mk)| self.b.ins().band(v, mk)).collect();
                        Rp::L(masked)
                    }
                } else if i.shape == Shape::Uniform && self.chunked {
                    // Once for the SIMD group: by the chunk that has its first lane of the mask, whose result every
                    // chunk reads.
                    let k = self.mask(i.d);
                    let at = self.x_half();
                    self.x_put_bits(at, &k);
                    self.x_wait();
                    let at = self.x_read();
                    let word = self.b.ins().load(I32, mf(), at, XWORD);
                    let lead = self.x_lead(word);
                    let some = self.b.ins().icmp_imm(IntCC::NotEqual, word, 0);
                    let mine = self.b.ins().icmp(IntCC::Equal, lead, self.lane0);
                    let go = self.b.ins().band(some, mine);
                    let rt = uty(m);
                    let [does, skip, zero, keep] = std::array::from_fn(|_| self.b.create_block());
                    self.b.ins().brif(go, does, &[], skip, &[]);
                    self.b.switch_to_block(does);
                    let p = self.u(i.a);
                    let xv = if i.b != NONE { self.u(i.b) } else { self.konst_u(m, 0) };
                    let yv = if i.c != NONE { self.u(i.c) } else { self.konst_u(m, 0) };
                    let r = self.atomic_u(bi, m, p, xv, yv);
                    // The leader's result at the half's first place, for every chunk; with no lane of the mask,
                    // every chunk's 0.
                    let r64 = if rt == I64 { r } else { self.b.ins().bitcast(if rt == F32 { I32 } else { I64 }, MemFlags::new(), r) };
                    let r64 = if self.b.func.dfg.value_type(r64) == I32 { self.b.ins().uextend(I64, r64) } else { r64 };
                    let at2 = self.x_half();
                    self.b.ins().store(mf(), r64, at2, 0);
                    self.b.ins().jump(keep, &[]);
                    self.b.switch_to_block(skip);
                    self.b.ins().brif(some, keep, &[], zero, &[]);
                    self.b.switch_to_block(zero);
                    let at2 = self.x_half();
                    let z = self.b.ins().iconst(I64, 0);
                    self.b.ins().store(mf(), z, at2, 0);
                    self.b.ins().jump(keep, &[]);
                    self.b.switch_to_block(keep);
                    self.x_wait();
                    let at2 = self.x_read();
                    let r = self.b.ins().load(I64, mf(), at2, 0);
                    Rp::U(if rt == I64 {
                        r
                    } else {
                        let r = if rt == F32 { self.b.ins().ireduce(I32, r) } else { r };
                        self.b.ins().bitcast(rt, MemFlags::new(), r)
                    })
                } else if i.shape == Shape::Uniform {
                    let p = self.u(i.a);
                    let xv = if i.b != NONE { self.u(i.b) } else { self.konst_u(m, 0) };
                    let yv = if i.c != NONE { self.u(i.c) } else { self.konst_u(m, 0) };
                    Rp::U(self.atomic_u(bi, m, p, xv, yv))
                } else {
                    let pa = self.lane_addrs(i.a);
                    let xu = if i.b != NONE && matches!(self.vals[i.b as usize], Rp::U(_)) { Some(self.u(i.b)) } else { None };
                    let px = if i.b != NONE && xu.is_none() { Some(self.lanes(i.b, m)) } else { None };
                    let yu = if i.c != NONE && matches!(self.vals[i.c as usize], Rp::U(_)) { Some(self.u(i.c)) } else { None };
                    let py = if i.c != NONE && yu.is_none() { Some(self.lanes(i.c, m)) } else { None };
                    let full = self.all(i.d);
                    if unread {
                        let mut emit = |g: &mut Self, j: u32| {
                            let a = g.lane_addr(&pa, j);
                            let xv = match (xu, &px) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = g.extract(p, m, j);
                                    g.uniform_of(s, m)
                                }
                                _ => g.konst_u(m, 0),
                            };
                            let yv = match (yu, &py) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = g.extract(p, m, j);
                                    g.uniform_of(s, m)
                                }
                                _ => g.konst_u(m, 0),
                            };
                            g.atomic_u(bi, m, a, xv, yv);
                        };
                        if full {
                            for j in 0..w {
                                emit(self, j);
                            }
                        } else {
                            let k = self.mask(i.d);
                            self.each_lane(&k, &mut emit);
                        }
                        Rp::None
                    } else if full {
                        let mut xs = Vec::with_capacity(w as usize);
                        for j in 0..w {
                            let a = self.lane_addr(&pa, j);
                            let xv = match (xu, &px) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = self.extract(p, m, j);
                                    self.uniform_of(s, m)
                                }
                                _ => self.konst_u(m, 0),
                            };
                            let yv = match (yu, &py) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = self.extract(p, m, j);
                                    self.uniform_of(s, m)
                                }
                                _ => self.konst_u(m, 0),
                            };
                            let old = self.atomic_u(bi, m, a, xv, yv);
                            xs.push(self.lane_scalar(old, m));
                        }
                        Rp::L(self.assemble(m, &xs))
                    } else {
                        let k = self.mask(i.d);
                        let slot = self.slot();
                        let size = if wide(m) { 8 } else { 4 };
                        // Each running lane's in order, its old value to the slot.
                        let z = self.zero_lanes(m);
                        for (p, &v) in z.iter().enumerate() {
                            self.b.ins().stack_store(v, slot, self.r.bytes() * p as i32);
                        }
                        self.each_lane(&k, &mut |g, j| {
                            let a = g.lane_addr(&pa, j);
                            let xv = match (xu, &px) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = g.extract(p, m, j);
                                    g.uniform_of(s, m)
                                }
                                _ => g.konst_u(m, 0),
                            };
                            let yv = match (yu, &py) {
                                (Some(u), _) => u,
                                (None, Some(p)) => {
                                    let s = g.extract(p, m, j);
                                    g.uniform_of(s, m)
                                }
                                _ => g.konst_u(m, 0),
                            };
                            let old = g.atomic_u(bi, m, a, xv, yv);
                            let s = g.lane_scalar(old, m);
                            g.b.ins().stack_store(s, slot, (j * size) as i32);
                        });
                        let (n, t) = self.r.parts(m);
                        Rp::L(if w == 1 {
                            let (_, lt) = Regs::ONE.parts(m);
                            vec![self.b.ins().stack_load(lt, slot, 0)]
                        } else {
                            (0..n).map(|p| self.b.ins().stack_load(t, slot, self.r.bytes() * p as i32)).collect()
                        })
                    }
                }
            }
            O::Agree => {
                // A chunk's decision is its SIMD group's (the leading chunk's) before the groups compare theirs.
                let d = self.u(i.c);
                let d = if self.chunked { self.x_leader(d, i.d) } else { d };
                let node = self.b.ins().iconst(I64, i64::from(i.a));
                let site = self.b.ins().iconst(I64, i64::from(i.b));
                let sg = self.sg;
                if self.chunked {
                    // Once for the SIMD group: by its first chunk with a lane.
                    let live = self.b.ins().uload32(mf(), sg, self.pl.live);
                    let first = self.b.ins().ctz(live);
                    let first = self.b.ins().band_imm(first, !(i64::from(self.w) - 1));
                    let mine = self.b.ins().icmp(IntCC::Equal, first, self.lane0);
                    let (call, join) = (self.b.create_block(), self.b.create_block());
                    self.b.ins().brif(mine, call, &[], join, &[]);
                    self.b.switch_to_block(call);
                    self.helper(H_AGREE, 4, 0, &[sg, node, d, site]);
                    self.b.ins().jump(join, &[]);
                    self.b.switch_to_block(join);
                } else {
                    self.helper(H_AGREE, 4, 0, &[sg, node, d, site]);
                }
                self.check_failed();
                if m == M::VOID { Rp::None } else { Rp::U(d) }
            }
            // A chunked kernel's barrier and poll are its SIMD group's, once its chunks are all at them.
            O::Bar if self.chunked => {
                self.split(ACT_BAR | i64::from(i.a) << 8);
                Rp::None
            }
            O::Bar => {
                let site = self.b.ins().iconst(I64, i64::from(i.a));
                let sg = self.sg;
                self.helper(H_BAR, 2, 0, &[sg, site]);
                Rp::None
            }
            // At the group's width its lanes run in step: what one wrote, the others read after it; a chunk's region
            // ends, and the next starts once the others have run theirs.
            O::SgBar => {
                if self.chunked {
                    self.split(ACT_NONE);
                }
                Rp::None
            }
            O::Yield if self.chunked => {
                self.split(ACT_YIELD);
                Rp::None
            }
            O::Yield => {
                let sg = self.sg;
                self.helper(H_YIELD, 1, 0, &[sg]);
                Rp::None
            }
            O::Clock => {
                let t = self.helper(H_CLOCK, 0, 1, &[])[0];
                Rp::U(norm_u(&mut self.b, i.m, t))
            }
            O::Prefetch => {
                // Non-faulting L1 read prefetch (`prefetcht0` on x64, `prfm pldl1keep` on AArch64):
                // emit for uniform and strided/contiguous addresses (zero lane-extract overhead).
                // For unstrided per-lane gather addresses, match AOT preludes (`neon/w*.rs` is a no-op
                // to avoid saturating issue width with `W` scalar extract+mul+add+prfm ops; x86-64
                // prefetches lane 0 as a lightweight single-op hint without 512-bit extract churn).
                match self.rp(i.a) {
                    Rp::U(a) => {
                        self.b.ins().prefetch(a);
                    }
                    _ if self.sme => {}
                    _ => {
                        if let Some((at, step)) = self.strided(i.a) {
                            let step_abs = step.unsigned_abs();
                            let stride_lanes = if step_abs == 0 {
                                w
                            } else {
                                (64 / step_abs).clamp(1, u64::from(w)) as u32
                            };
                            let mut j = 0u32;
                            while j < w {
                                let a = if j == 0 { at } else { self.b.ins().iadd_imm(at, step * i64::from(j)) };
                                self.b.ins().prefetch(a);
                                j += stride_lanes;
                            }
                        } else if let Some(a) = self.based(i.a) {
                            if a.iota {
                                let stride_lanes = (64 / a.scale.max(1)).clamp(1, u64::from(w)) as u32;
                                let mut j = 0u32;
                                while j < w {
                                    let p = if j == 0 { a.base } else { self.b.ins().iadd_imm(a.base, (u64::from(j) * a.scale) as i64) };
                                    self.b.ins().prefetch(p);
                                    j += stride_lanes;
                                }
                            } else if cfg!(target_arch = "x86_64") {
                                let o = self.extract(&a.idx, a.from, 0);
                                let o = if a.from.signed() { self.b.ins().sextend(I64, o) } else { self.b.ins().uextend(I64, o) };
                                let o = self.times(o, a.scale);
                                let p = self.b.ins().iadd(a.base, o);
                                self.b.ins().prefetch(p);
                            }
                        } else if cfg!(target_arch = "x86_64") {
                            let pa = self.lanes(i.a, M::PTR);
                            let p = if w == 1 { pa[0] } else { self.extract(&pa, M::PTR, 0) };
                            self.b.ins().prefetch(p);
                        }
                    }
                }
                Rp::None
            }
            O::LanesAllEqual => match self.rp(i.a) {
                Rp::U(_) => Rp::U(self.b.ins().iconst(I64, 1)),
                Rp::L(p) if w == 1 => {
                    let _ = p;
                    Rp::U(self.b.ins().iconst(I64, 1))
                }
                Rp::L(p) if self.all(i.b) => {
                    // Full mask: compare every lane against lane 0 (zero horizontal reductions).
                    let v0 = self.extract(&p, M::U32, 0);
                    let sp = self.b.ins().splat(self.r.i32s(), v0);
                    let mut diff = self.b.ins().bxor(p[0], sp);
                    for &x in &p[1..] {
                        let d = self.b.ins().bxor(x, sp);
                        diff = self.b.ins().bor(diff, d);
                    }
                    let any = self.b.ins().vany_true(diff);
                    let eq = self.b.ins().icmp_imm(IntCC::Equal, any, 0);
                    Rp::U(self.b.ins().uextend(I64, eq))
                }
                Rp::L(p) => {
                    // Partial mask: single active-lane max reduction, then XOR against active lanes (1 reduction instead of 2).
                    let v0 = self.reduce_lanes(Builtin::SubGroupReduceMax, M::U32, i.b, p.clone());
                    let v0 = self.b.ins().ireduce(I32, v0);
                    let sp = self.b.ins().splat(self.r.i32s(), v0);
                    let k = self.mask(i.b);
                    let d0 = self.b.ins().bxor(p[0], sp);
                    let mut diff = self.b.ins().band(k[0], d0);
                    for (&x, &km) in p[1..].iter().zip(&k[1..]) {
                        let d = self.b.ins().bxor(x, sp);
                        let masked = self.b.ins().band(km, d);
                        diff = self.b.ins().bor(diff, masked);
                    }
                    let any = self.b.ins().vany_true(diff);
                    let eq = self.b.ins().icmp_imm(IntCC::Equal, any, 0);
                    Rp::U(self.b.ins().uextend(I64, eq))
                }
                r => return Err(Error(format!("all_equal of {r:?}"))),
            },
            O::MatrixGemm => {
                let kind = self.u(i.a);
                let k = self.mask(i.c);
                let desc = self.lane_addrs(i.b);
                self.each_lane(&k, &mut |g, j| {
                    let dp = g.lane_addr(&desc, j);
                    g.helper(H_GEMM_TILE, 2, 0, &[kind, dp]);
                });
                Rp::None
            }
            O::MatrixSgMma => {
                let cs = self.lane_addrs(i.a);
                let as_ = self.lane_addrs(i.b);
                let bs = self.lane_addrs(i.c);
                let sl = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 3 * w * 8, 3));
                for j in 0..w {
                    let cp = self.lane_addr(&cs, j);
                    let ap = self.lane_addr(&as_, j);
                    let bp = self.lane_addr(&bs, j);
                    self.b.ins().stack_store(cp, sl, (j * 8) as i32);
                    self.b.ins().stack_store(ap, sl, ((w + j) * 8) as i32);
                    self.b.ins().stack_store(bp, sl, ((2 * w + j) * 8) as i32);
                }
                let c_base = self.b.ins().stack_addr(I64, sl, 0);
                let a_base = self.b.ins().stack_addr(I64, sl, (w * 8) as i32);
                let b_base = self.b.ins().stack_addr(I64, sl, (2 * w * 8) as i32);
                let wv = self.b.ins().iconst(I64, i64::from(w));
                if self.chunked {
                    let (sg, lane0) = (self.sg, self.lane0);
                    self.helper(H_SG_MMA_PUT, 6, 0, &[sg, lane0, wv, c_base, a_base, b_base]);
                    self.split(ACT_MMA | i64::from(i.sub) << 8);
                } else {
                    let kind = self.b.ins().iconst(I64, i64::from(i.sub));
                    self.helper(H_SG_MMA, 5, 0, &[kind, wv, c_base, a_base, b_base]);
                }
                Rp::None
            }
            O::Call => {
                let callee = &self.ssa.funcs[i.a as usize];
                // The frame's advance: past the body the call is in (the extra word after its arguments).
                let region = self.f.extra[(i.b + i.c) as usize];
                let fp = self.b.ins().iadd_imm(self.fp, i64::from(region) * 32);
                let mut args = vec![self.sg, fp, self.lane0];
                args.extend(self.mask(i.d));
                let vals: Vec<V> = self.f.args_of(i).to_vec();
                for (k, &v) in vals.iter().enumerate() {
                    let (am, sh) = callee.args[k];
                    match sh {
                        Shape::Uniform => args.push(self.u(v)),
                        _ => args.extend(self.lanes(v, am)),
                    }
                }
                let fr = self.callees[i.a as usize];
                let call = self.b.ins().call(fr, &args);
                let res = self.b.inst_results(call).to_vec();
                if self.can_fail[i.a as usize] {
                    self.check_failed();
                }
                match callee.ret.1 {
                    Shape::Uniform => Rp::U(res[0]),
                    Shape::Lanes => Rp::L(res),
                    _ => Rp::None,
                }
            }
            O::Jump => {
                let to = i.a as usize;
                let targs: Vec<V> = self.f.args_of(i).to_vec();
                let params: Vec<V> = self.f.blocks[to].params.clone();
                let mut each = Vec::new();
                for (&a, &p) in targs.iter().zip(&params) {
                    let pi = self.f.inst(p);
                    let (kind, vs) = match pi.shape {
                        Shape::Uniform if self.counted.contains_key(&p) => {
                            let k = self.counted[&p].1;
                            let l = self.lin(a).plus(Lin::konst(-k));
                            (0, vec![self.sum(&l)])
                        }
                        Shape::Uniform => (0, vec![self.u(a)]),
                        Shape::Lanes => (1, self.lanes(a, pi.m)),
                        Shape::Mask => (2, self.mask(a)),
                        Shape::None => continue,
                    };
                    each.push((p, kind, vs));
                }
                if self.resume[to] {
                    // A block that starts a region: the values it reads, and its parameters, kept for it.
                    let k = self.reg(crate::ssa::Lab::Join(to));
                    let live = self.live_in(to);
                    self.save(&live);
                    for (p, kind, vs) in &each {
                        self.save_parts(*p, *kind, vs);
                    }
                    self.leave(k as i64, ACT_NONE);
                    return Ok(Rp::None);
                }
                let ba: Vec<BlockArg> = each.into_iter().flat_map(|(_, _, vs)| vs).map(BlockArg::Value).collect();
                self.b.ins().jump(self.blocks[to], &ba);
                Rp::None
            }
            O::Br if !(self.chunked && self.group_dec[self.cur_block]) && {
                let mut c = i.a;
                while !self.reloaded.contains(&(self.region, c)) && self.f.inst(c).op == O::Cast && self.f.inst(c).shape == Shape::Uniform {
                    c = self.f.inst(c).a;
                }
                !self.reloaded.contains(&(self.region, c)) && self.count_tests.contains_key(&c)
            } => {
                // A counted loop's test: its counter's next value (`k + 1 - N`) not 0.
                let mut c = i.a;
                while self.f.inst(c).op == O::Cast && self.f.inst(c).shape == Shape::Uniform {
                    c = self.f.inst(c).a;
                }
                let t = *self.f.inst(c);
                let k = self.counted[&self.count_tests[&c]].1;
                let l = self.lin(t.a).plus(Lin::konst(-k));
                let n = self.sum(&l);
                self.b.ins().brif(n, self.blocks[i.b as usize], &[], self.blocks[i.c as usize], &[]);
                Rp::None
            }
            O::Br => {
                let c = self.decided(i.a, i.d);
                let c = self.cond(c);
                match self.known(c) {
                    // A known decision: a jump (Cranelift's mid-end keeps a branch on a constant).
                    Some(k) => {
                        let t = if k != 0 { i.b } else { i.c };
                        self.b.ins().jump(self.blocks[t as usize], &[]);
                    }
                    None => {
                        // On whether a lane of a mask is on, at 4 lanes or more: a test of its lanes themselves.
                        let any = *self.f.inst(i.a);
                        let group = self.chunked && self.group_dec[self.cur_block];
                        let c = if any.op == O::Any && !self.reloaded.contains(&(self.region, i.a)) && self.w >= 4 && !group && !self.sme { self.any_nonzero(any.a) } else { c };
                        self.b.ins().brif(c, self.blocks[i.b as usize], &[], self.blocks[i.c as usize], &[]);
                    }
                }
                Rp::None
            }
            O::Switch => {
                let xv = self.decided(i.a, i.d);
                let mut sw = cranelift_frontend::Switch::new();
                for (val, t) in self.f.labels(i) {
                    sw.set_entry(u128::from(val), self.blocks[t as usize]);
                }
                sw.emit(&mut self.b, xv, self.blocks[self.f.default_of(i) as usize]);
                Rp::None
            }
            O::Ret | O::Halt if self.chunked => {
                self.leave(NEXT_END, ACT_NONE);
                Rp::None
            }
            O::Ret => {
                let (rm, sh) = self.f.ret;
                let vs: Vec<Value> = match sh {
                    Shape::Uniform => vec![self.u(i.a)],
                    Shape::Lanes => self.lanes(i.a, rm),
                    _ => vec![],
                };
                if self.sme {
                    self.b.ins().sme_smstop(1);
                }
                self.b.ins().return_(&vs);
                Rp::None
            }
            O::Halt => {
                if self.sme {
                    self.b.ins().sme_smstop(1);
                }
                self.b.ins().return_(&[]);
                Rp::None
            }
        })
    }

    fn norm32_if(&mut self, m: M, v: Value) -> Value {
        if wide(m) || m.float() { v } else { self.norm32(m, v) }
    }
}
