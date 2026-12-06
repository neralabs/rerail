//! GPU-native planning kernel (`cone_plan_ukl`) operating directly over shared `rerail_blocks` `PlanBlock` memory
//! (`Block::device_buffer`), aligned with `abstraction-design` P1–P9 (`ukl/delta/price.h`, `chains.uglykl`).
//!
//! Runs join-order search (exact bitmask DP over up to 8 positive atoms + greedy fallback + eager deferred
//! neg/semi/agg interleaving + `$node -> $doc` FD selectivity + `SkReading` skew/NDV pricing + PostHog disconnected
//! cross-product penalties) AND CPU/GPU/Hybrid placement directly on Metal GPU / CUDA / OpenCL / `ukl_vec` CPU SIMD,
//! writing `GpuPlanResult` in-place into the shared `PlanBlock` with zero host round-trips!

use rerail_exec::gpu_plan::{
    FlatPredictNode, GpuPlanResult, MAX_EXACT_DP_LITS, PlanBatchBlock, PlanBlock, PlanOrderOut,
};

/// Portable UKL C source for the shared-block GPU join-order & placement planner (`cone_plan_ukl`).
/// Valid OpenCL C 1.2, Metal MSL, CUDA, WebGPU WGSL, and `ukl_vec` SSA!
pub const CONE_PLAN_UKL_SOURCE: &str = r#"
#include <ukl/backend.h>

typedef struct ConePlanArgs {
    uint32_t hdr_off;
    uint32_t _pad;
} ConePlanArgs;
UKL_REFLECT_STRUCT(ConePlanArgs, hdr_off, _pad)

#define GP_MAX_ATOMS 16u
#define GP_DP_MAX 8u
#define GP_DP_STATES 256u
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

UKL_INLINE uint32_t gp_ld_u32(UKL_GLOBAL uint8_t* blk, uint32_t off)
{
    return (uint32_t)blk[off]
         | ((uint32_t)blk[off + 1u] << 8u)
         | ((uint32_t)blk[off + 2u] << 16u)
         | ((uint32_t)blk[off + 3u] << 24u);
}

UKL_INLINE uint64_t gp_ld_u64(UKL_GLOBAL uint8_t* blk, uint32_t off)
{
    return (uint64_t)gp_ld_u32(blk, off) | ((uint64_t)gp_ld_u32(blk, off + 4u) << 32u);
}

UKL_INLINE void gp_st_u32(UKL_GLOBAL uint8_t* blk, uint32_t off, uint32_t v)
{
    blk[off]      = (uint8_t)(v & 0xFFu);
    blk[off + 1u] = (uint8_t)((v >> 8u) & 0xFFu);
    blk[off + 2u] = (uint8_t)((v >> 16u) & 0xFFu);
    blk[off + 3u] = (uint8_t)((v >> 24u) & 0xFFu);
}

UKL_INLINE void gp_st_u64(UKL_GLOBAL uint8_t* blk, uint32_t off, uint64_t v)
{
    gp_st_u32(blk, off, (uint32_t)(v & 0xFFFFFFFFull));
    gp_st_u32(blk, off + 4u, (uint32_t)(v >> 32u));
}

