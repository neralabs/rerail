//! Direct 512-bit Streaming SVE2 (`w = 16`, ACLE `<arm_sme.h>`) C code generator from `ssa::Ssa`
//! for Apple M4/M5 (and ARMv9 SME2) CPUs.
//!
//! Why C (`__arm_locally_streaming` / `__arm_streaming` + `<arm_sme.h>`) instead of Rust?
//! - On Apple Silicon (`aarch64-apple-darwin`), plain non-streaming SVE faults (`SIGILL`), NEON
//!   instructions are illegal inside streaming mode (`smstart sm`), and `rustc` does not yet emit
//!   ACLE Streaming SVE2 codegen.
//! - Apple Clang (`-march=armv8.6-a+sme2 -O3`) natively compiles `__arm_locally_streaming` functions
//!   with full 512-bit `z0..z31` and `p0..p15` register allocation, ONE `smstart sm` at kernel entry
//!   and ONE `smstop sm` at kernel exit, and zero NEON instructions.
//! - Every 32-bit lane vector occupies 1 `z` register (`svuint32_t` / `svfloat32_t`, 16 lanes),
//!   every 64-bit lane vector occupies 2 `z` registers (`svuint64_t` / `svfloat64_t`, 8+8 lanes),
//!   and every 16-lane mask occupies 1 predicate register (`svbool_t`).
//! - Contiguous unit-stride accesses emit single predicated `svld1` / `svst1` instructions;
//!   non-contiguous gathers/scatters use legal Streaming SVE2 scalar-to-stack sequences (since SVE
//!   gather/scatter is illegal in streaming mode).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use crate::Error;
use crate::k::{Builtin, M, Op, View};
use crate::ssa::{Func, Inst, NONE, O, Shape, Ssa, V};

type R<T> = Result<T, Error>;

const W: u32 = 16;
const SG: u32 = crate::run::W as u32;
const END_REG: u32 = u32::MAX;

fn err<T>(msg: impl std::fmt::Display) -> R<T> {
    Err(Error(format!("sme2_c: {msg}")))
}

fn wide(m: M) -> bool {
    m.bytes() == 8 && !m.is_agg()
}

/// Shared C header + Streaming SVE2 runtime helpers emitted once at the top of a generated `.c` file.
pub fn c_prelude() -> &'static str {
    r#"// Generated 512-bit Streaming SVE2 (w=16) kernels from rerail-ukl-vec (sme2_c.rs). Do not edit.
#include <arm_sme.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include <stdlib.h>

typedef struct UklLaunch {
    uint32_t group[3];
    uint32_t block[3];
    uint32_t groups[3];
} UklLaunch;

typedef struct UklSmeScratch {
    uint8_t *buf;
    size_t cap;
} UklSmeScratch;

typedef union UklPack16 {
    uint64_t u64[8];
    uint32_t u32[16];
    float f32[16];
} UklPack16;

static _Thread_local UklSmeScratch ukl_sme_scratch = { NULL, 0 };

static uint8_t *ukl_sme_get_scratch(size_t need) {
    if (need == 0) return NULL;
    if (ukl_sme_scratch.cap < need) {
        size_t cap = need < 4096 ? 4096 : need;
        uint8_t *p = NULL;
        if (posix_memalign((void**)&p, 64, cap) != 0) return NULL;
        free(ukl_sme_scratch.buf);
        ukl_sme_scratch.buf = p;
        ukl_sme_scratch.cap = cap;
    }
    return ukl_sme_scratch.buf;
}

static inline uint32_t ukl_ld_u8(uint64_t p) __arm_streaming { uint8_t v; memcpy(&v, (const void*)(uintptr_t)p, 1); return (uint32_t)v; }
static inline int32_t  ukl_ld_i8(uint64_t p) __arm_streaming { int8_t v; memcpy(&v, (const void*)(uintptr_t)p, 1); return (int32_t)v; }
static inline uint32_t ukl_ld_u16(uint64_t p) __arm_streaming { uint16_t v; memcpy(&v, (const void*)(uintptr_t)p, 2); return (uint32_t)v; }
static inline int32_t  ukl_ld_i16(uint64_t p) __arm_streaming { int16_t v; memcpy(&v, (const void*)(uintptr_t)p, 2); return (int32_t)v; }
static inline uint32_t ukl_ld_u32(uint64_t p) __arm_streaming { uint32_t v; memcpy(&v, (const void*)(uintptr_t)p, 4); return v; }
static inline int32_t  ukl_ld_i32(uint64_t p) __arm_streaming { int32_t v; memcpy(&v, (const void*)(uintptr_t)p, 4); return v; }
static inline uint64_t ukl_ld_u64(uint64_t p) __arm_streaming { uint64_t v; memcpy(&v, (const void*)(uintptr_t)p, 8); return v; }
static inline int64_t  ukl_ld_i64(uint64_t p) __arm_streaming { int64_t v; memcpy(&v, (const void*)(uintptr_t)p, 8); return v; }
static inline float    ukl_ld_f32(uint64_t p) __arm_streaming { float v; memcpy(&v, (const void*)(uintptr_t)p, 4); return v; }
static inline double   ukl_ld_f64(uint64_t p) __arm_streaming { double v; memcpy(&v, (const void*)(uintptr_t)p, 8); return v; }

static inline void ukl_st_u8(uint64_t p, uint32_t x) __arm_streaming { uint8_t v = (uint8_t)x; memcpy((void*)(uintptr_t)p, &v, 1); }
static inline void ukl_st_u16(uint64_t p, uint32_t x) __arm_streaming { uint16_t v = (uint16_t)x; memcpy((void*)(uintptr_t)p, &v, 2); }
static inline void ukl_st_u32(uint64_t p, uint32_t x) __arm_streaming { memcpy((void*)(uintptr_t)p, &x, 4); }
static inline void ukl_st_u64(uint64_t p, uint64_t x) __arm_streaming { memcpy((void*)(uintptr_t)p, &x, 8); }
static inline void ukl_st_f32(uint64_t p, float x) __arm_streaming { memcpy((void*)(uintptr_t)p, &x, 4); }
static inline void ukl_st_f64(uint64_t p, double x) __arm_streaming { memcpy((void*)(uintptr_t)p, &x, 8); }

static inline void ukl_copy_bytes(uint64_t to, uint64_t from, size_t n) __arm_streaming {
    uint8_t *d = (uint8_t*)(uintptr_t)to;
    const uint8_t *s = (const uint8_t*)(uintptr_t)from;
    if (d == s || n == 0) return;
    if (d < s || d >= s + n) {
        size_t i = 0;
        for (; i + 8 <= n; i += 8) {
            uint64_t v;
            memcpy(&v, s + i, 8);
            memcpy(d + i, &v, 8);
        }
        if (i + 4 <= n) {
            uint32_t v;
            memcpy(&v, s + i, 4);
            memcpy(d + i, &v, 4);
            i += 4;
        }
        if (i + 2 <= n) {
            uint16_t v;
            memcpy(&v, s + i, 2);
            memcpy(d + i, &v, 2);
            i += 2;
        }
        if (i < n) d[i] = s[i];
    } else {
        for (size_t i = n; i > 0; --i) d[i - 1] = s[i - 1];
    }
}

static inline void ukl_zero_bytes(uint64_t to, size_t n) __arm_streaming {
    uint8_t *d = (uint8_t*)(uintptr_t)to;
    size_t i = 0;
    uint64_t z64 = 0ull;
    for (; i + 8 <= n; i += 8) memcpy(d + i, &z64, 8);
    if (i + 4 <= n) { uint32_t z32 = 0u; memcpy(d + i, &z32, 4); i += 4; }
    if (i + 2 <= n) { uint16_t z16 = 0u; memcpy(d + i, &z16, 2); i += 2; }
    if (i < n) d[i] = 0u;
}

static const _Alignas(64) uint32_t UKL_BIT16[16] = {
    1u, 2u, 4u, 8u, 16u, 32u, 64u, 128u,
    256u, 512u, 1024u, 2048u, 4096u, 8192u, 16384u, 32768u
};

static inline bool ukl_all16(svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    return !svptest_any(pt, svnot_b_z(pt, m));
}

static inline uint32_t ukl_bits16(svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    return (uint32_t)svaddv_u32(m, svld1_u32(pt, UKL_BIT16));
}

static inline uint32_t ukl_first16(svbool_t m) __arm_streaming {
    uint32_t b = ukl_bits16(m);
    return b == 0u ? 0u : (uint32_t)__builtin_ctz(b);
}

static inline float ukl_f32_of_u32(uint32_t x) __arm_streaming { float f; memcpy(&f, &x, 4); return f; }
static inline uint32_t ukl_u32_of_f32(float f) __arm_streaming { uint32_t x; memcpy(&x, &f, 4); return x; }
static inline double ukl_f64_of_u64(uint64_t x) __arm_streaming { double d; memcpy(&d, &x, 8); return d; }
static inline uint64_t ukl_u64_of_f64(double d) __arm_streaming { uint64_t x; memcpy(&x, &d, 8); return x; }

static inline float ukl_sqrt_f32_s(float x) __arm_streaming {
    return __builtin_sqrtf(x);
}

static inline double ukl_sqrt_f64_s(double x) __arm_streaming {
    return __builtin_sqrt(x);
}

static inline float ukl_fma_f32_s(float a, float b, float c) __arm_streaming {
    return __builtin_fmaf(a, b, c);
}

static inline double ukl_fma_f64_s(double a, double b, double c) __arm_streaming {
    return __builtin_fma(a, b, c);
}

static inline uint32_t ukl_clz32(uint32_t x) __arm_streaming { return x == 0u ? 32u : (uint32_t)__builtin_clz(x); }
static inline uint64_t ukl_clz64(uint64_t x) __arm_streaming { return x == 0u ? 64u : (uint64_t)__builtin_clzll(x); }

static inline svuint32_t ukl_div_u32_v(svuint32_t a, svuint32_t b, svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    svuint32_t sb = svsel_u32(svand_b_z(pt, m, svcmpne_n_u32(pt, b, 0u)), b, svdup_u32(1u));
    return svdiv_u32_x(pt, a, sb);
}

static inline svuint32_t ukl_div_s32_v(svuint32_t a, svuint32_t b, svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    svint32_t sa = svreinterpret_s32_u32(a);
    svint32_t sb = svreinterpret_s32_u32(b);
    svbool_t ok = svand_b_z(pt, m, svcmpne_n_s32(pt, sb, 0));
    svbool_t ovf = svand_b_z(pt, svcmpeq_n_s32(pt, sa, INT32_MIN), svcmpeq_n_s32(pt, sb, -1));
    svint32_t safe_b = svsel_s32(svbic_b_z(pt, ok, ovf), sb, svdup_s32(1));
    return svreinterpret_u32_s32(svdiv_s32_x(pt, sa, safe_b));
}

static inline svuint32_t ukl_rem_u32_v(svuint32_t a, svuint32_t b, svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    svuint32_t q = ukl_div_u32_v(a, b, m);
    return svmls_u32_x(pt, a, q, b);
}

static inline svuint32_t ukl_rem_s32_v(svuint32_t a, svuint32_t b, svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    svint32_t sa = svreinterpret_s32_u32(a);
    svint32_t sb = svreinterpret_s32_u32(b);
    svbool_t ok = svand_b_z(pt, m, svcmpne_n_s32(pt, sb, 0));
    svbool_t ovf = svand_b_z(pt, svcmpeq_n_s32(pt, sa, INT32_MIN), svcmpeq_n_s32(pt, sb, -1));
    svint32_t safe_b = svsel_s32(svbic_b_z(pt, ok, ovf), sb, svdup_s32(1));
    svint32_t q = svdiv_s32_x(pt, sa, safe_b);
    svint32_t r = svmls_s32_x(pt, sa, q, safe_b);
    return svreinterpret_u32_s32(svsel_s32(ovf, svdup_s32(0), r));
}

static inline svuint32_t ukl_shuf_u32(int kind, svuint32_t x, svuint32_t d, svbool_t m) __arm_streaming {
    svbool_t pt = svptrue_b32();
    svuint32_t id = svindex_u32(0u, 1u);
    svuint32_t mx = svsel_u32(m, x, svdup_u32(0u));
    if (kind == 0) { // SubGroupShuffle
        svbool_t inr = svcmplt_n_u32(pt, d, 16u);
        return svsel_u32(inr, svtbl_u32(mx, svand_n_u32_x(pt, d, 15u)), svdup_u32(0u));
    } else if (kind == 1) { // SubGroupShuffleXor
        svuint32_t s = sveor_u32_x(pt, id, d);
        svbool_t inr = svcmplt_n_u32(pt, s, 16u);
        return svsel_u32(inr, svtbl_u32(mx, svand_n_u32_x(pt, s, 15u)), svdup_u32(0u));
    } else if (kind == 2) { // SubGroupShuffleUp
        svbool_t inr = svcmple_u32(pt, d, id);
        svuint32_t s = svsub_u32_x(pt, id, d);
        svbool_t src_on = svcmpne_n_u32(pt, svtbl_u32(svsel_u32(m, svdup_u32(1u), svdup_u32(0u)), svand_n_u32_x(pt, s, 15u)), 0u);
        return svsel_u32(svand_b_z(pt, inr, src_on), svtbl_u32(mx, svand_n_u32_x(pt, s, 15u)), x);
    } else { // SubGroupShuffleDown
        svuint32_t s = svadd_u32_x(pt, id, d);
        svbool_t inr = svcmplt_n_u32(pt, s, 16u);
        svbool_t src_on = svcmpne_n_u32(pt, svtbl_u32(svsel_u32(m, svdup_u32(1u), svdup_u32(0u)), svand_n_u32_x(pt, s, 15u)), 0u);
        return svsel_u32(svand_b_z(pt, inr, src_on), svtbl_u32(mx, svand_n_u32_x(pt, s, 15u)), x);
    }
}

static inline svfloat32_t ukl_shuf_f32(int kind, svfloat32_t x, svuint32_t d, svbool_t m) __arm_streaming {
    return svreinterpret_f32_u32(ukl_shuf_u32(kind, svreinterpret_u32_f32(x), d, m));
}
"#
}

/// Linear stride info for a value `v`: lane `j`'s value is `base + j * stride` (in `u64` / `u32`).
/// When `aos` is `Some((struct_base, field_off))` with `stride` in `{4, 8, 12, 16}` and
/// `0 <= field_off < stride`, `struct_base` points to byte 0 of lane 0's struct so hardware
/// `svld{1,2,3,4}_u32` loads active lanes with zero out-of-bounds reads and zero stack spills.
#[derive(Clone, Debug)]
struct Lin {
    base: String,
    stride: i64,
    aos: Option<(String, u32)>,
}

/// Indexed address `base + (uint64_t)zext(ix) * scale` where `ix` is a 32-bit `Shape::Lanes` value.
#[derive(Clone, Debug)]
struct IdxAt {
    base: String,
    ix: V,
    scale: u64,
}

/// Emits one kernel (its constant data, its callees, its full/partial region functions, and its
/// `extern "C"` `__arm_locally_streaming` entry `<name>_sme2_w16`) into C source.
pub fn kernel_c(prog: &crate::lower::Program, k: &crate::vector::Kernel, ssa: &Ssa) -> R<String> {
    let cv = View::new(&k.code);
    let words = cv.p(0);
    let (frame, tg, np) = (words[0], words[1], words[2] as usize);
    let params: Vec<(u32, M)> = (0..np)
        .map(|j| (words[crate::code::HEADER + 2 * j], M(words[crate::code::HEADER + 2 * j + 1])))
        .collect();
    let mut g = Gen {
        ssa,
        name: k.name.clone(),
        frame,
        tg,
        params,
        data: prog.data(),
        out: String::new(),
        uses_frame: false,
        uses_data: false,
    };
    g.emit_kernel()?;
    Ok(g.out)
}

struct Gen<'a> {
    ssa: &'a Ssa,
    name: String,
    frame: u32,
    tg: u32,
    params: Vec<(u32, M)>,
    data: &'a [u8],
    out: String,
    uses_frame: bool,
    uses_data: bool,
}

fn c_u_ty(m: M) -> R<&'static str> {
    Ok(match m {
        M::B | M::U32 => "uint32_t",
        M::I8 => "int8_t",
        M::U8 => "uint8_t",
        M::I16 => "int16_t",
        M::U16 => "uint16_t",
        M::I32 => "int32_t",
        M::I64 => "int64_t",
        M::U64 | M::PTR => "uint64_t",
        M::F32 => "float",
        M::F64 => "double",
        _ => return err(format!("uniform type {m:?}")),
    })
}

/// Whether `f` has any `O::Bar` (workgroup barrier across chunks).
fn has_bar(f: &Func) -> bool {
    f.insts.iter().any(|i| i.op == O::Bar)
}

/// Compute barrier-only regions for `f`: splits ONLY at `O::Bar` (and join blocks whose predecessors
/// end in different regions). `O::Shuffle` / `O::Reduce` / `O::Bits` do NOT split at `w = 16`.
struct BarRegions {
    /// For each block `b`, the region id at its start (`0` = entry).
    block_reg: Vec<u32>,
    /// Whether block `b` starts a new region (other than block 0).
    is_join: Vec<bool>,
    /// For each `O::Bar` instruction `x`, the region id that resumes immediately after `x`.
    after_bar: HashMap<V, u32>,
    /// Total number of regions (`>= 1`).
    num_regs: u32,
    /// For each region `r`, the ordered list of SSA values live on entry to `r` (excluding `O::Entry`).
    live_in: Vec<Vec<V>>,
    /// All SSA values that need a slot in the per-chunk `State` struct.
    saved_vals: Vec<V>,
}

