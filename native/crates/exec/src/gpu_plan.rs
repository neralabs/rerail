//! Shared-block GPU planning data plane (`PlanBlock`, `RelPlanStats`, `JoinAtomDesc`, `GpuPlanHeader`,
//! `GpuPlanResult`), aligned with `abstraction-design` P1–P9 (`ukl/delta/price.h`, `sketch.h`, `chains.uglykl`).
//!
//! Exposes `OrderPlan` / `ConePlan` planning inputs — relation row counts, column sketches (`ndv`, `sq`), functional
//! dependency masks (`$node -> $doc`), shared index coverage (`LocalOrder` / `KeptOrder` / `lying`), join atoms, and
//! operator descriptors (`PlanOpDesc`) — directly in a single `rerail_blocks::Block` so planning executes identically
//! on CPU (`plan_block_cpu`) or on GPU (`rerail_class_exec::gpu_plan::plan_block_gpu`, via `Block::device_buffer`)
//! with zero host round-trips!

use std::sync::Arc;

use rerail_blocks::block::{Block, kind as block_kind};

use crate::local::LocalOrder;
use crate::pipeline::{PlanOpDesc, PlacementDecision, choose_placement};
use crate::plan_at::held::HeldRel;

/// Maximum atoms planned in a single `PlanBlock` (matches `chains.uglykl` exact DP + greedy join ordering).
pub const GPU_PLAN_MAX_ATOMS: usize = 16;

/// Maximum positive atoms for exact bitmask DP search (`2^8 = 256` states fits in private GPU registers/scratch).
pub const GPU_PLAN_DP_MAX: usize = 8;

/// `JoinAtomDesc::flags` bit constants.
pub const ATOM_FLAG_NEG: u32 = 1 << 0;
pub const ATOM_FLAG_SEMI: u32 = 1 << 1;
pub const ATOM_FLAG_AGG: u32 = 1 << 2;
pub const ATOM_FLAG_RECHECK: u32 = 1 << 3;
pub const ATOM_FLAG_TAPE_OR_AST: u32 = 1 << 4;

/// `GpuPlanResult::planner_mode` constants.
pub const PLANNER_MODE_GREEDY: u32 = 1;
pub const PLANNER_MODE_DP: u32 = 2;

/// Sentinel value in `JoinAtomDesc::col_var` indicating a constant or wildcard (not a join variable).
pub const COL_NO_VAR: u8 = 0xFF;

/// Per-relation planning statistics stored in `rerail_blocks` (96 bytes, `#[repr(C)]`, `Pod`), matching
/// `ukl/delta/price.h`'s `SkReading { rows, ndv, sq }`, `live_stats`, and `layer_serves`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelPlanStats {
    pub rows: u64,
    /// Distinct value estimates (`ndv`) for leading columns `0..4` (`0` = unknown).
    pub ndv: [u64; 4],
    /// Sum-of-squared-frequencies (`sq`) for leading columns `0..4` (`0` = unknown; `sq / rows` = skew fanout).
    pub sq: [u64; 4],
    /// Bitmask of columns functionally determined by another bound column (e.g., `$node -> $doc` FD selectivity 1.0).
    pub fd_mask: u32,
    /// Bitmask of columns covered by an existing index (`KeptOrder`, `lying` lead, or shared `LocalOrderBlock`).
    pub indexed_col_mask: u32,
    /// Optional byte offset & length of kept `SketchW` bytes inside the relation's own `rerail_blocks::Block`.
    pub sketch_off: u32,
    pub sketch_len: u32,
    /// Relation arity (number of columns).
    pub arity: u32,
    pub _pad: u32,
}
const _: () = assert!(core::mem::size_of::<RelPlanStats>() == 96);
// SAFETY: `RelPlanStats` is `#[repr(C)]` with only integer fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for RelPlanStats {}