// Bit-exact mirror of `rerail_exec::gpu_plan::price_atom_step`.
UKL_INLINE void gp_price_atom(
    UKL_GLOBAL uint8_t* blk, uint32_t rels_off, uint32_t n_rels, uint32_t atom_off,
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

UKL_DEFINE_KERNEL(cone_plan, cone_plan_ukl,
                  ARGS,     ConePlanArgs, args,    ,
                  RWBUFFER, uint8_t,      blk,     "[*]",
                  SHARED,   uint64_t,     dp_cost, 256,
                  SHARED,   uint64_t,     dp_rows, 256,
                  SHARED,   uint64_t,     dp_vars, 256,
                  SHARED,   uint16_t,     dp_prev, 256,
                  SHARED,   uint8_t,      dp_pick, 256,
                  GID0,     uint32_t,     gid,     )
{
    if (gid != 0u) return;
    uint32_t h = args.hdr_off;
    uint32_t n_rels       = gp_ld_u32(blk, h + 0u);
    uint32_t n_atoms      = gp_ld_u32(blk, h + 4u);
    uint32_t n_ops        = gp_ld_u32(blk, h + 8u);
    uint32_t total_rows   = gp_ld_u32(blk, h + 12u);
    uint32_t gpu_avail    = gp_ld_u32(blk, h + 16u);
    uint32_t gpu_frac_ppm = gp_ld_u32(blk, h + 20u);
    uint32_t rels_off     = gp_ld_u32(blk, h + 24u);
    uint32_t atoms_off    = gp_ld_u32(blk, h + 28u);
    uint32_t ops_off      = gp_ld_u32(blk, h + 32u);
    uint32_t res_off      = gp_ld_u32(blk, h + 36u);
    uint64_t start_vars   = gp_ld_u64(blk, h + 48u);

    if (n_atoms > GP_MAX_ATOMS) n_atoms = GP_MAX_ATOMS;

    uint32_t pos_idx[GP_MAX_ATOMS];
    uint32_t def_idx[GP_MAX_ATOMS];
    uint32_t n_pos = 0u, n_def = 0u;
    for (uint32_t i = 0u; i < n_atoms; i++) {
        uint32_t fl = gp_ld_u32(blk, atoms_off + i * 48u + 8u);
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
            dp_cost[s] = GP_U64_MAX;
            dp_rows[s] = 1ull;
            dp_vars[s] = 0ull;
            dp_prev[s] = 0u;
            dp_pick[s] = 0u;
        }
        dp_cost[0] = 0ull;
        dp_rows[0] = 1ull;
        dp_vars[0] = start_vars;
        for (uint32_t mask = 0u; mask < states; mask++) {
            uint64_t bc = dp_cost[mask];
            if (bc == GP_U64_MAX) continue;
            uint64_t br = dp_rows[mask];
            uint64_t bv = dp_vars[mask];
            bool first = (mask == 0u);
            for (uint32_t j = 0u; j < n_pos; j++) {
                if (((mask >> j) & 1u) != 0u) continue;
                uint32_t ai = pos_idx[j];
                uint64_t sc = 0ull, nr = 0ull;
                gp_price_atom(blk, rels_off, n_rels, atoms_off + ai * 48u, br, bv, first, &sc, &nr);
                uint64_t cand = gp_sat_add(bc, sc);
                uint32_t nxt = mask | (1u << j);
                if (cand < dp_cost[nxt] || (cand == dp_cost[nxt] && nr < dp_rows[nxt])) {
                    dp_cost[nxt] = cand;
                    dp_rows[nxt] = nr;
                    dp_vars[nxt] = bv | gp_ld_u64(blk, atoms_off + ai * 48u + 32u);
                    dp_prev[nxt] = (uint16_t)mask;
                    dp_pick[nxt] = (uint8_t)j;
                }
            }
        }
        uint32_t full = states - 1u;
        uint32_t s = full;
        uint32_t k = n_pos;
        while (s != 0u) {
            k--;
            uint32_t j = (uint32_t)dp_pick[s];
            pos_order[k] = (uint8_t)pos_idx[j];
            s = (uint32_t)dp_prev[s];
        }
        total_cost = dp_cost[full];
        cur_rows = dp_rows[full];
        cur_vars = dp_vars[full];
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
                gp_price_atom(blk, rels_off, n_rels, atoms_off + ai * 48u, cur_rows, cur_vars, step == 0u, &sc, &nr);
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
            cur_vars |= gp_ld_u64(blk, atoms_off + ai * 48u + 32u);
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
        gp_price_atom(blk, rels_off, n_rels, atoms_off + ai * 48u, sim_rows, bound, pi == 0u, &sc, &nr);
        sim_cost = gp_sat_add(sim_cost, sc);
        sim_rows = nr;
        bound |= gp_ld_u64(blk, atoms_off + ai * 48u + 32u);
        order[n_order++] = (uint8_t)ai;
        for (uint32_t di = 0u; di < n_def; di++) {
            if (((def_used >> di) & 1u) != 0u) continue;
            uint32_t dai = def_idx[di];
            uint64_t vm = gp_ld_u64(blk, atoms_off + dai * 48u + 32u);
            if ((vm & (~bound)) == 0ull) {
                uint64_t dsc = 0ull, dnr = 0ull;
                gp_price_atom(blk, rels_off, n_rels, atoms_off + dai * 48u, sim_rows, bound, false, &dsc, &dnr);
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
            gp_price_atom(blk, rels_off, n_rels, atoms_off + dai * 48u, sim_rows, bound, n_order == 0u, &dsc, &dnr);
            sim_cost = gp_sat_add(sim_cost, dsc);
            sim_rows = dnr;
            bound |= gp_ld_u64(blk, atoms_off + dai * 48u + 32u);
            order[n_order++] = (uint8_t)dai;
        }
    }
    if (n_pos == 0u && n_def == 0u) {
        sim_rows = (uint64_t)total_rows;
        sim_cost = total_cost;
    }

    // Placement decision (`choose_placement` / `PlacementModel::default()` mirror over PlanOpDesc[n_ops], 32 bytes each).
    uint64_t op_rows = (uint64_t)total_rows;
    uint64_t work_units = 0ull;
    bool all_gpu = (n_ops > 0u);
    for (uint32_t i = 0u; i < n_ops; i++) {
        uint32_t oo = ops_off + i * 32u;
        uint32_t sel = gp_ld_u32(blk, oo + 8u);
        uint32_t gcap = gp_ld_u32(blk, oo + 16u);
        uint64_t cw = gp_ld_u64(blk, oo + 24u);
        if (gcap == 0u) all_gpu = false;
        if (cw < 1ull) cw = 1ull;
        work_units = gp_sat_add(work_units, gp_sat_mul(op_rows, cw));
        op_rows = gp_sat_mul(op_rows, (uint64_t)sel) / 1000000ull;
        if (op_rows == 0ull && total_rows > 0u) op_rows = 1ull;
    }
    // Calibrated Metal `PlacementModel::default()` in integer nanoseconds:
    //   cpu_cost = work_units * 12.0 * (1.0 + 0.25) = work_units * 15
    //   gpu_cost = 200_000 + 85_000 * 0.25 + work_units * 1.5 = 221_250 + round(work_units * 1.5)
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

    // Write `GpuPlanResult` in-place into `blk[res_off..res_off + 64]`!
    for (uint32_t i = 0u; i < GP_MAX_ATOMS; i++) blk[res_off + i] = order[i];
    gp_st_u32(blk, res_off + 16u, n_order);
    gp_st_u32(blk, res_off + 20u, planner_mode);
    gp_st_u64(blk, res_off + 24u, sim_rows);
    gp_st_u64(blk, res_off + 32u, sim_cost);
    gp_st_u32(blk, res_off + 40u, target);
    gp_st_u32(blk, res_off + 44u, split);
    gp_st_u64(blk, res_off + 48u, cpu_cost);
    gp_st_u64(blk, res_off + 56u, gpu_cost);
}
"#;

#[cfg(feature = "device")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ConePlanArgs {
    hdr_off: u32,
    _pad: u32,
}

