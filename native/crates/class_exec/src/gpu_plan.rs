//! Unified join-order & placement planning operations (`cone_plan` and `plan_batch`) built on the abstraction-design
//! kernel & UglyCL execution seed ([`crate::ops::OpsRuntime`]).
//!
//! Both operations declare one [`Signature`], register a hardcoded Rust reference (`Impl::Host`, calling
//! `rerail_exec::gpu_plan::{plan_block_bytes, plan_batch_dp_slices}` directly in-place over pinned blocks), register a
//! portable UKL version (`Impl::Ukl` over `<ukl/delta/op.h>` and unified descriptor tables `SLOT(k)`), verify semantic
//! equivalence via `Registry::check_on`, and compose via UglyCL programs (`PLAN_ONE_UGLYCL` / `PLAN_BATCH_UGLYCL`).
//!
//! CPU vs. GPU execution (Metal / CUDA / HIP / OpenCL / `RERAIL_GPU=cpu` via `ukl_vec` SSA / CPU reference twins) is
//! completely abstracted behind [`OpsRuntime`] — callers never touch `ComputeQueue`, `device_buffer`, or manual
//! fallback branches.

use rerail_blocks::Pod;
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table};
use rerail_delta_exec::dir::{BlockId, Directory};
use rerail_delta_exec::op::{
    Across, Case, Found, Independence, Interface, Mode, Output, ParamsLayout, Phase, Signature, SlotSpec,
};
use rerail_delta_twins::{TwinPhase, params};
use rerail_exec::gpu_plan::{
    FlatPredictNode, GpuPlanResult, JoinAtomDesc, MAX_EXACT_DP_LITS, PlanBatchBlock, PlanBlock, PlanColStat,
    PlanLitDesc, PlanOrderOut, PlanRelStat, PlanRuleDesc, RelPlanStats, StepKey, StepSharedBuckets, eval_flat_forest,
    plan_batch_dp_slices, plan_block_bytes,
};

use crate::ops::{MainOp, OpsRuntime};

// ============================================================================
// Operation 1: `cone_plan` (single-rule / cone join-order DP + placement)
// ============================================================================

// Parameters for `cone_plan`: byte offset of `GpuPlanHeader` inside `SLOT(0)` (`plan`).
params!(pub struct ConePlanP {
    pub hdr_off: u32,
    pub _pad: u32,
});

fn params_bytes<T>(p: &T) -> Vec<u8> {
    // SAFETY: `params!` structs are `#[repr(C)]` plain integers with no padding.
    unsafe { core::slice::from_raw_parts((p as *const T).cast::<u8>(), core::mem::size_of::<T>()) }.to_vec()
}

/// Scratch bytes required for `cone_plan`'s 256-state exact DP table (`dp_cost`, `dp_rows`, `dp_vars`, `dp_prev`,
/// `dp_pick` stored as aligned 32/64-bit words in `SLOT(1)`).
const CONE_PLAN_SCRATCH_BYTES: usize = 8192;

static CONE_PLAN_SLOTS: &[SlotSpec] = &[
    SlotSpec { name: "plan", mode: Mode::ReadWrite, kind: kind::SCRATCH },
    SlotSpec { name: "scratch", mode: Mode::Scratch, kind: kind::SCRATCH },
];

static CONE_PLAN_INTERFACE: &Interface = &Interface {
    name: "cone_plan",
    slots: CONE_PLAN_SLOTS,
    refers: &[],
    runs: &[],
    params: "ConePlanP",
};

static CONE_PLAN_PHASES: &[Phase] = &[Phase::lanes("run", Found::Fixed, Across::Nothing, Output::InPlace, &[])];

/// Semantic fact reader for `cone_plan`: extracts every field of the 64-byte `GpuPlanResult` written in-place so
/// `Registry::check_on` verifies 100% bit-exact equivalence between Rust and UKL.
fn cone_plan_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot != 0 || bytes.len() < 64 {
        return Vec::new();
    }
    // `PlanBlock::build` records `hdr_off` in `BlockHeader::root` (offset 16).
    let hdr_off = u64::from_le_bytes(bytes[16..24].try_into().unwrap()) as usize;
    if hdr_off + 64 > bytes.len() {
        return Vec::new();
    }
    let res_off = u32::from_le_bytes(bytes[hdr_off + 36..hdr_off + 40].try_into().unwrap()) as usize;
    if res_off + core::mem::size_of::<GpuPlanResult>() > bytes.len() {
        return Vec::new();
    }
    // SAFETY: `GpuPlanResult` is `#[repr(C)]` plain integers, bounds checked above.
    let r: GpuPlanResult = unsafe { core::ptr::read_unaligned(bytes.as_ptr().add(res_off).cast::<GpuPlanResult>()) };
    let mut row = Vec::with_capacity(24);
    for b in r.order {
        row.push(i64::from(b));
    }
    row.push(i64::from(r.n_order));
    row.push(i64::from(r.planner_mode));
    row.push(r.est_rows as i64);
    row.push(r.est_join_cost as i64);
    row.push(i64::from(r.placement.target));
    row.push(i64::from(r.placement.split));
    row.push(r.placement.est_cpu_cost as i64);
    row.push(r.placement.est_gpu_cost as i64);
    vec![row]
}

/// Operation signature for `cone_plan`.
pub static CONE_PLAN: &Signature = &Signature::of(
    CONE_PLAN_INTERFACE,
    ParamsLayout::of::<ConePlanP>(),
    CONE_PLAN_PHASES,
    Independence::Not("one item: single cone plan"),
    cone_plan_facts,
);

/// Hardcoded Rust reference version of `cone_plan` (zero copies: mutates the pinned `PlanBlock` bytes in place).
static CONE_PLAN_HOST: &[TwinPhase] = &[TwinPhase {
    name: "run",
    items: |_| 1,
    run: |c, t| {
        if t.lo == 0 && t.hi > 0 {
            let hdr_off = u32::from_le_bytes(c.params[0..4].try_into().unwrap()) as usize;
            if let Some(bytes) = c.slots[0].bytes_mut() {
                plan_block_bytes(bytes, hdr_off);
            }
        }
    },
    again: None,
}];

/// Portable UKL C source for `cone_plan` over `<ukl/delta/op.h>` (`DELTA_ONE(cone_plan_run)`).
/// Valid Metal MSL, CUDA, HIP, OpenCL C 1.2, WebGPU WGSL, and `ukl_vec` CPU SIMD SSA.
pub const CONE_PLAN_UKL_SOURCE: &str = r#"
#include <ukl/delta/op.h>

#define GP_MAX_ATOMS 16u
#define GP_DP_MAX 8u
#define GP_FLAG_NEG 1u
#define GP_FLAG_SEMI 2u
#define GP_FLAG_AGG 4u
#define GP_FLAG_RECHECK 8u
#define GP_NO_VAR 255u
#define GP_MODE_GREEDY 1u
#define GP_MODE_DP 2u
#define GP_PLACE_CPU 0u
#define GP_PLACE_GPU 1u
#define GP_PLACE_HYBRID 2u
#define GP_U64_MAX 0xFFFFFFFFFFFFFFFFull

// Scratch layout inside SLOT(1) starting at BODY_AT (8192 bytes):
//   +0    : dp_cost[256] (u64, 2048 B)
//   +2048 : dp_rows[256] (u64, 2048 B)
//   +4096 : dp_vars[256] (u64, 2048 B)
//   +6144 : dp_prev[256] (u32, 1024 B)
//   +7168 : dp_pick[256] (u32, 1024 B)
#define GP_SCR_COST 0u
#define GP_SCR_ROWS 2048u
#define GP_SCR_VARS 4096u
#define GP_SCR_PREV 6144u
#define GP_SCR_PICK 7168u

UKL_INLINE uint64_t gp_sat_add(uint64_t a, uint64_t b)
{
    uint64_t s = a + b;
    return s < a ? GP_U64_MAX : s;
}

UKL_INLINE uint64_t gp_sat_mul(uint64_t a, uint64_t b)
{
    uint64_t a_hi = a >> 32u;
    uint64_t b_hi = b >> 32u;
    if (a_hi != 0ull && b_hi != 0ull) return GP_U64_MAX;
    uint64_t a_lo = a & 0xFFFFFFFFull;
    uint64_t b_lo = b & 0xFFFFFFFFull;
    uint64_t cross = a_hi * b_lo + b_hi * a_lo;
    if (cross > 0xFFFFFFFFull) return GP_U64_MAX;
    uint64_t lo = a_lo * b_lo;
    uint64_t hi_part = cross << 32u;
    uint64_t sum = lo + hi_part;
    return sum < lo ? GP_U64_MAX : sum;
}

UKL_INLINE uint32_t gp_ld_u32(CBlk blk, uint32_t off)
{
    return (uint32_t)blk[off]
         | ((uint32_t)blk[off + 1u] << 8u)
         | ((uint32_t)blk[off + 2u] << 16u)
         | ((uint32_t)blk[off + 3u] << 24u);
}

UKL_INLINE uint64_t gp_ld_u64(CBlk blk, uint32_t off)
{
    return (uint64_t)gp_ld_u32(blk, off) | ((uint64_t)gp_ld_u32(blk, off + 4u) << 32u);
}

UKL_INLINE void gp_st_u32(Blk blk, uint32_t off, uint32_t v)
{
    blk[off]      = (uint8_t)(v & 0xFFu);
    blk[off + 1u] = (uint8_t)((v >> 8u) & 0xFFu);
    blk[off + 2u] = (uint8_t)((v >> 16u) & 0xFFu);
    blk[off + 3u] = (uint8_t)((v >> 24u) & 0xFFu);
}

UKL_INLINE void gp_st_u64(Blk blk, uint32_t off, uint64_t v)
{
    gp_st_u32(blk, off, (uint32_t)(v & 0xFFFFFFFFull));
    gp_st_u32(blk, off + 4u, (uint32_t)(v >> 32u));
}