impl RelPlanStats {
    /// Builds `RelPlanStats` directly from a `HeldRel`'s live row count, `ColumnSketch`es, `kept` orders, `lying`
    /// runs, optional shared `LocalOrder`s, and functional-dependency column mask (`$node -> $doc`).
    pub fn from_held_rel(rel: &HeldRel, local_orders: &[LocalOrder], fd_mask: u32) -> Self {
        let mut s = RelPlanStats {
            rows: rel.n as u64,
            arity: rel.k as u32,
            fd_mask,
            ..Default::default()
        };
        for (c, sk) in rel.sketches.iter().take(4).enumerate() {
            s.ndv[c] = sk.ndv as u64;
            s.sq[c] = sk.sq;
        }
        let mut idx_mask = 0u32;
        // Single-run lying order covers its leading column (`lying_of` / `OneRun`).
        if rel.lying.len() == 1
            && let Some(&c0) = rel.lying[0].2.first()
            && c0 < 32
        {
            idx_mask |= 1u32 << c0;
        }
        for ko in &rel.kept {
            if let Some(&c0) = ko.cols.first()
                && c0 < 32
            {
                idx_mask |= 1u32 << c0;
            }
        }
        for lo in local_orders {
            if lo.upto as usize >= rel.n
                && let Some(&c0) = lo.cols.first()
                && c0 < 32
            {
                idx_mask |= 1u32 << c0;
            }
        }
        s.indexed_col_mask = idx_mask;
        s
    }
}

/// Flat 48-byte C-ABI join atom descriptor for GPU/CPU join-order planning inside `PlanBlock`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinAtomDesc {
    /// Index into `RelPlanStats[]`.
    pub rel_idx: u32,
    /// Number of columns referenced (`<= 8`).
    pub arity: u32,
    /// `ATOM_FLAG_*` bitmask (`NEG`, `SEMI`, `AGG`, `RECHECK`, `TAPE_OR_AST`).
    pub flags: u32,
    /// Base per-probe work weight (default `1`).
    pub cost_weight: u32,
    /// Static selectivity override in ppm (`1_000_000` = derive from relation sketches/FD/constants).
    pub sel_ppm: u32,
    /// Bitmask of columns bound to a constant literal in this atom.
    pub const_col_mask: u32,
    /// Variable id (`0..63`) at each column position `0..arity`, or `COL_NO_VAR` (`0xFF`) for constant/wild.
    pub col_var: [u8; 8],
    /// Bitmask of all variables (`0..63`) appearing in this atom.
    pub var_mask: u64,
    /// Bitmask of columns functionally determined by another variable in this atom (selectivity 1.0).
    pub fd_col_mask: u32,
    pub _pad: u32,
}
const _: () = assert!(core::mem::size_of::<JoinAtomDesc>() == 48);
// SAFETY: `JoinAtomDesc` is `#[repr(C)]` with only integer fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for JoinAtomDesc {}

impl Default for JoinAtomDesc {
    fn default() -> Self {
        JoinAtomDesc {
            rel_idx: 0,
            arity: 0,
            flags: 0,
            cost_weight: 1,
            sel_ppm: 1_000_000,
            const_col_mask: 0,
            col_var: [COL_NO_VAR; 8],
            var_mask: 0,
            fd_col_mask: 0,
            _pad: 0,
        }
    }
}

/// Fixed 64-byte header at `block.header().root` of a `PlanBlock` (`rerail_blocks::Block`), giving relative byte
/// offsets of every planning input and output section.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPlanHeader {
    pub n_rels: u32,
    pub n_atoms: u32,
    pub n_ops: u32,
    pub total_rows: u32,
    pub gpu_available: u32,
    /// Target GPU fraction in ppm (`0..=1_000_000`; `500_000` = 50/50 hybrid).
    pub gpu_frac_ppm: u32,
    pub rels_off: u32,
    pub atoms_off: u32,
    pub ops_off: u32,
    pub result_off: u32,
    pub total_bytes: u32,
    pub _pad0: u32,
    /// Bitmask of variables already bound before step 0 (e.g., head-bound recheck or streamed incoming bindings).
    pub start_vars: u64,
    pub _pad1: u64,
}
const _: () = assert!(core::mem::size_of::<GpuPlanHeader>() == 64);
// SAFETY: `GpuPlanHeader` is `#[repr(C)]` with only integer fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for GpuPlanHeader {}

/// Fixed 64-byte planning output written in-place inside `PlanBlock` (at `result_off`) by either CPU `plan_block_cpu`
/// or GPU UKL `plan_block_gpu` with 100% bit-exact parity!
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPlanResult {
    /// Planned atom execution order (`order[0..n_order]`, indices into `JoinAtomDesc[]`).
    pub order: [u8; GPU_PLAN_MAX_ATOMS],
    pub n_order: u32,
    /// `PLANNER_MODE_GREEDY` (1) or `PLANNER_MODE_DP` (2).
    pub planner_mode: u32,
    /// Estimated final row count after executing all atoms in `order`.
    pub est_rows: u64,
    /// Estimated total join work cost (in weighted row probes).
    pub est_join_cost: u64,
    /// Placement decision (`PLACEMENT_CPU` / `PLACEMENT_GPU` / `PLACEMENT_HYBRID { split }`).
    pub placement: PlacementDecision,
}
const _: () = assert!(core::mem::size_of::<GpuPlanResult>() == 64);
// SAFETY: `GpuPlanResult` is `#[repr(C)]` with only integer/Pod fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for GpuPlanResult {}