#[cfg(feature = "device")]
rerail_gpu::pod_struct!(ConePlanArgs { hdr_off, _pad });

/// Compiles `CONE_PLAN_UKL_SOURCE` directly through `rerail_ukl_vec` SSA (and WebGPU WGSL) to verify multi-target
/// UKL compilation of the GPU planner itself.
#[cfg(feature = "device")]
pub fn compile_gpu_plan_ssa() -> anyhow::Result<crate::ukl_cone::UklSsaArtifact> {
    let path = "/<cone>/cone_plan.uglykl";
    let p = rerail_ukl_vec::preprocess().file(path, CONE_PLAN_UKL_SOURCE);
    let program = rerail_ukl_vec::program(&p, path).map_err(|e| anyhow::anyhow!("ukl_vec cone_plan: {e}"))?;
    let k_idx = program
        .funcs
        .iter()
        .position(|f| f.kernel && f.name == "cone_plan_ukl")
        .ok_or_else(|| anyhow::anyhow!("cone_plan_ukl kernel not found"))?;
    let vk = rerail_ukl_vec::vector::vectorize(&program, k_idx as u32)
        .map_err(|e| anyhow::anyhow!("ukl_vec vectorize cone_plan_ukl: {e}"))?;
    let names = |id: u32| {
        if id == u32::MAX {
            "cone_plan_ukl".to_string()
        } else {
            program.funcs[id as usize].name.clone()
        }
    };
    let ssa = rerail_ukl_vec::ssa::build(&vk.tape, program.data(), &names, &|id| {
        program.funcs[id as usize].called
    })
    .map_err(|e| anyhow::anyhow!("ukl_vec ssa cone_plan_ukl: {e}"))?;
    for f in &ssa.funcs {
        rerail_ukl_vec::ssa::verify(f)
            .map_err(|e| anyhow::anyhow!("ukl_vec ssa verify {}: {e}", f.name))?;
    }
    let ssa_blocks: usize = ssa.funcs.iter().map(|f| f.blocks.len()).sum();
    let ssa_insts: usize = ssa.funcs.iter().map(|f| f.insts.len()).sum();
    let wp = rerail_ukl_vec::wgsl::preprocess(32).file(path, CONE_PLAN_UKL_SOURCE);
    let wgsl_bytes = rerail_ukl_vec::wgsl::kernels(&wp, path, rerail_ukl_vec::wgsl::Options::default())
        .map(|ks| ks.iter().map(|k| k.wgsl.len()).sum())
        .unwrap_or(0);
    Ok(crate::ukl_cone::UklSsaArtifact {
        kernel_name: "cone_plan_ukl".into(),
        funcs: ssa.funcs.len(),
        ssa_blocks,
        ssa_insts,
        wgsl_bytes,
    })
}