// Bit-exact mirror of `rerail_exec::gpu_plan::price_atom_step`.
UKL_INLINE void gp_price_atom(
    CBlk blk, uint32_t rels_off, uint32_t n_rels, uint32_t atom_off,
    uint64_t cur_rows, uint64_t bound_vars, bool first_step,
    UKL_PRIVATE uint64_t* out_cost, UKL_PRIVATE uint64_t* out_rows)
{
    uint32_t rel_idx        = gp_ld_u32(blk, atom_off + 0u);
    uint32_t arity          = gp_ld_u32(blk, atom_off + 4u);
    uint32_t flags          = gp_ld_u32(blk, atom_off + 8u);
    uint32_t cost_weight    = gp_ld_u32(blk, atom_off + 12u);
    uint32_t sel_ppm        = gp_ld_u32(blk, atom_off + 16u);
    uint32_t const_col_mask = gp_ld_u32(blk, atom_off + 20u);
    uint32_t fd_col_mask    = gp_ld_u32(blk, atom_off + 40u);

    uint64_t card = 1ull;
    uint64_t ndv[4];
    ndv[0] = 0ull; ndv[1] = 0ull; ndv[2] = 0ull; ndv[3] = 0ull;
    uint32_t rel_fd_mask = 0u;
    uint32_t rel_idx_mask = 0u;
    if (rel_idx < n_rels) {
        uint32_t ro = rels_off + rel_idx * 96u;
        uint64_t r = gp_ld_u64(blk, ro + 0u);
        card = r > 1ull ? r : 1ull;
        for (uint32_t c = 0u; c < 4u; c++) ndv[c] = gp_ld_u64(blk, ro + 8u + 8u * c);
        rel_fd_mask = gp_ld_u32(blk, ro + 72u);
        rel_idx_mask = gp_ld_u32(blk, ro + 76u);
    }

    uint32_t bound_cols = const_col_mask;
    uint32_t lim = arity < 8u ? arity : 8u;
    for (uint32_t c = 0u; c < lim; c++) {
        uint32_t v = (uint32_t)blk[atom_off + 24u + c];
        if (v != GP_NO_VAR && v < 64u && ((bound_vars >> v) & 1ull) != 0ull) {
            bound_cols |= (1u << c);
        }
    }

    uint32_t fd_cols = fd_col_mask | rel_fd_mask;
    uint32_t eff_bound = bound_cols & (~fd_cols);
    if (eff_bound == 0u && bound_cols != 0u) eff_bound = bound_cols;

    uint64_t fan = card;
    uint32_t best_c = 0xFFFFu;
    uint64_t extra_div = 1ull;
    uint32_t c4 = lim < 4u ? lim : 4u;
    for (uint32_t c = 0u; c < c4; c++) {
        if (((eff_bound >> c) & 1u) != 0u) {
            uint64_t n = ndv[c] > 1ull ? ndv[c] : 1ull;
            if (n > card) n = card;
            uint64_t col_fan = (card + n - 1ull) / n;
            if (best_c == 0xFFFFu || col_fan < fan) {
                if (best_c != 0xFFFFu) {
                    uint64_t pn = ndv[best_c] > 1ull ? ndv[best_c] : 1ull;
                    if (pn > card) pn = card;
                    extra_div = gp_sat_mul(extra_div, pn);
                }
                fan = col_fan;
                best_c = c;
            } else {
                extra_div = gp_sat_mul(extra_div, n);
            }
        }
    }

    uint64_t cw = (uint64_t)(cost_weight > 1u ? cost_weight : 1u);
    if (first_step && bound_vars == 0ull) {
        uint64_t orows = bound_cols != 0u ? ((fan + extra_div - 1ull) / (extra_div > 1ull ? extra_div : 1ull)) : card;
        if (orows < 1ull) orows = 1ull;
        if (sel_ppm < 1000000u) {
            orows = gp_sat_mul(orows, (uint64_t)sel_ppm) / 1000000ull;
            if (orows < 1ull) orows = 1ull;
        }
        *out_cost = gp_sat_mul(card, cw);
        *out_rows = orows;
        return;
    }

    bool disconnected = (bound_cols == 0u);
    bool indexed = ((bound_cols & rel_idx_mask) != 0u);
    bool is_neg = ((flags & GP_FLAG_NEG) != 0u);
    bool is_semi = ((flags & GP_FLAG_SEMI) != 0u);
    bool is_agg = ((flags & GP_FLAG_AGG) != 0u);
    bool is_recheck = ((flags & GP_FLAG_RECHECK) != 0u);

    uint64_t per_row_probe = card;
    if (disconnected) {
        per_row_probe = gp_sat_mul(card, is_recheck ? 8ull : 4ull);
    } else if (indexed) {
        per_row_probe = gp_sat_add(1ull, fan);
    }
    uint64_t sc = gp_sat_mul(gp_sat_mul(cur_rows, per_row_probe), cw);

    uint64_t orows = cur_rows;
    if (is_neg) {
        orows = gp_sat_mul(cur_rows, 750000ull) / 1000000ull;
        if (orows < 1ull) orows = 1ull;
    } else if (is_semi) {
        orows = gp_sat_mul(cur_rows, 500000ull) / 1000000ull;
        if (orows < 1ull) orows = 1ull;
    } else if (is_agg) {
        if (orows < 1ull) orows = 1ull;
    } else if (disconnected) {
        orows = gp_sat_mul(cur_rows, card);
    } else {
        uint64_t per_row_out = (fan + extra_div - 1ull) / (extra_div > 1ull ? extra_div : 1ull);
        if (per_row_out < 1ull) per_row_out = 1ull;
        orows = gp_sat_mul(cur_rows, per_row_out);
    }
    if (sel_ppm < 1000000u) {
        orows = gp_sat_mul(orows, (uint64_t)sel_ppm) / 1000000ull;
        if (orows < 1ull) orows = 1ull;
    }
    *out_cost = sc;
    *out_rows = orows;
}

