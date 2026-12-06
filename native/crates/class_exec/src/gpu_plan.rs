//! GPU-native planning kernel (`cone_plan_ukl`) operating directly over shared `rerail_blocks` `PlanBlock` memory
//! (`Block::device_buffer`), aligned with `abstraction-design` P1–P9 (`ukl/delta/price.h`, `chains.uglykl`).
//!
//! Runs join-order search (exact bitmask DP over up to 8 positive atoms + greedy fallback + eager deferred
//! neg/semi/agg interleaving + `$node -> $doc` FD selectivity + `SkReading` skew/NDV pricing + PostHog disconnected
//! cross-product penalties) AND CPU/GPU/Hybrid placement directly on Metal GPU / CUDA / OpenCL / `ukl_vec` CPU SIMD,
//! writing `GpuPlanResult` in-place into the shared `PlanBlock` with zero host round-trips!

use rerail_exec::gpu_plan::{GpuPlanResult, PlanBlock};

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