/// Single shared `rerail_blocks::Block` holding all GPU/CPU planning inputs (`GpuPlanHeader`, `RelPlanStats[]`,
/// `JoinAtomDesc[]`, `PlanOpDesc[]`) and output (`GpuPlanResult`) so planning runs directly on the GPU without host
/// round-trips (`Block::device_buffer(&device)`).
#[derive(Clone)]
pub struct PlanBlock {
    block: Arc<Block>,
    header_off: usize,
    header: GpuPlanHeader,
}

impl PlanBlock {
    /// Allocates and populates a `PlanBlock` inside a single anonymous page-aligned `rerail_blocks::Block`.
    pub fn build(
        rels: &[RelPlanStats],
        atoms: &[JoinAtomDesc],
        ops: &[PlanOpDesc],
        start_vars: u64,
        total_rows: u32,
        gpu_available: bool,
        gpu_fraction: f32,
    ) -> Self {
        let n_atoms = atoms.len().min(GPU_PLAN_MAX_ATOMS);
        let rels_bytes = rels.len() * core::mem::size_of::<RelPlanStats>();
        let atoms_bytes = n_atoms * core::mem::size_of::<JoinAtomDesc>();
        let ops_bytes = ops.len() * core::mem::size_of::<PlanOpDesc>();
        let res_bytes = core::mem::size_of::<GpuPlanResult>();
        let need = 256 + rels_bytes + atoms_bytes + ops_bytes + res_bytes + 128;
        let block = Block::anon(block_kind::SCRATCH, need);
        let hdr_off = block.alloc(core::mem::size_of::<GpuPlanHeader>(), 64);
        let rels_off = if rels_bytes > 0 { block.alloc(rels_bytes, 8) } else { 0 };
        let atoms_off = if atoms_bytes > 0 { block.alloc(atoms_bytes, 8) } else { 0 };
        let ops_off = if ops_bytes > 0 { block.alloc(ops_bytes, 8) } else { 0 };
        let result_off = block.alloc(res_bytes, 64);
        let total_bytes = block.used() as u32;
        let gpu_frac_ppm = (gpu_fraction.clamp(0.0, 1.0) * 1_000_000.0).round() as u32;
        let header = GpuPlanHeader {
            n_rels: rels.len() as u32,
            n_atoms: n_atoms as u32,
            n_ops: ops.len() as u32,
            total_rows,
            gpu_available: u32::from(gpu_available),
            gpu_frac_ppm,
            rels_off: rels_off as u32,
            atoms_off: atoms_off as u32,
            ops_off: ops_off as u32,
            result_off: result_off as u32,
            total_bytes,
            _pad0: 0,
            start_vars,
            _pad1: 0,
        };
        // SAFETY: every offset was just bump-allocated in our uniquely owned `block`.
        unsafe {
            let hp = block.ptr::<GpuPlanHeader>(hdr_off);
            hp.write(header);
            block.set_root(hp);
            if !rels.is_empty() {
                core::ptr::copy_nonoverlapping(rels.as_ptr(), block.ptr::<RelPlanStats>(rels_off), rels.len());
            }
            if n_atoms > 0 {
                core::ptr::copy_nonoverlapping(atoms.as_ptr(), block.ptr::<JoinAtomDesc>(atoms_off), n_atoms);
            }
            if !ops.is_empty() {
                core::ptr::copy_nonoverlapping(ops.as_ptr(), block.ptr::<PlanOpDesc>(ops_off), ops.len());
            }
            block.ptr::<GpuPlanResult>(result_off).write(GpuPlanResult::default());
        }
        PlanBlock { block: Arc::new(block), header_off: hdr_off, header }
    }

    #[inline]
    pub fn block(&self) -> &Arc<Block> {
        &self.block
    }

    #[inline]
    pub fn header_off(&self) -> usize {
        self.header_off
    }

    #[inline]
    pub fn header(&self) -> GpuPlanHeader {
        self.header
    }