/// Runs the UKL GPU planner (`cone_plan_ukl`) directly on the active compute device (Metal GPU / CUDA / OpenCL /
/// `RERAIL_GPU=cpu` via `ukl_vec` SSA) over `pb`'s shared `rerail_blocks::Block` (`Block::device_buffer`) in-place,
/// returning the `GpuPlanResult` written into `pb` with zero host-side copies!
#[cfg(feature = "device")]
pub fn plan_block_gpu(pb: &PlanBlock) -> anyhow::Result<GpuPlanResult> {
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{launch, program};

    let shared = rerail_gpu::shared::get().ok_or_else(|| anyhow::anyhow!("no compute device available"))?;
    let prog = program("cone_plan.uglykl", CONE_PLAN_UKL_SOURCE)
        .map_err(|e| anyhow::anyhow!("compile cone_plan.uglykl: {e}"))?;
    let func = prog
        .function("cone_plan_ukl")
        .map_err(|e| anyhow::anyhow!("function cone_plan_ukl: {e}"))?;
    let buf = pb
        .block()
        .device_buffer(&shared.device)
        .map_err(|e| anyhow::anyhow!("PlanBlock device_buffer: {e}"))?;
    let args = ConePlanArgs { hdr_off: pb.header_off() as u32, _pad: 0 };
    let mut q = ComputeQueue::new(&shared.queue);
    launch(&q, func)
        .value("args", &args)
        .buffer("blk", &buf)
        .run(&[1], &[1])
        .map_err(|e| anyhow::anyhow!("launch cone_plan_ukl: {e}"))?;
    q.flush()
        .await_()
        .map_err(|e| anyhow::anyhow!("await cone_plan_ukl: {e}"))?;
    Ok(pb.result())
}

#[cfg(not(feature = "device"))]
pub fn plan_block_gpu(pb: &PlanBlock) -> anyhow::Result<GpuPlanResult> {
    Ok(rerail_exec::gpu_plan::plan_block_cpu(pb))
}

// ============================================================================
// Batched Stratum GPU Join-Order DP + FlatForest Residual Kernel (`plan_batch_ukl`)
// Runs 1 threadgroup per rule over `PlanBatchBlock` + `FlatPredictNode[]` in one dispatch!
// ============================================================================

/// Portable UKL C source for stratum-batched GPU join-order DP + fused `FlatPredictNode` forest residual inference.
/// Valid Metal MSL, CUDA, OpenCL C 1.2, WebGPU WGSL, and `ukl_vec` CPU SIMD SSA!
/// Uses 32-bit `float` + pure-C IEEE math helpers (`pb_sqrt`/`pb_log2`/`pb_exp`) and `SHARED` threadgroup scratch
/// (`1024` exact DP states = 20 KB, fitting well inside Metal's 32 KB threadgroup limit, with greedy fallback > 10).
pub const PLAN_BATCH_UKL_SOURCE: &str = r#"
#include <ukl/backend.h>

typedef struct PlanBatchArgs {
    uint32_t n_rels;
    uint32_t n_cols;
    uint32_t n_lits;
    uint32_t n_rules;
    uint32_t n_nodes;
    uint32_t n_trees;
    uint32_t _pad0;
    uint32_t _pad1;
} PlanBatchArgs;
UKL_REFLECT_STRUCT(PlanBatchArgs, n_rels, n_cols, n_lits, n_rules, n_nodes, n_trees, _pad0, _pad1)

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
#define PB_DP_STATES 1024u
#define PB_INF 1.0e38f

UKL_INLINE uint32_t pb_u32(UKL_GLOBAL const uint8_t* p, uint32_t off)
{
    return (uint32_t)p[off]
         | ((uint32_t)p[off + 1u] << 8u)
         | ((uint32_t)p[off + 2u] << 16u)
         | ((uint32_t)p[off + 3u] << 24u);
}

UKL_INLINE uint16_t pb_u16(UKL_GLOBAL const uint8_t* p, uint32_t off)
{
    return (uint16_t)((uint32_t)p[off] | ((uint32_t)p[off + 1u] << 8u));
}

UKL_INLINE uint64_t pb_u64(UKL_GLOBAL const uint8_t* p, uint32_t off)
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