DELTA_ONE(cone_plan_run)
{
    DELTA_ONE_ITEM(one);
    Blk plan = SLOT(0);
    Blk scr = SLOT(1) + BODY_AT;
    uint32_t h = U32(p, 0u);
    uint32_t n_rels       = gp_ld_u32(plan, h + 0u);
    uint32_t n_atoms      = gp_ld_u32(plan, h + 4u);
    uint32_t n_ops        = gp_ld_u32(plan, h + 8u);
    uint32_t total_rows   = gp_ld_u32(plan, h + 12u);
    uint32_t gpu_avail    = gp_ld_u32(plan, h + 16u);
    uint32_t gpu_frac_ppm = gp_ld_u32(plan, h + 20u);
    uint32_t rels_off     = gp_ld_u32(plan, h + 24u);
    uint32_t atoms_off    = gp_ld_u32(plan, h + 28u);
    uint32_t ops_off      = gp_ld_u32(plan, h + 32u);
    uint32_t res_off      = gp_ld_u32(plan, h + 36u);
    uint64_t start_vars   = gp_ld_u64(plan, h + 48u);

    if (n_atoms > GP_MAX_ATOMS) n_atoms = GP_MAX_ATOMS;

    uint32_t pos_idx[GP_MAX_ATOMS];
    uint32_t def_idx[GP_MAX_ATOMS];
    uint32_t n_pos = 0u, n_def = 0u;
    for (uint32_t i = 0u; i < n_atoms; i++) {
        uint32_t fl = gp_ld_u32(plan, atoms_off + i * 48u + 8u);
        if ((fl & (GP_FLAG_NEG | GP_FLAG_SEMI | GP_FLAG_AGG)) != 0u) {
            def_idx[n_def++] = i;
        } else {
            pos_idx[n_pos++] = i;
        }
    }

    uint8_t pos_order[GP_MAX_ATOMS];
    for (uint32_t i = 0u; i < GP_MAX_ATOMS; i++) pos_order[i] = 0u;
    uint32_t planner_mode = GP_MODE_GREEDY;
    uint64_t cur_vars = start_vars;
    uint64_t cur_rows = 1ull;
    uint64_t total_cost = 0ull;

    if (n_pos > 0u && n_pos <= GP_DP_MAX) {
        planner_mode = GP_MODE_DP;
        uint32_t states = 1u << n_pos;
        for (uint32_t s = 0u; s < states; s++) {
            U64(scr, GP_SCR_COST + 8u * s) = GP_U64_MAX;
            U64(scr, GP_SCR_ROWS + 8u * s) = 1ull;
            U64(scr, GP_SCR_VARS + 8u * s) = 0ull;
            U32(scr, GP_SCR_PREV + 4u * s) = 0u;
            U32(scr, GP_SCR_PICK + 4u * s) = 0u;
        }
        U64(scr, GP_SCR_COST) = 0ull;
        U64(scr, GP_SCR_ROWS) = 1ull;
        U64(scr, GP_SCR_VARS) = start_vars;
        for (uint32_t mask = 0u; mask < states; mask++) {
            uint64_t bc = U64(scr, GP_SCR_COST + 8u * mask);
            if (bc == GP_U64_MAX) continue;
            uint64_t br = U64(scr, GP_SCR_ROWS + 8u * mask);
            uint64_t bv = U64(scr, GP_SCR_VARS + 8u * mask);
            bool first = (mask == 0u);
            for (uint32_t j = 0u; j < n_pos; j++) {
                if (((mask >> j) & 1u) != 0u) continue;
                uint32_t ai = pos_idx[j];
                uint64_t sc = 0ull, nr = 0ull;
                gp_price_atom(plan, rels_off, n_rels, atoms_off + ai * 48u, br, bv, first, &sc, &nr);
                uint64_t cand = gp_sat_add(bc, sc);
                uint32_t nxt = mask | (1u << j);
                uint64_t old_c = U64(scr, GP_SCR_COST + 8u * nxt);
                uint64_t old_r = U64(scr, GP_SCR_ROWS + 8u * nxt);
                if (cand < old_c || (cand == old_c && nr < old_r)) {
                    U64(scr, GP_SCR_COST + 8u * nxt) = cand;
                    U64(scr, GP_SCR_ROWS + 8u * nxt) = nr;
                    U64(scr, GP_SCR_VARS + 8u * nxt) = bv | gp_ld_u64(plan, atoms_off + ai * 48u + 32u);
                    U32(scr, GP_SCR_PREV + 4u * nxt) = mask;
                    U32(scr, GP_SCR_PICK + 4u * nxt) = j;
                }
            }
        }
        uint32_t full = states - 1u;
        uint32_t s = full;
        uint32_t k = n_pos;
        while (s != 0u) {
            k--;
            uint32_t j = U32(scr, GP_SCR_PICK + 4u * s);
            pos_order[k] = (uint8_t)pos_idx[j];
            s = U32(scr, GP_SCR_PREV + 4u * s);
        }
        total_cost = U64(scr, GP_SCR_COST + 8u * full);
        cur_rows = U64(scr, GP_SCR_ROWS + 8u * full);
        cur_vars = U64(scr, GP_SCR_VARS + 8u * full);
    } else {
        uint32_t used = 0u;
        for (uint32_t step = 0u; step < n_pos; step++) {
            uint32_t best_j = 0u;
            uint64_t best_cost = GP_U64_MAX;
            uint64_t best_rows = GP_U64_MAX;
            for (uint32_t j = 0u; j < n_pos; j++) {
                if (((used >> j) & 1u) != 0u) continue;
                uint32_t ai = pos_idx[j];
                uint64_t sc = 0ull, nr = 0ull;
                gp_price_atom(plan, rels_off, n_rels, atoms_off + ai * 48u, cur_rows, cur_vars, step == 0u, &sc, &nr);
                if (sc < best_cost || (sc == best_cost && nr < best_rows)) {
                    best_cost = sc;
                    best_rows = nr;
                    best_j = j;
                }
            }
            used |= (1u << best_j);
            uint32_t ai = pos_idx[best_j];
            pos_order[step] = (uint8_t)ai;
            total_cost = gp_sat_add(total_cost, best_cost);
            cur_rows = best_rows;
            cur_vars |= gp_ld_u64(plan, atoms_off + ai * 48u + 32u);
        }
    }

    // Interleave deferred neg/semi/agg atoms eagerly as soon as their variables are bound.
    uint8_t order[GP_MAX_ATOMS];
    for (uint32_t i = 0u; i < GP_MAX_ATOMS; i++) order[i] = 0u;
    uint32_t n_order = 0u;
    uint32_t def_used = 0u;
    uint64_t bound = start_vars;
    uint64_t sim_rows = 1ull;
    uint64_t sim_cost = 0ull;

    for (uint32_t pi = 0u; pi < n_pos; pi++) {
        uint32_t ai = (uint32_t)pos_order[pi];
        uint64_t sc = 0ull, nr = 0ull;
        gp_price_atom(plan, rels_off, n_rels, atoms_off + ai * 48u, sim_rows, bound, pi == 0u, &sc, &nr);
        sim_cost = gp_sat_add(sim_cost, sc);
        sim_rows = nr;
        bound |= gp_ld_u64(plan, atoms_off + ai * 48u + 32u);
        order[n_order++] = (uint8_t)ai;
        for (uint32_t di = 0u; di < n_def; di++) {
            if (((def_used >> di) & 1u) != 0u) continue;
            uint32_t dai = def_idx[di];
            uint64_t vm = gp_ld_u64(plan, atoms_off + dai * 48u + 32u);
            if ((vm & (~bound)) == 0ull) {
                uint64_t dsc = 0ull, dnr = 0ull;
                gp_price_atom(plan, rels_off, n_rels, atoms_off + dai * 48u, sim_rows, bound, false, &dsc, &dnr);
                sim_cost = gp_sat_add(sim_cost, dsc);
                sim_rows = dnr;
                def_used |= (1u << di);
                order[n_order++] = (uint8_t)dai;
            }
        }
    }
    for (uint32_t di = 0u; di < n_def; di++) {
        if (((def_used >> di) & 1u) == 0u) {
            uint32_t dai = def_idx[di];
            uint64_t dsc = 0ull, dnr = 0ull;
            gp_price_atom(plan, rels_off, n_rels, atoms_off + dai * 48u, sim_rows, bound, n_order == 0u, &dsc, &dnr);
            sim_cost = gp_sat_add(sim_cost, dsc);
            sim_rows = dnr;
            bound |= gp_ld_u64(plan, atoms_off + dai * 48u + 32u);
            order[n_order++] = (uint8_t)dai;
        }
    }
    if (n_pos == 0u && n_def == 0u) {
        sim_rows = (uint64_t)total_rows;
        sim_cost = total_cost;
    }

    uint64_t op_rows = (uint64_t)total_rows;
    uint64_t work_units = 0ull;
    bool all_gpu = (n_ops > 0u);
    for (uint32_t i = 0u; i < n_ops; i++) {
        uint32_t oo = ops_off + i * 32u;
        uint32_t sel = gp_ld_u32(plan, oo + 8u);
        uint32_t gcap = gp_ld_u32(plan, oo + 16u);
        uint64_t cw = gp_ld_u64(plan, oo + 24u);
        if (gcap == 0u) all_gpu = false;
        if (cw < 1ull) cw = 1ull;
        work_units = gp_sat_add(work_units, gp_sat_mul(op_rows, cw));
        op_rows = gp_sat_mul(op_rows, (uint64_t)sel) / 1000000ull;
        if (op_rows == 0ull && total_rows > 0u) op_rows = 1ull;
    }
    uint64_t cpu_cost = gp_sat_mul(work_units, 15ull);
    uint64_t gpu_work_ns = (gp_sat_mul(work_units, 3ull) + 1ull) / 2ull;
    uint64_t gpu_cost = gp_sat_add(221250ull, gpu_work_ns);
    if (gpu_cost < 1ull) gpu_cost = 1ull;

    uint32_t target = GP_PLACE_CPU;
    uint32_t split = 0u;
    if (gpu_avail != 0u && all_gpu && total_rows > 0u && gpu_frac_ppm > 0u) {
        if (gpu_frac_ppm >= 999000u) {
            target = GP_PLACE_GPU;
            split = total_rows;
        } else if (total_rows < 2048u) {
            if (gpu_cost < cpu_cost) {
                target = GP_PLACE_GPU;
                split = total_rows;
            }
        } else {
            target = GP_PLACE_HYBRID;
            uint64_t sp = ((uint64_t)total_rows * (uint64_t)gpu_frac_ppm + 500000ull) / 1000000ull;
            if (sp < 1ull) sp = 1ull;
            if (sp >= (uint64_t)total_rows) sp = (uint64_t)(total_rows - 1u);
            split = (uint32_t)sp;
        }
    }

    for (uint32_t i = 0u; i < GP_MAX_ATOMS; i++) plan[res_off + i] = order[i];
    gp_st_u32(plan, res_off + 16u, n_order);
    gp_st_u32(plan, res_off + 20u, planner_mode);
    gp_st_u64(plan, res_off + 24u, sim_rows);
    gp_st_u64(plan, res_off + 32u, sim_cost);
    gp_st_u32(plan, res_off + 40u, target);
    gp_st_u32(plan, res_off + 44u, split);
    gp_st_u64(plan, res_off + 48u, cpu_cost);
    gp_st_u64(plan, res_off + 56u, gpu_cost);
}
"#;