    #[inline]
    pub fn rels(&self) -> &[RelPlanStats] {
        let n = self.header.n_rels as usize;
        if n == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.block.ptr::<RelPlanStats>(self.header.rels_off as usize), n) }
        }
    }

    #[inline]
    pub fn atoms(&self) -> &[JoinAtomDesc] {
        let n = self.header.n_atoms as usize;
        if n == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.block.ptr::<JoinAtomDesc>(self.header.atoms_off as usize), n) }
        }
    }

    #[inline]
    pub fn ops(&self) -> &[PlanOpDesc] {
        let n = self.header.n_ops as usize;
        if n == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.block.ptr::<PlanOpDesc>(self.header.ops_off as usize), n) }
        }
    }

    #[inline]
    pub fn result(&self) -> GpuPlanResult {
        unsafe { *self.block.ptr::<GpuPlanResult>(self.header.result_off as usize) }
    }

    #[inline]
    pub fn write_result(&self, res: GpuPlanResult) {
        unsafe { self.block.ptr::<GpuPlanResult>(self.header.result_off as usize).write(res) };
    }
}

/// Integer-only step pricing shared bit-for-bit between CPU `plan_block_cpu` and GPU UKL `cone_plan_ukl`.
///
/// Returns `(step_cost, out_rows)` when appending `atom` to a prefix carrying `cur_rows` rows and `bound_vars` bound
/// variables. Mirrors `ukl/delta/price.h` (`layer_serves`, `SkReading { rows, ndv, sq }`) + symmetric `$node -> $doc`
/// FD selectivity + PostHog disconnected cross-product pricing!
pub fn price_atom_step(
    rels: &[RelPlanStats],
    atom: &JoinAtomDesc,
    cur_rows: u64,
    bound_vars: u64,
    first_step: bool,
) -> (u64, u64) {
    let rel = rels.get(atom.rel_idx as usize).copied().unwrap_or_default();
    let card = rel.rows.max(1);
    let is_neg = (atom.flags & ATOM_FLAG_NEG) != 0;
    let is_semi = (atom.flags & ATOM_FLAG_SEMI) != 0;
    let is_agg = (atom.flags & ATOM_FLAG_AGG) != 0;
    let is_recheck = (atom.flags & ATOM_FLAG_RECHECK) != 0;

    // Determine which columns of this atom are bound by already-bound variables or constants.
    let mut bound_cols = atom.const_col_mask;
    let arity = (atom.arity as usize).min(8);
    for c in 0..arity {
        let v = atom.col_var[c];
        if v != COL_NO_VAR && v < 64 && ((bound_vars >> v) & 1) != 0 {
            bound_cols |= 1u32 << c;
        }
    }

    // Effective selective columns exclude columns functionally determined by another bound column (`$node -> $doc`).
    let fd_cols = atom.fd_col_mask | rel.fd_mask;
    let mut eff_bound = bound_cols & !fd_cols;
    if eff_bound == 0 && bound_cols != 0 {
        eff_bound = bound_cols;
    }

    // Pick the most selective bound column (`best_fan = rows / ndv[c]`), matching `price.h` & `search.rs`.
    let mut fan = card;
    let mut best_c = 0xFFFFu32;
    let mut extra_div = 1u64;
    for c in 0..arity.min(4) {
        if ((eff_bound >> c) & 1) != 0 {
            let ndv = rel.ndv[c].max(1).min(card);
            let col_fan = (card + ndv - 1) / ndv;
            if best_c == 0xFFFF || col_fan < fan {
                if best_c != 0xFFFF {
                    let prev_ndv = rel.ndv[best_c as usize].max(1).min(card);
                    extra_div = extra_div.saturating_mul(prev_ndv);
                }
                fan = col_fan;
                best_c = c as u32;
            } else {
                extra_div = extra_div.saturating_mul(ndv);
            }
        }
    }

    if first_step && bound_vars == 0 {
        // First scan of a rule: pay `card` scan cost; constant filters shrink output via `fan`.
        let out_rows = if bound_cols != 0 {
            ((fan + extra_div - 1) / extra_div.max(1)).max(1)
        } else {
            card
        };
        let out_rows = if atom.sel_ppm < 1_000_000 {
            ((out_rows.saturating_mul(u64::from(atom.sel_ppm))) / 1_000_000).max(1)
        } else {
            out_rows
        };
        let cost = card.saturating_mul(u64::from(atom.cost_weight.max(1)));
        return (cost, out_rows);
    }

    let disconnected = bound_cols == 0;
    let indexed = (bound_cols & rel.indexed_col_mask) != 0;

    // Probe cost per incoming row:
    // - indexed lookup: `1 + fan` (1 probe + reading matching rows);
    // - unindexed bound probe: `card` (full scan or one-time index build amortized);
    // - disconnected cross-product (incl. PostHog `recheck`!): `card * 4` penalty!
    let per_row_probe = if disconnected {
        card.saturating_mul(if is_recheck { 8 } else { 4 })
    } else if indexed {
        1u64.saturating_add(fan)
    } else {
        card
    };
    let step_cost = cur_rows
        .saturating_mul(per_row_probe)
        .saturating_mul(u64::from(atom.cost_weight.max(1)));

    let out_rows = if is_neg {
        // Anti-join keeps ~75% of incoming rows.
        (cur_rows.saturating_mul(750_000) / 1_000_000).max(1)
    } else if is_semi {
        // Semi-join keeps ~50% of incoming rows.
        (cur_rows.saturating_mul(500_000) / 1_000_000).max(1)
    } else if is_agg {
        // Group aggregate preserves at most 1 row per incoming key.
        cur_rows.max(1)
    } else if disconnected {
        cur_rows.saturating_mul(card)
    } else {
        let per_row_out = ((fan + extra_div - 1) / extra_div.max(1)).max(1);
        cur_rows.saturating_mul(per_row_out)
    };
    let out_rows = if atom.sel_ppm < 1_000_000 {
        ((out_rows.saturating_mul(u64::from(atom.sel_ppm))) / 1_000_000).max(1)
    } else {
        out_rows
    };
    (step_cost, out_rows)
}