// Pure portable `sqrt(x)` via binary range reduction + 5 Newton steps (~24-bit accurate).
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
    UKL_GLOBAL const uint8_t* nodes_raw,
    UKL_GLOBAL const uint32_t* roots,
    UKL_GLOBAL const float* node_vals,
    uint32_t n_nodes,
    uint32_t n_trees,
    UKL_PRIVATE const uint32_t* buckets)
{
    if (n_trees == 0u || n_nodes == 0u) return 0.0f;
    float sum = 0.0f;
    for (uint32_t t = 0u; t < n_trees; t++) {
        uint32_t idx = roots[t];
        for (uint32_t d = 0u; d < 64u && idx < n_nodes; d++) {
            uint32_t no = idx * 16u;
            int32_t fl = (int32_t)pb_u32(nodes_raw, no + 0u);
            if (fl < 0) {
                sum += node_vals[idx];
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

// Mirror of `rerail_exec::gpu_plan::price_flat_step` + `StepKey::from_features` + `eval_flat_forest`.
UKL_INLINE void pb_price_step(
    UKL_GLOBAL const uint8_t* rels_raw, uint32_t n_rels,
    UKL_GLOBAL const uint8_t* cols_raw, uint32_t n_cols,
    UKL_GLOBAL const uint8_t* lits_raw, uint32_t lit_idx,
    UKL_GLOBAL const uint8_t* nodes_raw, UKL_GLOBAL const uint32_t* roots, UKL_GLOBAL const float* node_vals,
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
        uint64_t rc = pb_u64(rels_raw, ro + 8u);
        card = rc > 1ull ? (float)rc : 1.0f;
        index_mask = pb_u64(rels_raw, ro + 16u);
        solving = pb_u32(rels_raw, ro + 24u);
    }

    float const_sel = (float)const_sel_ppm / 1000000.0f;
    if (const_sel < 1.0e-6f) const_sel = 1.0e-6f;
    if (const_sel > 1.0f) const_sel = 1.0f;

    uint64_t bound_cols_mask = const_mask;
    uint32_t bound_count = pb_popcnt64(const_mask);
    float max_var_ndv = 1.0f;
    float prod_var_ndv = 1.0f;
    float card_sq = card * card;
    uint32_t lim = arity < 8u ? arity : 8u;
    for (uint32_t c = 0u; c < lim; c++) {
        uint32_t v = (uint32_t)pb_u16(lits_raw, lo + 32u + 2u * c);
        bool is_const = (((const_mask >> c) & 1ull) != 0ull);
        bool is_var_bound = !is_const && v != PB_NO_VAR && v < 64u && ((bound_vars >> v) & 1ull) != 0ull;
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
                    uint64_t n = pb_u64(cols_raw, co + 8u);
                    cndv = n > 1ull ? (float)n : 1.0f;
                    break;
                }
            }
            if (cndv > max_var_ndv) max_var_ndv = cndv;
            prod_var_ndv *= cndv;
            if (prod_var_ndv > card_sq) prod_var_ndv = card_sq;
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
        float resid = pb_eval_forest(nodes_raw, roots, node_vals, n_nodes, n_trees, buckets);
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

// 1 threadgroup per rule (`grid = [n_rules]`, `block = [1]`): exact bitmask DP up to 10 literals in SHARED memory
// (20 KB per threadgroup) + greedy fallback for larger rules, fusing `FlatPredictNode` forest inference in-kernel!
UKL_DEFINE_KERNEL(plan_batch, plan_batch_ukl,
                  ARGS,     PlanBatchArgs, args,      ,
                  ROBUFFER, uint8_t,       rels_raw,  "[*]",
                  ROBUFFER, uint8_t,       cols_raw,  "[*]",
                  ROBUFFER, uint8_t,       lits_raw,  "[*]",
                  ROBUFFER, uint8_t,       rules_raw, "[*]",
                  ROBUFFER, uint8_t,       nodes_raw, "[*]",
                  ROBUFFER, uint32_t,      roots,     "[*]",
                  ROBUFFER, float,         node_vals, "[*]",
                  RWBUFFER, uint32_t,      out_u32,   "[*]",
                  RWBUFFER, float,         out_f32,   "[*]",
                  SHARED,   float,         dp_cost,   1024,
                  SHARED,   float,         dp_rows,   1024,
                  SHARED,   uint64_t,      dp_vars,   1024,
                  SHARED,   uint16_t,      dp_prev,   1024,
                  SHARED,   uint16_t,      dp_last,   1024,
                  GID0,     uint32_t,      gid,       )
{
    if (gid >= args.n_rules) return;
    uint32_t ro = gid * 32u;
    uint32_t rule_id    = pb_u32(rules_raw, ro + 0u);
    uint32_t lit_start  = pb_u32(rules_raw, ro + 4u);
    uint32_t m          = pb_u32(rules_raw, ro + 8u);
    uint32_t seed       = pb_u32(rules_raw, ro + 16u);
    uint32_t anchor_lit = pb_u32(rules_raw, ro + 20u);

    uint32_t out_u_base = gid * 16u;
    uint32_t out_f_base = gid * 2u;
    out_u32[out_u_base + 0u] = rule_id;
    out_u32[out_u_base + 1u] = m;
    for (uint32_t i = 0u; i < PB_MAX_OUT_LITS; i++) out_u32[out_u_base + 2u + i] = 0u;
    out_f32[out_f_base + 0u] = 0.0f;
    out_f32[out_f_base + 1u] = 0.0f;
    if (m == 0u) return;

    if (m <= PB_MAX_EXACT_LITS) {
        uint32_t states = 1u << m;
        for (uint32_t s = 0u; s < states; s++) {
            dp_cost[s] = PB_INF;
            dp_rows[s] = 0.0f;
            dp_vars[s] = 0ull;
            dp_prev[s] = 0u;
            dp_last[s] = 0u;
        }
        // Step 0 seed
        for (uint32_t i = 0u; i < m; i++) {
            if (anchor_lit != PB_NO_ANCHOR && anchor_lit != i) continue;
            uint32_t lidx = lit_start + i;
            uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
            if (kind != PB_LIT_POS && anchor_lit == PB_NO_ANCHOR) continue;
            float bc = 0.0f, orows = 0.0f;
            pb_price_step(rels_raw, args.n_rels, cols_raw, args.n_cols, lits_raw, lidx,
                          nodes_raw, roots, node_vals, args.n_nodes, args.n_trees,
                          0ull, 1.0f, 0u, m, seed, false, &bc, &orows);
            uint32_t mask = 1u << i;
            dp_cost[mask] = bc;
            dp_rows[mask] = orows;
            dp_vars[mask] = pb_u64(lits_raw, lidx * 48u + 16u);
            dp_prev[mask] = 0u;
            dp_last[mask] = (uint16_t)i;
        }
        for (uint32_t mask = 1u; mask < states; mask++) {
            float cur_cost = dp_cost[mask];
            if (cur_cost >= PB_INF * 0.5f) continue;
            float cur_rows = dp_rows[mask];
            uint64_t cur_vars = dp_vars[mask];
            uint32_t step_idx = pb_popcnt32(mask);
            for (uint32_t j = 0u; j < m; j++) {
                if ((mask & (1u << j)) != 0u) continue;
                uint32_t lidx = lit_start + j;
                uint32_t kind = pb_u32(lits_raw, lidx * 48u + 4u);
                uint64_t vmask = pb_u64(lits_raw, lidx * 48u + 16u);
                if ((kind == PB_LIT_NEG || kind == PB_LIT_FILTER) && (vmask & (~cur_vars)) != 0ull) continue;
                float sc = 0.0f, nr = 0.0f;
                pb_price_step(rels_raw, args.n_rels, cols_raw, args.n_cols, lits_raw, lidx,
                              nodes_raw, roots, node_vals, args.n_nodes, args.n_trees,
                              cur_vars, cur_rows, step_idx, m, seed, true, &sc, &nr);
                float next_cost = cur_cost + sc;
                uint32_t next_mask = mask | (1u << j);
                if (next_cost < dp_cost[next_mask]) {
                    dp_cost[next_mask] = next_cost;
                    dp_rows[next_mask] = nr;
                    dp_vars[next_mask] = cur_vars | ((kind == PB_LIT_POS || kind == PB_LIT_AGG) ? vmask : 0ull);
                    dp_prev[next_mask] = (uint16_t)mask;
                    dp_last[next_mask] = (uint16_t)j;
                }
            }
        }
        uint32_t full = states - 1u;
        if (dp_cost[full] < PB_INF * 0.5f) {
            uint32_t cur = full;
            for (uint32_t p = m; p > 0u; p--) {
                out_u32[out_u_base + 2u + (p - 1u)] = (uint32_t)dp_last[cur];
                cur = (uint32_t)dp_prev[cur];
            }
            out_f32[out_f_base + 0u] = dp_cost[full];
            out_f32[out_f_base + 1u] = dp_rows[full];
        } else {
            for (uint32_t p = 0u; p < m; p++) out_u32[out_u_base + 2u + p] = p;
            out_f32[out_f_base + 0u] = PB_INF;
            out_f32[out_f_base + 1u] = 0.0f;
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
                pb_price_step(rels_raw, args.n_rels, cols_raw, args.n_cols, lits_raw, lidx,
                              nodes_raw, roots, node_vals, args.n_nodes, args.n_trees,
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
            if (step_idx < PB_MAX_OUT_LITS) out_u32[out_u_base + 2u + step_idx] = best_j;
        }
        out_u32[out_u_base + 1u] = m < PB_MAX_OUT_LITS ? m : PB_MAX_OUT_LITS;
        out_f32[out_f_base + 0u] = total_cost;
        out_f32[out_f_base + 1u] = cur_rows;
    }
}
"#;

#[cfg(feature = "device")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PlanBatchArgs {
    n_rels: u32,
    n_cols: u32,
    n_lits: u32,
    n_rules: u32,
    n_nodes: u32,
    n_trees: u32,
    _pad0: u32,
    _pad1: u32,
}

#[cfg(feature = "device")]
rerail_gpu::pod_struct!(PlanBatchArgs { n_rels, n_cols, n_lits, n_rules, n_nodes, n_trees, _pad0, _pad1 });

/// Compiles `PLAN_BATCH_UKL_SOURCE` (`plan_batch_ukl`) through `rerail_ukl_vec` SSA + verifier + WGSL.
#[cfg(feature = "device")]
pub fn compile_gpu_batch_plan_ssa() -> anyhow::Result<crate::ukl_cone::UklSsaArtifact> {
    let path = "/<cone>/plan_batch.uglykl";
    let p = rerail_ukl_vec::preprocess().file(path, PLAN_BATCH_UKL_SOURCE);
    let program = rerail_ukl_vec::program(&p, path).map_err(|e| anyhow::anyhow!("ukl_vec plan_batch: {e}"))?;
    let k_idx = program
        .funcs
        .iter()
        .position(|f| f.kernel && f.name == "plan_batch_ukl")
        .ok_or_else(|| anyhow::anyhow!("plan_batch_ukl kernel not found"))?;
    let vk = rerail_ukl_vec::vector::vectorize(&program, k_idx as u32)
        .map_err(|e| anyhow::anyhow!("ukl_vec vectorize plan_batch_ukl: {e}"))?;
    let names = |id: u32| {
        if id == u32::MAX {
            "plan_batch_ukl".to_string()
        } else {
            program.funcs[id as usize].name.clone()
        }
    };
    let ssa = rerail_ukl_vec::ssa::build(&vk.tape, program.data(), &names, &|id| {
        program.funcs[id as usize].called
    })
    .map_err(|e| anyhow::anyhow!("ukl_vec ssa plan_batch_ukl: {e}"))?;
    for f in &ssa.funcs {
        rerail_ukl_vec::ssa::verify(f)
            .map_err(|e| anyhow::anyhow!("ukl_vec ssa verify {}: {e}", f.name))?;
    }
    let ssa_blocks: usize = ssa.funcs.iter().map(|f| f.blocks.len()).sum();
    let ssa_insts: usize = ssa.funcs.iter().map(|f| f.insts.len()).sum();
    let wp = rerail_ukl_vec::wgsl::preprocess(32).file(path, PLAN_BATCH_UKL_SOURCE);
    let wgsl_bytes = rerail_ukl_vec::wgsl::kernels(&wp, path, rerail_ukl_vec::wgsl::Options::default())
        .map(|ks| ks.iter().map(|k| k.wgsl.len()).sum())
        .unwrap_or(0);
    Ok(crate::ukl_cone::UklSsaArtifact {
        kernel_name: "plan_batch_ukl".into(),
        funcs: ssa.funcs.len(),
        ssa_blocks,
        ssa_insts,
        wgsl_bytes,
    })
}

/// Plans an entire stratum/phase [`PlanBatchBlock`] (with optional trained [`FlatPredictNode`] forest residuals)
/// in ONE single GPU dispatch (`plan_batch_ukl`, 1 threadgroup per rule) on Metal / CUDA / OpenCL / `RERAIL_GPU=cpu`!
#[cfg(feature = "device")]
pub fn plan_batch_gpu(
    batch: &PlanBatchBlock,
    nodes: &[FlatPredictNode],
    tree_roots: &[u32],
) -> anyhow::Result<Vec<PlanOrderOut>> {
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, program, read};

    let n_rules = batch.rules.len();
    if n_rules == 0 {
        return Ok(Vec::new());
    }
    let shared = rerail_gpu::shared::get().ok_or_else(|| anyhow::anyhow!("no compute device available"))?;
    let prog = program("plan_batch.uglykl", PLAN_BATCH_UKL_SOURCE)
        .map_err(|e| anyhow::anyhow!("compile plan_batch.uglykl: {e}"))?;
    let func = prog
        .function("plan_batch_ukl")
        .map_err(|e| anyhow::anyhow!("function plan_batch_ukl: {e}"))?;

    fn pod_bytes<T: rerail_blocks::Pod>(slice: &[T]) -> &[u8] {
        if slice.is_empty() {
            &[0u8; 4]
        } else {
            // SAFETY: `T: Pod` is `#[repr(C)]` with no padding.
            unsafe { core::slice::from_raw_parts(slice.as_ptr().cast::<u8>(), core::mem::size_of_val(slice)) }
        }
    }

    let rels_buf = buffer_of(pod_bytes(&batch.rels)).map_err(|e| anyhow::anyhow!("upload rels: {e}"))?;
    let cols_buf = buffer_of(pod_bytes(&batch.cols)).map_err(|e| anyhow::anyhow!("upload cols: {e}"))?;
    let lits_buf = buffer_of(pod_bytes(&batch.lits)).map_err(|e| anyhow::anyhow!("upload lits: {e}"))?;
    let rules_buf = buffer_of(pod_bytes(&batch.rules)).map_err(|e| anyhow::anyhow!("upload rules: {e}"))?;
    let nodes_buf = buffer_of(pod_bytes(nodes)).map_err(|e| anyhow::anyhow!("upload nodes: {e}"))?;
    let roots_slice: &[u32] = if tree_roots.is_empty() { &[0u32] } else { tree_roots };
    let roots_buf = buffer_of(roots_slice).map_err(|e| anyhow::anyhow!("upload roots: {e}"))?;
    let node_vals: Vec<f32> = if nodes.is_empty() {
        vec![0.0f32]
    } else {
        nodes.iter().map(|n| n.leaf_value).collect()
    };
    let vals_buf = buffer_of(&node_vals).map_err(|e| anyhow::anyhow!("upload node_vals: {e}"))?;
    let out_u_buf = alloc::<u32>(n_rules * 16).map_err(|e| anyhow::anyhow!("alloc out_u32: {e}"))?;
    let out_f_buf = alloc::<f32>(n_rules * 2).map_err(|e| anyhow::anyhow!("alloc out_f32: {e}"))?;

    let args = PlanBatchArgs {
        n_rels: batch.rels.len() as u32,
        n_cols: batch.cols.len() as u32,
        n_lits: batch.lits.len() as u32,
        n_rules: n_rules as u32,
        n_nodes: nodes.len() as u32,
        n_trees: tree_roots.len() as u32,
        _pad0: 0,
        _pad1: 0,
    };

    let mut q = ComputeQueue::new(&shared.queue);
    launch(&q, func)
        .value("args", &args)
        .buffer("rels_raw", &rels_buf)
        .buffer("cols_raw", &cols_buf)
        .buffer("lits_raw", &lits_buf)
        .buffer("rules_raw", &rules_buf)
        .buffer("nodes_raw", &nodes_buf)
        .buffer("roots", &roots_buf)
        .buffer("node_vals", &vals_buf)
        .buffer("out_u32", &out_u_buf)
        .buffer("out_f32", &out_f_buf)
        .run(&[n_rules as u64], &[1])
        .map_err(|e| anyhow::anyhow!("launch plan_batch_ukl: {e}"))?;
    q.flush()
        .await_()
        .map_err(|e| anyhow::anyhow!("await plan_batch_ukl: {e}"))?;

    let raw_u = read::<u32>(&out_u_buf, n_rules * 16);
    let raw_f = read::<f32>(&out_f_buf, n_rules * 2);
    let mut outs = Vec::with_capacity(n_rules);
    for r in 0..n_rules {
        let ub = r * 16;
        let fb = r * 2;
        let mut order = [0u16; MAX_EXACT_DP_LITS];
        for i in 0..MAX_EXACT_DP_LITS {
            order[i] = raw_u[ub + 2 + i] as u16;
        }
        let tc = raw_f[fb];
        outs.push(PlanOrderOut {
            rule_id: raw_u[ub],
            lit_count: raw_u[ub + 1],
            total_cost: if tc >= 5.0e37f32 { f64::INFINITY } else { f64::from(tc) },
            est_out: f64::from(raw_f[fb + 1]),
            order,
        });
    }
    Ok(outs)
}

#[cfg(not(feature = "device"))]
pub fn plan_batch_gpu(
    batch: &PlanBatchBlock,
    nodes: &[FlatPredictNode],
    tree_roots: &[u32],
) -> anyhow::Result<Vec<PlanOrderOut>> {
    use rerail_exec::gpu_plan::{StepKey, StepSharedBuckets, eval_flat_forest};
    Ok(plan_batch_dp(batch, None, |f| {
        let k = StepKey::from_features(f, StepSharedBuckets { seed: f.seed, steps: f.steps });
        eval_flat_forest(nodes, tree_roots, &k.0)
    }))
}