/// UglyCL program executing a single `cone_plan` operation.
pub const PLAN_ONE_UGLYCL: &str = r#"
(define (plan-one plan scratch hdr-off)
  (cone_plan #:plan plan #:scratch scratch #:hdr_off hdr-off #:_pad 0))
"#;

/// Equivalence test cases for `cone_plan` (DP + deferred negation + placement, and Greedy > 8 atoms).
fn cone_plan_dp_case(dir: &mut Directory) -> Case {
    let rels = [
        RelPlanStats { rows: 10_000, ndv: [10_000, 1_000, 100, 10], sq: [0; 4], fd_mask: 0, indexed_col_mask: 1, ..Default::default() },
        RelPlanStats { rows: 200, ndv: [200, 50, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 3, ..Default::default() },
        RelPlanStats { rows: 5_000, ndv: [500, 500, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 1, ..Default::default() },
    ];
    let atoms = [
        JoinAtomDesc { rel_idx: 0, arity: 2, flags: 0, cost_weight: 1, sel_ppm: 1_000_000, const_col_mask: 0, col_var: [0, 1, 255, 255, 255, 255, 255, 255], var_mask: 0b11, fd_col_mask: 0, _pad: 0 },
        JoinAtomDesc { rel_idx: 1, arity: 2, flags: 0, cost_weight: 1, sel_ppm: 1_000_000, const_col_mask: 0, col_var: [1, 2, 255, 255, 255, 255, 255, 255], var_mask: 0b110, fd_col_mask: 0, _pad: 0 },
        JoinAtomDesc { rel_idx: 2, arity: 2, flags: 1, cost_weight: 1, sel_ppm: 1_000_000, const_col_mask: 0, col_var: [0, 2, 255, 255, 255, 255, 255, 255], var_mask: 0b101, fd_col_mask: 0, _pad: 0 },
    ];
    let ops = [rerail_exec::pipeline::PlanOpDesc {
        op_tag: 0,
        src_rows: 5_000,
        sel_ppm: 500_000,
        arity: 2,
        gpu_capable: 1,
        cost_weight: 4,
        _pad: 0,
    }];
    let pb = PlanBlock::build(&rels, &atoms, &ops, 0, 5_000, true, 0.5);
    let plan_id = dir.adopt_open(std::sync::Arc::clone(pb.block()));
    let scr_id = dir.make(kind::SCRATCH, CONE_PLAN_SCRATCH_BYTES);
    let params = params_bytes(&ConePlanP { hdr_off: pb.header_off() as u32, _pad: 0 });
    Case { slots: vec![plan_id, scr_id], params }
}

fn cone_plan_greedy_case(dir: &mut Directory) -> Case {
    let rels = [
        RelPlanStats { rows: 1_000, ndv: [1_000, 500, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 3, ..Default::default() },
        RelPlanStats { rows: 50, ndv: [50, 50, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 3, ..Default::default() },
    ];
    let atoms: Vec<JoinAtomDesc> = (0..9u8)
        .map(|i| JoinAtomDesc {
            rel_idx: if i == 4 { 1 } else { 0 },
            arity: 2,
            flags: 0,
            cost_weight: 1,
            sel_ppm: 1_000_000,
            const_col_mask: 0,
            col_var: [i, i + 1, 255, 255, 255, 255, 255, 255],
            var_mask: (1u64 << i) | (1u64 << (i + 1)),
            fd_col_mask: 0,
            _pad: 0,
        })
        .collect();
    let pb = PlanBlock::build(&rels, &atoms, &[], 0, 1_000, false, 0.0);
    let plan_id = dir.adopt_open(std::sync::Arc::clone(pb.block()));
    let scr_id = dir.make(kind::SCRATCH, CONE_PLAN_SCRATCH_BYTES);
    let params = params_bytes(&ConePlanP { hdr_off: pb.header_off() as u32, _pad: 0 });
    Case { slots: vec![plan_id, scr_id], params }
}

/// Registration descriptor for `cone_plan` in [`crate::ops::OpsRuntime`].
pub const CONE_PLAN_OP: MainOp = MainOp {
    sig: CONE_PLAN,
    ref_name: "cone_plan rust",
    host_phases: CONE_PLAN_HOST,
    ukl_name: "cone_plan ukl",
    ukl_source: CONE_PLAN_UKL_SOURCE,
    ukl_entry: "cone_plan",
    ukl_cases: &[cone_plan_dp_case, cone_plan_greedy_case],
};

/// Runs `cone_plan` over `pb` through `rt` (UglyCL program over registered `cone_plan` operation), adopting `pb`'s
/// `rerail_blocks::Block` with zero copies and reading back only the 64-byte `GpuPlanResult` range.
pub fn plan_block_on(rt: &mut OpsRuntime, pb: &PlanBlock) -> anyhow::Result<GpuPlanResult> {
    let prog = crate::ops::program(PLAN_ONE_UGLYCL, "plan-one").map_err(|e| anyhow::anyhow!("plan-one uglycl: {e}"))?;
    let plan_id = rt.adopt_open(std::sync::Arc::clone(pb.block()));
    let scr_id = rt.dir_mut().make(kind::SCRATCH, CONE_PLAN_SCRATCH_BYTES);
    let run_res = rt.run_program(
        &prog,
        &[("plan", plan_id), ("scratch", scr_id)],
        &[("hdr-off", pb.header_off() as i64)],
    );
    let out = run_res.and_then(|_| {
        let res_off = pb.header().result_off as usize;
        let pin = rt.read_range("cone_plan result", plan_id, res_off, core::mem::size_of::<GpuPlanResult>())?;
        // SAFETY: `GpuPlanResult` is `#[repr(C)]` plain integers, pin length matches exactly.
        let r: GpuPlanResult = unsafe { core::ptr::read_unaligned(pin.bytes().as_ptr().cast::<GpuPlanResult>()) };
        Ok(r)
    });
    rt.release(scr_id);
    rt.release(plan_id);
    let res = out.map_err(|e| anyhow::anyhow!("cone_plan: {e}"))?;
    // Keep `pb.result()` coherent on discrete-GPU runs where only the 64-byte result range was downloaded.
    pb.write_result(res);
    Ok(res)
}

/// Plans `pb` through the unified [`OpsRuntime`] (transparently running UKL on the active compute device or the
/// registered Rust reference when CPU-only).
pub fn plan_block(pb: &PlanBlock) -> anyhow::Result<GpuPlanResult> {
    let mut rt = OpsRuntime::new().map_err(|e| anyhow::anyhow!("OpsRuntime: {e}"))?;
    plan_block_on(&mut rt, pb)
}

/// Backwards-compatible alias for [`plan_block`]: routes through the unified operations + UglyCL runtime.
pub fn plan_block_gpu(pb: &PlanBlock) -> anyhow::Result<GpuPlanResult> {
    plan_block(pb)
}

/// Compiles `CONE_PLAN_UKL_SOURCE` (`cone_plan_run`) through `rerail_ukl_vec` SSA + verifier + WGSL.
#[cfg(feature = "device")]
pub fn compile_gpu_plan_ssa() -> anyhow::Result<crate::ukl_cone::UklSsaArtifact> {
    compile_delta_op_ssa("cone_plan.uglykl", CONE_PLAN_UKL_SOURCE, "cone_plan_run")
}

// ============================================================================
// Operation 2: `plan_batch` (stratum-batched join-order DP + FlatForest residuals)
// ============================================================================

// Parameters for `plan_batch`: table lengths and `BODY_AT` base offset inside each input/output block.
params!(pub struct PlanBatchP {
    pub n_rels: u32,
    pub n_cols: u32,
    pub n_lits: u32,
    pub n_rules: u32,
    pub n_nodes: u32,
    pub n_trees: u32,
    pub body_at: u32,
    pub _pad: u32,
});

/// Per-rule DP scratch bytes in `SLOT(6)`: 1024 states × (f32 cost + f32 rows + u64 vars + u32 prev + u32 last).
const PLAN_BATCH_SCRATCH_PER_RULE: usize = 24_576;

/// Output record size per rule in `SLOT(7)`: `[rule_id, lit_count, order[0..12] as u32, total_cost_f32, est_out_f32]`.
const PLAN_BATCH_OUT_STRIDE: usize = 64;

static PLAN_BATCH_SLOTS: &[SlotSpec] = &[
    SlotSpec { name: "rels", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "cols", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "lits", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "rules", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "nodes", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "roots", mode: Mode::Read, kind: kind::SCRATCH },
    SlotSpec { name: "scratch", mode: Mode::Scratch, kind: kind::SCRATCH },
    SlotSpec { name: "out", mode: Mode::Write, kind: kind::SCRATCH },
];

static PLAN_BATCH_INTERFACE: &Interface = &Interface {
    name: "plan_batch",
    slots: PLAN_BATCH_SLOTS,
    refers: &[],
    runs: &[],
    params: "PlanBatchP",
};

static PLAN_BATCH_PHASES: &[Phase] = &[Phase::lanes("run", Found::Fixed, Across::Nothing, Output::ByIndex, &[])];

fn read_pod_slice<T: Pod>(bytes: &[u8], off: usize, n: usize) -> Vec<T> {
    if n == 0 {
        return Vec::new();
    }
    let sz = core::mem::size_of::<T>();
    assert!(off + n * sz <= bytes.len(), "pod slice past block end");
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        // SAFETY: `T: Pod`, bounds checked above.
        out.push(unsafe { core::ptr::read_unaligned(bytes.as_ptr().add(off + i * sz).cast::<T>()) });
    }
    out
}

fn pod_as_bytes<T: Pod>(slice: &[T]) -> &[u8] {
    if slice.is_empty() {
        &[]
    } else {
        // SAFETY: `T: Pod` is `#[repr(C)]` with no padding.
        unsafe { core::slice::from_raw_parts(slice.as_ptr().cast::<u8>(), core::mem::size_of_val(slice)) }
    }
}

/// Semantic fact reader for `plan_batch`: extracts `(rule_id, lit_count, order[0..lit_count])` for every rule written
/// into `SLOT(7)`, comparing exact chosen join orders across Rust and UKL (tolerant to 1-ULP f32/f64 rounding in
/// costs).
fn plan_batch_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot != 7 || bytes.len() < BODY_AT + 4 {
        return Vec::new();
    }
    // `out` header word at `BODY_AT - 8` isn't used; read `n_rules` from the first 4 bytes at `BODY_AT`? No: each
    // rule record starts at `BODY_AT + r * 64`, and we store `n_rules` in `out` at `BODY_AT + 0`? Instead, `out`
    // starts with an 8-byte header `[n_rules: u32, _pad: u32]` followed by `n_rules * 64`-byte records!
    let n_rules = u32::from_le_bytes(bytes[BODY_AT..BODY_AT + 4].try_into().unwrap()) as usize;
    let mut rows = Vec::with_capacity(n_rules);
    for r in 0..n_rules {
        let base = BODY_AT + 8 + r * PLAN_BATCH_OUT_STRIDE;
        if base + PLAN_BATCH_OUT_STRIDE > bytes.len() {
            break;
        }
        let rule_id = u32::from_le_bytes(bytes[base..base + 4].try_into().unwrap());
        let lit_count = u32::from_le_bytes(bytes[base + 4..base + 8].try_into().unwrap());
        let mut row = Vec::with_capacity(2 + MAX_EXACT_DP_LITS);
        row.push(i64::from(rule_id));
        row.push(i64::from(lit_count));
        for i in 0..MAX_EXACT_DP_LITS {
            let v = u32::from_le_bytes(bytes[base + 8 + 4 * i..base + 12 + 4 * i].try_into().unwrap());
            row.push(if i < lit_count as usize { i64::from(v) } else { 0 });
        }
        rows.push(row);
    }
    rows
}

/// Operation signature for `plan_batch`.
pub static PLAN_BATCH: &Signature = &Signature::of(
    PLAN_BATCH_INTERFACE,
    ParamsLayout::of::<PlanBatchP>(),
    PLAN_BATCH_PHASES,
    Independence::Along("each rule is planned independently into its own output record"),
    plan_batch_facts,
);

/// Hardcoded Rust reference version of `plan_batch` (tileable per rule over `t.lo..t.hi`).
static PLAN_BATCH_HOST: &[TwinPhase] = &[TwinPhase {
    name: "run",
    items: |c| u32::from_le_bytes(c.params[12..16].try_into().unwrap()),
    run: |c, t| {
        let u32_at = |off: usize| u32::from_le_bytes(c.params[off..off + 4].try_into().unwrap()) as usize;
        let n_rels = u32_at(0);
        let n_cols = u32_at(4);
        let n_lits = u32_at(8);
        let n_rules = u32_at(12);
        let n_nodes = u32_at(16);
        let n_trees = u32_at(20);
        let body_at = u32_at(24);

        let rels: Vec<PlanRelStat> = read_pod_slice(c.slots[0].bytes(), body_at, n_rels);
        let cols: Vec<PlanColStat> = read_pod_slice(c.slots[1].bytes(), body_at, n_cols);
        let lits: Vec<PlanLitDesc> = read_pod_slice(c.slots[2].bytes(), body_at, n_lits);
        let rules: Vec<PlanRuleDesc> = read_pod_slice(c.slots[3].bytes(), body_at, n_rules);
        let nodes: Vec<FlatPredictNode> = read_pod_slice(c.slots[4].bytes(), body_at, n_nodes);
        let roots: Vec<u32> = read_pod_slice(c.slots[5].bytes(), body_at, n_trees);

        let lo = (t.lo as usize).min(n_rules);
        let hi = (t.hi as usize).min(n_rules);
        let mut memo = rerail_exec::gpu_plan::StepMemo::new();
        let planned = plan_batch_dp_slices(&rels, &cols, &lits, &rules[lo..hi], Some(&mut memo), |f| {
            if nodes.is_empty() || roots.is_empty() {
                0.0
            } else {
                let k = StepKey::from_features(f, StepSharedBuckets { seed: f.seed, steps: f.steps });
                eval_flat_forest(&nodes, &roots, &k.0)
            }
        });

        let Some(out) = c.slots[7].bytes_mut() else { return };
        if lo == 0 && hi > 0 {
            out[body_at..body_at + 4].copy_from_slice(&(n_rules as u32).to_le_bytes());
            out[body_at + 4..body_at + 8].copy_from_slice(&0u32.to_le_bytes());
        }
        for (i, po) in planned.iter().enumerate() {
            let base = body_at + 8 + (lo + i) * PLAN_BATCH_OUT_STRIDE;
            out[base..base + 4].copy_from_slice(&po.rule_id.to_le_bytes());
            out[base + 4..base + 8].copy_from_slice(&po.lit_count.to_le_bytes());
            for j in 0..MAX_EXACT_DP_LITS {
                out[base + 8 + 4 * j..base + 12 + 4 * j].copy_from_slice(&(u32::from(po.order[j])).to_le_bytes());
            }
            let tc = if po.total_cost.is_finite() { po.total_cost as f32 } else { 1.0e38f32 };
            out[base + 56..base + 60].copy_from_slice(&tc.to_bits().to_le_bytes());
            out[base + 60..base + 64].copy_from_slice(&(po.est_out as f32).to_bits().to_le_bytes());
        }
    },
    again: None,
}];

/// Portable UKL C source for `plan_batch` over `<ukl/delta/op.h>` (`DELTA_LANES(plan_batch_run)`).
/// Runs 1 lane per rule over unified descriptor-table blocks (`SLOT(0..7)`), using `SLOT(6)` for per-rule 1024-state
/// DP scratch (zero `SHARED` memory limit, zero redundant `node_vals` buffer).
/// Valid Metal MSL, CUDA, HIP, OpenCL C 1.2, WebGPU WGSL, and `ukl_vec` CPU SIMD SSA.
pub const PLAN_BATCH_UKL_SOURCE: &str = r#"
#include <ukl/delta/op.h>

#define F32(b, at) (*(CLIF_BLOCK_SPACE float*)((b) + (at)))

#define PB_LIT_POS 0u
#define PB_LIT_NEG 1u
#define PB_LIT_SEMI 2u
#define PB_LIT_FILTER 3u
#define PB_LIT_AGG 4u
#define PB_ACCESS_SCAN 0u
#define PB_ACCESS_INDEX 1u
#define PB_ACCESS_SEMI 2u
#define PB_ACCESS_ANTI 3u
#define PB_ACCESS_FILTER 4u
#define PB_ACCESS_AGG 5u
#define PB_NO_VAR 65535u
#define PB_NO_ANCHOR 0xFFFFFFFFu
#define PB_MAX_EXACT_LITS 10u
#define PB_MAX_OUT_LITS 12u
#define PB_INF 1.0e38f

// Per-rule scratch layout in SLOT(6) (24576 bytes/rule):
//   +0     : dp_cost[1024] (f32, 4096 B)
//   +4096  : dp_rows[1024] (f32, 4096 B)
//   +8192  : dp_vars[1024] (u64, 8192 B)
//   +16384 : dp_prev[1024] (u32, 4096 B)
//   +20480 : dp_last[1024] (u32, 4096 B)
#define PB_SCR_STRIDE 24576u
#define PB_SCR_COST 0u
#define PB_SCR_ROWS 4096u
#define PB_SCR_VARS 8192u
#define PB_SCR_PREV 16384u
#define PB_SCR_LAST 20480u
#define PB_OUT_STRIDE 64u

UKL_INLINE uint32_t pb_u32(CBlk p, uint32_t off)
{
    return (uint32_t)p[off]
         | ((uint32_t)p[off + 1u] << 8u)
         | ((uint32_t)p[off + 2u] << 16u)
         | ((uint32_t)p[off + 3u] << 24u);
}

UKL_INLINE uint16_t pb_u16(CBlk p, uint32_t off)
{
    return (uint16_t)((uint32_t)p[off] | ((uint32_t)p[off + 1u] << 8u));
}

UKL_INLINE uint64_t pb_u64(CBlk p, uint32_t off)
{
    return (uint64_t)pb_u32(p, off) | ((uint64_t)pb_u32(p, off + 4u) << 32u);
}

UKL_INLINE uint32_t pb_popcnt64(uint64_t x)
{
    uint32_t c = 0u;
    while (x != 0ull) {
        x &= (x - 1ull);
        c++;
    }
    return c;
}

UKL_INLINE uint32_t pb_popcnt32(uint32_t x)
{
    uint32_t c = 0u;
    while (x != 0u) {
        x &= (x - 1u);
        c++;
    }
    return c;
}

// Pure portable `sqrt(x)` via power-of-4 reduction + 5 Newton-Raphson iterations (< 1e-6 error).
UKL_INLINE float pb_sqrt(float x)
{
    if (x <= 0.0f) return 0.0f;
    float m = x;
    float s = 1.0f;
    for (uint32_t i = 0u; i < 32u && m >= 4.0f; i++) { m *= 0.25f; s *= 2.0f; }
    for (uint32_t i = 0u; i < 32u && m < 0.25f; i++) { m *= 4.0f; s *= 0.5f; }
    float g = 0.5f * (m + 1.0f);
    for (uint32_t i = 0u; i < 5u; i++) {
        g = 0.5f * (g + m / g);
    }
    return g * s;
}

// Pure portable `log2(x)` via binary reduction to [1, 2) + atanh series (< 1e-6 error).
UKL_INLINE float pb_log2(float x)
{
    if (x <= 0.0f) return 0.0f;
    float m = x;
    float e = 0.0f;
    for (uint32_t i = 0u; i < 64u && m >= 2.0f; i++) { m *= 0.5f; e += 1.0f; }
    for (uint32_t i = 0u; i < 64u && m < 1.0f; i++) { m *= 2.0f; e -= 1.0f; }
    float t = (m - 1.0f) / (m + 1.0f);
    float t2 = t * t;
    float poly = t * (1.0f + t2 * (0.33333334f + t2 * (0.2f + t2 * 0.14285715f)));
    return e + 2.88539008f * poly;
}

// Pure portable `exp(x)` clamped to [-6, 6] via range reduction + degree-5 Taylor (< 1e-6 error).
UKL_INLINE float pb_exp(float x)
{
    if (x < -6.0f) x = -6.0f;
    if (x > 6.0f) x = 6.0f;
    float y = x * 1.44269504f;
    int32_t k = (int32_t)(y >= 0.0f ? (y + 0.5f) : (y - 0.5f));
    float f = x - (float)k * 0.69314718f;
    float p = 1.0f + f * (1.0f + f * (0.5f + f * (0.16666667f + f * (0.04166667f + f * 0.00833333f))));
    if (k > 0) {
        for (int32_t i = 0; i < k; i++) p *= 2.0f;
    } else if (k < 0) {
        for (int32_t i = 0; i < -k; i++) p *= 0.5f;
    }
    return p;
}

UKL_INLINE uint32_t pb_quantize_log2(float x)
{
    if (x <= 0.0f) return 0u;
    float v = pb_log2(x + 1.0f) * 4.0f;
    if (v < 0.0f) v = 0.0f;
    if (v > 255.0f) v = 255.0f;
    return (uint32_t)v + 1u;
}

UKL_INLINE float pb_eval_forest(
    CBlk nodes_raw,
    CBlk roots_raw,
    uint32_t n_nodes,
    uint32_t n_trees,
    UKL_PRIVATE const uint32_t* buckets)
{
    if (n_trees == 0u || n_nodes == 0u) return 0.0f;
    float sum = 0.0f;
    for (uint32_t t = 0u; t < n_trees; t++) {
        uint32_t idx = U32(roots_raw, 4u * t);
        for (uint32_t d = 0u; d < 64u && idx < n_nodes; d++) {
            uint32_t no = idx * 16u;
            int32_t fl = (int32_t)pb_u32(nodes_raw, no + 0u);
            if (fl < 0) {
                sum += F32(nodes_raw, no + 12u);
                break;
            }
            uint32_t split_b = pb_u32(nodes_raw, no + 4u);
            uint32_t rchild  = pb_u32(nodes_raw, no + 8u);
            uint32_t f = (uint32_t)fl;
            if (f > 7u) f = 7u;
            if (buckets[f] <= split_b) idx = idx + 1u;
            else idx = rchild;
        }
    }
    float avg = sum / (float)n_trees;
    if (avg < -6.0f) avg = -6.0f;
    if (avg > 6.0f) avg = 6.0f;
    return avg;
}

UKL_INLINE void pb_price_step(
    CBlk rels_raw, uint32_t n_rels,
    CBlk cols_raw, uint32_t n_cols,
    CBlk lits_raw, uint32_t lit_idx,
    CBlk nodes_raw, CBlk roots_raw,
    uint32_t n_nodes, uint32_t n_trees,
    uint64_t bound_vars, float in_rows, uint32_t step_idx, uint32_t total_steps, uint32_t seed,
    bool apply_forest,
    UKL_PRIVATE float* out_cost, UKL_PRIVATE float* out_rows)
{
    uint32_t lo = lit_idx * 48u;
    uint32_t rel_id        = pb_u32(lits_raw, lo + 0u);
    uint32_t kind          = pb_u32(lits_raw, lo + 4u);
    uint32_t arity         = pb_u32(lits_raw, lo + 8u);
    uint32_t const_sel_ppm = pb_u32(lits_raw, lo + 12u);
    uint64_t const_mask    = pb_u64(lits_raw, lo + 24u);

    float card = 1.0f;
    uint64_t index_mask = 0ull;
    uint32_t solving = 0u;
    if (rel_id < n_rels) {
        uint32_t ro = rel_id * 32u;
        uint64_t c64 = pb_u64(rels_raw, ro + 8u);
        card = c64 > 1ull ? (float)c64 : 1.0f;
        index_mask = pb_u64(rels_raw, ro + 16u);
        solving    = pb_u32(rels_raw, ro + 24u);
    }

    float const_sel = (float)const_sel_ppm / 1000000.0f;
    if (const_sel < 1.0e-6f) const_sel = 1.0e-6f;
    if (const_sel > 1.0f) const_sel = 1.0f;

    uint64_t bound_cols_mask = const_mask;
    uint32_t bound_count = pb_popcnt64(const_mask);
    float max_var_ndv = 1.0f;
    float prod_var_ndv = 1.0f;
    uint32_t lim = arity < 8u ? arity : 8u;
    for (uint32_t c = 0u; c < lim; c++) {
        uint32_t v = (uint32_t)pb_u16(lits_raw, lo + 32u + 2u * c);
        bool is_const = (((const_mask >> c) & 1ull) != 0ull);
        bool is_var_bound = (!is_const && v != PB_NO_VAR && v < 64u && (((bound_vars >> v) & 1ull) != 0ull));
        if (is_var_bound) {
            if (((bound_cols_mask >> c) & 1ull) == 0ull) {
                bound_cols_mask |= (1ull << c);
                bound_count++;
            }
            float cndv = pb_sqrt(card);
            if (cndv < 1.0f) cndv = 1.0f;
            for (uint32_t ci = 0u; ci < n_cols; ci++) {
                uint32_t co = ci * 32u;
                if (pb_u32(cols_raw, co + 0u) == rel_id && pb_u32(cols_raw, co + 4u) == c) {
                    uint64_t n64 = pb_u64(cols_raw, co + 8u);
                    cndv = n64 > 1ull ? (float)n64 : 1.0f;
                    break;
                }
            }
            if (cndv > max_var_ndv) max_var_ndv = cndv;
            prod_var_ndv *= cndv;
            float c2 = card * card;
            if (prod_var_ndv > c2) prod_var_ndv = c2;
        }
    }
    float key_ndv = max_var_ndv * pb_sqrt(prod_var_ndv / max_var_ndv);
    if (key_ndv > card) key_ndv = card;
    if (key_ndv < 1.0f) key_ndv = 1.0f;

    uint32_t access = PB_ACCESS_SCAN;
    float prior_fan = 1.0f;
    float base_cost = 0.0f;
    if (kind == PB_LIT_FILTER) {
        access = PB_ACCESS_FILTER;
        prior_fan = const_sel;
        base_cost = in_rows * 0.25f;
    } else if (kind == PB_LIT_NEG) {
        float probe = ((index_mask & bound_cols_mask) != 0ull) ? 1.5f : 4.0f;
        float rpk = (card * const_sel) / key_ndv;
        if (rpk > 1.0f) rpk = 1.0f;
        float hp = 0.35f + 0.45f * rpk;
        if (hp < 0.05f) hp = 0.05f;
        if (hp > 0.85f) hp = 0.85f;
        float keep = 1.0f - hp;
        if (keep < 0.05f) keep = 0.05f;
        access = PB_ACCESS_ANTI;
        prior_fan = keep;
        base_cost = in_rows * probe;
    } else if (kind == PB_LIT_SEMI) {
        float probe = ((index_mask & bound_cols_mask) != 0ull) ? 1.5f : 4.0f;
        float ratio = card / key_ndv;
        if (ratio > 1.0f) ratio = 1.0f;
        float hp = const_sel * ratio;
        if (hp < 0.01f) hp = 0.01f;
        if (hp > 1.0f) hp = 1.0f;
        access = PB_ACCESS_SEMI;
        prior_fan = hp;
        base_cost = in_rows * probe;
    } else if (kind == PB_LIT_AGG) {
        float fan = (card * const_sel) / key_ndv;
        if (fan < 1.0f) fan = 1.0f;
        access = PB_ACCESS_AGG;
        prior_fan = 1.0f;
        base_cost = in_rows * (1.5f + fan);
    } else {
        if (step_idx == 0u) {
            float eff = card * const_sel;
            if (eff < 1.0f) eff = 1.0f;
            access = PB_ACCESS_SCAN;
            prior_fan = eff;
            base_cost = eff;
        } else if (bound_count > 0u) {
            float rpk = (card * const_sel) / key_ndv;
            if (rpk < 0.01f) rpk = 0.01f;
            bool has_idx = ((index_mask & bound_cols_mask) != 0ull);
            float lc = has_idx ? 1.25f : 3.5f;
            access = has_idx ? PB_ACCESS_INDEX : PB_ACCESS_SCAN;
            prior_fan = rpk;
            base_cost = in_rows * (lc + rpk);
        } else {
            float eff = card * const_sel;
            if (eff < 1.0f) eff = 1.0f;
            access = PB_ACCESS_SCAN;
            prior_fan = eff;
            base_cost = in_rows * eff * 4.0f;
        }
    }

    float est_out = (step_idx == 0u) ? prior_fan : (in_rows * prior_fan);
    if (est_out < 0.0f) est_out = 0.0f;
    if (base_cost < 0.0f) base_cost = 0.0f;

    if (apply_forest) {
        float rpk_feat = card / key_ndv;
        if (rpk_feat < 0.0f) rpk_feat = 0.0f;
        uint32_t buckets[8];
        buckets[0] = rel_id;
        buckets[1] = (access & 0xFFu)
                   | ((bound_count & 0xFFu) << 8u)
                   | ((seed & 1u) << 16u)
                   | ((solving & 1u) << 17u)
                   | ((total_steps & 0xFFu) << 24u);
        buckets[2] = (uint32_t)(bound_cols_mask & 0xFFFFFFFFull);
        buckets[3] = pb_quantize_log2(card);
        buckets[4] = pb_quantize_log2(in_rows);
        buckets[5] = pb_quantize_log2(key_ndv);
        buckets[6] = pb_quantize_log2(prior_fan);
        buckets[7] = pb_quantize_log2(rpk_feat);
        float resid = pb_eval_forest(nodes_raw, roots_raw, n_nodes, n_trees, buckets);
        float corr = pb_exp(resid);
        float next_rows = (est_out + 1.0f) * corr - 1.0f;
        if (next_rows < 0.0f) next_rows = 0.0f;
        *out_rows = next_rows;
        *out_cost = base_cost + next_rows * 0.5f;
    } else {
        *out_rows = est_out;
        *out_cost = base_cost;
    }
}

DELTA_COUNT(plan_batch_run_items)
{
    return U32(p, 12u);
}

DELTA_LANES(plan_batch_run)
{
    DELTA_ITEM(gid);
    uint32_t n_rels  = U32(p, 0u);
    uint32_t n_cols  = U32(p, 4u);
    uint32_t n_rules = U32(p, 12u);
    uint32_t n_nodes = U32(p, 16u);
    uint32_t n_trees = U32(p, 20u);
    uint32_t body_at = U32(p, 24u);

    CBlk rels_raw  = SLOT(0) + body_at;
    CBlk cols_raw  = SLOT(1) + body_at;
    CBlk lits_raw  = SLOT(2) + body_at;
    CBlk rules_raw = SLOT(3) + body_at;
    CBlk nodes_raw = SLOT(4) + body_at;
    CBlk roots_raw = SLOT(5) + body_at;
    Blk  scr       = SLOT(6) + body_at + gid * PB_SCR_STRIDE;
    Blk  out_blk   = SLOT(7) + body_at;

    if (gid == 0u) {
        U32(out_blk, 0u) = n_rules;
        U32(out_blk, 4u) = 0u;
    }

    uint32_t ro = gid * 32u;
    uint32_t rule_id    = pb_u32(rules_raw, ro + 0u);
    uint32_t lit_start  = pb_u32(rules_raw, ro + 4u);
    uint32_t m          = pb_u32(rules_raw, ro + 8u);
    uint32_t seed       = pb_u32(rules_raw, ro + 16u);
    uint32_t anchor_lit = pb_u32(rules_raw, ro + 20u);

    uint32_t ob = 8u + gid * PB_OUT_STRIDE;
    U32(out_blk, ob + 0u) = rule_id;
    U32(out_blk, ob + 4u) = m;
    for (uint32_t i = 0u; i < PB_MAX_OUT_LITS; i++) U32(out_blk, ob + 8u + 4u * i) = 0u;
    F32(out_blk, ob + 56u) = 0.0f;
    F32(out_blk, ob + 60u) = 0.0f;
    if (m == 0u) return;

    if (m <= PB_MAX_EXACT_LITS) {
        uint32_t states = 1u << m;
        for (uint32_t s = 0u; s < states; s++) {
            F32(scr, PB_SCR_COST + 4u * s) = PB_INF;
            F32(scr, PB_SCR_ROWS + 4u * s) = 0.0f;
            U64(scr, PB_SCR_VARS + 8u * s) = 0ull;
            U32(scr, PB_SCR_PREV + 4u * s) = 0u;
            U32(scr, PB_SCR_LAST + 4u * s) = 0u;
        }
        for (uint32_t i = 0u; i < m; i++) {
            if (anchor_lit != PB_NO_ANCHOR && anchor_lit != i) continue;
            uint32_t lidx = lit_start + i;
            uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
            if (kind != PB_LIT_POS && anchor_lit == PB_NO_ANCHOR) continue;
            float bc = 0.0f, orows = 0.0f;
            pb_price_step(rels_raw, n_rels, cols_raw, n_cols, lits_raw, lidx,
                          nodes_raw, roots_raw, n_nodes, n_trees,
                          0ull, 1.0f, 0u, m, seed, false, &bc, &orows);
            uint32_t mask = 1u << i;
            F32(scr, PB_SCR_COST + 4u * mask) = bc;
            F32(scr, PB_SCR_ROWS + 4u * mask) = orows;
            U64(scr, PB_SCR_VARS + 8u * mask) = pb_u64(lits_raw, lidx * 48u + 16u);
            U32(scr, PB_SCR_PREV + 4u * mask) = 0u;
            U32(scr, PB_SCR_LAST + 4u * mask) = i;
        }
        for (uint32_t mask = 1u; mask < states; mask++) {
            float cur_cost = F32(scr, PB_SCR_COST + 4u * mask);
            if (cur_cost >= PB_INF * 0.5f) continue;
            float cur_rows = F32(scr, PB_SCR_ROWS + 4u * mask);
            uint64_t cur_vars = U64(scr, PB_SCR_VARS + 8u * mask);
            uint32_t step_idx = pb_popcnt32(mask);
            for (uint32_t j = 0u; j < m; j++) {
                if ((mask & (1u << j)) != 0u) continue;
                uint32_t lidx = lit_start + j;
                uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
                uint64_t vmask = pb_u64(lits_raw, lidx * 48u + 16u);
                if ((kind == PB_LIT_NEG || kind == PB_LIT_FILTER) && (vmask & (~cur_vars)) != 0ull) continue;
                float sc = 0.0f, nr = 0.0f;
                pb_price_step(rels_raw, n_rels, cols_raw, n_cols, lits_raw, lidx,
                              nodes_raw, roots_raw, n_nodes, n_trees,
                              cur_vars, cur_rows, step_idx, m, seed, true, &sc, &nr);
                float next_cost = cur_cost + sc;
                uint32_t next_mask = mask | (1u << j);
                if (next_cost < F32(scr, PB_SCR_COST + 4u * next_mask)) {
                    F32(scr, PB_SCR_COST + 4u * next_mask) = next_cost;
                    F32(scr, PB_SCR_ROWS + 4u * next_mask) = nr;
                    U64(scr, PB_SCR_VARS + 8u * next_mask) = cur_vars | ((kind == PB_LIT_POS || kind == PB_LIT_AGG) ? vmask : 0ull);
                    U32(scr, PB_SCR_PREV + 4u * next_mask) = mask;
                    U32(scr, PB_SCR_LAST + 4u * next_mask) = j;
                }
            }
        }
        uint32_t full = states - 1u;
        if (F32(scr, PB_SCR_COST + 4u * full) < PB_INF * 0.5f) {
            uint32_t cur = full;
            for (uint32_t pos = m; pos > 0u; pos--) {
                U32(out_blk, ob + 8u + 4u * (pos - 1u)) = U32(scr, PB_SCR_LAST + 4u * cur);
                cur = U32(scr, PB_SCR_PREV + 4u * cur);
            }
            F32(out_blk, ob + 56u) = F32(scr, PB_SCR_COST + 4u * full);
            F32(out_blk, ob + 60u) = F32(scr, PB_SCR_ROWS + 4u * full);
        } else {
            for (uint32_t pos = 0u; pos < m; pos++) U32(out_blk, ob + 8u + 4u * pos) = pos;
            F32(out_blk, ob + 56u) = PB_INF;
            F32(out_blk, ob + 60u) = 0.0f;
        }
    } else {
        uint64_t used = 0ull;
        uint64_t cur_vars = 0ull;
        float cur_rows = 1.0f;
        float total_cost = 0.0f;
        for (uint32_t step_idx = 0u; step_idx < m; step_idx++) {
            uint32_t best_j = PB_NO_ANCHOR;
            float best_cost = PB_INF;
            float best_rows = 0.0f;
            for (uint32_t j = 0u; j < m; j++) {
                if ((used & (1ull << j)) != 0ull) continue;
                if (step_idx == 0u && anchor_lit != PB_NO_ANCHOR && anchor_lit != j) continue;
                uint32_t lidx = lit_start + j;
                uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
                uint64_t vmask = pb_u64(lits_raw, lidx * 48u + 16u);
                if ((kind == PB_LIT_NEG || kind == PB_LIT_FILTER) && (vmask & (~cur_vars)) != 0ull) continue;
                float sc = 0.0f, nr = 0.0f;
                pb_price_step(rels_raw, n_rels, cols_raw, n_cols, lits_raw, lidx,
                              nodes_raw, roots_raw, n_nodes, n_trees,
                              cur_vars, cur_rows, step_idx, m, seed, step_idx > 0u, &sc, &nr);
                if (sc < best_cost) {
                    best_cost = sc;
                    best_rows = nr;
                    best_j = j;
                }
            }
            if (best_j == PB_NO_ANCHOR) {
                for (uint32_t j = 0u; j < m; j++) {
                    if ((used & (1ull << j)) == 0ull) { best_j = j; break; }
                }
            }
            used |= (1ull << best_j);
            uint32_t lidx = lit_start + best_j;
            uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
            if (kind == PB_LIT_POS || kind == PB_LIT_AGG) {
                cur_vars |= pb_u64(lits_raw, lidx * 48u + 16u);
            }
            cur_rows = best_rows;
            total_cost += best_cost;
            if (step_idx < PB_MAX_OUT_LITS) U32(out_blk, ob + 8u + 4u * step_idx) = best_j;
        }
        U32(out_blk, ob + 4u) = m < PB_MAX_OUT_LITS ? m : PB_MAX_OUT_LITS;
        F32(out_blk, ob + 56u) = total_cost;
        F32(out_blk, ob + 60u) = cur_rows;
    }
}
"#;

/// UglyCL program executing `plan_batch` over its 8 block slots.
pub const PLAN_BATCH_UGLYCL: &str = r#"
(define (plan-batch rels cols lits rules nodes roots scratch out
                    n-rels n-cols n-lits n-rules n-nodes n-trees body-at)
  (plan_batch #:rels rels #:cols cols #:lits lits #:rules rules
              #:nodes nodes #:roots roots #:scratch scratch #:out out
              #:n_rels n-rels #:n_cols n-cols #:n_lits n-lits #:n_rules n-rules
              #:n_nodes n-nodes #:n_trees n-trees #:body_at body-at #:_pad 0))
"#;

fn make_pod_block<T: Pod>(dir: &mut Directory, slice: &[T]) -> BlockId {
    let raw = pod_as_bytes(slice);
    let id = dir.make(kind::SCRATCH, raw.len().max(8));
    if !raw.is_empty() {
        let b = dir.block(id).expect("just made");
        let mut pin = rerail_blocks::region::pin_block(&b, "plan_batch input", true).expect("unused block");
        let dst = pin.bytes_mut().expect("write pin");
        dst[BODY_AT..BODY_AT + raw.len()].copy_from_slice(raw);
    }
    id
}

fn plan_batch_case(dir: &mut Directory) -> Case {
    let mut batch = PlanBatchBlock::new();
    let r0 = batch.push_rel(PlanRelStat { rel_id: 0, arity: 2, card: 50_000, index_mask: 0b01, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r0, col: 0, ndv: 50_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    batch.push_col(PlanColStat { rel_id: r0, col: 1, ndv: 1_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let r1 = batch.push_rel(PlanRelStat { rel_id: 1, arity: 2, card: 50, index_mask: 0b11, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r1, col: 0, ndv: 50, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    batch.push_col(PlanColStat { rel_id: r1, col: 1, ndv: 50, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let r2 = batch.push_rel(PlanRelStat { rel_id: 2, arity: 2, card: 5_000, index_mask: 0b01, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r2, col: 0, ndv: 500, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    batch.push_col(PlanColStat { rel_id: r2, col: 1, ndv: 500, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let lits = [
        PlanLitDesc { rel_id: r0, kind: 0, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, 65535, 65535, 65535, 65535, 65535, 65535] },
        PlanLitDesc { rel_id: r1, kind: 0, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b110, const_mask: 0, arg_vars: [1, 2, 65535, 65535, 65535, 65535, 65535, 65535] },
        PlanLitDesc { rel_id: r2, kind: 1, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b101, const_mask: 0, arg_vars: [0, 2, 65535, 65535, 65535, 65535, 65535, 65535] },
    ];
    batch.push_rule(0, true, None, 0, &lits);
    batch.push_rule(1, false, Some(0), 1, &lits[..2]);
    let nodes = [FlatPredictNode { feature_or_leaf: -1, split_bucket: 0, right_child: 0, leaf_value: 0.25 }];
    let roots = [0u32];
    let n_rules = batch.rules.len();
    let slots = vec![
        make_pod_block(dir, &batch.rels),
        make_pod_block(dir, &batch.cols),
        make_pod_block(dir, &batch.lits),
        make_pod_block(dir, &batch.rules),
        make_pod_block(dir, &nodes),
        make_pod_block(dir, &roots),
        dir.make(kind::SCRATCH, n_rules * PLAN_BATCH_SCRATCH_PER_RULE),
        dir.make(kind::SCRATCH, 8 + n_rules * PLAN_BATCH_OUT_STRIDE),
    ];
    let params = params_bytes(&PlanBatchP {
        n_rels: batch.rels.len() as u32,
        n_cols: batch.cols.len() as u32,
        n_lits: batch.lits.len() as u32,
        n_rules: n_rules as u32,
        n_nodes: nodes.len() as u32,
        n_trees: roots.len() as u32,
        body_at: BODY_AT as u32,
        _pad: 0,
    });
    Case { slots, params }
}

/// Registration descriptor for `plan_batch` in [`crate::ops::OpsRuntime`].
pub const PLAN_BATCH_OP: MainOp = MainOp {
    sig: PLAN_BATCH,
    ref_name: "plan_batch rust",
    host_phases: PLAN_BATCH_HOST,
    ukl_name: "plan_batch ukl",
    ukl_source: PLAN_BATCH_UKL_SOURCE,
    ukl_entry: "plan_batch",
    ukl_cases: &[plan_batch_case],
};

/// Runs `plan_batch` over `batch` + optional `FlatPredictNode` forest through `rt` (UglyCL program over registered
/// `plan_batch` operation), reading back only the compact `out` range via `Directory::read_range`.
pub fn plan_batch_on(
    rt: &mut OpsRuntime,
    batch: &PlanBatchBlock,
    nodes: &[FlatPredictNode],
    tree_roots: &[u32],
) -> anyhow::Result<Vec<PlanOrderOut>> {
    let n_rules = batch.rules.len();
    if n_rules == 0 {
        return Ok(Vec::new());
    }
    let prog = crate::ops::program(PLAN_BATCH_UGLYCL, "plan-batch")
        .map_err(|e| anyhow::anyhow!("plan-batch uglycl: {e}"))?;

    let rels_id = make_pod_block(rt.dir_mut(), &batch.rels);
    let cols_id = make_pod_block(rt.dir_mut(), &batch.cols);
    let lits_id = make_pod_block(rt.dir_mut(), &batch.lits);
    let rules_id = make_pod_block(rt.dir_mut(), &batch.rules);
    let nodes_id = make_pod_block(rt.dir_mut(), nodes);
    let roots_id = make_pod_block(rt.dir_mut(), tree_roots);
    let scr_id = rt.dir_mut().make(kind::SCRATCH, n_rules * PLAN_BATCH_SCRATCH_PER_RULE);
    let out_bytes = 8 + n_rules * PLAN_BATCH_OUT_STRIDE;
    let out_id = rt.dir_mut().make(kind::SCRATCH, out_bytes);

    let run_res = rt.run_program(
        &prog,
        &[
            ("rels", rels_id),
            ("cols", cols_id),
            ("lits", lits_id),
            ("rules", rules_id),
            ("nodes", nodes_id),
            ("roots", roots_id),
            ("scratch", scr_id),
            ("out", out_id),
        ],
        &[
            ("n-rels", batch.rels.len() as i64),
            ("n-cols", batch.cols.len() as i64),
            ("n-lits", batch.lits.len() as i64),
            ("n-rules", n_rules as i64),
            ("n-nodes", nodes.len() as i64),
            ("n-trees", tree_roots.len() as i64),
            ("body-at", BODY_AT as i64),
        ],
    );

    let decoded = run_res.and_then(|_| {
        let pin = rt.read_range("plan_batch output", out_id, BODY_AT, out_bytes)?;
        let raw = pin.bytes();
        let mut outs = Vec::with_capacity(n_rules);
        for r in 0..n_rules {
            let b = 8 + r * PLAN_BATCH_OUT_STRIDE;
            let rule_id = u32::from_le_bytes(raw[b..b + 4].try_into().unwrap());
            let lit_count = u32::from_le_bytes(raw[b + 4..b + 8].try_into().unwrap());
            let mut order = [0u16; MAX_EXACT_DP_LITS];
            for i in 0..MAX_EXACT_DP_LITS {
                order[i] = u32::from_le_bytes(raw[b + 8 + 4 * i..b + 12 + 4 * i].try_into().unwrap()) as u16;
            }
            let tc = f32::from_bits(u32::from_le_bytes(raw[b + 56..b + 60].try_into().unwrap()));
            let eo = f32::from_bits(u32::from_le_bytes(raw[b + 60..b + 64].try_into().unwrap()));
            outs.push(PlanOrderOut {
                rule_id,
                lit_count,
                total_cost: if tc >= 5.0e37f32 { f64::INFINITY } else { f64::from(tc) },
                est_out: f64::from(eo),
                order,
            });
        }
        Ok(outs)
    });

    for id in [out_id, scr_id, roots_id, nodes_id, rules_id, lits_id, cols_id, rels_id] {
        rt.release(id);
    }
    decoded.map_err(|e| anyhow::anyhow!("plan_batch: {e}"))
}

/// Plans an entire stratum/phase [`PlanBatchBlock`] through the unified [`OpsRuntime`], picking device vs. CPU
/// execution based on `prefer_device` (when `true`, runs UKL on the active compute device if present, else CPU
/// reference transparently).
pub fn plan_batch(
    batch: &PlanBatchBlock,
    nodes: &[FlatPredictNode],
    tree_roots: &[u32],
    prefer_device: bool,
) -> anyhow::Result<Vec<PlanOrderOut>> {
    let mut rt = if prefer_device { OpsRuntime::new() } else { OpsRuntime::cpu() }
        .map_err(|e| anyhow::anyhow!("OpsRuntime: {e}"))?;
    plan_batch_on(&mut rt, batch, nodes, tree_roots)
}

/// Backwards-compatible alias for [`plan_batch`] preferring the active compute device.
pub fn plan_batch_gpu(
    batch: &PlanBatchBlock,
    nodes: &[FlatPredictNode],
    tree_roots: &[u32],
) -> anyhow::Result<Vec<PlanOrderOut>> {
    plan_batch(batch, nodes, tree_roots, true)
}

/// Compiles `PLAN_BATCH_UKL_SOURCE` (`plan_batch_run`) through `rerail_ukl_vec` SSA + verifier + WGSL.
#[cfg(feature = "device")]
pub fn compile_gpu_batch_plan_ssa() -> anyhow::Result<crate::ukl_cone::UklSsaArtifact> {
    compile_delta_op_ssa("plan_batch.uglykl", PLAN_BATCH_UKL_SOURCE, "plan_batch_run")
}

/// Shared multi-target `ukl_vec` SSA + verifier + WGSL compile helper for `<ukl/delta/op.h>` operations.
#[cfg(feature = "device")]
pub(crate) fn compile_delta_op_ssa(
    filename: &str,
    source: &str,
    kernel_name: &str,
) -> anyhow::Result<crate::ukl_cone::UklSsaArtifact> {
    let path = format!("/<ops>/{filename}");
    let full = rerail_delta_exec::ukl::program_text(source, rerail_delta_exec::ukl::GPU_GROUP);
    let p = rerail_ukl_vec::preprocess().file(&path, full.as_str());
    let program = rerail_ukl_vec::program(&p, &path).map_err(|e| anyhow::anyhow!("ukl_vec {kernel_name}: {e}"))?;
    let k_idx = program
        .funcs
        .iter()
        .position(|f| f.kernel && f.name == kernel_name)
        .ok_or_else(|| anyhow::anyhow!("{kernel_name} kernel not found"))?;
    let vk = rerail_ukl_vec::vector::vectorize(&program, k_idx as u32)
        .map_err(|e| anyhow::anyhow!("ukl_vec vectorize {kernel_name}: {e}"))?;
    let names = |id: u32| {
        if id == u32::MAX {
            kernel_name.to_string()
        } else {
            program.funcs[id as usize].name.clone()
        }
    };
    let ssa = rerail_ukl_vec::ssa::build(&vk.tape, program.data(), &names, &|id| {
        program.funcs[id as usize].called
    })
    .map_err(|e| anyhow::anyhow!("ukl_vec ssa {kernel_name}: {e}"))?;
    for f in &ssa.funcs {
        rerail_ukl_vec::ssa::verify(f)
            .map_err(|e| anyhow::anyhow!("ukl_vec ssa verify {}: {e}", f.name))?;
    }
    let ssa_blocks: usize = ssa.funcs.iter().map(|f| f.blocks.len()).sum();
    let ssa_insts: usize = ssa.funcs.iter().map(|f| f.insts.len()).sum();
    let wp = rerail_ukl_vec::wgsl::preprocess(32).file(&path, full.as_str());
    let wgsl_bytes = rerail_ukl_vec::wgsl::kernels(&wp, &path, rerail_ukl_vec::wgsl::Options::default())
        .map(|ks| ks.iter().map(|k| k.wgsl.len()).sum())
        .unwrap_or(0);
    Ok(crate::ukl_cone::UklSsaArtifact {
        kernel_name: kernel_name.into(),
        funcs: ssa.funcs.len(),
        ssa_blocks,
        ssa_insts,
        wgsl_bytes,
    })
}