/// CPU reference planner operating directly over a shared `PlanBlock` (bit-exact mirror of GPU UKL `cone_plan_ukl`).
///
/// 1. Separates positive join atoms from deferred negative/semi/agg atoms.
/// 2. Runs exact bitmask DP over up to `GPU_PLAN_DP_MAX` (8) positive atoms (matching `chains.uglykl::po_search`),
///    falling back to greedy selection for larger rules.
/// 3. Places deferred negative/semi/agg atoms as soon as all their variables are bound.
/// 4. Computes CPU/GPU/Hybrid `PlacementDecision` over the embedded `PlanOpDesc[]` and writes `GpuPlanResult` in-place.
pub fn plan_block_cpu(pb: &PlanBlock) -> GpuPlanResult {
    let hdr = pb.header();
    let rels = pb.rels();
    let atoms = pb.atoms();
    let ops = pb.ops();
    let n = atoms.len().min(GPU_PLAN_MAX_ATOMS);

    let mut pos_idx = [0usize; GPU_PLAN_MAX_ATOMS];
    let mut n_pos = 0usize;
    let mut def_idx = [0usize; GPU_PLAN_MAX_ATOMS];
    let mut n_def = 0usize;
    for (i, a) in atoms.iter().take(n).enumerate() {
        if (a.flags & (ATOM_FLAG_NEG | ATOM_FLAG_SEMI | ATOM_FLAG_AGG)) != 0 {
            def_idx[n_def] = i;
            n_def += 1;
        } else {
            pos_idx[n_pos] = i;
            n_pos += 1;
        }
    }

    let mut pos_order = [0u8; GPU_PLAN_MAX_ATOMS];
    let planner_mode;
    let mut total_cost = 0u64;

    if n_pos > 0 && n_pos <= GPU_PLAN_DP_MAX {
        // Exact bitmask DP over subsets of positive atoms (`1 << n_pos <= 256` states).
        planner_mode = PLANNER_MODE_DP;
        let states = 1usize << n_pos;
        let mut dp_cost = [u64::MAX; 1 << GPU_PLAN_DP_MAX];
        let mut dp_rows = [1u64; 1 << GPU_PLAN_DP_MAX];
        let mut dp_vars = [0u64; 1 << GPU_PLAN_DP_MAX];
        let mut dp_prev = [0u16; 1 << GPU_PLAN_DP_MAX];
        let mut dp_pick = [0u8; 1 << GPU_PLAN_DP_MAX];
        dp_cost[0] = 0;
        dp_rows[0] = 1;
        dp_vars[0] = hdr.start_vars;

        for mask in 0..states {
            let base_cost = dp_cost[mask];
            if base_cost == u64::MAX {
                continue;
            }
            let base_rows = dp_rows[mask];
            let base_vars = dp_vars[mask];
            let first = mask == 0;
            for j in 0..n_pos {
                if ((mask >> j) & 1) != 0 {
                    continue;
                }
                let ai = pos_idx[j];
                let (sc, nr) = price_atom_step(rels, &atoms[ai], base_rows, base_vars, first);
                let cand = base_cost.saturating_add(sc);
                let next = mask | (1usize << j);
                if cand < dp_cost[next] || (cand == dp_cost[next] && nr < dp_rows[next]) {
                    dp_cost[next] = cand;
                    dp_rows[next] = nr;
                    dp_vars[next] = base_vars | atoms[ai].var_mask;
                    dp_prev[next] = mask as u16;
                    dp_pick[next] = j as u8;
                }
            }
        }
        let full = states - 1;
        let mut s = full;
        let mut k = n_pos;
        while s != 0 {
            k -= 1;
            let j = dp_pick[s] as usize;
            pos_order[k] = pos_idx[j] as u8;
            s = dp_prev[s] as usize;
        }
        total_cost = dp_cost[full];
    } else {
        // Greedy join ordering for larger rules (> 8 positive atoms).
        planner_mode = PLANNER_MODE_GREEDY;
        let mut cur_vars = hdr.start_vars;
        let mut cur_rows = 1u64;
        let mut used = 0u32;
        for step in 0..n_pos {
            let mut best_j = 0usize;
            let mut best_cost = u64::MAX;
            let mut best_rows = u64::MAX;
            for j in 0..n_pos {
                if ((used >> j) & 1) != 0 {
                    continue;
                }
                let (sc, nr) = price_atom_step(rels, &atoms[pos_idx[j]], cur_rows, cur_vars, step == 0);
                if sc < best_cost || (sc == best_cost && nr < best_rows) {
                    best_cost = sc;
                    best_rows = nr;
                    best_j = j;
                }
            }
            used |= 1u32 << best_j;
            let ai = pos_idx[best_j];
            pos_order[step] = ai as u8;
            total_cost = total_cost.saturating_add(best_cost);
            cur_rows = best_rows;
            cur_vars |= atoms[ai].var_mask;
        }
    }

    // Interleave deferred negative/semi/agg atoms as soon as their variables are bound (or at the end).
    let mut order = [0u8; GPU_PLAN_MAX_ATOMS];
    let mut n_order = 0usize;
    let mut def_used = 0u32;
    let mut bound = hdr.start_vars;
    let mut sim_rows = 1u64;
    let mut sim_cost = 0u64;

    for pi in 0..n_pos {
        let ai = pos_order[pi] as usize;
        let (sc, nr) = price_atom_step(rels, &atoms[ai], sim_rows, bound, pi == 0);
        sim_cost = sim_cost.saturating_add(sc);
        sim_rows = nr;
        bound |= atoms[ai].var_mask;
        order[n_order] = ai as u8;
        n_order += 1;

        // Fire any ready deferred neg/semi/agg atom immediately to prune intermediate rows early!
        for di in 0..n_def {
            if ((def_used >> di) & 1) != 0 {
                continue;
            }
            let dai = def_idx[di];
            if (atoms[dai].var_mask & !bound) == 0 {
                let (dsc, dnr) = price_atom_step(rels, &atoms[dai], sim_rows, bound, false);
                sim_cost = sim_cost.saturating_add(dsc);
                sim_rows = dnr;
                def_used |= 1u32 << di;
                order[n_order] = dai as u8;
                n_order += 1;
            }
        }
    }
    for di in 0..n_def {
        if ((def_used >> di) & 1) == 0 {
            let dai = def_idx[di];
            let (dsc, dnr) = price_atom_step(rels, &atoms[dai], sim_rows, bound, n_order == 0);
            sim_cost = sim_cost.saturating_add(dsc);
            sim_rows = dnr;
            bound |= atoms[dai].var_mask;
            order[n_order] = dai as u8;
            n_order += 1;
        }
    }
    if n_pos == 0 && n_def == 0 {
        sim_rows = u64::from(hdr.total_rows);
        sim_cost = total_cost;
    }

    let placement = choose_placement(
        ops,
        hdr.total_rows,
        hdr.gpu_available != 0,
        (hdr.gpu_frac_ppm as f32) / 1_000_000.0,
    );
    let res = GpuPlanResult {
        order,
        n_order: n_order as u32,
        planner_mode,
        est_rows: sim_rows,
        est_join_cost: sim_cost,
        placement,
    };
    pb.write_result(res);
    res
}