fn compute_bar_regions(f: &Func) -> BarRegions {
    let nb = f.blocks.len();
    let order = crate::ssa::rpo(f);
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in f.succs(b) {
            preds[s as usize].push(b);
        }
    }
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    enum RLab {
        Start,
        AfterBar(V),
        Join(usize),
    }
    let last_bar: Vec<Option<RLab>> = (0..nb)
        .map(|b| f.blocks[b].insts.iter().rev().find(|&&x| f.inst(x).op == O::Bar).map(|&x| RLab::AfterBar(x)))
        .collect();
    let mut is_join = vec![false; nb];
    let lab: Vec<Option<RLab>> = loop {
        let mut lab: Vec<Option<RLab>> = vec![None; nb];
        let mut differ = None;
        for _ in 0..=2 * nb {
            let mut changed = false;
            differ = None;
            for &b in &order {
                let e = if b == 0 {
                    Some(RLab::Start)
                } else if is_join[b] {
                    Some(RLab::Join(b))
                } else {
                    let ends: Vec<RLab> = preds[b].iter().filter_map(|&p| last_bar[p].or(lab[p])).collect();
                    if ends.iter().any(|&x| x != ends[0]) {
                        differ = differ.or(Some(b));
                    }
                    ends.first().copied()
                };
                if lab[b] != e {
                    lab[b] = e;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        match differ {
            Some(b) => is_join[b] = true,
            None => break lab,
        }
    };

    // Assign integer region ids: 0 = Start, then each Join(b) and AfterBar(x) in RPO order.
    let mut ids: HashMap<RLab, u32> = HashMap::new();
    ids.insert(RLab::Start, 0);
    let mut next_id = 1u32;
    let mut reg_id = |l: RLab| -> u32 {
        *ids.entry(l).or_insert_with(|| {
            let r = next_id;
            next_id += 1;
            r
        })
    };
    let mut block_reg = vec![0u32; nb];
    let mut after_bar: HashMap<V, u32> = HashMap::new();
    for &b in &order {
        if let Some(l) = lab[b] {
            block_reg[b] = reg_id(l);
        }
        for &x in &f.blocks[b].insts {
            if f.inst(x).op == O::Bar {
                let r = reg_id(RLab::AfterBar(x));
                after_bar.insert(x, r);
            }
        }
    }
    let num_regs = next_id;

    // Standard liveness analysis across blocks (each block's live_in/live_out) plus at each `O::Bar`.
    let mut b_in: Vec<BTreeSet<V>> = vec![BTreeSet::new(); nb];
    let mut b_out: Vec<BTreeSet<V>> = vec![BTreeSet::new(); nb];
    loop {
        let mut changed = false;
        for &b in order.iter().rev() {
            let mut out = BTreeSet::new();
            for s in f.succs(b) {
                let su = s as usize;
                let params: HashSet<V> = f.blocks[su].params.iter().copied().collect();
                for &v in &b_in[su] {
                    if !params.contains(&v) {
                        out.insert(v);
                    }
                }
            }
            let mut cur = out.clone();
            for &x in f.blocks[b].insts.iter().rev() {
                cur.remove(&x);
                for u in crate::ssa::reads(f, x) {
                    if !matches!(f.inst(u).op, O::Const | O::Entry | O::AllLanes | O::NoLanes) {
                        cur.insert(u);
                    }
                }
            }
            for &p in &f.blocks[b].params {
                if !matches!(f.inst(p).op, O::Const | O::Entry | O::AllLanes | O::NoLanes) {
                    // Block params ARE live-in to `b`!
                    if b_in[b].contains(&p) || cur.contains(&p) {
                        cur.insert(p);
                    }
                }
            }
            if out != b_out[b] || cur != b_in[b] {
                b_out[b] = out;
                b_in[b] = cur;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut live_in: Vec<Vec<V>> = vec![Vec::new(); num_regs as usize];
    let mut saved: BTreeSet<V> = BTreeSet::new();
    for &b in &order {
        if is_join[b] {
            let r = block_reg[b] as usize;
            let mut set: BTreeSet<V> = b_in[b].clone();
            for &p in &f.blocks[b].params {
                set.insert(p);
            }
            let v: Vec<V> = set.into_iter().filter(|&x| f.inst(x).shape != Shape::None).collect();
            saved.extend(v.iter().copied());
            live_in[r] = v;
        }
        // Walk backwards through `b` to find liveness right after each `O::Bar`.
        let mut cur = b_out[b].clone();
        for &x in f.blocks[b].insts.iter().rev() {
            if f.inst(x).op == O::Bar {
                let r = after_bar[&x] as usize;
                let v: Vec<V> = cur.iter().copied().filter(|&v| f.inst(v).shape != Shape::None).collect();
                saved.extend(v.iter().copied());
                live_in[r] = v;
            }
            cur.remove(&x);
            for u in crate::ssa::reads(f, x) {
                if !matches!(f.inst(u).op, O::Const | O::Entry | O::AllLanes | O::NoLanes) {
                    cur.insert(u);
                }
            }
        }
    }

    BarRegions {
        block_reg,
        is_join,
        after_bar,
        num_regs,
        live_in,
        saved_vals: saved.into_iter().collect(),
    }
}

impl<'a> Gen<'a> {
    fn emit_kernel(&mut self) -> R<()> {
        let ssa = self.ssa;
        let all: Vec<&Func> = ssa.funcs.iter().chain(std::iter::once(&ssa.full)).collect();
        if all.iter().any(|f| f.insts.iter().any(|i| i.op == O::Yield)) {
            return err("Yield is not supported in AOT SME2 C");
        }
        if ssa.funcs[1..].iter().any(|f| f.insts.iter().any(|i| i.op == O::Bar)) {
            return err("Barrier inside a called function is not supported in AOT SME2 C");
        }
        self.uses_frame = all.iter().any(|f| f.insts.iter().any(|i| i.op == O::FrameAddr));
        self.uses_data = all.iter().any(|f| f.insts.iter().any(|i| i.op == O::Global));

        let kname = self.name.clone();
        let _ = writeln!(self.out, "// ---- Kernel: {kname} (512-bit Streaming SVE2, w={W}) ----");
        if self.uses_data && !self.data.is_empty() {
            let _ = write!(self.out, "static const _Alignas(16) uint8_t {kname}_DATA[{}] = {{", self.data.len());
            for (idx, &b) in self.data.iter().enumerate() {
                if idx % 24 == 0 {
                    self.out.push_str("\n    ");
                }
                let _ = write!(self.out, "{b},");
            }
            self.out.push_str("\n};\n");
        }

        // Forward declarations for all callees (`ssa.funcs[1..]`).
        for idx in 1..ssa.funcs.len() {
            let sig = self.callee_sig(idx)?;
            let _ = writeln!(self.out, "static {sig} __arm_streaming;");
        }
        // Emit callee definitions.
        for idx in 1..ssa.funcs.len() {
            self.emit_callee(idx)?;
        }

        // Emit kernel body (full and partial versions; regioned if `O::Bar` is present).
        let regioned = has_bar(&ssa.funcs[0]) || has_bar(&ssa.full);
        if regioned {
            self.emit_regioned_kernel(&ssa.full, true)?;
            self.emit_regioned_kernel(&ssa.funcs[0], false)?;
        } else {
            self.emit_flat_kernel(&ssa.full, true)?;
            self.emit_flat_kernel(&ssa.funcs[0], false)?;
        }

        self.emit_entry(regioned)?;
        Ok(())
    }

    fn callee_ret_ty(&self, f: &Func) -> R<&'static str> {
        let (m, sh) = f.ret;
        Ok(match sh {
            Shape::None => "void",
            Shape::Uniform => c_u_ty(m)?,
            Shape::Mask => "svbool_t",
            Shape::Lanes => {
                if m == M::F32 {
                    "svfloat32_t"
                } else if m == M::F64 {
                    "svfloat64x2_t"
                } else if wide(m) {
                    "svuint64x2_t"
                } else {
                    "svuint32_t"
                }
            }
        })
    }

    fn callee_sig(&self, idx: usize) -> R<String> {
        let f = &self.ssa.funcs[idx];
        let ret = self.callee_ret_ty(f)?;
        let mut s = format!(
            "{ret} {k}_fn{idx}(const uint8_t *const *argv, const UklLaunch *l, uint8_t *tg, const uint8_t *data, uint8_t *fp, uint32_t lid0, svbool_t entry_k",
            k = self.name
        );
        for (a, &(m, sh)) in f.args.iter().enumerate() {
            match sh {
                Shape::Uniform => {
                    let _ = write!(s, ", {} arg{a}", c_u_ty(m)?);
                }
                Shape::Mask => {
                    let _ = write!(s, ", svbool_t arg{a}");
                }
                Shape::Lanes => {
                    if m == M::F32 {
                        let _ = write!(s, ", svfloat32_t arg{a}");
                    } else if m == M::F64 {
                        let _ = write!(s, ", svfloat64_t arg{a}_0, svfloat64_t arg{a}_1");
                    } else if wide(m) {
                        let _ = write!(s, ", svuint64_t arg{a}_0, svuint64_t arg{a}_1");
                    } else {
                        let _ = write!(s, ", svuint32_t arg{a}");
                    }
                }
                Shape::None => {}
            }
        }
        s.push(')');
        Ok(s)
    }

    fn emit_callee(&mut self, idx: usize) -> R<()> {
        let sig = self.callee_sig(idx)?;
        let _ = writeln!(self.out, "static {sig} __arm_streaming {{");
        let f = &self.ssa.funcs[idx];
        let mut fe = FnEmit::new(self, f, false, false, None);
        fe.emit_body()?;
        self.out.push_str(&fe.body);
        self.out.push_str("}\n");
        Ok(())
    }

    fn emit_flat_kernel(&mut self, f: &Func, full: bool) -> R<()> {
        let suf = if full { "f" } else { "p" };
        let k = &self.name;
        if full {
            let _ = writeln!(
                self.out,
                "static void {k}_{suf}(const uint8_t *const *argv, const UklLaunch *l, uint8_t *tg, const uint8_t *data, uint8_t *fp, uint32_t lid0) __arm_streaming {{"
            );
        } else {
            let _ = writeln!(
                self.out,
                "static void {k}_{suf}(const uint8_t *const *argv, const UklLaunch *l, uint8_t *tg, const uint8_t *data, uint8_t *fp, uint32_t lid0, svbool_t entry_k) __arm_streaming {{"
            );
        }
        let mut fe = FnEmit::new(self, f, true, full, None);
        fe.emit_body()?;
        self.out.push_str(&fe.body);
        self.out.push_str("}\n");
        Ok(())
    }

    fn emit_regioned_kernel(&mut self, f: &Func, full: bool) -> R<()> {
        let suf = if full { "f" } else { "p" };
        let k = &self.name;
        let regs = compute_bar_regions(f);
        // State struct for this version's saved live-across-barrier values.
        let _ = writeln!(self.out, "typedef struct {k}_St_{suf} {{");
        let _ = writeln!(self.out, "    uint32_t next_reg;");
        for &x in &regs.saved_vals {
            let i = f.inst(x);
            match i.shape {
                Shape::Uniform => {
                    let _ = writeln!(self.out, "    {} v{x};", c_u_ty(i.m)?);
                }
                Shape::Mask => {
                    let _ = writeln!(self.out, "    _Alignas(64) uint32_t v{x}[16];");
                }
                Shape::Lanes => {
                    if i.m == M::F32 {
                        let _ = writeln!(self.out, "    _Alignas(64) float v{x}[16];");
                    } else if i.m == M::F64 {
                        let _ = writeln!(self.out, "    _Alignas(64) double v{x}[16];");
                    } else if wide(i.m) {
                        let _ = writeln!(self.out, "    _Alignas(64) uint64_t v{x}[16];");
                    } else {
                        let _ = writeln!(self.out, "    _Alignas(64) uint32_t v{x}[16];");
                    }
                }
                Shape::None => {}
            }
        }
        let _ = writeln!(self.out, "}} {k}_St_{suf};");

        if full {
            let _ = writeln!(
                self.out,
                "static uint32_t {k}_{suf}(const uint8_t *const *argv, const UklLaunch *l, uint8_t *tg, const uint8_t *data, uint8_t *fp, uint32_t lid0, {k}_St_{suf} *st) __arm_streaming {{"
            );
        } else {
            let _ = writeln!(
                self.out,
                "static uint32_t {k}_{suf}(const uint8_t *const *argv, const UklLaunch *l, uint8_t *tg, const uint8_t *data, uint8_t *fp, uint32_t lid0, svbool_t entry_k, {k}_St_{suf} *st) __arm_streaming {{"
            );
        }
        let mut fe = FnEmit::new(self, f, true, full, Some(&regs));
        fe.emit_body()?;
        self.out.push_str(&fe.body);
        self.out.push_str("}\n");
        Ok(())
    }

    fn emit_entry(&mut self, regioned: bool) -> R<()> {
        let k = self.name.clone();
        let data_expr = if self.uses_data && !self.data.is_empty() {
            format!("{k}_DATA")
        } else {
            "NULL".to_string()
        };
        let tg_bytes = self.tg.next_multiple_of(64).max(64);
        let fb = (self.frame.next_multiple_of(16) * SG).max(64);

        // Compute frame param fill code (only for parameters whose address is taken via FrameAddr).
        let mut fill_code = String::new();
        if self.uses_frame {
            let ssa = self.ssa;
            let addressed: Vec<(u32, bool)> = ssa
                .funcs
                .iter()
                .chain(std::iter::once(&ssa.full))
                .flat_map(|f| f.insts.iter().filter(|i| i.op == O::FrameAddr).map(|i| (i.a, i.c != 0)))
                .collect();
            for (j, &(off, m)) in self.params.iter().enumerate() {
                let bytes = m.bytes();
                let at: Vec<(u32, bool)> = addressed
                    .iter()
                    .copied()
                    .filter(|&(a, _)| a >= off * SG && a < off * SG + SG * bytes)
                    .collect();
                if at.is_empty() {
                    continue;
                }
                let each = !at.iter().all(|&(a, uni)| uni && a < off * SG + bytes);
                let base_off = off * SG;
                if each {
                    let _ = writeln!(
                        fill_code,
                        "            for (uint32_t _ln = 0; _ln < {W}; _ln++) ukl_copy_bytes((uint64_t)(uintptr_t)(fp + {base_off}u + _ln * {bytes}u), (uint64_t)(uintptr_t)argv[{j}], {bytes}u);"
                    );
                } else {
                    let _ = writeln!(
                        fill_code,
                        "            ukl_copy_bytes((uint64_t)(uintptr_t)(fp + {base_off}u), (uint64_t)(uintptr_t)argv[{j}], {bytes}u);"
                    );
                }
            }
        }

        let need_scratch = regioned || self.uses_frame || tg_bytes > 2048;
        // Inner per-workgroup streaming body, shared by single-WG entry and range entry.
        if need_scratch {
            let _ = writeln!(
                self.out,
                "static inline void {k}_one(const uint8_t *const *argv, const UklLaunch *l, uint8_t *scratch, uint32_t n) __arm_streaming {{"
            );
            let _ = writeln!(self.out, "    uint8_t *tg = scratch;");
            let _ = writeln!(self.out, "    uint8_t *sp = scratch + {tg_bytes}u;");
        } else {
            let _ = writeln!(
                self.out,
                "static inline void {k}_one(const uint8_t *const *argv, const UklLaunch *l, uint32_t n) __arm_streaming {{"
            );
            let _ = writeln!(self.out, "    _Alignas(64) uint8_t tg[{tg_bytes}];");
        }
        let _ = writeln!(self.out, "    const uint8_t *data = {data_expr};");
        let _ = writeln!(self.out, "    uint32_t nchunks = (n + {W}u - 1u) / {W}u;");

        if regioned {
            let _ = writeln!(self.out, "    uint32_t full_chunks = n / {W}u;");
            let _ = writeln!(self.out, "    bool has_part = (n % {W}u) != 0u;");
            if self.uses_frame {
                let _ = writeln!(self.out, "    uint8_t *frames = sp;");
                let _ = writeln!(self.out, "    sp += ((size_t)nchunks * {fb}u + 63u) & ~(size_t)63u;");
                if !fill_code.is_empty() {
                    let _ = writeln!(self.out, "    for (uint32_t c = 0; c < nchunks; c++) {{");
                    let _ = writeln!(self.out, "        uint8_t *fp = frames + (size_t)c * {fb}u;");
                    self.out.push_str(&fill_code);
                    let _ = writeln!(self.out, "        (void)fp;");
                    let _ = writeln!(self.out, "    }}");
                }
            } else {
                let _ = writeln!(self.out, "    uint8_t *frames = NULL;");
            }
            let _ = writeln!(self.out, "    {k}_St_f *st_f = ({k}_St_f*)sp;");
            let _ = writeln!(self.out, "    sp += ((size_t)full_chunks * sizeof({k}_St_f) + 63u) & ~(size_t)63u;");
            let _ = writeln!(self.out, "    {k}_St_p *st_p = ({k}_St_p*)sp;");
            let _ = writeln!(self.out, "    for (uint32_t c = 0; c < full_chunks; c++) st_f[c].next_reg = 0u;");
            let _ = writeln!(self.out, "    if (has_part) st_p->next_reg = 0u;");
            let _ = writeln!(self.out, "    for (;;) {{");
            let _ = writeln!(self.out, "        bool more = false;");
            let _ = writeln!(self.out, "        for (uint32_t c = 0; c < full_chunks; c++) {{");
            let _ = writeln!(self.out, "            if (st_f[c].next_reg == {END_REG}u) continue;");
            let _ = writeln!(self.out, "            uint8_t *fp = frames ? (frames + (size_t)c * {fb}u) : NULL;");
            let _ = writeln!(self.out, "            uint32_t nx = {k}_f(argv, l, tg, data, fp, c * {W}u, &st_f[c]);");
            let _ = writeln!(self.out, "            st_f[c].next_reg = nx;");
            let _ = writeln!(self.out, "            if (nx != {END_REG}u) more = true;");
            let _ = writeln!(self.out, "        }}");
            let _ = writeln!(self.out, "        if (has_part && st_p->next_reg != {END_REG}u) {{");
            let _ = writeln!(self.out, "            uint32_t lid0 = full_chunks * {W}u;");
            let _ = writeln!(self.out, "            uint8_t *fp = frames ? (frames + (size_t)full_chunks * {fb}u) : NULL;");
            let _ = writeln!(self.out, "            svbool_t ek = svwhilelt_b32(lid0, n);");
            let _ = writeln!(self.out, "            uint32_t nx = {k}_p(argv, l, tg, data, fp, lid0, ek, st_p);");
            let _ = writeln!(self.out, "            st_p->next_reg = nx;");
            let _ = writeln!(self.out, "            if (nx != {END_REG}u) more = true;");
            let _ = writeln!(self.out, "        }}");
            let _ = writeln!(self.out, "        if (!more) break;");
            let _ = writeln!(self.out, "    }}");
        } else {
            if self.uses_frame {
                let _ = writeln!(self.out, "    uint8_t *fp = sp;");
            } else {
                let _ = writeln!(self.out, "    uint8_t *fp = NULL;");
                if need_scratch {
                    let _ = writeln!(self.out, "    (void)sp;");
                }
            }
            let _ = writeln!(self.out, "    for (uint32_t c = 0; c < nchunks; c++) {{");
            let _ = writeln!(self.out, "        uint32_t lid0 = c * {W}u;");
            if !fill_code.is_empty() {
                self.out.push_str(&fill_code);
            }
            let _ = writeln!(self.out, "        if (lid0 + {W}u <= n) {{");
            let _ = writeln!(self.out, "            {k}_f(argv, l, tg, data, fp, lid0);");
            let _ = writeln!(self.out, "        }} else {{");
            let _ = writeln!(self.out, "            svbool_t ek = svwhilelt_b32(lid0, n);");
            let _ = writeln!(self.out, "            {k}_p(argv, l, tg, data, fp, lid0, ek);");
            let _ = writeln!(self.out, "        }}");
            let _ = writeln!(self.out, "    }}");
        }
        let _ = writeln!(self.out, "}}");

        // Scratch size computation helper snippet (in non-streaming wrapper).
        let mut need_code = String::new();
        if need_scratch {
            let _ = writeln!(need_code, "    size_t need = {tg_bytes}u;");
            if regioned {
                let _ = writeln!(need_code, "    uint32_t nchunks = (n + {W}u - 1u) / {W}u;");
                let _ = writeln!(need_code, "    uint32_t full_chunks = n / {W}u;");
                if self.uses_frame {
                    let _ = writeln!(need_code, "    need += ((size_t)nchunks * {fb}u + 63u) & ~(size_t)63u;");
                }
                let _ = writeln!(need_code, "    need += ((size_t)full_chunks * sizeof({k}_St_f) + 63u) & ~(size_t)63u;");
                let _ = writeln!(need_code, "    need += (sizeof({k}_St_p) + 63u) & ~(size_t)63u;");
            } else if self.uses_frame {
                let _ = writeln!(need_code, "    need += ({fb}u + 63u) & ~(size_t)63u;");
            }
            let _ = writeln!(need_code, "    uint8_t *scratch = ukl_sme_get_scratch(need);");
        }

        // Single-workgroup entry `<k>_sme2_w16`.
        if need_scratch {
            let _ = writeln!(
                self.out,
                "__arm_locally_streaming\nstatic void {k}_sme2_w{W}_s(const uint8_t *const *argv, const UklLaunch *l, uint8_t *scratch, uint32_t n) {{\n    {k}_one(argv, l, scratch, n);\n}}"
            );
            let _ = writeln!(self.out, "void {k}_sme2_w{W}(const uint8_t *const *argv, const UklLaunch *l) {{");
            let _ = writeln!(self.out, "    uint32_t n = l->block[0] * l->block[1] * l->block[2];");
            let _ = writeln!(self.out, "    if (n == 0u) return;");
            self.out.push_str(&need_code);
            let _ = writeln!(self.out, "    {k}_sme2_w{W}_s(argv, l, scratch, n);");
            let _ = writeln!(self.out, "}}");
        } else {
            let _ = writeln!(
                self.out,
                "__arm_locally_streaming\nvoid {k}_sme2_w{W}(const uint8_t *const *argv, const UklLaunch *l) {{"
            );
            let _ = writeln!(self.out, "    uint32_t n = l->block[0] * l->block[1] * l->block[2];");
            let _ = writeln!(self.out, "    if (n == 0u) return;");
            let _ = writeln!(self.out, "    {k}_one(argv, l, n);");
            let _ = writeln!(self.out, "}}");
        }

        // Workgroup-range entry `<k>_sme2_w16_range`: ONE `smstart sm`/`smstop sm` + ONE scratch lookup per thread range!
        let call_one = if need_scratch {
            format!("{k}_one(argv, &l, scratch, n);")
        } else {
            format!("{k}_one(argv, &l, n);")
        };
        if need_scratch {
            let _ = writeln!(
                self.out,
                "__arm_locally_streaming\nstatic void {k}_sme2_w{W}_range_s(const uint8_t *const *argv, uint32_t gx, uint32_t gy, uint32_t gz, uint32_t bx, uint32_t by, uint32_t bz, size_t start, size_t end, uint8_t *scratch, uint32_t n) {{"
            );
        } else {
            let _ = writeln!(
                self.out,
                "__arm_locally_streaming\nvoid {k}_sme2_w{W}_range(const uint8_t *const *argv, uint32_t gx, uint32_t gy, uint32_t gz, uint32_t bx, uint32_t by, uint32_t bz, size_t start, size_t end) {{"
            );
            let _ = writeln!(self.out, "    uint32_t n = bx * by * bz;");
            let _ = writeln!(self.out, "    if (n == 0u || start >= end) return;");
        }
        let _ = writeln!(self.out, "    UklLaunch l;");
        let _ = writeln!(self.out, "    l.block[0] = bx; l.block[1] = by; l.block[2] = bz;");
        let _ = writeln!(self.out, "    l.groups[0] = gx; l.groups[1] = gy; l.groups[2] = gz;");
        let _ = writeln!(self.out, "    if (gy == 1u && gz == 1u) {{");
        let _ = writeln!(self.out, "        l.group[1] = 0u; l.group[2] = 0u;");
        let _ = writeln!(self.out, "        for (size_t idx = start; idx < end; idx++) {{");
        let _ = writeln!(self.out, "            l.group[0] = (uint32_t)idx;");
        let _ = writeln!(self.out, "            {call_one}");
        let _ = writeln!(self.out, "        }}");
        let _ = writeln!(self.out, "    }} else {{");
        let _ = writeln!(self.out, "        for (size_t idx = start; idx < end; idx++) {{");
        let _ = writeln!(self.out, "            uint64_t i = (uint64_t)idx;");
        let _ = writeln!(self.out, "            uint32_t x = (uint32_t)(i % (uint64_t)gx); uint64_t rest = i / (uint64_t)gx;");
        let _ = writeln!(self.out, "            l.group[0] = x; l.group[1] = (uint32_t)(rest % (uint64_t)gy); l.group[2] = (uint32_t)(rest / (uint64_t)gy);");
        let _ = writeln!(self.out, "            {call_one}");
        let _ = writeln!(self.out, "        }}");
        let _ = writeln!(self.out, "    }}");
        let _ = writeln!(self.out, "}}");
        if need_scratch {
            let _ = writeln!(
                self.out,
                "void {k}_sme2_w{W}_range(const uint8_t *const *argv, uint32_t gx, uint32_t gy, uint32_t gz, uint32_t bx, uint32_t by, uint32_t bz, size_t start, size_t end) {{"
            );
            let _ = writeln!(self.out, "    uint32_t n = bx * by * bz;");
            let _ = writeln!(self.out, "    if (n == 0u || start >= end) return;");
            self.out.push_str(&need_code);
            let _ = writeln!(self.out, "    {k}_sme2_w{W}_range_s(argv, gx, gy, gz, bx, by, bz, start, end, scratch, n);");
            let _ = writeln!(self.out, "}}");
        }
        self.out.push('\n');
        Ok(())
    }
}

/// Optimistic fixed-point lattice for lane-stride propagation across loop-carried `O::Param` phis.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stride {
    Top,
    Const(i64),
    Bot,
}

fn join_stride(a: Stride, b: Stride) -> Stride {
    match (a, b) {
        (Stride::Top, x) | (x, Stride::Top) => x,
        (Stride::Const(x), Stride::Const(y)) if x == y => Stride::Const(x),
        _ => Stride::Bot,
    }
}

fn compute_param_strides(f: &Func) -> Vec<Option<i64>> {
    let n = f.insts.len();
    // Collect incoming edges per block param.
    let mut incoming: HashMap<V, Vec<V>> = HashMap::new();
    for blk in &f.blocks {
        for &x in &blk.insts {
            let i = f.inst(x);
            if i.op == O::Jump {
                let to = i.a as usize;
                let targs = f.args_of(i);
                for (&a, &p) in targs.iter().zip(&f.blocks[to].params) {
                    incoming.entry(p).or_default().push(a);
                }
            }
        }
    }
    let konst = |v: V| -> Option<i64> {
        let i = f.inst(v);
        if i.op != O::Const {
            return None;
        }
        let bits = u64::from(i.a) | (u64::from(i.b) << 32);
        Some(if i.m.signed() {
            match i.m {
                M::I8 => (bits as i8) as i64,
                M::I16 => (bits as i16) as i64,
                M::I32 => (bits as i32) as i64,
                _ => bits as i64,
            }
        } else {
            bits as i64
        })
    };
    let mut st = vec![Stride::Bot; n];
    for x in 0..n {
        let i = f.inst(x as V);
        st[x] = if i.shape == Shape::Uniform {
            Stride::Const(0)
        } else if i.shape == Shape::Lanes && !i.m.float() && i.m != M::B {
            match i.op {
                O::Lid | O::Gid if konst(i.a) == Some(0) => Stride::Const(1),
                O::Lane => Stride::Const(1),
                O::FrameAddr => Stride::Const(i64::from(i.b)),
                O::Param | O::Bin | O::Cast | O::Copy => Stride::Top,
                _ => Stride::Bot,
            }
        } else {
            Stride::Bot
        };
    }
    for _ in 0..24 {
        let mut changed = false;
        for x in 0..n {
            let i = f.inst(x as V);
            if i.shape != Shape::Lanes || i.m.float() || i.m == M::B {
                continue;
            }
            let next = match i.op {
                O::Lid | O::Gid if konst(i.a) == Some(0) => Stride::Const(1),
                O::Lane => Stride::Const(1),
                O::FrameAddr => Stride::Const(i64::from(i.b)),
                O::Copy => st[i.a as usize],
                O::Cast => {
                    let from = M(i.b);
                    let to = i.m;
                    if !from.float() && !to.float() && from != M::B && to.bytes() >= from.bytes() && !from.signed() {
                        st[i.a as usize]
                    } else {
                        Stride::Bot
                    }
                }
                O::Bin => {
                    let op = Op::of(u32::from(i.sub));
                    let om = M(i.d);
                    if om.float() || om == M::B {
                        Stride::Bot
                    } else {
                        match op {
                            Op::Add => match (st[i.a as usize], st[i.b as usize]) {
                                (Stride::Const(a), Stride::Const(b)) => a.checked_add(b).filter(|s| s.abs() < (1 << 20)).map_or(Stride::Bot, Stride::Const),
                                (Stride::Top, Stride::Const(0)) | (Stride::Const(0), Stride::Top) | (Stride::Top, Stride::Top) => Stride::Top,
                                _ => Stride::Bot,
                            },
                            Op::Sub => match (st[i.a as usize], st[i.b as usize]) {
                                (Stride::Const(a), Stride::Const(b)) => a.checked_sub(b).filter(|s| s.abs() < (1 << 20)).map_or(Stride::Bot, Stride::Const),
                                (Stride::Top, Stride::Const(0)) => Stride::Top,
                                _ => Stride::Bot,
                            },
                            Op::Mul => {
                                if let Some(c) = konst(i.b) {
                                    match st[i.a as usize] {
                                        Stride::Const(a) => a.checked_mul(c).filter(|s| s.abs() < (1 << 20)).map_or(Stride::Bot, Stride::Const),
                                        Stride::Top => Stride::Top,
                                        Stride::Bot => Stride::Bot,
                                    }
                                } else if let Some(c) = konst(i.a) {
                                    match st[i.b as usize] {
                                        Stride::Const(b) => b.checked_mul(c).filter(|s| s.abs() < (1 << 20)).map_or(Stride::Bot, Stride::Const),
                                        Stride::Top => Stride::Top,
                                        Stride::Bot => Stride::Bot,
                                    }
                                } else {
                                    Stride::Bot
                                }
                            }
                            Op::Shl => {
                                if let Some(c) = konst(i.b).filter(|&c| (0..32).contains(&c)) {
                                    match st[i.a as usize] {
                                        Stride::Const(a) => a.checked_shl(c as u32).filter(|s| s.abs() < (1 << 20)).map_or(Stride::Bot, Stride::Const),
                                        Stride::Top => Stride::Top,
                                        Stride::Bot => Stride::Bot,
                                    }
                                } else {
                                    Stride::Bot
                                }
                            }
                            _ => Stride::Bot,
                        }
                    }
                }
                O::Param => {
                    if let Some(args) = incoming.get(&(x as V)) {
                        let mut acc = Stride::Top;
                        for &a in args {
                            acc = join_stride(acc, st[a as usize]);
                        }
                        acc
                    } else {
                        Stride::Bot
                    }
                }
                _ => Stride::Bot,
            };
            if next != st[x] {
                st[x] = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    st.into_iter().map(|s| match s { Stride::Const(v) if v != 0 => Some(v), _ => None }).collect()
}

/// Whether uniform pointer `v` is always mapped/valid memory (`data`, `tg`, `fp`, plus constant offset)
/// so loading a scalar from it never faults even when the active mask is empty.
fn is_safe_u_ptr(f: &Func, v: V) -> bool {
    let i = f.inst(v);
    if i.shape != Shape::Uniform {
        return false;
    }
    match i.op {
        O::Global | O::Shared | O::FrameAddr => true,
        O::Bin if Op::of(u32::from(i.sub)) == Op::Add => {
            (is_safe_u_ptr(f, i.a) && f.inst(i.b).op == O::Const)
                || (is_safe_u_ptr(f, i.b) && f.inst(i.a).op == O::Const)
        }
        _ => false,
    }
}

/// Reconstructs a constant `Lin` (independent of loop/block temporaries: `FrameAddr`, `Lane`,
/// `Lid(0)`, `Gid(0)`, plus constant offsets) so linear addressing survives `O::Bar` reloads.
fn const_lin_of(f: &Func, v: V) -> Option<Lin> {
    let i = f.inst(v);
    if i.shape != Shape::Lanes {
        return None;
    }
    match i.op {
        O::FrameAddr => {
            let base = format!("((uint64_t)(uintptr_t)(fp + {}u))", i.a);
            let stride = i64::from(i.b);
            let aos = if matches!(stride, 4 | 8 | 12 | 16) { Some((base.clone(), 0)) } else { None };
            Some(Lin { base, stride, aos })
        }
        O::Lane => Some(Lin { base: "0ull".into(), stride: 1, aos: None }),
        O::Lid | O::Gid => {
            let ai = f.inst(i.a);
            if ai.op == O::Const && ai.a == 0 && ai.b == 0 {
                let base = if i.op == O::Gid {
                    "((uint64_t)(lid0 + l->group[0] * l->block[0]))".into()
                } else {
                    "((uint64_t)(lid0))".into()
                };
                Some(Lin { base, stride: 1, aos: None })
            } else {
                None
            }
        }
        O::Bin if Op::of(u32::from(i.sub)) == Op::Add => {
            let (base_v, c_v) = if f.inst(i.b).op == O::Const {
                (i.a, i.b)
            } else if f.inst(i.a).op == O::Const {
                (i.b, i.a)
            } else {
                return None;
            };
            let la = const_lin_of(f, base_v)?;
            let ci = f.inst(c_v);
            let c = (u64::from(ci.a) | (u64::from(ci.b) << 32)) as i64;
            let new_base = format!("(({}) + (uint64_t)({c}ll))", la.base);
            let aos = la.aos.and_then(|(sb, off)| {
                if c >= 0 && (i64::from(off) + c) < la.stride {
                    Some((sb, off + c as u32))
                } else if off == 0 && c >= 0 && c % la.stride == 0 {
                    Some((format!("(({sb}) + (uint64_t)({c}ll))"), 0))
                } else {
                    None
                }
            });
            Some(Lin { base: new_base, stride: la.stride, aos })
        }
        _ => None,
    }
}

/// Whether predicate `m` is provably a subset of `root` (false whenever `root` is all-false).
fn submask_of(f: &Func, m: V, root: V, depth: u32) -> bool {
    if m == root {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let i = f.inst(m);
    match i.op {
        O::NoLanes => true,
        O::MAnd => submask_of(f, i.a, root, depth - 1) || submask_of(f, i.b, root, depth - 1),
        O::MAndNot => submask_of(f, i.a, root, depth - 1),
        O::MOr => submask_of(f, i.a, root, depth - 1) && submask_of(f, i.b, root, depth - 1),
        _ => false,
    }
}

/// Whether `t_val` is provably identical to `f_val` whenever `mask` is all-false.
fn eq_when_mask_false(f: &Func, t_val: V, f_val: V, mask: V, depth: u32) -> bool {
    if t_val == f_val {
        return true;
    }
    let ti = f.inst(t_val);
    let fi = f.inst(f_val);
    if ti.op == O::Const && fi.op == O::Const && ti.m == fi.m && ti.a == fi.a && ti.b == fi.b {
        return true;
    }
    if depth == 0 {
        return false;
    }
    if ti.op == O::Select && submask_of(f, ti.a, mask, 8) {
        return eq_when_mask_false(f, ti.c, f_val, mask, depth - 1);
    }
    false
}

/// Pure-diamond if-conversion for Streaming SVE2: eliminates `O::Br(O::Any(mask), bt, bf)` when
/// `bt` is a small acyclic side-effect-free ALU sub-DAG reaching the same `join` as `bf` and every
/// `join` argument produced by `bt` is provably bit-identical to `bf`'s argument when `mask` is
/// all-false. On Apple M4/M5, each eliminated `svptest_any` branch saves ~30 ns (~130 cycles)
/// of SME-coprocessor-to-CPU synchronization stall!
fn compute_elided_branches(f: &Func, regs: Option<&BarRegions>) -> HashSet<usize> {
    let nb = f.blocks.len();
    let order = crate::ssa::rpo(f);
    let mut rpo_pos = vec![usize::MAX; nb];
    for (idx, &b) in order.iter().enumerate() {
        rpo_pos[b] = idx;
    }
    let mut preds = vec![Vec::new(); nb];
    for &b in &order {
        for s in f.succs(b) {
            preds[s as usize].push(b);
        }
    }
    let mut elided = HashSet::new();
    let mut dead_blocks: HashSet<usize> = HashSet::new();

    // Bottom-up (reverse RPO) so inner diamonds (e.g. `sqrt_down`) collapse before enclosing ones!
    for &b in order.iter().rev() {
        let Some(&term_v) = f.blocks[b].insts.last() else {
            continue;
        };
        let ti = f.inst(term_v);
        if ti.op != O::Br {
            continue;
        }
        let ci = f.inst(ti.a);
        if !matches!(ci.op, O::Any | O::AnyGroup) {
            continue;
        }
        let mask = ci.a;
        let (bt, bf) = (ti.b as usize, ti.c as usize);
        if bt == bf || rpo_pos[bt] <= rpo_pos[b] || rpo_pos[bf] <= rpo_pos[b] {
            continue;
        }
        if let Some(r) = regs {
            if r.is_join[bt] || r.is_join[bf] {
                continue;
            }
        }
        // `bf` must be a trivial trampoline block (`preds == [b]`, only `O::Jump(join, f_args)`).
        if preds[bf].len() != 1 || preds[bf][0] != b || f.blocks[bf].insts.len() != 1 {
            continue;
        }
        let f_jump = f.inst(f.blocks[bf].insts[0]);
        if f_jump.op != O::Jump {
            continue;
        }
        let join = f_jump.a as usize;
        if let Some(r) = regs {
            if r.is_join[join] {
                continue;
            }
        }
        let f_args: Vec<V> = f.args_of(f_jump).to_vec();

        // Collect acyclic sub-region rooted at `bt` whose every exit is `O::Jump(join, t_args)`.
        let mut sub: HashSet<usize> = HashSet::new();
        let mut work: Vec<usize> = vec![bt];
        let mut ok = true;
        let mut inst_count = 0usize;
        let mut exit_jumps: Vec<V> = Vec::new();

        while let Some(u) = work.pop() {
            if !sub.insert(u) {
                continue;
            }
            if let Some(r) = regs {
                if r.is_join[u] {
                    ok = false;
                    break;
                }
            }
            if sub.len() > 24 {
                ok = false;
                break;
            }
            let Some(&ut_v) = f.blocks[u].insts.last() else {
                ok = false;
                break;
            };
            for &iv in &f.blocks[u].insts {
                let ii = f.inst(iv);
                if iv == ut_v {
                    break;
                }
                inst_count += 1;
                if inst_count > 24 {
                    ok = false;
                    break;
                }
                match ii.op {
                    O::Const | O::AllLanes | O::NoLanes | O::Undef | O::Param | O::Un
                    | O::Cast | O::Select | O::MaskOf | O::MAnd | O::MOr | O::MAndNot
                    | O::Shuffle | O::Lid | O::Gid | O::Lane | O::GroupInfo
                    | O::Global | O::Shared | O::FrameAddr | O::Agree => {}
                    O::Bin => {
                        if matches!(Op::of(u32::from(ii.sub)), Op::Div | Op::Rem) {
                            ok = false;
                            break;
                        }
                    }
                    O::LaneOp => {
                        if Builtin::of(u32::from(ii.sub)) == Builtin::Sqrt {
                            ok = false;
                            break;
                        }
                    }
                    O::Any | O::AnyGroup => {
                        // Allowed only if every `Br` using it inside `sub` is already elided (checked below).
                    }
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                break;
            }
            let ut = f.inst(ut_v);
            match ut.op {
                O::Jump => {
                    let s = ut.a as usize;
                    if s == join {
                        exit_jumps.push(ut_v);
                    } else if rpo_pos[s] > rpo_pos[u] {
                        work.push(s);
                    } else {
                        ok = false;
                        break;
                    }
                }
                O::Br => {
                    if elided.contains(&u) {
                        // Already elided -> unconditionally goes to `ut.b`.
                        let s = ut.b as usize;
                        if s == join {
                            ok = false;
                            break;
                        }
                        if rpo_pos[s] > rpo_pos[u] {
                            work.push(s);
                        } else {
                            ok = false;
                            break;
                        }
                    } else if f.inst(ut.a).shape == Shape::Uniform && !matches!(f.inst(ut.a).op, O::Any | O::AnyGroup) {
                        // Pure uniform dispatch inside sub-region (e.g., classification vs regression).
                        for s in [ut.b as usize, ut.c as usize] {
                            if s == join || rpo_pos[s] <= rpo_pos[u] {
                                ok = false;
                                break;
                            }
                            work.push(s);
                        }
                    } else {
                        // Non-elided `O::Any` branch inside `sub`: don't speculate past it!
                        ok = false;
                        break;
                    }
                }
                _ => {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        if !ok || exit_jumps.is_empty() {
            continue;
        }
        // Every block in `sub` (except `bt`, whose sole pred must be `b`) must only have predecessors in `sub`.
        if preds[bt].len() != 1 || preds[bt][0] != b {
            continue;
        }
        for &u in &sub {
            if u == bt {
                continue;
            }
            for &p in &preds[u] {
                if !sub.contains(&p) && !dead_blocks.contains(&p) {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        if !ok {
            continue;
        }
        // Every exit jump to `join` must produce values provably bit-identical to `f_args` when `mask` is all-false!
        // For internal join params inside `sub`, check recursively against their incoming edges in `sub`.
        let sub_param_ok = |t_v: V, f_v: V| -> bool {
            fn check(f: &Func, sub: &HashSet<usize>, preds: &[Vec<usize>], dead: &HashSet<usize>, t_v: V, f_v: V, mask: V, depth: u32) -> bool {
                if eq_when_mask_false(f, t_v, f_v, mask, 8) {
                    return true;
                }
                if depth == 0 {
                    return false;
                }
                let ti = f.inst(t_v);
                if ti.op == O::Param {
                    let pb = ti.a as usize;
                    if !sub.contains(&pb) {
                        return false;
                    }
                    let Some(pidx) = f.blocks[pb].params.iter().position(|&p| p == t_v) else {
                        return false;
                    };
                    let mut saw = false;
                    for &p in &preds[pb] {
                        if dead.contains(&p) {
                            continue;
                        }
                        if !sub.contains(&p) {
                            return false;
                        }
                        let Some(&pt_v) = f.blocks[p].insts.last() else {
                            return false;
                        };
                        let pt = f.inst(pt_v);
                        if pt.op == O::Jump && pt.a as usize == pb {
                            let arg = f.args_of(pt)[pidx];
                            if !check(f, sub, preds, dead, arg, f_v, mask, depth - 1) {
                                return false;
                            }
                            saw = true;
                        } else {
                            return false;
                        }
                    }
                    return saw;
                }
                false
            }
            check(f, &sub, &preds, &dead_blocks, t_v, f_v, mask, 6)
        };
        for &ej_v in &exit_jumps {
            let ej = f.inst(ej_v);
            let t_args = f.args_of(ej);
            if t_args.len() != f_args.len() {
                ok = false;
                break;
            }
            for (&tv, &fv) in t_args.iter().zip(&f_args) {
                if !sub_param_ok(tv, fv) {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        if ok {
            elided.insert(b);
            dead_blocks.insert(bf);
        }
    }
    elided
}

/// Forward dataflow: for each block `b`, the set of mask SSA values proven non-empty on every
/// path reaching `b` (via non-elided `O::Br(O::Any(mask), bt, bf)` true edges).
fn compute_non_empty(f: &Func, elided_br: &HashSet<usize>) -> Vec<HashSet<V>> {
    let nb = f.blocks.len();
    let order = crate::ssa::rpo(f);
    let mut preds = vec![Vec::new(); nb];
    for &b in &order {
        if elided_br.contains(&b) {
            if let Some(&term_v) = f.blocks[b].insts.last() {
                let ti = f.inst(term_v);
                if ti.op == O::Br {
                    preds[ti.b as usize].push(b);
                    continue;
                }
            }
        }
        for s in f.succs(b) {
            preds[s as usize].push(b);
        }
    }
    let mut ins: Vec<Option<HashSet<V>>> = vec![None; nb];
    ins[0] = Some(HashSet::new());
    loop {
        let mut changed = false;
        for &b in &order {
            if b == 0 {
                continue;
            }
            let mut acc: Option<HashSet<V>> = None;
            for &p in &preds[b] {
                let Some(pin) = &ins[p] else {
                    continue;
                };
                let mut edge = pin.clone();
                if !elided_br.contains(&p) {
                    if let Some(&term_v) = f.blocks[p].insts.last() {
                        let ti = f.inst(term_v);
                        if ti.op == O::Br && ti.b as usize == b {
                            let ci = f.inst(ti.a);
                            if matches!(ci.op, O::Any | O::AnyGroup) {
                                edge.insert(ci.a);
                            }
                        }
                    }
                }
                for &param in &f.blocks[b].params {
                    edge.remove(&param);
                }
                acc = Some(match acc {
                    None => edge,
                    Some(prev) => prev.intersection(&edge).copied().collect(),
                });
            }
            let next = acc.unwrap_or_default();
            if ins[b].as_ref() != Some(&next) {
                ins[b] = Some(next);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    ins.into_iter().map(|s| s.unwrap_or_default()).collect()
}

/// Reachable blocks and live `used` flags after `elided_br` removes trivial `bf` edges.
fn compute_reachable_and_used(f: &Func, elided_br: &HashSet<usize>) -> (Vec<bool>, Vec<bool>) {
    let nb = f.blocks.len();
    let mut reach = vec![false; nb];
    let mut stack = vec![0usize];
    reach[0] = true;
    while let Some(b) = stack.pop() {
        if elided_br.contains(&b) {
            if let Some(&tv) = f.blocks[b].insts.last() {
                let ti = f.inst(tv);
                if ti.op == O::Br {
                    let s = ti.b as usize;
                    if !reach[s] {
                        reach[s] = true;
                        stack.push(s);
                    }
                    continue;
                }
            }
        }
        for s in f.succs(b) {
            let s = s as usize;
            if !reach[s] {
                reach[s] = true;
                stack.push(s);
            }
        }
    }
    let mut used = vec![false; f.insts.len()];
    for b in 0..nb {
        if !reach[b] {
            continue;
        }
        let term = f.blocks[b].insts.last().copied();
        for &x in &f.blocks[b].insts {
            if Some(x) == term && elided_br.contains(&b) {
                continue;
            }
            for v in crate::ssa::reads(f, x) {
                if (v as usize) < used.len() {
                    used[v as usize] = true;
                }
            }
        }
    }
    (reach, used)
}

struct FnEmit<'a, 'b> {
    g: &'a Gen<'b>,
    f: &'a Func,
    kernel: bool,
    full: bool,
    regs: Option<&'a BarRegions>,
    body: String,
    /// Linear-stride tracking for contiguous `svld1`/`svst1` and AoS `svld{2,3,4}` loads.
    lin: HashMap<V, Lin>,
    /// Indexed gather/scatter address tracking (`base + zext(ix_32) * scale`).
    idx_at: HashMap<V, IdxAt>,
    /// Precomputed loop-carried linear strides for `O::Param`.
    param_strides: Vec<Option<i64>>,
    /// Whether each SSA value has any live users (after branch elision).
    used: Vec<bool>,
    /// Blocks whose `O::Br(O::Any(mask), bt, bf)` is if-converted to unconditional `goto bt`.
    elided_br: HashSet<usize>,
    /// Blocks reachable after branch elision.
    reachable: Vec<bool>,
    /// Masks proven non-empty on entry to each block.
    non_empty: Vec<HashSet<V>>,
    /// Current block being emitted.
    cur_block: usize,
    /// Per-block memoized `svptest_any(pt32, m)` results to avoid repeated SME->CPU ptest stalls.
    block_any: HashMap<V, String>,
    /// Next temporary counter.
    tmp: u32,
}

impl<'a, 'b> FnEmit<'a, 'b> {
    fn new(g: &'a Gen<'b>, f: &'a Func, kernel: bool, full: bool, regs: Option<&'a BarRegions>) -> Self {
        let param_strides = compute_param_strides(f);
        let elided_br = compute_elided_branches(f, regs);
        let (reachable, used) = compute_reachable_and_used(f, &elided_br);
        let non_empty = compute_non_empty(f, &elided_br);
        Self {
            g,
            f,
            kernel,
            full,
            regs,
            body: String::new(),
            lin: HashMap::new(),
            idx_at: HashMap::new(),
            param_strides,
            used,
            elided_br,
            reachable,
            non_empty,
            cur_block: 0,
            block_any: HashMap::new(),
            tmp: 0,
        }
    }

    fn fresh(&mut self) -> u32 {
        let t = self.tmp;
        self.tmp += 1;
        t
    }

    fn inst(&self, x: V) -> &Inst {
        self.f.inst(x)
    }

    fn is_all_lanes(&self, x: V) -> bool {
        let op = self.inst(x).op;
        op == O::AllLanes || (op == O::Entry && self.full)
    }

    fn is_non_empty(&self, x: V) -> bool {
        let op = self.inst(x).op;
        // `O::Entry` is always non-empty: `_one` only invokes `_p` when `lid0 < n` (`whilelt(lid0, n)` has >=1 active lane).
        op == O::AllLanes
            || (op == O::Entry && self.kernel)
            || self.non_empty[self.cur_block].contains(&x)
    }

    /// Returns a C boolean expression for `svptest_any(pt32, x)`, memoized within the current block
    /// so repeated uniform ops guarded by the same mask execute at most ONE `ptest` (~30 ns on M5).
    fn any_expr(&mut self, x: V) -> String {
        if let Some(cached) = self.block_any.get(&x) {
            return cached.clone();
        }
        let t = self.fresh();
        let name = format!("_any{t}");
        let m = self.m_expr(x);
        let _ = writeln!(self.body, "    bool {name} = svptest_any(pt32, {m});");
        self.block_any.insert(x, name.clone());
        name
    }

    fn emit_body(&mut self) -> R<()> {
        let _ = writeln!(self.body, "    svbool_t pt32 = svptrue_b32();");
        let _ = writeln!(self.body, "    svbool_t pt64 = svptrue_b64();");
        let _ = writeln!(self.body, "    (void)pt32; (void)pt64; (void)argv; (void)l; (void)tg; (void)data; (void)fp; (void)lid0;");
        if self.full {
            let _ = writeln!(self.body, "    svbool_t entry_k = pt32; (void)entry_k;");
        } else {
            let _ = writeln!(self.body, "    (void)entry_k;");
        }

        // Declare all SSA values at function top (sizeless SVE locals are legal in C!).
        for x in 0..self.f.insts.len() as V {
            let i = *self.inst(x);
            if i.shape == Shape::None || matches!(i.op, O::Arg) && !self.kernel {
                continue;
            }
            self.declare_val(x, &i)?;
            if i.op == O::Param && self.param_strides[x as usize].is_some() && i.shape == Shape::Lanes && !i.m.float() && i.m != M::B {
                let _ = writeln!(self.body, "    uint64_t _lb{x} = 0ull;");
            }
        }

        // Region dispatch switch for barrier kernels.
        if let Some(regs) = self.regs {
            let _ = writeln!(self.body, "    switch (st->next_reg) {{");
            for r in 0..regs.num_regs {
                let _ = writeln!(self.body, "        case {r}u: goto reg_{r};");
            }
            let _ = writeln!(self.body, "        default: return {END_REG}u;");
            let _ = writeln!(self.body, "    }}");
        }

        let order = crate::ssa::rpo(self.f);
        for &b in &order {
            if !self.reachable[b] {
                if let Some(regs) = self.regs {
                    if regs.is_join[b] {
                        let r = regs.block_reg[b];
                        let _ = writeln!(self.body, "reg_{r}:; return {END_REG}u;");
                    }
                }
                continue;
            }
            self.cur_block = b;
            self.block_any.clear();
            if b == 0 && self.regs.is_some() {
                let _ = writeln!(self.body, "reg_0:;");
            }
            if let Some(regs) = self.regs {
                if regs.is_join[b] {
                    let r = regs.block_reg[b];
                    let _ = writeln!(self.body, "reg_{r}:;");
                    let vals = regs.live_in[r as usize].clone();
                    self.emit_reloads(&vals)?;
                }
            }
            let _ = writeln!(self.body, "b{b}:;");
            for &p in &self.f.blocks[b].params {
                if let Some(stride) = self.param_strides[p as usize] {
                    let pi = *self.inst(p);
                    if pi.shape == Shape::Lanes && !pi.m.float() && pi.m != M::B {
                        if wide(pi.m) {
                            let _ = writeln!(self.body, "    _lb{p} = svlasta_u64(svpfalse_b(), v{p}_0);");
                        } else {
                            let _ = writeln!(self.body, "    _lb{p} = (uint64_t)svlasta_u32(svpfalse_b(), v{p});");
                        }
                        self.lin.insert(p, Lin { base: format!("_lb{p}"), stride, aos: None });
                    }
                }
            }
            for &x in &self.f.blocks[b].insts {
                let i = *self.inst(x);
                self.emit_inst(x, &i)?;
            }
        }
        Ok(())
    }

    fn declare_val(&mut self, x: V, i: &Inst) -> R<()> {
        match i.shape {
            Shape::Uniform => {
                let _ = writeln!(self.body, "    {} v{x} = 0;", c_u_ty(i.m)?);
            }
            Shape::Mask => {
                let _ = writeln!(self.body, "    svbool_t v{x} = svpfalse_b();");
            }
            Shape::Lanes => {
                if i.m == M::F32 {
                    let _ = writeln!(self.body, "    svfloat32_t v{x} = svdup_f32(0.0f);");
                } else if i.m == M::F64 {
                    let _ = writeln!(self.body, "    svfloat64_t v{x}_0 = svdup_f64(0.0), v{x}_1 = svdup_f64(0.0);");
                } else if wide(i.m) {
                    let _ = writeln!(self.body, "    svuint64_t v{x}_0 = svdup_u64(0), v{x}_1 = svdup_u64(0);");
                } else {
                    let _ = writeln!(self.body, "    svuint32_t v{x} = svdup_u32(0);");
                }
            }
            Shape::None => {}
        }
        Ok(())
    }

    fn emit_saves(&mut self, vals: &[V]) -> R<()> {
        for &x in vals {
            let i = *self.inst(x);
            match i.shape {
                Shape::Uniform => {
                    let _ = writeln!(self.body, "    st->v{x} = {};", self.u_expr(x));
                }
                Shape::Mask => {
                    let _ = writeln!(self.body, "    svst1_u32(pt32, st->v{x}, svsel_u32({}, svdup_u32(1u), svdup_u32(0u)));", self.m_expr(x));
                }
                Shape::Lanes => {
                    if i.m == M::F32 {
                        let _ = writeln!(self.body, "    svst1_f32(pt32, st->v{x}, {});", self.l32_f_expr(x));
                    } else if i.m == M::F64 {
                        let (e0, e1) = self.l64_f_expr(x);
                        let _ = writeln!(self.body, "    svst1_f64(pt64, st->v{x}, {e0}); svst1_f64(pt64, st->v{x} + 8, {e1});");
                    } else if wide(i.m) {
                        let (e0, e1) = self.l64_u_expr(x);
                        let _ = writeln!(self.body, "    svst1_u64(pt64, st->v{x}, {e0}); svst1_u64(pt64, st->v{x} + 8, {e1});");
                    } else {
                        let _ = writeln!(self.body, "    svst1_u32(pt32, st->v{x}, {});", self.l32_u_expr(x));
                    }
                }
                Shape::None => {}
            }
        }
        Ok(())
    }

    fn emit_reloads(&mut self, vals: &[V]) -> R<()> {
        for &x in vals {
            let i = *self.inst(x);
            if matches!(i.op, O::Arg) && !self.kernel {
                continue;
            }
            match i.shape {
                Shape::Uniform => {
                    let _ = writeln!(self.body, "    v{x} = st->v{x};");
                }
                Shape::Mask => {
                    let _ = writeln!(self.body, "    v{x} = svcmpne_n_u32(pt32, svld1_u32(pt32, st->v{x}), 0u);");
                }
                Shape::Lanes => {
                    if i.m == M::F32 {
                        let _ = writeln!(self.body, "    v{x} = svld1_f32(pt32, st->v{x});");
                    } else if i.m == M::F64 {
                        let _ = writeln!(self.body, "    v{x}_0 = svld1_f64(pt64, st->v{x}); v{x}_1 = svld1_f64(pt64, st->v{x} + 8);");
                    } else if wide(i.m) {
                        let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(pt64, st->v{x}); v{x}_1 = svld1_u64(pt64, st->v{x} + 8);");
                    } else {
                        let _ = writeln!(self.body, "    v{x} = svld1_u32(pt32, st->v{x});");
                    }
                    if let Some(lin) = const_lin_of(self.f, x) {
                        self.lin.insert(x, lin);
                    }
                }
                Shape::None => {}
            }
        }
        Ok(())
    }

    /// Reference a value's C name (handling callee `O::Arg` -> `arg{a}`).
    fn name_of(&self, x: V) -> String {
        let i = self.inst(x);
        if i.op == O::Arg && !self.kernel {
            format!("arg{}", i.a)
        } else {
            format!("v{x}")
        }
    }

    fn u_expr(&self, x: V) -> String {
        let i = self.inst(x);
        if i.op == O::Const {
            let bits = u64::from(i.a) | (u64::from(i.b) << 32);
            return match i.m {
                M::B => if bits != 0 { "1u".into() } else { "0u".into() },
                M::I8 => format!("((int8_t){})", bits as i8),
                M::U8 => format!("((uint8_t){}u)", bits as u8),
                M::I16 => format!("((int16_t){})", bits as i16),
                M::U16 => format!("((uint16_t){}u)", bits as u16),
                M::I32 => format!("((int32_t){}u)", bits as u32),
                M::U32 => format!("{}u", bits as u32),
                M::I64 => format!("((int64_t){}ull)", bits),
                M::U64 | M::PTR => format!("{}ull", bits),
                M::F32 => format!("ukl_f32_of_u32({}u)", bits as u32),
                M::F64 => format!("ukl_f64_of_u64({}ull)", bits),
                _ => format!("{}ull", bits),
            };
        }
        self.name_of(x)
    }

    fn m_expr(&self, x: V) -> String {
        let i = self.inst(x);
        match i.op {
            O::AllLanes => "pt32".into(),
            O::NoLanes => "svpfalse_b()".into(),
            O::Entry => if self.full { "pt32".into() } else { "entry_k".into() },
            _ if i.shape == Shape::Mask => self.name_of(x),
            _ if i.shape == Shape::Uniform => format!("(({} != 0) ? pt32 : svpfalse_b())", self.u_expr(x)),
            _ => format!("svcmpne_n_u32(pt32, {}, 0u)", self.l32_u_expr(x)),
        }
    }

    fn l32_u_expr(&self, x: V) -> String {
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => format!("svdup_u32((uint32_t)({}))", self.u_expr(x)),
            Shape::Mask => format!("svsel_u32({}, svdup_u32(1u), svdup_u32(0u))", self.m_expr(x)),
            Shape::Lanes => {
                if i.m == M::F32 {
                    format!("svreinterpret_u32_f32({})", self.name_of(x))
                } else {
                    self.name_of(x)
                }
            }
            Shape::None => "svdup_u32(0u)".into(),
        }
    }

    fn l32_s_expr(&self, x: V) -> String {
        format!("svreinterpret_s32_u32({})", self.l32_u_expr(x))
    }

    fn l32_f_expr(&self, x: V) -> String {
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => format!("svdup_f32((float)({}))", self.u_expr(x)),
            Shape::Lanes if i.m == M::F32 => self.name_of(x),
            _ => format!("svreinterpret_f32_u32({})", self.l32_u_expr(x)),
        }
    }

    fn l64_u_expr(&self, x: V) -> (String, String) {
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => {
                let s = format!("svdup_u64((uint64_t)({}))", self.u_expr(x));
                (s.clone(), s)
            }
            Shape::Lanes if i.m == M::F64 => {
                let n = self.name_of(x);
                (format!("svreinterpret_u64_f64({n}_0)"), format!("svreinterpret_u64_f64({n}_1)"))
            }
            Shape::Lanes if wide(i.m) => {
                let n = self.name_of(x);
                (format!("{n}_0"), format!("{n}_1"))
            }
            _ => {
                let u = self.l32_u_expr(x);
                (format!("svunpklo_u64({u})"), format!("svunpkhi_u64({u})"))
            }
        }
    }

    fn l64_s_expr(&self, x: V) -> (String, String) {
        let (a, b) = self.l64_u_expr(x);
        (format!("svreinterpret_s64_u64({a})"), format!("svreinterpret_s64_u64({b})"))
    }

    fn l64_f_expr(&self, x: V) -> (String, String) {
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => {
                let s = format!("svdup_f64((double)({}))", self.u_expr(x));
                (s.clone(), s)
            }
            Shape::Lanes if i.m == M::F64 => {
                let n = self.name_of(x);
                (format!("{n}_0"), format!("{n}_1"))
            }
            _ => {
                let (a, b) = self.l64_u_expr(x);
                (format!("svreinterpret_f64_u64({a})"), format!("svreinterpret_f64_u64({b})"))
            }
        }
    }

    fn konst_i64(&self, x: V) -> Option<i64> {
        let i = self.inst(x);
        if i.op != O::Const {
            return None;
        }
        let bits = u64::from(i.a) | (u64::from(i.b) << 32);
        Some(if i.m.signed() {
            match i.m {
                M::I8 => (bits as i8) as i64,
                M::I16 => (bits as i16) as i64,
                M::I32 => (bits as i32) as i64,
                _ => bits as i64,
            }
        } else {
            bits as i64
        })
    }

    fn emit_inst(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        match i.op {
            O::Const => {
                let _ = writeln!(self.body, "    v{x} = {};", self.u_expr(x));
            }
            O::Arg => {
                if self.kernel {
                    let j = i.a as usize;
                    let (_, pm) = self.g.params[j];
                    if pm.is_agg() {
                        let _ = writeln!(self.body, "    v{x} = (uint64_t)(uintptr_t)argv[{j}];");
                    } else {
                        let _ = writeln!(self.body, "    v{x} = {};", self.ld_scalar_expr(m, &format!("(uint64_t)(uintptr_t)argv[{j}]")));
                    }
                }
            }
            O::Entry => {
                let _ = writeln!(self.body, "    v{x} = {};", if self.full { "pt32" } else { "entry_k" });
            }
            O::AllLanes => {
                let _ = writeln!(self.body, "    v{x} = pt32;");
            }
            O::NoLanes => {
                let _ = writeln!(self.body, "    v{x} = svpfalse_b();");
            }
            O::Undef | O::Param => {}
            O::Bin => self.emit_bin(x, i)?,
            O::Un => self.emit_un(x, i)?,
            O::Cast => self.emit_cast(x, i)?,
            O::Select => {
                if i.shape == Shape::Uniform {
                    if self.inst(i.a).shape == Shape::Uniform {
                        let _ = writeln!(self.body, "    v{x} = ({} != 0) ? ({}) : ({});", self.u_expr(i.a), self.u_expr(i.b), self.u_expr(i.c));
                    } else if self.is_non_empty(i.a) {
                        let _ = writeln!(self.body, "    v{x} = ({});", self.u_expr(i.b));
                    } else {
                        let c = self.any_expr(i.a);
                        let _ = writeln!(self.body, "    v{x} = ({c}) ? ({}) : ({});", self.u_expr(i.b), self.u_expr(i.c));
                    }
                } else if i.shape == Shape::Mask {
                    let k = self.m_expr(i.a);
                    let a = self.m_expr(i.b);
                    let b = self.m_expr(i.c);
                    let _ = writeln!(self.body, "    v{x} = svsel_b({k}, {a}, {b});");
                } else if m == M::F32 {
                    let _ = writeln!(self.body, "    v{x} = svsel_f32({}, {}, {});", self.m_expr(i.a), self.l32_f_expr(i.b), self.l32_f_expr(i.c));
                } else if m == M::F64 {
                    let k = self.m_expr(i.a);
                    let (a0, a1) = self.l64_f_expr(i.b);
                    let (b0, b1) = self.l64_f_expr(i.c);
                    let _ = writeln!(self.body, "    v{x}_0 = svsel_f64(svunpklo_b({k}), {a0}, {b0});");
                    let _ = writeln!(self.body, "    v{x}_1 = svsel_f64(svunpkhi_b({k}), {a1}, {b1});");
                } else if wide(m) {
                    let k = self.m_expr(i.a);
                    let (a0, a1) = self.l64_u_expr(i.b);
                    let (b0, b1) = self.l64_u_expr(i.c);
                    let _ = writeln!(self.body, "    v{x}_0 = svsel_u64(svunpklo_b({k}), {a0}, {b0});");
                    let _ = writeln!(self.body, "    v{x}_1 = svsel_u64(svunpkhi_b({k}), {a1}, {b1});");
                } else {
                    let _ = writeln!(self.body, "    v{x} = svsel_u32({}, {}, {});", self.m_expr(i.a), self.l32_u_expr(i.b), self.l32_u_expr(i.c));
                }
            }
            O::First => {
                if self.inst(i.a).shape == Shape::Uniform {
                    let _ = writeln!(self.body, "    v{x} = ({})({});", c_u_ty(m)?, self.u_expr(i.a));
                } else if self.is_all_lanes(i.b) {
                    if m == M::F32 {
                        let _ = writeln!(self.body, "    v{x} = svlasta_f32(svpfalse_b(), {});", self.l32_f_expr(i.a));
                    } else if m == M::F64 {
                        let (a0, _) = self.l64_f_expr(i.a);
                        let _ = writeln!(self.body, "    v{x} = svlasta_f64(svpfalse_b(), {a0});");
                    } else if wide(m) {
                        let (a0, _) = self.l64_u_expr(i.a);
                        let _ = writeln!(self.body, "    v{x} = ({})svlasta_u64(svpfalse_b(), {a0});", c_u_ty(m)?);
                    } else {
                        let _ = writeln!(self.body, "    v{x} = ({})svlasta_u32(svpfalse_b(), {});", c_u_ty(m)?, self.l32_u_expr(i.a));
                    }
                } else {
                    let k = self.m_expr(i.b);
                    if m == M::F32 {
                        let _ = writeln!(self.body, "    v{x} = svlasta_f32(svbrkb_b_z(pt32, {k}), {});", self.l32_f_expr(i.a));
                    } else if m == M::F64 {
                        let t = self.fresh();
                        let (a0, a1) = self.l64_f_expr(i.a);
                        let _ = writeln!(self.body, "    svbool_t _fp{t} = svunpklo_b({k});");
                        let _ = writeln!(self.body, "    v{x} = svptest_any(pt64, _fp{t}) ? svlasta_f64(svbrkb_b_z(pt64, _fp{t}), {a0}) : svlasta_f64(svbrkb_b_z(pt64, svunpkhi_b({k})), {a1});");
                    } else if wide(m) {
                        let t = self.fresh();
                        let (a0, a1) = self.l64_u_expr(i.a);
                        let _ = writeln!(self.body, "    svbool_t _fp{t} = svunpklo_b({k});");
                        let _ = writeln!(self.body, "    v{x} = ({})(svptest_any(pt64, _fp{t}) ? svlasta_u64(svbrkb_b_z(pt64, _fp{t}), {a0}) : svlasta_u64(svbrkb_b_z(pt64, svunpkhi_b({k})), {a1}));", c_u_ty(m)?);
                    } else {
                        let _ = writeln!(self.body, "    v{x} = ({})svlasta_u32(svbrkb_b_z(pt32, {k}), {});", c_u_ty(m)?, self.l32_u_expr(i.a));
                    }
                }
            }
            // A hint: a uniform address prefetched, lanes' left to the loads (as `rsa`'s per-lane form, no gather).
            O::Prefetch => {
                if self.inst(i.a).shape == Shape::Uniform {
                    let _ = writeln!(self.body, "    __builtin_prefetch((const void*)(uintptr_t)({}));", self.u_expr(i.a));
                }
            }
            // Every active lane holds the first active lane's value (`svlasta` after `svbrkb`, as `O::First`).
            O::LanesAllEqual => {
                if self.inst(i.a).shape == Shape::Uniform {
                    let _ = writeln!(self.body, "    v{x} = ({})1;", c_u_ty(m)?);
                } else {
                    let k = self.m_expr(i.b);
                    let a = self.l32_u_expr(i.a);
                    let _ = writeln!(self.body, "    v{x} = ({})!svptest_any({k}, svcmpne_n_u32({k}, {a}, svlasta_u32(svbrkb_b_z(pt32, {k}), {a})));", c_u_ty(m)?);
                }
            }
            O::MaskOf => {
                let a = self.inst(i.a);
                let expr = match a.shape {
                    Shape::Uniform => format!("(({} != 0) ? pt32 : svpfalse_b())", self.u_expr(i.a)),
                    Shape::Mask => self.m_expr(i.a),
                    Shape::Lanes if wide(a.m) => {
                        let (a0, a1) = self.l64_u_expr(i.a);
                        format!("svcmpne_n_u32(pt32, svuzp1_u32(svreinterpret_u32_u64(svsel_u64(svcmpne_n_u64(pt64, {a0}, 0ull), svdup_u64(1ull), svdup_u64(0ull))), svreinterpret_u32_u64(svsel_u64(svcmpne_n_u64(pt64, {a1}, 0ull), svdup_u64(1ull), svdup_u64(0ull)))), 0u)")
                    }
                    _ => format!("svcmpne_n_u32(pt32, {}, 0u)", self.l32_u_expr(i.a)),
                };
                let _ = writeln!(self.body, "    v{x} = {expr};");
            }
            O::MAnd => {
                let _ = writeln!(self.body, "    v{x} = svand_b_z(pt32, {}, {});", self.m_expr(i.a), self.m_expr(i.b));
            }
            O::MOr => {
                let _ = writeln!(self.body, "    v{x} = svorr_b_z(pt32, {}, {});", self.m_expr(i.a), self.m_expr(i.b));
            }
            O::MAndNot => {
                let _ = writeln!(self.body, "    v{x} = svbic_b_z(pt32, {}, {});", self.m_expr(i.a), self.m_expr(i.b));
            }
            O::Any | O::AnyGroup => {
                if !self.used[x as usize] {
                    // Dead after pure-diamond branch elision: skip `svptest_any` (~30 ns)!
                } else if self.is_non_empty(i.a) {
                    let _ = writeln!(self.body, "    v{x} = 1u;");
                } else {
                    let a = self.any_expr(i.a);
                    let _ = writeln!(self.body, "    v{x} = {a} ? 1u : 0u;");
                }
            }
            O::Bits => {
                let _ = writeln!(self.body, "    v{x} = ({})ukl_bits16({});", c_u_ty(m)?, self.m_expr(i.a));
            }
            O::Global => {
                let _ = writeln!(self.body, "    v{x} = (uint64_t)(uintptr_t)(data + {}u);", i.a);
            }
            O::Shared => {
                let _ = writeln!(self.body, "    v{x} = (uint64_t)(uintptr_t)(tg + {}u);", i.a);
            }
            O::FrameAddr if i.shape == Shape::Uniform => {
                let _ = writeln!(self.body, "    v{x} = (uint64_t)(uintptr_t)(fp + {}u);", i.a);
            }
            O::FrameAddr => {
                let base = format!("((uint64_t)(uintptr_t)(fp + {}u))", i.a);
                let stride = i64::from(i.b);
                let _ = writeln!(self.body, "    v{x}_0 = svadd_u64_x(pt64, svdup_u64({base}), svindex_u64(0ull, {}ull));", i.b);
                let _ = writeln!(self.body, "    v{x}_1 = svadd_u64_x(pt64, svdup_u64({base}), svindex_u64({}ull, {}ull));", 8u64 * u64::from(i.b), i.b);
                let aos = if matches!(stride, 4 | 8 | 12 | 16) { Some((base.clone(), 0)) } else { None };
                self.lin.insert(x, Lin { base, stride, aos });
            }
            O::Load => self.emit_load(x, i)?,
            O::Store => self.emit_store(i)?,
            O::Copy | O::Zero => self.emit_copy_zero(i)?,
            O::Lid | O::Gid => {
                let is_gid = i.op == O::Gid;
                if i.shape == Shape::Uniform {
                    let d = self.u_expr(i.a);
                    let base = format!("((({d}) == 0u) ? lid0 : 0u)");
                    let expr = if is_gid {
                        format!("({base} + ((({d}) < 3u) ? (l->group[{d}] * l->block[{d}]) : 0u))")
                    } else {
                        base
                    };
                    let _ = writeln!(self.body, "    v{x} = ({})({expr});", c_u_ty(m)?);
                } else if self.konst_i64(i.a) == Some(0) {
                    let base = if is_gid {
                        "(lid0 + l->group[0] * l->block[0])".to_string()
                    } else {
                        "lid0".to_string()
                    };
                    if wide(m) {
                        let _ = writeln!(self.body, "    v{x}_0 = svindex_u64((uint64_t)({base}), 1ull);");
                        let _ = writeln!(self.body, "    v{x}_1 = svindex_u64((uint64_t)({base}) + 8ull, 1ull);");
                    } else {
                        let _ = writeln!(self.body, "    v{x} = svindex_u32((uint32_t)({base}), 1u);");
                    }
                    self.lin.insert(x, Lin { base: format!("((uint64_t)({base}))"), stride: 1, aos: None });
                } else {
                    let d = self.u_expr(i.a);
                    let t = self.fresh();
                    let _ = writeln!(self.body, "    uint32_t _d{t} = (uint32_t)({d});");
                    let _ = writeln!(self.body, "    svuint32_t _v{t} = (_d{t} == 0u) ? svindex_u32(lid0, 1u) : svdup_u32(0u);");
                    if is_gid {
                        let _ = writeln!(self.body, "    if (_d{t} < 3u) _v{t} = svadd_n_u32_x(pt32, _v{t}, l->group[_d{t}] * l->block[_d{t}]);");
                    }
                    if wide(m) {
                        let _ = writeln!(self.body, "    v{x}_0 = svunpklo_u64(_v{t}); v{x}_1 = svunpkhi_u64(_v{t});");
                    } else {
                        let _ = writeln!(self.body, "    v{x} = _v{t};");
                    }
                }
            }
            O::Lane => {
                let _ = writeln!(self.body, "    v{x} = svindex_u32(0u, 1u);");
                self.lin.insert(x, Lin { base: "0ull".into(), stride: 1, aos: None });
            }
            O::GroupInfo => {
                let bi = Builtin::of(u32::from(i.sub));
                let d = self.u_expr(i.a);
                let e = match bi {
                    Builtin::LocalSize => format!("((({d}) < 3u) ? l->block[{d}] : 1u)"),
                    Builtin::GroupId => format!("((({d}) < 3u) ? l->group[{d}] : 0u)"),
                    Builtin::NumGroups => format!("((({d}) < 3u) ? l->groups[{d}] : 1u)"),
                    _ => format!("((({d}) < 3u) ? (l->groups[{d}] * l->block[{d}]) : 1u)"),
                };
                let _ = writeln!(self.body, "    v{x} = ({})({e});", c_u_ty(m)?);
            }
            O::LaneOp => self.emit_laneop(x, i)?,
            O::Shuffle => self.emit_shuffle(x, i)?,
            O::Reduce => self.emit_reduce(x, i)?,
            O::Atomic => self.emit_atomic(x, i)?,
            O::Agree => {
                if m != M::VOID && i.shape != Shape::None {
                    let _ = writeln!(self.body, "    v{x} = {};", self.u_expr(i.c));
                }
            }
            O::Bar => {
                if let Some(regs) = self.regs {
                    let next = regs.after_bar[&x];
                    let vals = regs.live_in[next as usize].clone();
                    self.emit_saves(&vals)?;
                    let _ = writeln!(self.body, "    return {next}u;");
                    let _ = writeln!(self.body, "reg_{next}:;");
                    self.lin.clear();
                    self.idx_at.clear();
                    self.block_any.clear();
                    self.emit_reloads(&vals)?;
                }
            }
            O::SgBar => {}
            O::Yield => return err("Yield"),
            O::Clock => {
                let _ = writeln!(self.body, "    v{x} = 0ull;");
            }
            O::MatrixGemm | O::MatrixSgMma => return err("Matrix builtins not emitted in SME2 C AOT"),
            // A hint: nothing to emit.
            O::Prefetch => {}
            // Whether the mask's lanes of `a` are one value: the first's (as `First`), and no lane's unlike it.
            O::LanesAllEqual => {
                if self.inst(i.a).shape == Shape::Uniform {
                    let _ = writeln!(self.body, "    v{x} = 1;");
                } else {
                    let k = self.m_expr(i.b);
                    let a = self.l32_u_expr(i.a);
                    let t = self.fresh();
                    let _ = writeln!(self.body, "    uint32_t _f{t} = svlasta_u32(svbrkb_b_z(pt32, {k}), {a});");
                    let _ = writeln!(self.body, "    v{x} = !svptest_any({k}, svcmpne_n_u32({k}, {a}, _f{t}));");
                }
            }
            O::Call => self.emit_call(x, i)?,
            O::Jump => self.emit_jump(i)?,
            O::Br => {
                let (bt, bf) = (i.b as usize, i.c as usize);
                let ci = self.inst(i.a);
                if self.elided_br.contains(&self.cur_block)
                    || (matches!(ci.op, O::Any | O::AnyGroup) && self.is_non_empty(ci.a))
                {
                    self.emit_branch_to(bt)?;
                } else {
                    let c = self.u_expr(i.a);
                    let _ = writeln!(self.body, "    if ({c} != 0) {{");
                    self.emit_branch_to(bt)?;
                    let _ = writeln!(self.body, "    }} else {{");
                    self.emit_branch_to(bf)?;
                    let _ = writeln!(self.body, "    }}");
                }
            }
            O::Switch => {
                let v = self.u_expr(i.a);
                let labels: Vec<(u64, u32)> = self.f.labels(i).collect();
                let def = self.f.default_of(i) as usize;
                let _ = writeln!(self.body, "    switch ((uint64_t)({v})) {{");
                for (val, to) in labels {
                    let _ = writeln!(self.body, "        case {val}ull: {{");
                    self.emit_branch_to(to as usize)?;
                    let _ = writeln!(self.body, "        }}");
                }
                let _ = writeln!(self.body, "        default: {{");
                self.emit_branch_to(def)?;
                let _ = writeln!(self.body, "        }}");
                let _ = writeln!(self.body, "    }}");
            }
            O::Ret => {
                if i.a == NONE || self.f.ret.1 == Shape::None {
                    let _ = writeln!(self.body, "    return;");
                } else {
                    let (rm, rsh) = self.f.ret;
                    match rsh {
                        Shape::Uniform => {
                            let _ = writeln!(self.body, "    return ({})({});", c_u_ty(rm)?, self.u_expr(i.a));
                        }
                        Shape::Mask => {
                            let _ = writeln!(self.body, "    return {};", self.m_expr(i.a));
                        }
                        Shape::Lanes => {
                            if rm == M::F32 {
                                let _ = writeln!(self.body, "    return {};", self.l32_f_expr(i.a));
                            } else if rm == M::F64 {
                                let (a0, a1) = self.l64_f_expr(i.a);
                                let _ = writeln!(self.body, "    return svcreate2_f64({a0}, {a1});");
                            } else if wide(rm) {
                                let (a0, a1) = self.l64_u_expr(i.a);
                                let _ = writeln!(self.body, "    return svcreate2_u64({a0}, {a1});");
                            } else {
                                let _ = writeln!(self.body, "    return {};", self.l32_u_expr(i.a));
                            }
                        }
                        Shape::None => {
                            let _ = writeln!(self.body, "    return;");
                        }
                    }
                }
            }
            O::Halt => {
                if self.regs.is_some() {
                    let _ = writeln!(self.body, "    return {END_REG}u;");
                } else {
                    let _ = writeln!(self.body, "    return;");
                }
            }
        }
        Ok(())
    }

    fn emit_jump(&mut self, i: &Inst) -> R<()> {
        let to = i.a as usize;
        let targs: Vec<V> = self.f.args_of(i).to_vec();
        let params: Vec<V> = self.f.blocks[to].params.clone();
        // Parallel copy via temporaries to avoid clobbering mutually-dependent block params.
        let mut tmps: Vec<(V, String)> = Vec::new();
        for (&a, &p) in targs.iter().zip(&params) {
            let pi = *self.inst(p);
            let t = self.fresh();
            match pi.shape {
                Shape::Uniform => {
                    let _ = writeln!(self.body, "    {} _jp{t} = ({})({});", c_u_ty(pi.m)?, c_u_ty(pi.m)?, self.u_expr(a));
                    tmps.push((p, format!("_jp{t}")));
                }
                Shape::Mask => {
                    let _ = writeln!(self.body, "    svbool_t _jp{t} = {};", self.m_expr(a));
                    tmps.push((p, format!("_jp{t}")));
                }
                Shape::Lanes => {
                    if pi.m == M::F32 {
                        let _ = writeln!(self.body, "    svfloat32_t _jp{t} = {};", self.l32_f_expr(a));
                        tmps.push((p, format!("_jp{t}")));
                    } else if pi.m == M::F64 {
                        let (e0, e1) = self.l64_f_expr(a);
                        let _ = writeln!(self.body, "    svfloat64_t _jp{t}_0 = {e0}, _jp{t}_1 = {e1};");
                        tmps.push((p, format!("_jp{t}")));
                    } else if wide(pi.m) {
                        let (e0, e1) = self.l64_u_expr(a);
                        let _ = writeln!(self.body, "    svuint64_t _jp{t}_0 = {e0}, _jp{t}_1 = {e1};");
                        tmps.push((p, format!("_jp{t}")));
                    } else {
                        let _ = writeln!(self.body, "    svuint32_t _jp{t} = {};", self.l32_u_expr(a));
                        tmps.push((p, format!("_jp{t}")));
                    }
                }
                Shape::None => {}
            }
        }
        for (p, tn) in tmps {
            let pi = *self.inst(p);
            if pi.shape == Shape::Lanes && wide(pi.m) {
                let _ = writeln!(self.body, "    v{p}_0 = {tn}_0; v{p}_1 = {tn}_1;");
            } else {
                let _ = writeln!(self.body, "    v{p} = {tn};");
            }
        }
        if let Some(regs) = self.regs {
            if regs.is_join[to] {
                let r = regs.block_reg[to];
                let vals = regs.live_in[r as usize].clone();
                self.emit_saves(&vals)?;
                let _ = writeln!(self.body, "    return {r}u;");
                return Ok(());
            }
        }
        let _ = writeln!(self.body, "    goto b{to};");
        Ok(())
    }

    fn emit_branch_to(&mut self, to: usize) -> R<()> {
        if let Some(regs) = self.regs {
            if regs.is_join[to] {
                let r = regs.block_reg[to];
                let vals = regs.live_in[r as usize].clone();
                self.emit_saves(&vals)?;
                let _ = writeln!(self.body, "        return {r}u;");
                return Ok(());
            }
        }
        let _ = writeln!(self.body, "        goto b{to};");
        Ok(())
    }

    fn emit_call(&mut self, x: V, i: &Inst) -> R<()> {
        let ci = i.a as usize;
        let callee = &self.g.ssa.funcs[ci];
        let region = self.f.extra[(i.b + i.c) as usize];
        let vals: Vec<V> = self.f.args_of(i).to_vec();
        let mut call_args = format!(
            "argv, l, tg, data, fp ? (fp + {}u) : NULL, lid0, {}",
            u64::from(region) * u64::from(SG),
            self.m_expr(i.d)
        );
        for (idx, &v) in vals.iter().enumerate() {
            let (am, sh) = callee.args[idx];
            match sh {
                Shape::Uniform => {
                    let _ = write!(call_args, ", ({})({})", c_u_ty(am)?, self.u_expr(v));
                }
                Shape::Mask => {
                    let _ = write!(call_args, ", {}", self.m_expr(v));
                }
                Shape::Lanes => {
                    if am == M::F32 {
                        let _ = write!(call_args, ", {}", self.l32_f_expr(v));
                    } else if am == M::F64 {
                        let (a0, a1) = self.l64_f_expr(v);
                        let _ = write!(call_args, ", {a0}, {a1}");
                    } else if wide(am) {
                        let (a0, a1) = self.l64_u_expr(v);
                        let _ = write!(call_args, ", {a0}, {a1}");
                    } else {
                        let _ = write!(call_args, ", {}", self.l32_u_expr(v));
                    }
                }
                Shape::None => {}
            }
        }
        let call = format!("{}_fn{ci}({call_args})", self.g.name);
        match callee.ret.1 {
            Shape::None => {
                let _ = writeln!(self.body, "    {call};");
            }
            Shape::Lanes if callee.ret.0 == M::F64 => {
                let t = self.fresh();
                let _ = writeln!(self.body, "    svfloat64x2_t _cr{t} = {call}; v{x}_0 = svget2_f64(_cr{t}, 0); v{x}_1 = svget2_f64(_cr{t}, 1);");
            }
            Shape::Lanes if wide(callee.ret.0) => {
                let t = self.fresh();
                let _ = writeln!(self.body, "    svuint64x2_t _cr{t} = {call}; v{x}_0 = svget2_u64(_cr{t}, 0); v{x}_1 = svget2_u64(_cr{t}, 1);");
            }
            _ => {
                let _ = writeln!(self.body, "    v{x} = {call};");
            }
        }
        Ok(())
    }

    fn ld_scalar_expr(&self, m: M, addr: &str) -> String {
        match m {
            M::B => format!("(ukl_ld_u8({addr}) != 0u ? 1u : 0u)"),
            M::I8 => format!("((int8_t)ukl_ld_i8({addr}))"),
            M::U8 => format!("((uint8_t)ukl_ld_u8({addr}))"),
            M::I16 => format!("((int16_t)ukl_ld_i16({addr}))"),
            M::U16 => format!("((uint16_t)ukl_ld_u16({addr}))"),
            M::I32 => format!("ukl_ld_i32({addr})"),
            M::U32 => format!("ukl_ld_u32({addr})"),
            M::I64 => format!("ukl_ld_i64({addr})"),
            M::U64 | M::PTR => format!("ukl_ld_u64({addr})"),
            M::F32 => format!("ukl_ld_f32({addr})"),
            M::F64 => format!("ukl_ld_f64({addr})"),
            _ => format!("ukl_ld_u64({addr})"),
        }
    }

    fn st_scalar_stmt(&self, m: M, addr: &str, val: &str) -> String {
        match m {
            M::B | M::I8 | M::U8 => format!("ukl_st_u8({addr}, (uint32_t)({val}));"),
            M::I16 | M::U16 => format!("ukl_st_u16({addr}, (uint32_t)({val}));"),
            M::I32 | M::U32 => format!("ukl_st_u32({addr}, (uint32_t)({val}));"),
            M::I64 | M::U64 | M::PTR => format!("ukl_st_u64({addr}, (uint64_t)({val}));"),
            M::F32 => format!("ukl_st_f32({addr}, (float)({val}));"),
            M::F64 => format!("ukl_st_f64({addr}, (double)({val}));"),
            _ => format!("ukl_st_u64({addr}, (uint64_t)({val}));"),
        }
    }

    fn emit_load(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let e = self.ld_scalar_expr(m, &a);
            if self.is_non_empty(i.b) || is_safe_u_ptr(self.f, i.a) {
                let _ = writeln!(self.body, "    v{x} = {e};");
            } else {
                let any = self.any_expr(i.b);
                let _ = writeln!(self.body, "    if ({any}) v{x} = {e};");
            }
            return Ok(());
        }
        let k = self.m_expr(i.b);
        // Fast path 1: contiguous unit-stride linear address -> ONE 512-bit predicated `svld1`!
        if let Some(lin) = self.lin.get(&i.a).cloned() {
            if lin.stride == i64::from(m.bytes()) {
                let ptr = format!("(uintptr_t)({})", lin.base);
                match m {
                    M::B => {
                        let _ = writeln!(self.body, "    v{x} = svsel_u32(svcmpne_n_u32(pt32, svld1ub_u32({k}, (const uint8_t*){ptr}), 0u), svdup_u32(1u), svdup_u32(0u));");
                    }
                    M::U8 => {
                        let _ = writeln!(self.body, "    v{x} = svld1ub_u32({k}, (const uint8_t*){ptr});");
                    }
                    M::I8 => {
                        let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32(svld1sb_s32({k}, (const int8_t*){ptr}));");
                    }
                    M::U16 => {
                        let _ = writeln!(self.body, "    v{x} = svld1uh_u32({k}, (const uint16_t*){ptr});");
                    }
                    M::I16 => {
                        let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32(svld1sh_s32({k}, (const int16_t*){ptr}));");
                    }
                    M::U32 | M::I32 => {
                        let _ = writeln!(self.body, "    v{x} = svld1_u32({k}, (const uint32_t*){ptr});");
                    }
                    M::F32 => {
                        let _ = writeln!(self.body, "    v{x} = svld1_f32({k}, (const float*){ptr});");
                    }
                    M::U64 | M::I64 | M::PTR => {
                        let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(svunpklo_b({k}), (const uint64_t*){ptr});");
                        let _ = writeln!(self.body, "    v{x}_1 = svld1_u64(svunpkhi_b({k}), ((const uint64_t*){ptr}) + 8);");
                    }
                    M::F64 => {
                        let _ = writeln!(self.body, "    v{x}_0 = svld1_f64(svunpklo_b({k}), (const double*){ptr});");
                        let _ = writeln!(self.body, "    v{x}_1 = svld1_f64(svunpkhi_b({k}), ((const double*){ptr}) + 8);");
                    }
                    _ => return err(format!("contiguous load {m:?}")),
                }
                return Ok(());
            }
        }
        // Fast path 1a: AoS struct stride (4, 8, 12, or 16 bytes) -> ONE hardware `svld{1,2,3,4}_u32` or `svld2_u64`!
        // Zero stack spills, zero `ukl_bits16`, zero store-forwarding stalls; LLVM CSEs sibling field loads into ONE instruction.
        if let Some(lin) = self.lin.get(&i.a).cloned() {
            if let Some((sb, off)) = &lin.aos {
                let bytes = m.bytes();
                let off = *off;
                if matches!(lin.stride, 4 | 8 | 12 | 16) && (u64::from(off) + u64::from(bytes)) <= lin.stride as u64 && off % bytes == 0 {
                    let ptr = format!("(uintptr_t)({sb})");
                    if wide(m) && lin.stride == 16 && (off == 0 || off == 8) {
                        let slot = off / 8;
                        if m == M::F64 {
                            let _ = writeln!(self.body, "    v{x}_0 = svget2_f64(svld2_f64(svunpklo_b({k}), (const double*){ptr}), {slot});");
                            let _ = writeln!(self.body, "    v{x}_1 = svget2_f64(svld2_f64(svunpkhi_b({k}), ((const double*){ptr}) + 16), {slot});");
                        } else {
                            let _ = writeln!(self.body, "    v{x}_0 = svget2_u64(svld2_u64(svunpklo_b({k}), (const uint64_t*){ptr}), {slot});");
                            let _ = writeln!(self.body, "    v{x}_1 = svget2_u64(svld2_u64(svunpkhi_b({k}), ((const uint64_t*){ptr}) + 16), {slot});");
                        }
                        return Ok(());
                    } else if !wide(m) {
                        let word_idx = off / 4;
                        let bit_off = (off % 4) * 8;
                        let w_expr = match lin.stride {
                            4 => format!("svld1_u32({k}, (const uint32_t*){ptr})"),
                            8 => format!("svget2_u32(svld2_u32({k}, (const uint32_t*){ptr}), {word_idx})"),
                            12 => format!("svget3_u32(svld3_u32({k}, (const uint32_t*){ptr}), {word_idx})"),
                            16 => format!("svget4_u32(svld4_u32({k}, (const uint32_t*){ptr}), {word_idx})"),
                            _ => unreachable!(),
                        };
                        let shifted = if bit_off == 0 {
                            w_expr.clone()
                        } else {
                            format!("svlsr_n_u32_x(pt32, {w_expr}, {bit_off}u)")
                        };
                        match m {
                            M::F32 => {
                                let _ = writeln!(self.body, "    v{x} = svreinterpret_f32_u32({w_expr});");
                            }
                            M::U32 | M::I32 => {
                                let _ = writeln!(self.body, "    v{x} = {w_expr};");
                            }
                            M::U16 => {
                                let _ = writeln!(self.body, "    v{x} = svand_n_u32_x(pt32, {shifted}, 0xffffu);");
                            }
                            M::I16 => {
                                let lsh = 16 - bit_off;
                                let top = if lsh == 0 {
                                    w_expr
                                } else {
                                    format!("svlsl_n_u32_x(pt32, {w_expr}, {lsh}u)")
                                };
                                let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32(svasr_n_s32_x(pt32, svreinterpret_s32_u32({top}), 16));");
                            }
                            M::U8 => {
                                let _ = writeln!(self.body, "    v{x} = svand_n_u32_x(pt32, {shifted}, 0xffu);");
                            }
                            M::I8 => {
                                let lsh = 24 - bit_off;
                                let top = if lsh == 0 {
                                    w_expr
                                } else {
                                    format!("svlsl_n_u32_x(pt32, {w_expr}, {lsh}u)")
                                };
                                let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32(svasr_n_s32_x(pt32, svreinterpret_s32_u32({top}), 24));");
                            }
                            M::B => {
                                let _ = writeln!(self.body, "    v{x} = svsel_u32(svcmpne_n_u32(pt32, svand_n_u32_x(pt32, {shifted}, 0xffu), 0u), svdup_u32(1u), svdup_u32(0u));");
                            }
                            _ => unreachable!(),
                        }
                        return Ok(());
                    }
                }
            }
        }
        // Fast path 2: uniform address loaded into lanes (broadcast load).
        if self.inst(i.a).shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let t = self.fresh();
            let e = self.ld_scalar_expr(m, &a);
            let guard = if self.is_non_empty(i.b) || is_safe_u_ptr(self.f, i.a) {
                String::new()
            } else {
                let any = self.any_expr(i.b);
                format!("if ({any}) ")
            };
            let _ = writeln!(self.body, "    {} _bl{t} = 0; {guard}_bl{t} = {e};", c_u_ty(m)?);
            if m == M::F32 {
                let _ = writeln!(self.body, "    v{x} = svdup_f32(_bl{t});");
            } else if m == M::F64 {
                let _ = writeln!(self.body, "    v{x}_0 = svdup_f64(_bl{t}); v{x}_1 = svdup_f64(_bl{t});");
            } else if wide(m) {
                let _ = writeln!(self.body, "    v{x}_0 = svdup_u64((uint64_t)_bl{t}); v{x}_1 = svdup_u64((uint64_t)_bl{t});");
            } else {
                let _ = writeln!(self.body, "    v{x} = svdup_u32((uint32_t)(int32_t)_bl{t});");
            }
            return Ok(());
        }
        // Fast path 3: non-unit constant stride, indexed `base + ix * scale`, or general gather.
        // Uses 32-bit index spills (64B vs 128B) when `idx_at` matches, and an unrolled 64-bit-packed
        // MLP path whenever all 16 lanes are active, with at most ONE `ukl_bits16` crossing.
        let t = self.fresh();
        let addr_tmpl: String = if let Some(lin) = self.lin.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _gb{t} = (uint64_t)({});", lin.base);
            format!("(_gb{t} + (uint64_t)(IDX) * {}ull)", lin.stride as u64)
        } else if let Some(ia) = self.idx_at.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _gb{t} = (uint64_t)({});", ia.base);
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _gx{t}[16]; svst1_u32(pt32, _gx{t}, {});", self.l32_u_expr(ia.ix));
            if ia.scale == 1 {
                format!("(_gb{t} + (uint64_t)_gx{t}[IDX])")
            } else {
                format!("(_gb{t} + (uint64_t)_gx{t}[IDX] * {}ull)", ia.scale)
            }
        } else {
            let (a0, a1) = self.l64_u_expr(i.a);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _ga{t}[16]; svst1_u64(pt64, _ga{t}, {a0}); svst1_u64(pt64, _ga{t} + 8, {a1});");
            format!("_ga{t}[IDX]")
        };
        let addr_j = addr_tmpl.replace("IDX", "_j");
        let addr_j0 = addr_tmpl.replace("IDX", "_p * 2");
        let addr_j1 = addr_tmpl.replace("IDX", "_p * 2 + 1");
        let full_mask = self.is_all_lanes(i.b);
        if m == M::F32 {
            if full_mask {
                let _ = writeln!(self.body, "    _Alignas(64) UklPack16 _gp{t};");
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (int _p = 0; _p < 8; _p++) {{ uint32_t _a0 = ukl_u32_of_f32(ukl_ld_f32({addr_j0})); uint32_t _a1 = ukl_u32_of_f32(ukl_ld_f32({addr_j1})); _gp{t}.u64[_p] = (uint64_t)_a0 | ((uint64_t)_a1 << 32); }}");
                let _ = writeln!(self.body, "    v{x} = svld1_f32(pt32, _gp{t}.f32);");
            } else {
                let _ = writeln!(self.body, "    uint32_t _gm{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_gm{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        _Alignas(64) UklPack16 _gp{t};");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (int _p = 0; _p < 8; _p++) {{ uint32_t _a0 = ukl_u32_of_f32(ukl_ld_f32({addr_j0})); uint32_t _a1 = ukl_u32_of_f32(ukl_ld_f32({addr_j1})); _gp{t}.u64[_p] = (uint64_t)_a0 | ((uint64_t)_a1 << 32); }}");
                let _ = writeln!(self.body, "        v{x} = svld1_f32(pt32, _gp{t}.f32);");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        _Alignas(64) float _gr{t}[16] = {{0}};");
                let _ = writeln!(self.body, "        for (uint32_t _m = _gm{t}; _m != 0u; _m &= _m - 1u) {{ int _j = __builtin_ctz(_m); _gr{t}[_j] = ukl_ld_f32({addr_j}); }}");
                let _ = writeln!(self.body, "        v{x} = svld1_f32(pt32, _gr{t});");
                let _ = writeln!(self.body, "    }}");
            }
        } else if m == M::F64 {
            if full_mask {
                let _ = writeln!(self.body, "    _Alignas(64) double _gr{t}[16];");
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (int _j = 0; _j < 16; _j++) _gr{t}[_j] = ukl_ld_f64({addr_j});");
                let _ = writeln!(self.body, "    v{x}_0 = svld1_f64(pt64, _gr{t}); v{x}_1 = svld1_f64(pt64, _gr{t} + 8);");
            } else {
                let _ = writeln!(self.body, "    _Alignas(64) double _gr{t}[16] = {{0}};");
                let _ = writeln!(self.body, "    uint32_t _gm{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_gm{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (int _j = 0; _j < 16; _j++) _gr{t}[_j] = ukl_ld_f64({addr_j});");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        for (uint32_t _m = _gm{t}; _m != 0u; _m &= _m - 1u) {{ int _j = __builtin_ctz(_m); _gr{t}[_j] = ukl_ld_f64({addr_j}); }}");
                let _ = writeln!(self.body, "    }}");
                let _ = writeln!(self.body, "    v{x}_0 = svld1_f64(pt64, _gr{t}); v{x}_1 = svld1_f64(pt64, _gr{t} + 8);");
            }
        } else if wide(m) {
            let expr = self.ld_scalar_expr(m, &addr_j);
            if full_mask {
                let _ = writeln!(self.body, "    _Alignas(64) uint64_t _gr{t}[16];");
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (int _j = 0; _j < 16; _j++) _gr{t}[_j] = (uint64_t)({expr});");
                let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(pt64, _gr{t}); v{x}_1 = svld1_u64(pt64, _gr{t} + 8);");
            } else {
                let _ = writeln!(self.body, "    _Alignas(64) uint64_t _gr{t}[16] = {{0}};");
                let _ = writeln!(self.body, "    uint32_t _gm{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_gm{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (int _j = 0; _j < 16; _j++) _gr{t}[_j] = (uint64_t)({expr});");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        for (uint32_t _m = _gm{t}; _m != 0u; _m &= _m - 1u) {{ int _j = __builtin_ctz(_m); _gr{t}[_j] = (uint64_t)({expr}); }}");
                let _ = writeln!(self.body, "    }}");
                let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(pt64, _gr{t}); v{x}_1 = svld1_u64(pt64, _gr{t} + 8);");
            }
        } else {
            let expr = self.ld_scalar_expr(m, &addr_j);
            let expr0 = self.ld_scalar_expr(m, &addr_j0);
            let expr1 = self.ld_scalar_expr(m, &addr_j1);
            if full_mask {
                let _ = writeln!(self.body, "    _Alignas(64) UklPack16 _gp{t};");
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (int _p = 0; _p < 8; _p++) {{ uint32_t _a0 = (uint32_t)({expr0}); uint32_t _a1 = (uint32_t)({expr1}); _gp{t}.u64[_p] = (uint64_t)_a0 | ((uint64_t)_a1 << 32); }}");
                let _ = writeln!(self.body, "    v{x} = svld1_u32(pt32, _gp{t}.u32);");
            } else {
                let _ = writeln!(self.body, "    uint32_t _gm{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_gm{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        _Alignas(64) UklPack16 _gp{t};");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (int _p = 0; _p < 8; _p++) {{ uint32_t _a0 = (uint32_t)({expr0}); uint32_t _a1 = (uint32_t)({expr1}); _gp{t}.u64[_p] = (uint64_t)_a0 | ((uint64_t)_a1 << 32); }}");
                let _ = writeln!(self.body, "        v{x} = svld1_u32(pt32, _gp{t}.u32);");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        _Alignas(64) uint32_t _gr{t}[16] = {{0}};");
                let _ = writeln!(self.body, "        for (uint32_t _m = _gm{t}; _m != 0u; _m &= _m - 1u) {{ int _j = __builtin_ctz(_m); _gr{t}[_j] = (uint32_t)({expr}); }}");
                let _ = writeln!(self.body, "        v{x} = svld1_u32(pt32, _gr{t});");
                let _ = writeln!(self.body, "    }}");
            }
        }
        Ok(())
    }

    fn emit_store(&mut self, i: &Inst) -> R<()> {
        let m = i.m;
        let k = self.m_expr(i.c);
        // Uniform address + uniform value.
        if self.inst(i.a).shape == Shape::Uniform && self.inst(i.b).shape == Shape::Uniform {
            let stmt = self.st_scalar_stmt(m, &self.u_expr(i.a), &self.u_expr(i.b));
            if self.is_non_empty(i.c) {
                let _ = writeln!(self.body, "    {stmt}");
            } else {
                let any = self.any_expr(i.c);
                let _ = writeln!(self.body, "    if ({any}) {{ {stmt} }}");
            }
            return Ok(());
        }
        // Uniform address + lane value: lanes write in order 0..15, so only the last active lane wins!
        // Uses `svlastb` -> ONE scalar store, ZERO stack spills, ZERO 16-lane loop!
        if self.inst(i.a).shape == Shape::Uniform {
            let addr = self.u_expr(i.a);
            let t = self.fresh();
            let guard_open = if self.is_non_empty(i.c) {
                String::new()
            } else {
                let any = self.any_expr(i.c);
                format!("if ({any}) {{ ")
            };
            let guard_close = if guard_open.is_empty() { "" } else { " }" };
            if m == M::F32 {
                let val = format!("svlastb_f32({k}, {})", self.l32_f_expr(i.b));
                let _ = writeln!(self.body, "    {guard_open}ukl_st_f32({addr}, {val});{guard_close}");
            } else if m == M::F64 {
                let (b0, b1) = self.l64_f_expr(i.b);
                let _ = writeln!(self.body, "    {guard_open}svbool_t _sh{t} = svunpkhi_b({k}); double _lv{t} = svptest_any(pt64, _sh{t}) ? svlastb_f64(_sh{t}, {b1}) : svlastb_f64(svunpklo_b({k}), {b0}); ukl_st_f64({addr}, _lv{t});{guard_close}");
            } else if wide(m) {
                let (b0, b1) = self.l64_u_expr(i.b);
                let _ = writeln!(self.body, "    {guard_open}svbool_t _sh{t} = svunpkhi_b({k}); uint64_t _lv{t} = svptest_any(pt64, _sh{t}) ? svlastb_u64(_sh{t}, {b1}) : svlastb_u64(svunpklo_b({k}), {b0}); ukl_st_u64({addr}, _lv{t});{guard_close}");
            } else {
                let val = format!("svlastb_u32({k}, {})", self.l32_u_expr(i.b));
                let stmt = self.st_scalar_stmt(m, &addr, &val);
                let _ = writeln!(self.body, "    {guard_open}{stmt}{guard_close}");
            }
            return Ok(());
        }
        // Contiguous unit-stride linear address -> ONE 512-bit predicated `svst1`!
        if let Some(lin) = self.lin.get(&i.a).cloned() {
            if lin.stride == i64::from(m.bytes()) {
                let ptr = format!("(uintptr_t)({})", lin.base);
                match m {
                    M::B | M::U8 | M::I8 => {
                        let _ = writeln!(self.body, "    svst1b_u32({k}, (uint8_t*){ptr}, {});", self.l32_u_expr(i.b));
                    }
                    M::U16 | M::I16 => {
                        let _ = writeln!(self.body, "    svst1h_u32({k}, (uint16_t*){ptr}, {});", self.l32_u_expr(i.b));
                    }
                    M::U32 | M::I32 => {
                        let _ = writeln!(self.body, "    svst1_u32({k}, (uint32_t*){ptr}, {});", self.l32_u_expr(i.b));
                    }
                    M::F32 => {
                        let _ = writeln!(self.body, "    svst1_f32({k}, (float*){ptr}, {});", self.l32_f_expr(i.b));
                    }
                    M::U64 | M::I64 | M::PTR => {
                        let (b0, b1) = self.l64_u_expr(i.b);
                        let _ = writeln!(self.body, "    svst1_u64(svunpklo_b({k}), (uint64_t*){ptr}, {b0});");
                        let _ = writeln!(self.body, "    svst1_u64(svunpkhi_b({k}), ((uint64_t*){ptr}) + 8, {b1});");
                    }
                    M::F64 => {
                        let (b0, b1) = self.l64_f_expr(i.b);
                        let _ = writeln!(self.body, "    svst1_f64(svunpklo_b({k}), (double*){ptr}, {b0});");
                        let _ = writeln!(self.body, "    svst1_f64(svunpkhi_b({k}), ((double*){ptr}) + 8, {b1});");
                    }
                    _ => return err(format!("contiguous store {m:?}")),
                }
                return Ok(());
            }
        }
        // Non-unit constant stride, indexed `base + ix * scale`, or general scatter.
        let t = self.fresh();
        let full_mask = self.is_all_lanes(i.c);
        let addr_j = if let Some(lin) = self.lin.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _sb{t} = (uint64_t)({});", lin.base);
            format!("(_sb{t} + (uint64_t)_j * {}ull)", lin.stride as u64)
        } else if let Some(ia) = self.idx_at.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _sb{t} = (uint64_t)({});", ia.base);
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _sx{t}[16]; svst1_u32(pt32, _sx{t}, {});", self.l32_u_expr(ia.ix));
            if ia.scale == 1 {
                format!("(_sb{t} + (uint64_t)_sx{t}[_j])")
            } else {
                format!("(_sb{t} + (uint64_t)_sx{t}[_j] * {}ull)", ia.scale)
            }
        } else {
            let (a0, a1) = self.l64_u_expr(i.a);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _sa{t}[16]; svst1_u64(pt64, _sa{t}, {a0}); svst1_u64(pt64, _sa{t} + 8, {a1});");
            format!("_sa{t}[_j]")
        };
        let emit_st_loop = |body: &mut String, one_stmt: &str| {
            if full_mask {
                let _ = writeln!(body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(body, "    for (int _j = 0; _j < 16; _j++) {{ {one_stmt} }}");
            } else {
                let _ = writeln!(body, "    uint32_t _sm{t} = ukl_bits16({k});");
                let _ = writeln!(body, "    if (_sm{t} == 0xffffu) {{");
                let _ = writeln!(body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(body, "        for (int _j = 0; _j < 16; _j++) {{ {one_stmt} }}");
                let _ = writeln!(body, "    }} else {{");
                let _ = writeln!(body, "        for (uint32_t _m = _sm{t}; _m != 0u; _m &= _m - 1u) {{ int _j = __builtin_ctz(_m); {one_stmt} }}");
                let _ = writeln!(body, "    }}");
            }
        };
        // If value is Uniform, NEVER spill it to stack via `svst1`! Store the scalar GPR directly.
        if self.inst(i.b).shape == Shape::Uniform {
            let val = self.u_expr(i.b);
            let stmt = self.st_scalar_stmt(m, &addr_j, &val);
            emit_st_loop(&mut self.body, &stmt);
        } else if m == M::F32 {
            let _ = writeln!(self.body, "    _Alignas(64) float _sv{t}[16]; svst1_f32(pt32, _sv{t}, {});", self.l32_f_expr(i.b));
            emit_st_loop(&mut self.body, &format!("ukl_st_f32({addr_j}, _sv{t}[_j]);"));
        } else if m == M::F64 {
            let (b0, b1) = self.l64_f_expr(i.b);
            let _ = writeln!(self.body, "    _Alignas(64) double _sv{t}[16]; svst1_f64(pt64, _sv{t}, {b0}); svst1_f64(pt64, _sv{t} + 8, {b1});");
            emit_st_loop(&mut self.body, &format!("ukl_st_f64({addr_j}, _sv{t}[_j]);"));
        } else if wide(m) {
            let (b0, b1) = self.l64_u_expr(i.b);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _sv{t}[16]; svst1_u64(pt64, _sv{t}, {b0}); svst1_u64(pt64, _sv{t} + 8, {b1});");
            emit_st_loop(&mut self.body, &format!("ukl_st_u64({addr_j}, _sv{t}[_j]);"));
        } else {
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _sv{t}[16]; svst1_u32(pt32, _sv{t}, {});", self.l32_u_expr(i.b));
            let stmt = self.st_scalar_stmt(m, &addr_j, &format!("_sv{t}[_j]"));
            emit_st_loop(&mut self.body, &stmt);
        }
        Ok(())
    }

    fn emit_copy_zero(&mut self, i: &Inst) -> R<()> {
        let n = i.m.0;
        let copy = i.op == O::Copy;
        let mask_v = if copy { i.c } else { i.b };
        let k = self.m_expr(mask_v);
        let full_mask = self.is_all_lanes(mask_v);
        if self.inst(i.a).shape == Shape::Uniform {
            let to = self.u_expr(i.a);
            let guard_open = if self.is_non_empty(mask_v) {
                String::new()
            } else {
                let any = self.any_expr(mask_v);
                format!("if ({any}) {{ ")
            };
            let guard_close = if guard_open.is_empty() { "" } else { " }" };
            if copy {
                if self.inst(i.b).shape == Shape::Uniform {
                    let from = self.u_expr(i.b);
                    let _ = writeln!(self.body, "    {guard_open}ukl_copy_bytes({to}, {from}, {n}u);{guard_close}");
                } else if let Some(lin) = self.lin.get(&i.b).cloned() {
                    if full_mask {
                        let _ = writeln!(self.body, "    {guard_open}ukl_copy_bytes({to}, (uint64_t)({}), {n}u);{guard_close}", lin.base);
                    } else {
                        let _ = writeln!(self.body, "    {guard_open}ukl_copy_bytes({to}, (uint64_t)({}) + (uint64_t)ukl_first16({k}) * {}ull, {n}u);{guard_close}", lin.base, lin.stride as u64);
                    }
                } else {
                    let t = self.fresh();
                    let (f0, f1) = self.l64_u_expr(i.b);
                    let _ = writeln!(self.body, "    {guard_open}svbool_t _cp{t} = svunpklo_b({k}); uint64_t _cf{t} = svptest_any(pt64, _cp{t}) ? svlasta_u64(svbrkb_b_z(pt64, _cp{t}), {f0}) : svlasta_u64(svbrkb_b_z(pt64, svunpkhi_b({k})), {f1}); ukl_copy_bytes({to}, _cf{t}, {n}u);{guard_close}");
                }
            } else {
                let _ = writeln!(self.body, "    {guard_open}ukl_zero_bytes({to}, {n}u);{guard_close}");
            }
            return Ok(());
        }
        // Contiguous full-width zero: ONE scalar zero call for all 16 lanes!
        if !copy && full_mask {
            if let Some(lin) = self.lin.get(&i.a).cloned() {
                if lin.stride == i64::from(n) {
                    let _ = writeln!(self.body, "    ukl_zero_bytes((uint64_t)({}), {}u);", lin.base, u64::from(n) * 16);
                    return Ok(());
                }
            }
        }
        let t = self.fresh();
        let to_j = if let Some(lin) = self.lin.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _ctb{t} = (uint64_t)({});", lin.base);
            format!("(_ctb{t} + (uint64_t)_j * {}ull)", lin.stride as u64)
        } else if let Some(ia) = self.idx_at.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _ctb{t} = (uint64_t)({});", ia.base);
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _ctx{t}[16]; svst1_u32(pt32, _ctx{t}, {});", self.l32_u_expr(ia.ix));
            if ia.scale == 1 {
                format!("(_ctb{t} + (uint64_t)_ctx{t}[_j])")
            } else {
                format!("(_ctb{t} + (uint64_t)_ctx{t}[_j] * {}ull)", ia.scale)
            }
        } else {
            let (t0, t1) = self.l64_u_expr(i.a);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _ct{t}[16]; svst1_u64(pt64, _ct{t}, {t0}); svst1_u64(pt64, _ct{t} + 8, {t1});");
            format!("_ct{t}[_j]")
        };
        let one_stmt = if copy {
            let from_j = if self.inst(i.b).shape == Shape::Uniform {
                self.u_expr(i.b)
            } else if let Some(lin) = self.lin.get(&i.b).cloned() {
                let _ = writeln!(self.body, "    uint64_t _cfb{t} = (uint64_t)({});", lin.base);
                format!("(_cfb{t} + (uint64_t)_j * {}ull)", lin.stride as u64)
            } else if let Some(ia) = self.idx_at.get(&i.b).cloned() {
                let _ = writeln!(self.body, "    uint64_t _cfb{t} = (uint64_t)({});", ia.base);
                let _ = writeln!(self.body, "    _Alignas(64) uint32_t _cfx{t}[16]; svst1_u32(pt32, _cfx{t}, {});", self.l32_u_expr(ia.ix));
                if ia.scale == 1 {
                    format!("(_cfb{t} + (uint64_t)_cfx{t}[_j])")
                } else {
                    format!("(_cfb{t} + (uint64_t)_cfx{t}[_j] * {}ull)", ia.scale)
                }
            } else {
                let (f0, f1) = self.l64_u_expr(i.b);
                let _ = writeln!(self.body, "    _Alignas(64) uint64_t _cf{t}[16]; svst1_u64(pt64, _cf{t}, {f0}); svst1_u64(pt64, _cf{t} + 8, {f1});");
                format!("_cf{t}[_j]")
            };
            format!("ukl_copy_bytes({to_j}, {from_j}, {n}u);")
        } else {
            format!("ukl_zero_bytes({to_j}, {n}u);")
        };
        if full_mask {
            let _ = writeln!(self.body, "    for (int _j = 0; _j < 16; _j++) {{ {one_stmt} }}");
        } else {
            let _ = writeln!(self.body, "    for (uint32_t _cm{t} = ukl_bits16({k}); _cm{t} != 0u; _cm{t} &= _cm{t} - 1u) {{ int _j = __builtin_ctz(_cm{t}); {one_stmt} }}");
        }
        Ok(())
    }

    fn emit_bin(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let om = M(i.d); // operand type
        let rm = i.m;    // result type

        // Linear stride + AoS struct + indexed gather/scatter propagation!
        if i.shape == Shape::Lanes && !om.float() {
            match op {
                Op::Add => {
                    if let (Some(la), Shape::Uniform) = (self.lin.get(&i.a).cloned(), self.inst(i.b).shape) {
                        let b = self.u_expr(i.b);
                        let new_base = format!("(({}) + (uint64_t)({b}))", la.base);
                        let aos = if let Some((sb, off)) = la.aos {
                            if let Some(c) = self.konst_i64(i.b) {
                                if c >= 0 && (i64::from(off) + c) < la.stride {
                                    Some((sb, off + c as u32))
                                } else if off == 0 && c >= 0 && c % la.stride == 0 {
                                    Some((format!("(({sb}) + (uint64_t)({c}ll))"), 0))
                                } else {
                                    None
                                }
                            } else if off == 0 {
                                Some((format!("(({sb}) + (uint64_t)({b}))"), 0))
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        self.lin.insert(x, Lin { base: new_base, stride: la.stride, aos });
                    } else if let (Shape::Uniform, Some(lb)) = (self.inst(i.a).shape, self.lin.get(&i.b).cloned()) {
                        let a = self.u_expr(i.a);
                        let new_base = format!("((uint64_t)({a}) + ({}))", lb.base);
                        let aos = if let Some((sb, off)) = lb.aos {
                            if let Some(c) = self.konst_i64(i.a) {
                                if c >= 0 && (i64::from(off) + c) < lb.stride {
                                    Some((sb, off + c as u32))
                                } else if off == 0 && c >= 0 && c % lb.stride == 0 {
                                    Some((format!("((uint64_t)({c}ll) + ({sb}))"), 0))
                                } else {
                                    None
                                }
                            } else if off == 0 {
                                Some((format!("((uint64_t)({a}) + ({sb}))"), 0))
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        self.lin.insert(x, Lin { base: new_base, stride: lb.stride, aos });
                    }
                    // Indexed address propagation: `idx_at + uniform` -> shifts `base`.
                    if let (Some(ia), Shape::Uniform) = (self.idx_at.get(&i.a).cloned(), self.inst(i.b).shape) {
                        let b = self.u_expr(i.b);
                        self.idx_at.insert(x, IdxAt { base: format!("(({}) + (uint64_t)({b}))", ia.base), ix: ia.ix, scale: ia.scale });
                    } else if let (Shape::Uniform, Some(ib)) = (self.inst(i.a).shape, self.idx_at.get(&i.b).cloned()) {
                        let a = self.u_expr(i.a);
                        self.idx_at.insert(x, IdxAt { base: format!("((uint64_t)({a}) + ({}))", ib.base), ix: ib.ix, scale: ib.scale });
                    }
                }
                Op::Sub => {
                    if let (Some(la), Shape::Uniform) = (self.lin.get(&i.a).cloned(), self.inst(i.b).shape) {
                        let b = self.u_expr(i.b);
                        self.lin.insert(x, Lin { base: format!("(({}) - (uint64_t)({b}))", la.base), stride: la.stride, aos: None });
                    }
                    if let (Some(ia), Shape::Uniform) = (self.idx_at.get(&i.a).cloned(), self.inst(i.b).shape) {
                        let b = self.u_expr(i.b);
                        self.idx_at.insert(x, IdxAt { base: format!("(({}) - (uint64_t)({b}))", ia.base), ix: ia.ix, scale: ia.scale });
                    }
                }
                Op::Mul => {
                    if let (Some(la), Some(c)) = (self.lin.get(&i.a).cloned(), self.konst_i64(i.b)) {
                        if let Some(st) = la.stride.checked_mul(c) {
                            let base = format!("(({}) * (uint64_t)({c}ll))", la.base);
                            let aos = if matches!(st, 4 | 8 | 12 | 16) { Some((base.clone(), 0)) } else { None };
                            self.lin.insert(x, Lin { base, stride: st, aos });
                        }
                    } else if let (Some(c), Some(lb)) = (self.konst_i64(i.a), self.lin.get(&i.b).cloned()) {
                        if let Some(st) = lb.stride.checked_mul(c) {
                            let base = format!("((uint64_t)({c}ll) * ({}))", lb.base);
                            let aos = if matches!(st, 4 | 8 | 12 | 16) { Some((base.clone(), 0)) } else { None };
                            self.lin.insert(x, Lin { base, stride: st, aos });
                        }
                    }
                    if let (Some(ia), Some(c)) = (self.idx_at.get(&i.a).cloned(), self.konst_i64(i.b)) {
                        if ia.base == "0ull" && c > 0 {
                            if let Some(sc) = ia.scale.checked_mul(c as u64) {
                                self.idx_at.insert(x, IdxAt { base: "0ull".into(), ix: ia.ix, scale: sc });
                            }
                        }
                    } else if let (Some(c), Some(ib)) = (self.konst_i64(i.a), self.idx_at.get(&i.b).cloned()) {
                        if ib.base == "0ull" && c > 0 {
                            if let Some(sc) = ib.scale.checked_mul(c as u64) {
                                self.idx_at.insert(x, IdxAt { base: "0ull".into(), ix: ib.ix, scale: sc });
                            }
                        }
                    }
                }
                Op::Shl => {
                    if let (Some(la), Some(c)) = (self.lin.get(&i.a).cloned(), self.konst_i64(i.b)) {
                        if (0..32).contains(&c) {
                            if let Some(st) = la.stride.checked_mul(1i64 << c) {
                                let base = format!("(({}) << {c})", la.base);
                                let aos = if matches!(st, 4 | 8 | 12 | 16) { Some((base.clone(), 0)) } else { None };
                                self.lin.insert(x, Lin { base, stride: st, aos });
                            }
                        }
                    }
                    if let (Some(ia), Some(c)) = (self.idx_at.get(&i.a).cloned(), self.konst_i64(i.b)) {
                        if ia.base == "0ull" && (0..32).contains(&c) {
                            if let Some(sc) = ia.scale.checked_shl(c as u32) {
                                self.idx_at.insert(x, IdxAt { base: "0ull".into(), ix: ia.ix, scale: sc });
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let b = self.u_expr(i.b);
            let ty = c_u_ty(om)?;
            let rty = c_u_ty(rm)?;
            let expr = if om.float() {
                let (fa, fb) = (format!("(({ty})({a}))"), format!("(({ty})({b}))"));
                match op {
                    Op::Add => format!("({fa} + {fb})"),
                    Op::Sub => format!("({fa} - {fb})"),
                    Op::Mul => format!("({fa} * {fb})"),
                    Op::Div => format!("({fa} / {fb})"),
                    Op::Eq => format!("({fa} == {fb} ? 1u : 0u)"),
                    Op::Ne => format!("({fa} != {fb} ? 1u : 0u)"),
                    Op::Lt => format!("({fa} < {fb} ? 1u : 0u)"),
                    Op::Le => format!("({fa} <= {fb} ? 1u : 0u)"),
                    Op::Gt => format!("({fa} > {fb} ? 1u : 0u)"),
                    Op::Ge => format!("({fa} >= {fb} ? 1u : 0u)"),
                    _ => return err(format!("uniform float bin {op:?}")),
                }
            } else {
                let uty = if wide(om) { "uint64_t" } else { "uint32_t" };
                let sty = if wide(om) { "int64_t" } else { "int32_t" };
                let sh_mask = if wide(om) { "63u" } else { "31u" };
                let (ua, ub) = (format!("(({uty})({a}))"), format!("(({uty})({b}))"));
                let (sa, sb) = (format!("(({sty})({a}))"), format!("(({sty})({b}))"));
                match op {
                    Op::Add => format!("({ua} + {ub})"),
                    Op::Sub => format!("({ua} - {ub})"),
                    Op::Mul => format!("({ua} * {ub})"),
                    Op::And => format!("({ua} & {ub})"),
                    Op::Or => format!("({ua} | {ub})"),
                    Op::Xor => format!("({ua} ^ {ub})"),
                    Op::Shl => format!("({ua} << ({ub} & {sh_mask}))"),
                    Op::Shr if om.signed() => format!("({sa} >> ({ub} & {sh_mask}))"),
                    Op::Shr => format!("({ua} >> ({ub} & {sh_mask}))"),
                    Op::Div if om.signed() => format!("(({sb} == 0 || ({sa} == {} && {sb} == -1)) ? 0 : ({sa} / {sb}))", if wide(om) { "INT64_MIN" } else { "INT32_MIN" }),
                    Op::Div => format!("({ub} == 0 ? 0 : ({ua} / {ub}))"),
                    Op::Rem if om.signed() => format!("(({sb} == 0 || ({sa} == {} && {sb} == -1)) ? 0 : ({sa} % {sb}))", if wide(om) { "INT64_MIN" } else { "INT32_MIN" }),
                    Op::Rem => format!("({ub} == 0 ? 0 : ({ua} % {ub}))"),
                    Op::Eq => format!("({ua} == {ub} ? 1u : 0u)"),
                    Op::Ne => format!("({ua} != {ub} ? 1u : 0u)"),
                    Op::Lt if om.signed() => format!("({sa} < {sb} ? 1u : 0u)"),
                    Op::Lt => format!("({ua} < {ub} ? 1u : 0u)"),
                    Op::Le if om.signed() => format!("({sa} <= {sb} ? 1u : 0u)"),
                    Op::Le => format!("({ua} <= {ub} ? 1u : 0u)"),
                    Op::Gt if om.signed() => format!("({sa} > {sb} ? 1u : 0u)"),
                    Op::Gt => format!("({ua} > {ub} ? 1u : 0u)"),
                    Op::Ge if om.signed() => format!("({sa} >= {sb} ? 1u : 0u)"),
                    Op::Ge => format!("({ua} >= {ub} ? 1u : 0u)"),
                    _ => return err(format!("uniform int bin {op:?}")),
                }
            };
            let _ = writeln!(self.body, "    v{x} = ({rty})({expr});");
            return Ok(());
        }

        // Vector 512-bit Streaming SVE2 binary ops!
        if om == M::F32 {
            let (a, b) = (self.l32_f_expr(i.a), self.l32_f_expr(i.b));
            if op.compares() {
                let cmp = match op {
                    Op::Eq => format!("svcmpeq_f32(pt32, {a}, {b})"),
                    Op::Ne => format!("svcmpne_f32(pt32, {a}, {b})"),
                    Op::Lt => format!("svcmplt_f32(pt32, {a}, {b})"),
                    Op::Le => format!("svcmple_f32(pt32, {a}, {b})"),
                    Op::Gt => format!("svcmpgt_f32(pt32, {a}, {b})"),
                    Op::Ge => format!("svcmpge_f32(pt32, {a}, {b})"),
                    _ => unreachable!(),
                };
                if i.shape == Shape::Mask {
                    let _ = writeln!(self.body, "    v{x} = {cmp};");
                } else {
                    let _ = writeln!(self.body, "    v{x} = svsel_u32({cmp}, svdup_u32(1u), svdup_u32(0u));");
                }
            } else {
                let expr = match op {
                    Op::Add => format!("svadd_f32_x(pt32, {a}, {b})"),
                    Op::Sub => format!("svsub_f32_x(pt32, {a}, {b})"),
                    Op::Mul => format!("svmul_f32_x(pt32, {a}, {b})"),
                    Op::Div => format!("svdiv_f32_x(pt32, {a}, {b})"),
                    _ => return err(format!("vec f32 bin {op:?}")),
                };
                let _ = writeln!(self.body, "    v{x} = {expr};");
            }
            return Ok(());
        }

        if om == M::F64 {
            let (a0, a1) = self.l64_f_expr(i.a);
            let (b0, b1) = self.l64_f_expr(i.b);
            if op.compares() {
                let mk = |a: &str, b: &str| match op {
                    Op::Eq => format!("svcmpeq_f64(pt64, {a}, {b})"),
                    Op::Ne => format!("svcmpne_f64(pt64, {a}, {b})"),
                    Op::Lt => format!("svcmplt_f64(pt64, {a}, {b})"),
                    Op::Le => format!("svcmple_f64(pt64, {a}, {b})"),
                    Op::Gt => format!("svcmpgt_f64(pt64, {a}, {b})"),
                    Op::Ge => format!("svcmpge_f64(pt64, {a}, {b})"),
                    _ => unreachable!(),
                };
                let (c0, c1) = (mk(&a0, &b0), mk(&a1, &b1));
                let packed = format!("svuzp1_u32(svreinterpret_u32_u64(svsel_u64({c0}, svdup_u64(1ull), svdup_u64(0ull))), svreinterpret_u32_u64(svsel_u64({c1}, svdup_u64(1ull), svdup_u64(0ull))))");
                if i.shape == Shape::Mask {
                    let _ = writeln!(self.body, "    v{x} = svcmpne_n_u32(pt32, {packed}, 0u);");
                } else {
                    let _ = writeln!(self.body, "    v{x} = {packed};");
                }
            } else {
                let mk = |a: &str, b: &str| -> R<String> {
                    Ok(match op {
                        Op::Add => format!("svadd_f64_x(pt64, {a}, {b})"),
                        Op::Sub => format!("svsub_f64_x(pt64, {a}, {b})"),
                        Op::Mul => format!("svmul_f64_x(pt64, {a}, {b})"),
                        Op::Div => format!("svdiv_f64_x(pt64, {a}, {b})"),
                        _ => return err(format!("vec f64 bin {op:?}")),
                    })
                };
                let (e0, e1) = (mk(&a0, &b0)?, mk(&a1, &b1)?);
                let _ = writeln!(self.body, "    v{x}_0 = {e0}; v{x}_1 = {e1};");
            }
            return Ok(());
        }

        if wide(om) {
            let (a0, a1) = self.l64_u_expr(i.a);
            let (b0, b1) = self.l64_u_expr(i.b);
            let (sa0, sa1) = self.l64_s_expr(i.a);
            let (sb0, sb1) = self.l64_s_expr(i.b);
            if op.compares() {
                let mk = |u_a: &str, u_b: &str, s_a: &str, s_b: &str| match op {
                    Op::Eq => format!("svcmpeq_u64(pt64, {u_a}, {u_b})"),
                    Op::Ne => format!("svcmpne_u64(pt64, {u_a}, {u_b})"),
                    Op::Lt if om.signed() => format!("svcmplt_s64(pt64, {s_a}, {s_b})"),
                    Op::Lt => format!("svcmplt_u64(pt64, {u_a}, {u_b})"),
                    Op::Le if om.signed() => format!("svcmple_s64(pt64, {s_a}, {s_b})"),
                    Op::Le => format!("svcmple_u64(pt64, {u_a}, {u_b})"),
                    Op::Gt if om.signed() => format!("svcmpgt_s64(pt64, {s_a}, {s_b})"),
                    Op::Gt => format!("svcmpgt_u64(pt64, {u_a}, {u_b})"),
                    Op::Ge if om.signed() => format!("svcmpge_s64(pt64, {s_a}, {s_b})"),
                    Op::Ge => format!("svcmpge_u64(pt64, {u_a}, {u_b})"),
                    _ => unreachable!(),
                };
                let c0 = mk(&a0, &b0, &sa0, &sb0);
                let c1 = mk(&a1, &b1, &sa1, &sb1);
                let packed = format!("svuzp1_u32(svreinterpret_u32_u64(svsel_u64({c0}, svdup_u64(1ull), svdup_u64(0ull))), svreinterpret_u32_u64(svsel_u64({c1}, svdup_u64(1ull), svdup_u64(0ull))))");
                if i.shape == Shape::Mask {
                    let _ = writeln!(self.body, "    v{x} = svcmpne_n_u32(pt32, {packed}, 0u);");
                } else {
                    let _ = writeln!(self.body, "    v{x} = {packed};");
                }
                return Ok(());
            }
            let mk = |u_a: &str, u_b: &str, s_a: &str, s_b: &str| -> R<String> {
                Ok(match op {
                    Op::Add => format!("svadd_u64_x(pt64, {u_a}, {u_b})"),
                    Op::Sub => format!("svsub_u64_x(pt64, {u_a}, {u_b})"),
                    Op::Mul => format!("svmul_u64_x(pt64, {u_a}, {u_b})"),
                    Op::And => format!("svand_u64_x(pt64, {u_a}, {u_b})"),
                    Op::Or => format!("svorr_u64_x(pt64, {u_a}, {u_b})"),
                    Op::Xor => format!("sveor_u64_x(pt64, {u_a}, {u_b})"),
                    Op::Shl => format!("svlsl_u64_x(pt64, {u_a}, svand_n_u64_x(pt64, {u_b}, 63ull))"),
                    Op::Shr if om.signed() => format!("svreinterpret_u64_s64(svasr_s64_x(pt64, {s_a}, svand_n_u64_x(pt64, {u_b}, 63ull)))"),
                    Op::Shr => format!("svlsr_u64_x(pt64, {u_a}, svand_n_u64_x(pt64, {u_b}, 63ull))"),
                    Op::Div if om.signed() => format!("svreinterpret_u64_s64(svdiv_s64_x(pt64, {s_a}, svsel_s64(svcmpne_n_s64(pt64, {s_b}, 0ll), {s_b}, svdup_s64(1ll))))"),
                    Op::Div => format!("svdiv_u64_x(pt64, {u_a}, svsel_u64(svcmpne_n_u64(pt64, {u_b}, 0ull), {u_b}, svdup_u64(1ull)))"),
                    Op::Rem if om.signed() => format!("svreinterpret_u64_s64(svmls_s64_x(pt64, {s_a}, svdiv_s64_x(pt64, {s_a}, svsel_s64(svcmpne_n_s64(pt64, {s_b}, 0ll), {s_b}, svdup_s64(1ll))), {s_b}))"),
                    Op::Rem => format!("svmls_u64_x(pt64, {u_a}, svdiv_u64_x(pt64, {u_a}, svsel_u64(svcmpne_n_u64(pt64, {u_b}, 0ull), {u_b}, svdup_u64(1ull))), {u_b})"),
                    _ => return err(format!("vec i64 bin {op:?}")),
                })
            };
            let e0 = mk(&a0, &b0, &sa0, &sb0)?;
            let e1 = mk(&a1, &b1, &sa1, &sb1)?;
            let _ = writeln!(self.body, "    v{x}_0 = {e0}; v{x}_1 = {e1};");
            return Ok(());
        }

        // 32-bit (and narrower) integer vector binary ops (1 Z register = 16 lanes!).
        let (a, b) = (self.l32_u_expr(i.a), self.l32_u_expr(i.b));
        let (sa, sb) = (self.l32_s_expr(i.a), self.l32_s_expr(i.b));
        if op.compares() {
            let cmp = match op {
                Op::Eq => format!("svcmpeq_u32(pt32, {a}, {b})"),
                Op::Ne => format!("svcmpne_u32(pt32, {a}, {b})"),
                Op::Lt if om.signed() => format!("svcmplt_s32(pt32, {sa}, {sb})"),
                Op::Lt => format!("svcmplt_u32(pt32, {a}, {b})"),
                Op::Le if om.signed() => format!("svcmple_s32(pt32, {sa}, {sb})"),
                Op::Le => format!("svcmple_u32(pt32, {a}, {b})"),
                Op::Gt if om.signed() => format!("svcmpgt_s32(pt32, {sa}, {sb})"),
                Op::Gt => format!("svcmpgt_u32(pt32, {a}, {b})"),
                Op::Ge if om.signed() => format!("svcmpge_s32(pt32, {sa}, {sb})"),
                Op::Ge => format!("svcmpge_u32(pt32, {a}, {b})"),
                _ => unreachable!(),
            };
            if i.shape == Shape::Mask {
                let _ = writeln!(self.body, "    v{x} = {cmp};");
            } else {
                let _ = writeln!(self.body, "    v{x} = svsel_u32({cmp}, svdup_u32(1u), svdup_u32(0u));");
            }
            return Ok(());
        }
        let mk = if i.c != NONE { self.m_expr(i.c) } else { "pt32".into() };
        let raw = match op {
            Op::Add => format!("svadd_u32_x(pt32, {a}, {b})"),
            Op::Sub => format!("svsub_u32_x(pt32, {a}, {b})"),
            Op::Mul => format!("svmul_u32_x(pt32, {a}, {b})"),
            Op::And => format!("svand_u32_x(pt32, {a}, {b})"),
            Op::Or => format!("svorr_u32_x(pt32, {a}, {b})"),
            Op::Xor => format!("sveor_u32_x(pt32, {a}, {b})"),
            Op::Shl => format!("svlsl_u32_x(pt32, {a}, svand_n_u32_x(pt32, {b}, 31u))"),
            Op::Shr if om.signed() => format!("svreinterpret_u32_s32(svasr_s32_x(pt32, {sa}, svand_n_u32_x(pt32, {b}, 31u)))"),
            Op::Shr => format!("svlsr_u32_x(pt32, {a}, svand_n_u32_x(pt32, {b}, 31u))"),
            Op::Div if om.signed() => format!("ukl_div_s32_v({a}, {b}, {mk})"),
            Op::Div => format!("ukl_div_u32_v({a}, {b}, {mk})"),
            Op::Rem if om.signed() => format!("ukl_rem_s32_v({a}, {b}, {mk})"),
            Op::Rem => format!("ukl_rem_u32_v({a}, {b}, {mk})"),
            _ => return err(format!("vec i32 bin {op:?}")),
        };
        let norm = self.norm32_v(rm, &raw);
        let _ = writeln!(self.body, "    v{x} = {norm};");
        Ok(())
    }

    fn norm32_v(&self, m: M, e: &str) -> String {
        match m {
            M::U8 => format!("svand_n_u32_x(pt32, {e}, 0xffu)"),
            M::I8 => format!("svreinterpret_u32_s32(svextb_s32_x(pt32, svreinterpret_s32_u32({e})))"),
            M::U16 => format!("svand_n_u32_x(pt32, {e}, 0xffffu)"),
            M::I16 => format!("svreinterpret_u32_s32(svexth_s32_x(pt32, svreinterpret_s32_u32({e})))"),
            M::B => format!("svsel_u32(svcmpne_n_u32(pt32, {e}, 0u), svdup_u32(1u), svdup_u32(0u))"),
            _ => e.to_string(),
        }
    }

    fn emit_un(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let m = i.m;
        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let expr = match op {
                Op::Neg if m.float() => format!("(-({a}))"),
                Op::Neg => format!("(({})(-(uint64_t)({a})))", c_u_ty(m)?),
                Op::Not => format!("(({})(~(uint64_t)({a})))", c_u_ty(m)?),
                Op::LNot => format!("(({a}) == 0 ? 1u : 0u)"),
                _ => return err(format!("uniform un {op:?}")),
            };
            let _ = writeln!(self.body, "    v{x} = ({})({expr});", c_u_ty(m)?);
            return Ok(());
        }
        if m == M::F32 {
            let a = self.l32_f_expr(i.a);
            match op {
                Op::Neg => {
                    let _ = writeln!(self.body, "    v{x} = svneg_f32_x(pt32, {a});");
                }
                _ => return err(format!("vec f32 un {op:?}")),
            }
        } else if m == M::F64 {
            let (a0, a1) = self.l64_f_expr(i.a);
            match op {
                Op::Neg => {
                    let _ = writeln!(self.body, "    v{x}_0 = svneg_f64_x(pt64, {a0}); v{x}_1 = svneg_f64_x(pt64, {a1});");
                }
                _ => return err(format!("vec f64 un {op:?}")),
            }
        } else if wide(m) {
            let (a0, a1) = self.l64_u_expr(i.a);
            match op {
                Op::Neg => {
                    let _ = writeln!(self.body, "    v{x}_0 = svsubr_n_u64_x(pt64, {a0}, 0ull); v{x}_1 = svsubr_n_u64_x(pt64, {a1}, 0ull);");
                }
                Op::Not => {
                    let _ = writeln!(self.body, "    v{x}_0 = svnot_u64_x(pt64, {a0}); v{x}_1 = svnot_u64_x(pt64, {a1});");
                }
                _ => return err(format!("vec i64 un {op:?}")),
            }
        } else {
            let a = self.l32_u_expr(i.a);
            let expr = match op {
                Op::Neg => self.norm32_v(m, &format!("svsubr_n_u32_x(pt32, {a}, 0u)")),
                Op::Not => self.norm32_v(m, &format!("svnot_u32_x(pt32, {a})")),
                Op::LNot => format!("svsel_u32(svcmpeq_n_u32(pt32, {a}, 0u), svdup_u32(1u), svdup_u32(0u))"),
                _ => return err(format!("vec i32 un {op:?}")),
            };
            let _ = writeln!(self.body, "    v{x} = {expr};");
        }
        Ok(())
    }

    fn emit_cast(&mut self, x: V, i: &Inst) -> R<()> {
        let from = M(i.b);
        let to = i.m;
        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let expr = if to == M::B {
                format!("(({a}) != 0 ? 1u : 0u)")
            } else {
                format!("(({})({a}))", c_u_ty(to)?)
            };
            let _ = writeln!(self.body, "    v{x} = {expr};");
            return Ok(());
        }
        // Preserve linear stride on integer widening (e.g. u32 -> u64/ptr) and seed `idx_at` for indexed gathers.
        if !from.float() && !to.float() && to.bytes() >= from.bytes() {
            if let Some(la) = self.lin.get(&i.a).cloned() {
                self.lin.insert(x, la);
            }
            if !wide(from) && !from.signed() && from != M::B && wide(to) && self.inst(i.a).shape == Shape::Lanes {
                self.idx_at.insert(x, IdxAt { base: "0ull".into(), ix: i.a, scale: 1 });
            }
        }
        if to == M::F32 {
            if from == M::F32 {
                let _ = writeln!(self.body, "    v{x} = {};", self.l32_f_expr(i.a));
            } else if from == M::F64 {
                let (a0, a1) = self.l64_f_expr(i.a);
                let _ = writeln!(self.body, "    v{x} = svuzp1_f32(svcvt_f32_f64_x(pt64, {a0}), svcvt_f32_f64_x(pt64, {a1}));");
            } else if wide(from) {
                let (a0, a1) = self.l64_u_expr(i.a);
                if from.signed() {
                    let _ = writeln!(self.body, "    v{x} = svuzp1_f32(svcvt_f32_s64_x(pt64, svreinterpret_s64_u64({a0})), svcvt_f32_s64_x(pt64, svreinterpret_s64_u64({a1})));");
                } else {
                    let _ = writeln!(self.body, "    v{x} = svuzp1_f32(svcvt_f32_u64_x(pt64, {a0}), svcvt_f32_u64_x(pt64, {a1}));");
                }
            } else if from.signed() {
                let _ = writeln!(self.body, "    v{x} = svcvt_f32_s32_x(pt32, {});", self.l32_s_expr(i.a));
            } else {
                let _ = writeln!(self.body, "    v{x} = svcvt_f32_u32_x(pt32, {});", self.l32_u_expr(i.a));
            }
        } else if to == M::F64 {
            if from == M::F64 {
                let (a0, a1) = self.l64_f_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = {a0}; v{x}_1 = {a1};");
            } else if from == M::F32 {
                let a = self.l32_f_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svcvt_f64_f32_x(pt64, svzip1_f32({a}, {a})); v{x}_1 = svcvt_f64_f32_x(pt64, svzip2_f32({a}, {a}));");
            } else if wide(from) {
                let (a0, a1) = self.l64_u_expr(i.a);
                if from.signed() {
                    let _ = writeln!(self.body, "    v{x}_0 = svcvt_f64_s64_x(pt64, svreinterpret_s64_u64({a0})); v{x}_1 = svcvt_f64_s64_x(pt64, svreinterpret_s64_u64({a1}));");
                } else {
                    let _ = writeln!(self.body, "    v{x}_0 = svcvt_f64_u64_x(pt64, {a0}); v{x}_1 = svcvt_f64_u64_x(pt64, {a1});");
                }
            } else if from.signed() {
                let a = self.l32_s_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svcvt_f64_s64_x(pt64, svunpklo_s64({a})); v{x}_1 = svcvt_f64_s64_x(pt64, svunpkhi_s64({a}));");
            } else {
                let a = self.l32_u_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svcvt_f64_u64_x(pt64, svunpklo_u64({a})); v{x}_1 = svcvt_f64_u64_x(pt64, svunpkhi_u64({a}));");
            }
        } else if wide(to) {
            if from == M::F64 {
                let (a0, a1) = self.l64_f_expr(i.a);
                if to.signed() {
                    let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_u64_s64(svcvt_s64_f64_x(pt64, {a0})); v{x}_1 = svreinterpret_u64_s64(svcvt_s64_f64_x(pt64, {a1}));");
                } else {
                    let _ = writeln!(self.body, "    v{x}_0 = svcvt_u64_f64_x(pt64, {a0}); v{x}_1 = svcvt_u64_f64_x(pt64, {a1});");
                }
            } else if from == M::F32 {
                let a = self.l32_f_expr(i.a);
                if to.signed() {
                    let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_u64_s64(svcvt_s64_f32_x(pt64, svzip1_f32({a}, {a}))); v{x}_1 = svreinterpret_u64_s64(svcvt_s64_f32_x(pt64, svzip2_f32({a}, {a})));");
                } else {
                    let _ = writeln!(self.body, "    v{x}_0 = svcvt_u64_f32_x(pt64, svzip1_f32({a}, {a})); v{x}_1 = svcvt_u64_f32_x(pt64, svzip2_f32({a}, {a}));");
                }
            } else if wide(from) {
                let (a0, a1) = self.l64_u_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = {a0}; v{x}_1 = {a1};");
            } else if from.signed() {
                let a = self.l32_s_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_u64_s64(svunpklo_s64({a})); v{x}_1 = svreinterpret_u64_s64(svunpkhi_s64({a}));");
            } else {
                let a = self.l32_u_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svunpklo_u64({a}); v{x}_1 = svunpkhi_u64({a});");
            }
        } else {
            // To 32-bit or narrower integer/bool.
            let raw = if from == M::F32 {
                let a = self.l32_f_expr(i.a);
                if to == M::B {
                    format!("svsel_u32(svcmpne_n_f32(pt32, {a}, 0.0f), svdup_u32(1u), svdup_u32(0u))")
                } else if to.signed() {
                    format!("svreinterpret_u32_s32(svcvt_s32_f32_x(pt32, {a}))")
                } else {
                    format!("svcvt_u32_f32_x(pt32, {a})")
                }
            } else if from == M::F64 {
                let (a0, a1) = self.l64_f_expr(i.a);
                if to == M::B {
                    format!("svuzp1_u32(svreinterpret_u32_u64(svsel_u64(svcmpne_n_f64(pt64, {a0}, 0.0), svdup_u64(1ull), svdup_u64(0ull))), svreinterpret_u32_u64(svsel_u64(svcmpne_n_f64(pt64, {a1}, 0.0), svdup_u64(1ull), svdup_u64(0ull))))")
                } else if to.signed() {
                    format!("svuzp1_u32(svreinterpret_u32_s32(svcvt_s32_f64_x(pt64, {a0})), svreinterpret_u32_s32(svcvt_s32_f64_x(pt64, {a1})))")
                } else {
                    format!("svuzp1_u32(svcvt_u32_f64_x(pt64, {a0}), svcvt_u32_f64_x(pt64, {a1}))")
                }
            } else if wide(from) {
                let (a0, a1) = self.l64_u_expr(i.a);
                if to == M::B {
                    format!("svuzp1_u32(svreinterpret_u32_u64(svsel_u64(svcmpne_n_u64(pt64, {a0}, 0ull), svdup_u64(1ull), svdup_u64(0ull))), svreinterpret_u32_u64(svsel_u64(svcmpne_n_u64(pt64, {a1}, 0ull), svdup_u64(1ull), svdup_u64(0ull))))")
                } else {
                    format!("svuzp1_u32(svreinterpret_u32_u64({a0}), svreinterpret_u32_u64({a1}))")
                }
            } else {
                self.l32_u_expr(i.a)
            };
            let _ = writeln!(self.body, "    v{x} = {};", self.norm32_v(to, &raw));
        }
        Ok(())
    }

    fn emit_laneop(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let from = M(i.c);
        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let b = if i.b != NONE { self.u_expr(i.b) } else { String::new() };
            let c = if i.d != NONE { self.u_expr(i.d) } else { String::new() };
            let rty = c_u_ty(m)?;
            let expr = match bi {
                Builtin::Popcount if wide(m) => format!("((uint64_t)__builtin_popcountll((uint64_t)({a})))"),
                Builtin::Popcount => format!("((uint32_t)__builtin_popcount((uint32_t)({a})))"),
                Builtin::Clz if wide(m) => format!("ukl_clz64((uint64_t)({a}))"),
                Builtin::Clz => format!("ukl_clz32((uint32_t)({a}))"),
                Builtin::MulHi if wide(m) && m.signed() => format!("((int64_t)(((__int128)(int64_t)({a}) * (__int128)(int64_t)({b})) >> 64))"),
                Builtin::MulHi if wide(m) => format!("((uint64_t)(((unsigned __int128)(uint64_t)({a}) * (unsigned __int128)(uint64_t)({b})) >> 64))"),
                Builtin::MulHi if m.signed() => format!("((int32_t)(((int64_t)(int32_t)({a}) * (int64_t)(int32_t)({b})) >> 32))"),
                Builtin::MulHi => format!("((uint32_t)(((uint64_t)(uint32_t)({a}) * (uint64_t)(uint32_t)({b})) >> 32))"),
                Builtin::As => match (from, m) {
                    (M::F32, _) => format!("(({rty})ukl_u32_of_f32({a}))"),
                    (_, M::F32) => format!("ukl_f32_of_u32((uint32_t)({a}))"),
                    (M::F64, _) => format!("(({rty})ukl_u64_of_f64({a}))"),
                    (_, M::F64) => format!("ukl_f64_of_u64((uint64_t)({a}))"),
                    _ => format!("(({rty})({a}))"),
                },
                Builtin::Min => format!("((({rty})({a})) < (({rty})({b})) ? (({rty})({a})) : (({rty})({b})))"),
                Builtin::Max => format!("((({rty})({a})) > (({rty})({b})) ? (({rty})({a})) : (({rty})({b})))"),
                Builtin::Fma if m == M::F32 => format!("ukl_fma_f32_s({a}, {b}, {c})"),
                Builtin::Fma => format!("ukl_fma_f64_s({a}, {b}, {c})"),
                Builtin::Sqrt if m == M::F32 => format!("ukl_sqrt_f32_s({a})"),
                Builtin::Sqrt => format!("ukl_sqrt_f64_s({a})"),
                _ => return err(format!("uniform laneop {bi:?}")),
            };
            let _ = writeln!(self.body, "    v{x} = ({rty})({expr});");
            return Ok(());
        }

        // Vector 512-bit Streaming SVE2 laneops!
        match bi {
            Builtin::Fma if m == M::F32 => {
                let _ = writeln!(self.body, "    v{x} = svmla_f32_x(pt32, {}, {}, {});", self.l32_f_expr(i.d), self.l32_f_expr(i.a), self.l32_f_expr(i.b));
            }
            Builtin::Fma => {
                let (a0, a1) = self.l64_f_expr(i.a);
                let (b0, b1) = self.l64_f_expr(i.b);
                let (c0, c1) = self.l64_f_expr(i.d);
                let _ = writeln!(self.body, "    v{x}_0 = svmla_f64_x(pt64, {c0}, {a0}, {b0}); v{x}_1 = svmla_f64_x(pt64, {c1}, {a1}, {b1});");
            }
            Builtin::Sqrt if m == M::F32 => {
                let _ = writeln!(self.body, "    v{x} = svsqrt_f32_x(pt32, {});", self.l32_f_expr(i.a));
            }
            Builtin::Sqrt => {
                let (a0, a1) = self.l64_f_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svsqrt_f64_x(pt64, {a0}); v{x}_1 = svsqrt_f64_x(pt64, {a1});");
            }
            Builtin::Popcount if wide(m) => {
                let (a0, a1) = self.l64_u_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svcnt_u64_x(pt64, {a0}); v{x}_1 = svcnt_u64_x(pt64, {a1});");
            }
            Builtin::Popcount => {
                let _ = writeln!(self.body, "    v{x} = svcnt_u32_x(pt32, {});", self.l32_u_expr(i.a));
            }
            Builtin::Clz if wide(m) => {
                let (a0, a1) = self.l64_u_expr(i.a);
                let _ = writeln!(self.body, "    v{x}_0 = svclz_u64_x(pt64, {a0}); v{x}_1 = svclz_u64_x(pt64, {a1});");
            }
            Builtin::Clz => {
                let _ = writeln!(self.body, "    v{x} = svclz_u32_x(pt32, {});", self.l32_u_expr(i.a));
            }
            Builtin::MulHi if wide(m) => {
                let (a0, a1) = self.l64_u_expr(i.a);
                let (b0, b1) = self.l64_u_expr(i.b);
                if m.signed() {
                    let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_u64_s64(svmulh_s64_x(pt64, svreinterpret_s64_u64({a0}), svreinterpret_s64_u64({b0})));");
                    let _ = writeln!(self.body, "    v{x}_1 = svreinterpret_u64_s64(svmulh_s64_x(pt64, svreinterpret_s64_u64({a1}), svreinterpret_s64_u64({b1})));");
                } else {
                    let _ = writeln!(self.body, "    v{x}_0 = svmulh_u64_x(pt64, {a0}, {b0}); v{x}_1 = svmulh_u64_x(pt64, {a1}, {b1});");
                }
            }
            Builtin::MulHi => {
                if m.signed() {
                    let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32(svmulh_s32_x(pt32, {}, {}));", self.l32_s_expr(i.a), self.l32_s_expr(i.b));
                } else {
                    let _ = writeln!(self.body, "    v{x} = svmulh_u32_x(pt32, {}, {});", self.l32_u_expr(i.a), self.l32_u_expr(i.b));
                }
            }
            Builtin::As => {
                if m == M::F32 {
                    let _ = writeln!(self.body, "    v{x} = svreinterpret_f32_u32({});", self.l32_u_expr(i.a));
                } else if m == M::F64 {
                    let (a0, a1) = self.l64_u_expr(i.a);
                    let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_f64_u64({a0}); v{x}_1 = svreinterpret_f64_u64({a1});");
                } else if wide(m) {
                    let (a0, a1) = self.l64_u_expr(i.a);
                    let _ = writeln!(self.body, "    v{x}_0 = {a0}; v{x}_1 = {a1};");
                } else {
                    let _ = writeln!(self.body, "    v{x} = {};", self.norm32_v(m, &self.l32_u_expr(i.a)));
                }
            }
            Builtin::Min | Builtin::Max => {
                let is_min = bi == Builtin::Min;
                if m == M::F32 {
                    let fn_ = if is_min { "svmin_f32_x" } else { "svmax_f32_x" };
                    let _ = writeln!(self.body, "    v{x} = {fn_}(pt32, {}, {});", self.l32_f_expr(i.a), self.l32_f_expr(i.b));
                } else if m == M::F64 {
                    let fn_ = if is_min { "svmin_f64_x" } else { "svmax_f64_x" };
                    let (a0, a1) = self.l64_f_expr(i.a);
                    let (b0, b1) = self.l64_f_expr(i.b);
                    let _ = writeln!(self.body, "    v{x}_0 = {fn_}(pt64, {a0}, {b0}); v{x}_1 = {fn_}(pt64, {a1}, {b1});");
                } else if wide(m) {
                    let (a0, a1) = self.l64_u_expr(i.a);
                    let (b0, b1) = self.l64_u_expr(i.b);
                    if m.signed() {
                        let fn_ = if is_min { "svmin_s64_x" } else { "svmax_s64_x" };
                        let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_u64_s64({fn_}(pt64, svreinterpret_s64_u64({a0}), svreinterpret_s64_u64({b0})));");
                        let _ = writeln!(self.body, "    v{x}_1 = svreinterpret_u64_s64({fn_}(pt64, svreinterpret_s64_u64({a1}), svreinterpret_s64_u64({b1})));");
                    } else {
                        let fn_ = if is_min { "svmin_u64_x" } else { "svmax_u64_x" };
                        let _ = writeln!(self.body, "    v{x}_0 = {fn_}(pt64, {a0}, {b0}); v{x}_1 = {fn_}(pt64, {a1}, {b1});");
                    }
                } else if m.signed() {
                    let fn_ = if is_min { "svmin_s32_x" } else { "svmax_s32_x" };
                    let _ = writeln!(self.body, "    v{x} = svreinterpret_u32_s32({fn_}(pt32, {}, {}));", self.l32_s_expr(i.a), self.l32_s_expr(i.b));
                } else {
                    let fn_ = if is_min { "svmin_u32_x" } else { "svmax_u32_x" };
                    let _ = writeln!(self.body, "    v{x} = {fn_}(pt32, {}, {});", self.l32_u_expr(i.a), self.l32_u_expr(i.b));
                }
            }
            _ => return err(format!("vec laneop {bi:?}")),
        }
        Ok(())
    }

    fn emit_shuffle(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let kind = match bi {
            Builtin::SubGroupShuffle => 0,
            Builtin::SubGroupShuffleXor => 1,
            Builtin::SubGroupShuffleUp => 2,
            _ => 3,
        };
        let m = i.m;
        let k = self.m_expr(i.c);
        let d = self.l32_u_expr(i.b);
        if m == M::F32 {
            let _ = writeln!(self.body, "    v{x} = ukl_shuf_f32({kind}, {}, {d}, {k});", self.l32_f_expr(i.a));
        } else if !wide(m) {
            let _ = writeln!(self.body, "    v{x} = ukl_shuf_u32({kind}, {}, {d}, {k});", self.l32_u_expr(i.a));
        } else {
            // 64-bit shuffle across 16 lanes via aligned stack array.
            let t = self.fresh();
            let (a0, a1) = self.l64_u_expr(i.a);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _sx{t}[16], _so{t}[16]; svst1_u64(pt64, _sx{t}, {a0}); svst1_u64(pt64, _sx{t} + 8, {a1});");
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _sd{t}[16]; svst1_u32(pt32, _sd{t}, {d}); uint32_t _sm{t} = ukl_bits16({k});");
            let _ = writeln!(self.body, "    for (uint32_t _l = 0; _l < 16u; _l++) {{");
            let _ = writeln!(self.body, "        uint32_t _dl = _sd{t}[_l], _s = 0; bool _ok = false; bool _keep = ({kind} >= 2);");
            let _ = writeln!(self.body, "        if ({kind} == 0) {{ _s = _dl; _ok = _s < 16u; }} else if ({kind} == 1) {{ _s = _l ^ _dl; _ok = _s < 16u; }} else if ({kind} == 2) {{ _ok = _dl <= _l; _s = _l - _dl; }} else {{ _s = _l + _dl; _ok = _s < 16u; }}");
            let _ = writeln!(self.body, "        _so{t}[_l] = (_ok && ((_sm{t} >> _s) & 1u)) ? _sx{t}[_s] : (_keep ? _sx{t}[_l] : 0ull);");
            let _ = writeln!(self.body, "    }}");
            if m == M::F64 {
                let _ = writeln!(self.body, "    v{x}_0 = svreinterpret_f64_u64(svld1_u64(pt64, _so{t})); v{x}_1 = svreinterpret_f64_u64(svld1_u64(pt64, _so{t} + 8));");
            } else {
                let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(pt64, _so{t}); v{x}_1 = svld1_u64(pt64, _so{t} + 8);");
            }
        }
        Ok(())
    }

    fn emit_reduce(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let k = self.m_expr(i.b);
        let rty = c_u_ty(m)?;
        let expr = if m == M::F32 {
            let a = self.l32_f_expr(i.a);
            match bi {
                Builtin::SubGroupReduceAdd => format!("svaddv_f32({k}, {a})"),
                Builtin::SubGroupReduceMin => format!("svminv_f32({k}, {a})"),
                _ => format!("svmaxv_f32({k}, {a})"),
            }
        } else if m == M::F64 {
            let (a0, a1) = self.l64_f_expr(i.a);
            let t = self.fresh();
            let (fn_, comb) = match bi {
                Builtin::SubGroupReduceAdd => ("svaddv_f64", "+"),
                Builtin::SubGroupReduceMin => ("svminv_f64", "min"),
                _ => ("svmaxv_f64", "max"),
            };
            let _ = writeln!(self.body, "    double _r0_{t} = {fn_}(svunpklo_b({k}), {a0}), _r1_{t} = {fn_}(svunpkhi_b({k}), {a1});");
            if comb == "+" {
                format!("(_r0_{t} + _r1_{t})")
            } else if comb == "min" {
                format!("(_r0_{t} < _r1_{t} ? _r0_{t} : _r1_{t})")
            } else {
                format!("(_r0_{t} > _r1_{t} ? _r0_{t} : _r1_{t})")
            }
        } else if wide(m) {
            let (a0, a1) = self.l64_u_expr(i.a);
            let t = self.fresh();
            if m.signed() {
                let (fn_, op) = match bi {
                    Builtin::SubGroupReduceAdd => ("svaddv_s64", "+"),
                    Builtin::SubGroupReduceMin => ("svminv_s64", "<"),
                    _ => ("svmaxv_s64", ">"),
                };
                let _ = writeln!(self.body, "    int64_t _r0_{t} = {fn_}(svunpklo_b({k}), svreinterpret_s64_u64({a0})), _r1_{t} = {fn_}(svunpkhi_b({k}), svreinterpret_s64_u64({a1}));");
                if op == "+" { format!("(_r0_{t} + _r1_{t})") } else { format!("(_r0_{t} {op} _r1_{t} ? _r0_{t} : _r1_{t})") }
            } else {
                let (fn_, op) = match bi {
                    Builtin::SubGroupReduceAdd => ("svaddv_u64", "+"),
                    Builtin::SubGroupReduceMin => ("svminv_u64", "<"),
                    _ => ("svmaxv_u64", ">"),
                };
                let _ = writeln!(self.body, "    uint64_t _r0_{t} = {fn_}(svunpklo_b({k}), {a0}), _r1_{t} = {fn_}(svunpkhi_b({k}), {a1});");
                if op == "+" { format!("(_r0_{t} + _r1_{t})") } else { format!("(_r0_{t} {op} _r1_{t} ? _r0_{t} : _r1_{t})") }
            }
        } else if m.signed() {
            let a = self.l32_s_expr(i.a);
            match bi {
                Builtin::SubGroupReduceAdd => format!("((int32_t)svaddv_s32({k}, {a}))"),
                Builtin::SubGroupReduceMin => format!("svminv_s32({k}, {a})"),
                _ => format!("svmaxv_s32({k}, {a})"),
            }
        } else {
            let a = self.l32_u_expr(i.a);
            match bi {
                Builtin::SubGroupReduceAdd => format!("((uint32_t)svaddv_u32({k}, {a}))"),
                Builtin::SubGroupReduceMin => format!("svminv_u32({k}, {a})"),
                _ => format!("svmaxv_u32({k}, {a})"),
            }
        };
        let _ = writeln!(self.body, "    v{x} = ({rty})({expr});");
        Ok(())
    }

    fn emit_atomic(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let k = self.m_expr(i.d);
        let is_local = matches!(
            bi,
            Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec
        );
        let ty = if wide(m) { if m.signed() { "int64_t" } else { "uint64_t" } } else { if m.signed() { "int32_t" } else { "uint32_t" } };
        let do_one = |dst: &str, addr: &str, xv: &str, yv: &str| -> String {
            let ptr = format!("({ty}*)(uintptr_t)({addr})");
            if is_local {
                match bi {
                    Builtin::LocalAtomicAdd => format!("{{ {ty} *_p = {ptr}; {ty} _o = *_p; *_p = _o + ({ty})({xv}); {dst} = _o; }}"),
                    Builtin::LocalAtomicSub => format!("{{ {ty} *_p = {ptr}; {ty} _o = *_p; *_p = _o - ({ty})({xv}); {dst} = _o; }}"),
                    Builtin::LocalAtomicInc => format!("{{ {ty} *_p = {ptr}; {ty} _o = *_p; *_p = _o + 1; {dst} = _o; }}"),
                    _ => format!("{{ {ty} *_p = {ptr}; {ty} _o = *_p; *_p = _o - 1; {dst} = _o; }}"),
                }
            } else {
                match bi {
                    Builtin::AtomicAdd => format!("{dst} = __atomic_fetch_add({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicSub => format!("{dst} = __atomic_fetch_sub({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicInc => format!("{dst} = __atomic_fetch_add({ptr}, ({ty})1, __ATOMIC_RELAXED);"),
                    Builtin::AtomicDec => format!("{dst} = __atomic_fetch_sub({ptr}, ({ty})1, __ATOMIC_RELAXED);"),
                    Builtin::AtomicAnd => format!("{dst} = __atomic_fetch_and({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicOr => format!("{dst} = __atomic_fetch_or({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicXor => format!("{dst} = __atomic_fetch_xor({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicXchg => format!("{dst} = __atomic_exchange_n({ptr}, ({ty})({xv}), __ATOMIC_RELAXED);"),
                    Builtin::AtomicLoad => format!("{dst} = __atomic_load_n({ptr}, __ATOMIC_RELAXED);"),
                    Builtin::AtomicStore => format!("__atomic_store_n({ptr}, ({ty})({xv}), __ATOMIC_RELAXED); {dst} = 0;"),
                    Builtin::AtomicMin => format!("{{ {ty} *_p = {ptr}, _o = __atomic_load_n(_p, __ATOMIC_RELAXED), _v = ({ty})({xv}); while (_v < _o && !__atomic_compare_exchange_n(_p, &_o, _v, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {{}} {dst} = _o; }}"),
                    Builtin::AtomicMax => format!("{{ {ty} *_p = {ptr}, _o = __atomic_load_n(_p, __ATOMIC_RELAXED), _v = ({ty})({xv}); while (_v > _o && !__atomic_compare_exchange_n(_p, &_o, _v, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {{}} {dst} = _o; }}"),
                    Builtin::AtomicCmpxchg => format!("{{ {ty} _e = ({ty})({xv}); __atomic_compare_exchange_n({ptr}, &_e, ({ty})({yv}), 0, __ATOMIC_RELAXED, __ATOMIC_RELAXED); {dst} = _e; }}"),
                    _ => format!("{dst} = 0;"),
                }
            }
        };

        if i.shape == Shape::Uniform {
            let a = self.u_expr(i.a);
            let xv = if i.b != NONE { self.u_expr(i.b) } else { "0".into() };
            let yv = if i.c != NONE { self.u_expr(i.c) } else { "0".into() };
            let op = do_one(&format!("v{x}"), &a, &xv, &yv);
            if self.is_non_empty(i.d) {
                let _ = writeln!(self.body, "    {op}");
            } else {
                let any = self.any_expr(i.d);
                let _ = writeln!(self.body, "    if ({any}) {{ {op} }}");
            }
            return Ok(());
        }

        let used = self.used[x as usize];
        // Fast path: uniform 32-bit address with unused return value -> single vector reduction + 1 atomic!
        if !used && !wide(m) && self.inst(i.a).shape == Shape::Uniform
            && matches!(bi, Builtin::AtomicAdd | Builtin::AtomicSub | Builtin::AtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec)
        {
            let a = self.u_expr(i.a);
            let t = self.fresh();
            let sum_expr = match bi {
                Builtin::AtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec => {
                    format!("(uint32_t)svcntp_b32(pt32, {k})")
                }
                _ => {
                    if self.inst(i.b).shape == Shape::Uniform {
                        format!("((uint32_t)({}) * (uint32_t)svcntp_b32(pt32, {k}))", self.u_expr(i.b))
                    } else {
                        format!("(uint32_t)svaddv_u32({k}, {})", self.l32_u_expr(i.b))
                    }
                }
            };
            let _ = writeln!(self.body, "    uint32_t _as{t} = {sum_expr};");
            let is_sub = matches!(bi, Builtin::AtomicSub | Builtin::AtomicDec | Builtin::LocalAtomicSub | Builtin::LocalAtomicDec);
            if is_local {
                if is_sub {
                    let _ = writeln!(self.body, "    if (_as{t} != 0u) *(uint32_t*)(uintptr_t)({a}) -= _as{t};");
                } else {
                    let _ = writeln!(self.body, "    if (_as{t} != 0u) *(uint32_t*)(uintptr_t)({a}) += _as{t};");
                }
            } else if is_sub {
                let _ = writeln!(self.body, "    if (_as{t} != 0u) __atomic_fetch_sub((uint32_t*)(uintptr_t)({a}), _as{t}, __ATOMIC_RELAXED);");
            } else {
                let _ = writeln!(self.body, "    if (_as{t} != 0u) __atomic_fetch_add((uint32_t*)(uintptr_t)({a}), _as{t}, __ATOMIC_RELAXED);");
            }
            return Ok(());
        }

        let t = self.fresh();
        let addr_l = if self.inst(i.a).shape == Shape::Uniform {
            self.u_expr(i.a)
        } else if let Some(lin) = self.lin.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _ab{t} = (uint64_t)({});", lin.base);
            format!("(_ab{t} + (uint64_t)_l * {}ull)", lin.stride as u64)
        } else if let Some(ia) = self.idx_at.get(&i.a).cloned() {
            let _ = writeln!(self.body, "    uint64_t _ab{t} = (uint64_t)({});", ia.base);
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _aix{t}[16]; svst1_u32(pt32, _aix{t}, {});", self.l32_u_expr(ia.ix));
            if ia.scale == 1 {
                format!("(_ab{t} + (uint64_t)_aix{t}[_l])")
            } else {
                format!("(_ab{t} + (uint64_t)_aix{t}[_l] * {}ull)", ia.scale)
            }
        } else {
            let (a0, a1) = self.l64_u_expr(i.a);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _aa{t}[16]; svst1_u64(pt64, _aa{t}, {a0}); svst1_u64(pt64, _aa{t} + 8, {a1});");
            format!("_aa{t}[_l]")
        };
        let full_mask = self.is_all_lanes(i.d);
        let xv = if i.b == NONE {
            "0".into()
        } else if self.inst(i.b).shape == Shape::Uniform {
            self.u_expr(i.b)
        } else if wide(m) {
            let (b0, b1) = self.l64_u_expr(i.b);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _ax{t}[16]; svst1_u64(pt64, _ax{t}, {b0}); svst1_u64(pt64, _ax{t} + 8, {b1});");
            format!("_ax{t}[_l]")
        } else {
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _ax{t}[16]; svst1_u32(pt32, _ax{t}, {});", self.l32_u_expr(i.b));
            format!("_ax{t}[_l]")
        };
        let yv = if i.c == NONE {
            "0".into()
        } else if self.inst(i.c).shape == Shape::Uniform {
            self.u_expr(i.c)
        } else if wide(m) {
            let (c0, c1) = self.l64_u_expr(i.c);
            let _ = writeln!(self.body, "    _Alignas(64) uint64_t _ay{t}[16]; svst1_u64(pt64, _ay{t}, {c0}); svst1_u64(pt64, _ay{t} + 8, {c1});");
            format!("_ay{t}[_l]")
        } else {
            let _ = writeln!(self.body, "    _Alignas(64) uint32_t _ay{t}[16]; svst1_u32(pt32, _ay{t}, {});", self.l32_u_expr(i.c));
            format!("_ay{t}[_l]")
        };
        if used {
            let rty = if wide(m) { "uint64_t" } else { "uint32_t" };
            let _ = writeln!(self.body, "    _Alignas(64) {rty} _ar{t}[16] = {{0}};");
            let body_one = do_one(&format!("_ar{t}[_l]"), &addr_l, &xv, &yv);
            if full_mask {
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (uint32_t _l = 0u; _l < 16u; _l++) {{ {body_one} }}");
            } else {
                let _ = writeln!(self.body, "    uint32_t _am{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_am{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (uint32_t _l = 0u; _l < 16u; _l++) {{ {body_one} }}");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        for (uint32_t _m = _am{t}; _m != 0u; _m &= _m - 1u) {{ uint32_t _l = (uint32_t)__builtin_ctz(_m); {body_one} }}");
                let _ = writeln!(self.body, "    }}");
            }
            if wide(m) {
                let _ = writeln!(self.body, "    v{x}_0 = svld1_u64(pt64, _ar{t}); v{x}_1 = svld1_u64(pt64, _ar{t} + 8);");
            } else {
                let _ = writeln!(self.body, "    v{x} = svld1_u32(pt32, _ar{t});");
            }
        } else {
            let body_one = do_one("_sink", &addr_l, &xv, &yv);
            if full_mask {
                let _ = writeln!(self.body, "    #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "    for (uint32_t _l = 0u; _l < 16u; _l++) {{ {ty} _sink; {body_one} (void)_sink; }}");
            } else {
                let _ = writeln!(self.body, "    uint32_t _am{t} = ukl_bits16({k});");
                let _ = writeln!(self.body, "    if (_am{t} == 0xffffu) {{");
                let _ = writeln!(self.body, "        #pragma clang loop unroll(full)");
                let _ = writeln!(self.body, "        for (uint32_t _l = 0u; _l < 16u; _l++) {{ {ty} _sink; {body_one} (void)_sink; }}");
                let _ = writeln!(self.body, "    }} else {{");
                let _ = writeln!(self.body, "        for (uint32_t _m = _am{t}; _m != 0u; _m &= _m - 1u) {{ uint32_t _l = (uint32_t)__builtin_ctz(_m); {ty} _sink; {body_one} (void)_sink; }}");
                let _ = writeln!(self.body, "    }}");
            }
        }
        Ok(())
    }
}

/// Generates the checked-in `forest_sme2` files (`forest_sme2.c` + `mod.rs`) for `rerail-ukl-rust`
/// at `w = 16` (512-bit Streaming SVE2 for Apple M4/M5).
pub fn forest_sme2_files(path: &str, text: &str, names: &[&str]) -> R<crate::Files> {
    let prog = crate::program(&crate::preprocess().file(path, text), path)?;
    let mut jobs: Vec<usize> = Vec::with_capacity(names.len());
    for &name in names {
        let k = prog.kernel(name).ok_or_else(|| Error(format!("forest_sme2_files: no kernel {name}")))?;
        jobs.push(k as usize);
    }
    let made = crate::par_map(&mut jobs, |&mut k| {
        let f = &prog.funcs[k];
        let vk = crate::vector::vectorize(&prog, k as u32).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?;
        Ok::<_, Error>((f.name.clone(), vk))
    });
    let mut kernels: Vec<(String, crate::vector::Kernel)> = Vec::with_capacity(made.len());
    for m in made {
        kernels.push(m?);
    }
    let all: Vec<(&crate::lower::Program, &crate::vector::Kernel)> = kernels.iter().map(|(_, vk)| (&prog, vk)).collect();
    let lib = crate::rsa::library(&all, crate::rsa::INLINED_VALUES, false)?;
    let mut idxs: Vec<usize> = (0..kernels.len()).collect();
    let ssas = crate::par_map(&mut idxs, |&mut j| {
        crate::rsa::kernel_ssa(&prog, &kernels[j].1, W, crate::rs::Target::Avx512, &lib, false)
    });
    let mut c_src = String::from(c_prelude());
    c_src.push('\n');
    let mut externs = String::new();
    let mut wrappers = String::new();
    let mut arms = String::new();
    let mut range_arms = String::new();
    for ((name, vk), ssa) in kernels.iter().zip(ssas) {
        let ssa = ssa.map_err(|e| Error(format!("{name}: {}", e.0)))?;
        let kc = kernel_c(&prog, vk, &ssa).map_err(|e| Error(format!("{name}: {}", e.0)))?;
        c_src.push_str(&kc);
        let _ = writeln!(externs, "    fn {name}_sme2_w{W}(argv: *const *const u8, l: *const Launch);");
        let _ = writeln!(externs, "    fn {name}_sme2_w{W}_range(argv: *const *const u8, gx: u32, gy: u32, gz: u32, bx: u32, by: u32, bz: u32, start: usize, end: usize);");
        let _ = writeln!(
            wrappers,
            "unsafe fn {name}_w{W}(argv: *const *const u8, l: &Launch) {{\n    unsafe {{ {name}_sme2_w{W}(argv, l as *const Launch) }}\n}}\n\
             unsafe fn {name}_range_w{W}(argv: *const *const u8, g: [u32; 3], b: [u32; 3], start: usize, end: usize) {{\n    unsafe {{ {name}_sme2_w{W}_range(argv, g[0], g[1], g[2], b[0], b[1], b[2], start, end) }}\n}}"
        );
        let _ = writeln!(arms, "            (\"{name}\", {name}_w{W} as Kernel),");
        let _ = writeln!(range_arms, "    if p == ({name}_w{W} as Kernel) as usize {{ return Some({name}_range_w{W} as RangeKernel); }}");
    }
    let d = crate::delta_digest(text);
    let mod_rs = format!(
        "//! Random-forest UKL kernels as 512-bit Streaming SVE2 (w={W}) AOT C (`forest_sme2.c`),\n\
         //! written by `rerail-forest`'s tests: do not edit;\n\
         //! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes them again.\n\
         #![allow(non_snake_case)]\n\
         \n\
         use crate::{{Kernel, Launch, RangeKernel}};\n\
         \n\
         unsafe extern \"C\" {{\n\
         {externs}\
         }}\n\
         \n\
         {wrappers}\n\
         /// The digest (`crate::digest` of `ukl_cpu_text({W})`, no defines) these kernels were written from.\n\
         pub const DIGEST: u64 = {d:#018x};\n\
         \n\
         /// The forest kernels of digest `d`, each its name and Streaming SVE2 entry; none for another.\n\
         pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {{\n\
             if d == DIGEST {{\n\
                 vec![\n\
         {arms}\
                 ]\n\
             }} else {{\n\
                 Vec::new()\n\
             }}\n\
         }}\n\
         \n\
         /// Range launcher for Streaming SVE2 kernel `k`: runs workgroups `start..end` inside a single\n\
         /// `smstart sm` / `smstop sm` streaming region.\n\
         pub fn range_for(k: Kernel) -> Option<RangeKernel> {{\n\
             let p = k as usize;\n\
         {range_arms}\
             None\n\
         }}\n"
    );
    Ok(vec![
        ("forest_sme2.c".into(), c_src),
        ("mod.rs".into(), mod_rs),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_streaming_sve2_for_contiguous_and_barrier_kernels() {
        let src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(sme2_smoke, vec_sum,
                  ROBUFFER, float, a, "[n]",
                  RWBUFFER, float, out, "[n]",
                  SHARED,   float, smem, 32,
                  LITERAL,  uint32_t, n, ,
                  LID0,     uint32_t, lid, ,
                  TGID0,    uint32_t, gid, )
{
    uint32_t idx = gid * 32u + lid;
    float v = idx < n ? a[idx] : 0.0f;
    smem[lid] = v;
    ukl_tg_barrier();
    if (idx < n) out[idx] = smem[lid] + 1.0f;
}
"#;
        let files = forest_sme2_files("test_sme2.ukl", src, &["vec_sum"]).expect("sme2_c");
        assert_eq!(files.len(), 2);
        let c = &files[0].1;
        assert!(c.contains("#include <arm_sme.h>"));
        assert!(c.contains("__arm_locally_streaming"));
        assert!(c.contains("svld1_f32"));
        assert!(c.contains("svst1_f32"));
        assert!(c.contains("ukl_sme_get_scratch"));
        assert!(c.contains("vec_sum_sme2_w16"));
    }
}
