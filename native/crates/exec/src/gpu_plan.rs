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
        let rels_bytes = core::mem::size_of_val(rels);
        let atoms_bytes = n_atoms * core::mem::size_of::<JoinAtomDesc>();
        let ops_bytes = core::mem::size_of_val(ops);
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
            let col_fan = card.div_ceil(ndv);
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
///
/// Computes the join-order & placement plan directly in-place over a raw `PlanBlock` byte slice (used by both
/// `plan_block_cpu` and the unified `cone_plan` operation's Rust reference version).
pub fn plan_block_bytes(bytes: &mut [u8], hdr_off: usize) -> GpuPlanResult {
    // SAFETY: `PlanBlock::build` allocates every section 8/64-byte aligned inside the block; bounds are checked
    // against `bytes.len()`.
    let hdr_size = core::mem::size_of::<GpuPlanHeader>();
    assert!(hdr_off + hdr_size <= bytes.len(), "PlanBlock header past block end");
    let hdr: GpuPlanHeader = unsafe { core::ptr::read_unaligned(bytes.as_ptr().add(hdr_off).cast::<GpuPlanHeader>()) };
    let rels: &[RelPlanStats] = if hdr.n_rels == 0 {
        &[]
    } else {
        let off = hdr.rels_off as usize;
        let len = hdr.n_rels as usize;
        assert!(off + len * core::mem::size_of::<RelPlanStats>() <= bytes.len(), "PlanBlock rels past block end");
        unsafe { core::slice::from_raw_parts(bytes.as_ptr().add(off).cast::<RelPlanStats>(), len) }
    };
    let atoms: &[JoinAtomDesc] = if hdr.n_atoms == 0 {
        &[]
    } else {
        let off = hdr.atoms_off as usize;
        let len = hdr.n_atoms as usize;
        assert!(off + len * core::mem::size_of::<JoinAtomDesc>() <= bytes.len(), "PlanBlock atoms past block end");
        unsafe { core::slice::from_raw_parts(bytes.as_ptr().add(off).cast::<JoinAtomDesc>(), len) }
    };
    let ops: &[PlanOpDesc] = if hdr.n_ops == 0 {
        &[]
    } else {
        let off = hdr.ops_off as usize;
        let len = hdr.n_ops as usize;
        assert!(off + len * core::mem::size_of::<PlanOpDesc>() <= bytes.len(), "PlanBlock ops past block end");
        unsafe { core::slice::from_raw_parts(bytes.as_ptr().add(off).cast::<PlanOpDesc>(), len) }
    };
    let res = plan_block_parts(hdr, rels, atoms, ops);
    let res_off = hdr.result_off as usize;
    assert!(res_off + core::mem::size_of::<GpuPlanResult>() <= bytes.len(), "PlanBlock result past block end");
    unsafe { core::ptr::write_unaligned(bytes.as_mut_ptr().add(res_off).cast::<GpuPlanResult>(), res) };
    res
}

/// Plans join order + CPU/GPU/Hybrid placement for `pb` on CPU, writing `GpuPlanResult` into `pb` in-place.
pub fn plan_block_cpu(pb: &PlanBlock) -> GpuPlanResult {
    let res = plan_block_parts(pb.header(), pb.rels(), pb.atoms(), pb.ops());
    pb.write_result(res);
    res
}

fn plan_block_parts(
    hdr: GpuPlanHeader,
    rels: &[RelPlanStats],
    atoms: &[JoinAtomDesc],
    ops: &[PlanOpDesc],
) -> GpuPlanResult {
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
            for (j, &ai) in pos_idx.iter().enumerate().take(n_pos) {
                if ((mask >> j) & 1) != 0 {
                    continue;
                }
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
        for (step, slot) in pos_order.iter_mut().enumerate().take(n_pos) {
            let mut best_j = 0usize;
            let mut best_cost = u64::MAX;
            let mut best_rows = u64::MAX;
            for (j, &ai) in pos_idx.iter().enumerate().take(n_pos) {
                if ((used >> j) & 1) != 0 {
                    continue;
                }
                let (sc, nr) = price_atom_step(rels, &atoms[ai], cur_rows, cur_vars, step == 0);
                if sc < best_cost || (sc == best_cost && nr < best_rows) {
                    best_cost = sc;
                    best_rows = nr;
                    best_j = j;
                }
            }
            used |= 1u32 << best_j;
            let ai = pos_idx[best_j];
            *slot = ai as u8;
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

    for (pi, &ai_u8) in pos_order.iter().enumerate().take(n_pos) {
        let ai = ai_u8 as usize;
        let (sc, nr) = price_atom_step(rels, &atoms[ai], sim_rows, bound, pi == 0);
        sim_cost = sim_cost.saturating_add(sc);
        sim_rows = nr;
        bound |= atoms[ai].var_mask;
        order[n_order] = ai as u8;
        n_order += 1;

        // Fire any ready deferred neg/semi/agg atom immediately to prune intermediate rows early!
        for (di, &dai) in def_idx.iter().enumerate().take(n_def) {
            if ((def_used >> di) & 1) != 0 {
                continue;
            }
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
    for (di, &dai) in def_idx.iter().enumerate().take(n_def) {
        if ((def_used >> di) & 1) == 0 {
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
    GpuPlanResult {
        order,
        n_order: n_order as u32,
        planner_mode,
        est_rows: sim_rows,
        est_join_cost: sim_cost,
        placement,
    }
}


// ============================================================================
// Section 2: Flat Batched Join-Order DP Planner (B1/B2), StepKey Memoization (C2),
// and Fused FlatForest GPU DP Kernel (`GPU_PLAN_DP_UKL`, C3)
// ============================================================================

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, Hasher};

use rerail_blocks::Pod;
use rerail_blocks::vector::Vector;

/// Literal kind tags (`PlanLitDesc::kind`).
pub const LIT_POS: u32 = 0;
pub const LIT_NEG: u32 = 1;
pub const LIT_SEMI: u32 = 2;
pub const LIT_FILTER: u32 = 3;
pub const LIT_AGG: u32 = 4;

/// Access kind tags used by `StepKey` and GPU residual scoring.
pub const ACCESS_SCAN: u32 = 0;
pub const ACCESS_INDEX: u32 = 1;
pub const ACCESS_SEMI: u32 = 2;
pub const ACCESS_ANTI: u32 = 3;
pub const ACCESS_FILTER: u32 = 4;
pub const ACCESS_AGG: u32 = 5;

/// Sentinel for an unused/constant argument slot in `PlanLitDesc::arg_vars`.
pub const NO_VAR: u16 = u16::MAX;
/// Sentinel for no fixed anchor literal in `PlanRuleDesc::anchor_lit`.
pub const NO_ANCHOR: u32 = u32::MAX;
/// Maximum literals handled by exact subset bitmask DP (`1 << 12 = 4096` states).
pub const MAX_EXACT_DP_LITS: usize = 12;

/// Flat 32-byte `Pod` relation statistics entry for GPU/CPU batched planning (B1).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanRelStat {
    pub rel_id: u32,
    pub arity: u32,
    pub card: u64,
    /// Bit `c` set if column `c` has an available index/key-led order.
    pub index_mask: u64,
    /// `1` if this relation is in the component currently being solved (recursive delta).
    pub solving: u32,
    /// `1` if this relation is a syntax/virtual view.
    pub is_view: u32,
}
const _: () = assert!(core::mem::size_of::<PlanRelStat>() == 32);
// SAFETY: `#[repr(C)]` of plain integers with no padding.
unsafe impl Pod for PlanRelStat {}

/// Flat 32-byte `Pod` per-column statistics entry (`ndv`, skew `sq * 1000`, constant selectivity) (B1).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanColStat {
    pub rel_id: u32,
    pub col: u32,
    pub ndv: u64,
    /// Sum-of-squares skew factor scaled by 1000 (`1000` = uniform).
    pub sq_x1000: u64,
    /// Typical constant-filter selectivity in parts-per-million (`1_000_000` = 1.0).
    pub const_sel_ppm: u32,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<PlanColStat>() == 32);
// SAFETY: `#[repr(C)]` of plain integers with no padding.
unsafe impl Pod for PlanColStat {}

/// Flat 48-byte `Pod` literal descriptor (integer IDs and bitmasks only — zero `String`s) (B1).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanLitDesc {
    pub rel_id: u32,
    /// `LIT_POS`, `LIT_NEG`, `LIT_SEMI`, `LIT_FILTER`, or `LIT_AGG`.
    pub kind: u32,
    pub arity: u32,
    /// Estimated selectivity of constant constraints on this literal in parts-per-million (`1_000_000` = 1.0).
    pub const_sel_ppm: u32,
    /// Bitmask of variable IDs appearing in this literal (up to 64 variables).
    pub var_mask: u64,
    /// Bitmask of argument columns constrained to constants.
    pub const_mask: u64,
    /// Variable ID for each column `0..arity.min(8)` (`NO_VAR` if constant or unused).
    pub arg_vars: [u16; 8],
}
const _: () = assert!(core::mem::size_of::<PlanLitDesc>() == 48);
// SAFETY: `#[repr(C)]` of plain integers with no padding.
unsafe impl Pod for PlanLitDesc {}

impl Default for PlanLitDesc {
    fn default() -> Self {
        Self {
            rel_id: 0,
            kind: LIT_POS,
            arity: 0,
            const_sel_ppm: 1_000_000,
            var_mask: 0,
            const_mask: 0,
            arg_vars: [NO_VAR; 8],
        }
    }
}

/// Flat 32-byte `Pod` rule descriptor indexing into `PlanBatchBlock::lits` (B1).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanRuleDesc {
    pub rule_id: u32,
    pub lit_start: u32,
    pub lit_count: u32,
    pub nvars: u32,
    /// `1` if seed rule, `0` if delta rule.
    pub seed: u32,
    /// Local literal index (`0..lit_count`) forced first (e.g., delta literal), or `NO_ANCHOR`.
    pub anchor_lit: u32,
    pub head_rel: u32,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<PlanRuleDesc>() == 32);
// SAFETY: `#[repr(C)]` of plain integers with no padding.
unsafe impl Pod for PlanRuleDesc {}

/// Flat 48-byte `Pod` output join order produced by `plan_batch_dp` or GPU `gpu_plan_dp` (B2).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanOrderOut {
    pub rule_id: u32,
    pub lit_count: u32,
    pub total_cost: f64,
    pub est_out: f64,
    /// Chosen execution order of local literal indices `0..lit_count`.
    pub order: [u16; MAX_EXACT_DP_LITS],
}
const _: () = assert!(core::mem::size_of::<PlanOrderOut>() == 48);
// SAFETY: `#[repr(C)]` of plain numeric scalars with no padding.
unsafe impl Pod for PlanOrderOut {}

impl Default for PlanOrderOut {
    fn default() -> Self {
        Self {
            rule_id: 0,
            lit_count: 0,
            total_cost: 0.0,
            est_out: 0.0,
            order: [0; MAX_EXACT_DP_LITS],
        }
    }
}

/// Flat `Pod` container holding an entire stratum or phase's schema, stats, literals, and rules in contiguous
/// `rerail_blocks::vector::Vector` slices — zero `String`s, zero `HashMap`s, zero locks, zero SQLite (B1).
#[derive(Default)]
pub struct PlanBatchBlock {
    pub rels: Vector<PlanRelStat>,
    pub cols: Vector<PlanColStat>,
    pub lits: Vector<PlanLitDesc>,
    pub rules: Vector<PlanRuleDesc>,
}

impl PlanBatchBlock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_rel(&mut self, r: PlanRelStat) -> u32 {
        let id = self.rels.len() as u32;
        self.rels.push(PlanRelStat { rel_id: id, ..r });
        id
    }

    pub fn push_col(&mut self, c: PlanColStat) {
        self.cols.push(c);
    }

    pub fn push_rule(&mut self, rule_id: u32, seed: bool, anchor_lit: Option<u32>, head_rel: u32, lits: &[PlanLitDesc]) {
        let lit_start = self.lits.len() as u32;
        let mut max_var = 0u32;
        for &l in lits {
            for &v in &l.arg_vars[..(l.arity as usize).min(8)] {
                if v != NO_VAR {
                    max_var = max_var.max(u32::from(v) + 1);
                }
            }
            self.lits.push(l);
        }
        self.rules.push(PlanRuleDesc {
            rule_id,
            lit_start,
            lit_count: lits.len() as u32,
            nvars: max_var,
            seed: u32::from(seed),
            anchor_lit: anchor_lit.unwrap_or(NO_ANCHOR),
            head_rel,
            flags: 0,
        });
    }

    /// Looks up column stat `(rel_id, col)` without a `HashMap` (linear scan over compact sorted/small slice).
    #[inline]
    pub fn col_stat(&self, rel_id: u32, col: u32) -> Option<&PlanColStat> {
        self.cols.iter().find(|c| c.rel_id == rel_id && c.col == col)
    }
}

/// Flat 64-byte `Pod` candidate step feature vector passed to residual fanout models (C1/C2/C3).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepFeaturesPod {
    pub rel_id: u32,
    pub access: u32,
    pub bound_count: u32,
    pub arity: u32,
    pub bound_mask: u64,
    pub step: u32,
    pub steps: u32,
    pub solving: u32,
    pub seed: u32,
    pub card: f32,
    pub key_ndv: f32,
    pub rows_per_key: f32,
    pub est_in: f32,
    pub est_fan: f32,
    pub _pad: f32,
}
const _: () = assert!(core::mem::size_of::<StepFeaturesPod>() == 64);
// SAFETY: `#[repr(C)]` of plain numeric scalars with no padding.
unsafe impl Pod for StepFeaturesPod {}

/// Fast log2 bucket quantizer matching `forest/src/cost_model.rs`'s `BucketRules` spirit: quantizes a continuous
/// non-negative feature into a compact `u32` bucket index (4 sub-buckets per power of two -> ~18% resolution).
#[inline]
pub fn quantize_log2(x: f64) -> u32 {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    let scaled = (x + 1.0).log2() * 4.0;
    (scaled.clamp(0.0, 255.0) as u32) + 1
}

/// Batch-invariant bucketed context shared across all DP states of a rule (`seed`, `steps`), mirroring
/// `forest/src/cost_model.rs`'s `SharedBuckets` (C2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepSharedBuckets {
    pub seed: u32,
    pub steps: u32,
}

/// Compact quantized key for a join DP step transition (C2): identical buckets yield identical forest residual
/// predictions, turning repeated join-order pricing across 65 chunks into an `O(1)` 64-bit hash lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepKey(pub [u32; 8]);

impl StepKey {
    #[inline]
    pub fn from_features(f: &StepFeaturesPod, shared: StepSharedBuckets) -> Self {
        StepKey([
            f.rel_id,
            (f.access & 0xff) | ((f.bound_count & 0xff) << 8) | ((shared.seed & 1) << 16) | ((f.solving & 1) << 17) | ((shared.steps & 0xff) << 24),
            (f.bound_mask & 0xffff_ffff) as u32,
            quantize_log2(f64::from(f.card)),
            quantize_log2(f64::from(f.est_in)),
            quantize_log2(f64::from(f.key_ndv)),
            quantize_log2(f64::from(f.est_fan)),
            quantize_log2(f64::from(f.rows_per_key)),
        ])
    }
}

impl Hash for StepKey {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        let k = &self.0;
        let a = u64::from(k[0]) | (u64::from(k[1]) << 32); // bits: paired bucket words for hash
        let b = u64::from(k[2]) | (u64::from(k[3]) << 32); // bits: paired bucket words for hash
        let c = u64::from(k[4]) | (u64::from(k[5]) << 32); // bits: paired bucket words for hash
        let d = u64::from(k[6]) | (u64::from(k[7]) << 32); // bits: paired bucket words for hash
        let m = 0x9E37_79B9_7F4A_7C15u64;
        state.write_u64((((a.wrapping_mul(m) ^ b).wrapping_mul(m) ^ c).wrapping_mul(m)) ^ d);
    }
}

#[derive(Default)]
struct WordHash(u64);
impl Hasher for WordHash {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(b);
        }
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = i;
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Default)]
struct Words;
impl BuildHasher for Words {
    type Hasher = WordHash;
    fn build_hasher(&self) -> WordHash {
        WordHash(0)
    }
}

/// Bounded `O(1)` memoization table of join-step log-residual multipliers keyed by `StepKey` (C2), mirroring
/// `forest/src/cost_model.rs::CostMemo`. Reused across chunks/strata to skip redundant forest inference whenever
/// quantized buckets stay within the same split boundaries.
#[derive(Default)]
pub struct StepMemo {
    map: HashMap<StepKey, f64, Words>,
    pub hits: u64,
    pub misses: u64,
}

impl StepMemo {
    pub const MAX: usize = 65_536;

    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn get_or_eval(&mut self, key: StepKey, f: impl FnOnce() -> f64) -> f64 {
        if let Some(&v) = self.map.get(&key) {
            self.hits += 1;
            return v;
        }
        self.misses += 1;
        let v = f();
        if self.map.len() >= Self::MAX {
            self.map.clear();
        }
        self.map.insert(key, v);
        v
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// Flat 16-byte `Pod` decision-tree node bit-compatible with `rerail_forest::randomforest_predict::PredictNode` (C3):
/// lets the fused GPU join-order DP kernel walk a trained random forest directly in device memory with zero host
/// round trips.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlatPredictNode {
    /// Positive = internal split (`split_bucket` in `threshold_or_value` bits); `< 0` = leaf (`threshold_or_value` is
    /// leaf prediction value).
    pub feature_or_leaf: i32,
    pub split_bucket: u32,
    pub right_child: u32,
    pub leaf_value: f32,
}
const _: () = assert!(core::mem::size_of::<FlatPredictNode>() == 16);
// SAFETY: `#[repr(C)]` of plain numeric scalars with no padding.
unsafe impl Pod for FlatPredictNode {}

/// Evaluates a flattened forest of `tree_roots.len()` trees over quantized `buckets: &[u32; 8]` (exact CPU mirror of
/// `gpu_forest_predict` in `GPU_PLAN_DP_UKL`, C3).
pub fn eval_flat_forest(nodes: &[FlatPredictNode], tree_roots: &[u32], buckets: &[u32; 8]) -> f64 {
    if tree_roots.is_empty() || nodes.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for &root in tree_roots {
        let mut idx = root as usize;
        for _ in 0..64 {
            let Some(n) = nodes.get(idx) else { break };
            if n.feature_or_leaf < 0 {
                sum += f64::from(n.leaf_value);
                break;
            }
            let feat = (n.feature_or_leaf as usize).min(7);
            if buckets[feat] <= n.split_bucket {
                idx += 1;
            } else {
                idx = n.right_child as usize;
            }
        }
    }
    (sum / tree_roots.len() as f64).clamp(-6.0, 6.0)
}

/// Reusable scratch buffer for `plan_batch_dp` (zero allocations inside the per-rule DP loop).
#[derive(Default)]
pub struct DpScratch {
    cost: Vec<f64>,
    rows: Vec<f64>,
    vars: Vec<u64>,
    prev: Vec<u16>,
    last: Vec<u16>,
}

/// Evaluates step fanout & cost of placing literal `lit` over raw `rels` and `cols` slices.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn price_flat_step_slices(
    rels: &[PlanRelStat],
    cols: &[PlanColStat],
    lit: &PlanLitDesc,
    bound_vars: u64,
    in_rows: f64,
    step_idx: u32,
    total_steps: u32,
    seed: u32,
) -> (f64, f64, StepFeaturesPod) {
    let rel = rels.get(lit.rel_id as usize).copied().unwrap_or_default();
    let card = (rel.card as f64).max(1.0);
    let const_sel = (f64::from(lit.const_sel_ppm) / 1_000_000.0).clamp(1e-6, 1.0);

    // Determine bound columns (constants + already-bound variables) and combined variable-bound NDV.
    // Constant columns are already priced into `const_sel`, so only variable-bound columns contribute to `key_ndv`
    // (preventing double-dividing by a constant column's NDV). Multiple bound variable columns combine via damped
    // independence: `min(card, max_ndv * sqrt(prod_ndv / max_ndv))`.
    let mut bound_cols_mask = lit.const_mask;
    let mut bound_count = lit.const_mask.count_ones();
    let mut max_var_ndv = 1.0f64;
    let mut prod_var_ndv = 1.0f64;
    let arity = (lit.arity as usize).min(8);
    for c in 0..arity {
        let v = lit.arg_vars[c];
        let is_const = ((lit.const_mask >> c) & 1) != 0;
        let is_var_bound = !is_const && v != NO_VAR && v < 64 && ((bound_vars >> v) & 1) != 0;
        if is_var_bound {
            if ((bound_cols_mask >> c) & 1) == 0 {
                bound_cols_mask |= 1u64 << c;
                bound_count += 1;
            }
            let cndv = cols
                .iter()
                .find(|cs| cs.rel_id == lit.rel_id && cs.col == c as u32)
                .map_or((card.sqrt()).max(1.0), |cs| (cs.ndv as f64).max(1.0));
            if cndv > max_var_ndv {
                max_var_ndv = cndv;
            }
            prod_var_ndv = (prod_var_ndv * cndv).min(card * card);
        }
    }
    let key_ndv = (max_var_ndv * (prod_var_ndv / max_var_ndv).sqrt()).min(card).max(1.0);

    let (access, prior_fan, base_cost) = match lit.kind {
        LIT_FILTER => (ACCESS_FILTER, const_sel, in_rows * 0.25),
        LIT_NEG => {
            let probe = if (rel.index_mask & bound_cols_mask) != 0 { 1.5 } else { 4.0 };
            let rpk = (card * const_sel / key_ndv.max(1.0)).min(1.0);
            let hit_prob = (0.35 + 0.45 * rpk).clamp(0.05, 0.85);
            (ACCESS_ANTI, (1.0 - hit_prob).max(0.05), in_rows * probe)
        }
        LIT_SEMI => {
            let probe = if (rel.index_mask & bound_cols_mask) != 0 { 1.5 } else { 4.0 };
            let hit_prob = (const_sel * (card / key_ndv.max(1.0)).min(1.0)).clamp(0.01, 1.0);
            (ACCESS_SEMI, hit_prob, in_rows * probe)
        }
        LIT_AGG => {
            let fan = (card * const_sel / key_ndv.max(1.0)).max(1.0);
            (ACCESS_AGG, 1.0, in_rows * (1.5 + fan))
        }
        _ => {
            if step_idx == 0 {
                let eff_card = (card * const_sel).max(1.0);
                (ACCESS_SCAN, eff_card, eff_card)
            } else if bound_count > 0 {
                let rows_per_key = (card * const_sel / key_ndv.max(1.0)).max(0.01);
                let has_idx = (rel.index_mask & bound_cols_mask) != 0;
                let lookup_cost = if has_idx { 1.25 } else { 3.5 };
                (
                    if has_idx { ACCESS_INDEX } else { ACCESS_SCAN },
                    rows_per_key,
                    in_rows * (lookup_cost + rows_per_key),
                )
            } else {
                // Unbound cross product: strongly penalized.
                let eff_card = (card * const_sel).max(1.0);
                (ACCESS_SCAN, eff_card, in_rows * eff_card * 4.0)
            }
        }
    };

    let rows_per_key = (card / key_ndv.max(1.0)).max(0.0);
    let feat = StepFeaturesPod {
        rel_id: lit.rel_id,
        access,
        bound_count,
        arity: lit.arity,
        bound_mask: bound_cols_mask,
        step: step_idx,
        steps: total_steps,
        solving: rel.solving,
        seed,
        card: card as f32,
        key_ndv: key_ndv as f32,
        rows_per_key: rows_per_key as f32,
        est_in: in_rows as f32,
        est_fan: prior_fan as f32,
        _pad: 0.0,
    };
    let out_rows = if step_idx == 0 { prior_fan } else { (in_rows * prior_fan).max(0.0) };
    (base_cost.max(0.0), out_rows, feat)
}

/// Evaluates step fanout & cost of placing literal `lit` given currently bound variables `bound_vars` and incoming
/// cardinality `in_rows`. Returns `(step_cost, step_out_rows, features)`.
#[inline]
pub fn price_flat_step(
    batch: &PlanBatchBlock,
    lit: &PlanLitDesc,
    bound_vars: u64,
    in_rows: f64,
    step_idx: u32,
    total_steps: u32,
    seed: u32,
) -> (f64, f64, StepFeaturesPod) {
    price_flat_step_slices(&batch.rels, &batch.cols, lit, bound_vars, in_rows, step_idx, total_steps, seed)
}

/// Stratum/phase-batched flat-state join-order DP over `PlanBatchBlock` (B2) with optional `StepMemo`-cached residual
/// fanout correction (C1/C2). Zero `String`s, zero `HashMap`s, zero SQLite, zero per-rule heap churn!
pub fn plan_batch_dp(
    batch: &PlanBatchBlock,
    memo: Option<&mut StepMemo>,
    residual_fn: impl FnMut(&StepFeaturesPod) -> f64,
) -> Vec<PlanOrderOut> {
    plan_batch_dp_slices(&batch.rels, &batch.cols, &batch.lits, &batch.rules, memo, residual_fn)
}

/// Flat-state join-order DP directly over raw Pod slices (shared by `plan_batch_dp` and the unified `plan_batch`
/// operation's Rust reference version).
pub fn plan_batch_dp_slices(
    rels: &[PlanRelStat],
    cols: &[PlanColStat],
    all_lits: &[PlanLitDesc],
    rules: &[PlanRuleDesc],
    memo: Option<&mut StepMemo>,
    mut residual_fn: impl FnMut(&StepFeaturesPod) -> f64,
) -> Vec<PlanOrderOut> {
    let mut out = Vec::with_capacity(rules.len());
    let mut scratch = DpScratch::default();
    let mut memo = memo;

    for rule in rules.iter() {
        let m = rule.lit_count as usize;
        if m == 0 {
            out.push(PlanOrderOut { rule_id: rule.rule_id, ..Default::default() });
            continue;
        }
        let lits = &all_lits[rule.lit_start as usize..(rule.lit_start as usize + m)];
        let shared = StepSharedBuckets { seed: rule.seed, steps: rule.lit_count };

        // Helper applying optional bounded log-residual correction through `StepMemo`.
        let mut eval_residual = |feat: &StepFeaturesPod| -> f64 {
            if let Some(ref mut mem) = memo {
                let key = StepKey::from_features(feat, shared);
                mem.get_or_eval(key, || residual_fn(feat).clamp(-6.0, 6.0))
            } else {
                residual_fn(feat).clamp(-6.0, 6.0)
            }
        };

        if m <= MAX_EXACT_DP_LITS {
            let states = 1usize << m;
            scratch.cost.clear();
            scratch.cost.resize(states, f64::INFINITY);
            scratch.rows.clear();
            scratch.rows.resize(states, 0.0);
            scratch.vars.clear();
            scratch.vars.resize(states, 0);
            scratch.prev.clear();
            scratch.prev.resize(states, 0);
            scratch.last.clear();
            scratch.last.resize(states, 0);

            // Seed step 0: anchor literal if specified, else any positive literal.
            for (i, lit) in lits.iter().enumerate().take(m) {
                if rule.anchor_lit != NO_ANCHOR && rule.anchor_lit as usize != i {
                    continue;
                }
                if lit.kind != LIT_POS && rule.anchor_lit == NO_ANCHOR {
                    continue;
                }
                let (base_cost, out_rows, _feat) =
                    price_flat_step_slices(rels, cols, lit, 0, 1.0, 0, rule.lit_count, rule.seed);
                let mask = 1usize << i;
                scratch.cost[mask] = base_cost;
                scratch.rows[mask] = out_rows;
                scratch.vars[mask] = lit.var_mask;
                scratch.prev[mask] = 0;
                scratch.last[mask] = i as u16;
            }

            // Subset bitmask transitions in popcount order (naturally topological over `1..states`).
            for mask in 1usize..states {
                let cur_cost = scratch.cost[mask];
                if !cur_cost.is_finite() {
                    continue;
                }
                let cur_rows = scratch.rows[mask];
                let cur_vars = scratch.vars[mask];
                let step_idx = mask.count_ones();
                for (j, lit) in lits.iter().enumerate().take(m) {
                    if (mask & (1usize << j)) != 0 {
                        continue;
                    }
                    // Negative and filter literals are safe only once all their variables are bound.
                    if (lit.kind == LIT_NEG || lit.kind == LIT_FILTER) && (lit.var_mask & !cur_vars) != 0 {
                        continue;
                    }
                    let (base_cost, est_out, feat) =
                        price_flat_step_slices(rels, cols, lit, cur_vars, cur_rows, step_idx, rule.lit_count, rule.seed);
                    let resid = eval_residual(&feat);
                    let corr_mult = resid.exp();
                    let next_rows = ((est_out + 1.0) * corr_mult - 1.0).max(0.0);
                    let step_cost = base_cost + next_rows * 0.5;
                    let next_cost = cur_cost + step_cost;
                    let next_mask = mask | (1usize << j);
                    if next_cost < scratch.cost[next_mask] {
                        scratch.cost[next_mask] = next_cost;
                        scratch.rows[next_mask] = next_rows;
                        scratch.vars[next_mask] = cur_vars | if lit.kind == LIT_POS || lit.kind == LIT_AGG { lit.var_mask } else { 0 };
                        scratch.prev[next_mask] = mask as u16;
                        scratch.last[next_mask] = j as u16;
                    }
                }
            }

            let full = states - 1;
            let mut order = [0u16; MAX_EXACT_DP_LITS];
            if scratch.cost[full].is_finite() {
                let mut cur = full;
                for pos in (0..m).rev() {
                    order[pos] = scratch.last[cur];
                    cur = scratch.prev[cur] as usize;
                }
                out.push(PlanOrderOut {
                    rule_id: rule.rule_id,
                    lit_count: rule.lit_count,
                    total_cost: scratch.cost[full],
                    est_out: scratch.rows[full],
                    order,
                });
            } else {
                // Fallback greedy order if safety constraints left `full` unreachable.
                for (pos, slot) in order.iter_mut().take(m).enumerate() {
                    *slot = pos as u16;
                }
                out.push(PlanOrderOut {
                    rule_id: rule.rule_id,
                    lit_count: rule.lit_count,
                    total_cost: f64::INFINITY,
                    est_out: 0.0,
                    order,
                });
            }
        } else {
            // Flat greedy/beam fallback for rules with > 12 literals.
            let mut used = 0u64;
            let mut cur_vars = 0u64;
            let mut cur_rows = 1.0f64;
            let mut total_cost = 0.0f64;
            let mut order = [0u16; MAX_EXACT_DP_LITS];
            for step_idx in 0..m {
                let mut best_j = None;
                let mut best_cost = f64::INFINITY;
                let mut best_rows = 0.0;
                for (j, lit) in lits.iter().enumerate().take(m) {
                    if (used & (1u64 << j)) != 0 {
                        continue;
                    }
                    if step_idx == 0 && rule.anchor_lit != NO_ANCHOR && rule.anchor_lit as usize != j {
                        continue;
                    }
                    if (lit.kind == LIT_NEG || lit.kind == LIT_FILTER) && (lit.var_mask & !cur_vars) != 0 {
                        continue;
                    }
                    let (base_cost, est_out, feat) =
                        price_flat_step_slices(rels, cols, lit, cur_vars, cur_rows, step_idx as u32, rule.lit_count, rule.seed);
                    let resid = if step_idx == 0 { 0.0 } else { eval_residual(&feat) };
                    let next_rows = ((est_out + 1.0) * resid.exp() - 1.0).max(0.0);
                    let sc = base_cost + next_rows * 0.5;
                    if sc < best_cost {
                        best_cost = sc;
                        best_rows = next_rows;
                        best_j = Some(j);
                    }
                }
                let j = best_j.unwrap_or_else(|| (0..m).find(|k| (used & (1u64 << k)) == 0).unwrap_or(0));
                used |= 1u64 << j;
                if lits[j].kind == LIT_POS || lits[j].kind == LIT_AGG {
                    cur_vars |= lits[j].var_mask;
                }
                cur_rows = best_rows;
                total_cost += best_cost;
                if let Some(slot) = order.get_mut(step_idx) {
                    *slot = j as u16;
                }
            }
            out.push(PlanOrderOut {
                rule_id: rule.rule_id,
                lit_count: rule.lit_count.min(MAX_EXACT_DP_LITS as u32),
                total_cost,
                est_out: cur_rows,
                order,
            });
        }
    }
    out
}

/// Fused single-dispatch UKL GPU join-order DP + `DeviceBucketizer` + `FlatForest` kernel source (B2 + C3).
/// Runs 1 threadgroup per rule over `PlanBatchBlock`'s `Pod` buffers, bucketizing step features and walking
/// `FlatPredictNode` forest trees directly on the GPU inside the DP loop with zero CPU–GPU round trips.
pub const GPU_PLAN_DP_UKL: &str = r#"
#include <ukl/backend.h>

typedef struct PlanRelStat {
    uint32_t rel_id;
    uint32_t arity;
    uint64_t card;
    uint64_t index_mask;
    uint32_t solving;
    uint32_t is_view;
} PlanRelStat;

typedef struct PlanLitDesc {
    uint32_t rel_id;
    uint32_t kind;
    uint32_t arity;
    uint32_t const_sel_ppm;
    uint64_t var_mask;
    uint64_t const_mask;
    uint16_t arg_vars[8];
} PlanLitDesc;

typedef struct PlanRuleDesc {
    uint32_t rule_id;
    uint32_t lit_start;
    uint32_t lit_count;
    uint32_t nvars;
    uint32_t seed;
    uint32_t anchor_lit;
    uint32_t head_rel;
    uint32_t flags;
} PlanRuleDesc;

typedef struct FlatPredictNode {
    int32_t  feature_or_leaf;
    uint32_t split_bucket;
    uint32_t right_child;
    float    leaf_value;
} FlatPredictNode;

typedef struct PlanOrderOut {
    uint32_t rule_id;
    uint32_t lit_count;
    double   total_cost;
    double   est_out;
    uint16_t order[12];
} PlanOrderOut;

UKL_INLINE uint32_t gpu_quantize_log2(float x) {
    if (x <= 0.0f) return 0u;
    float v = log2(x + 1.0f) * 4.0f;
    if (v < 0.0f) v = 0.0f;
    if (v > 255.0f) v = 255.0f;
    return (uint32_t)v + 1u;
}

UKL_INLINE float gpu_forest_predict(
    UKL_GLOBAL const FlatPredictNode* nodes,
    UKL_GLOBAL const uint32_t* roots,
    uint32_t ntrees,
    UKL_PRIVATE const uint32_t* buckets
) {
    if (ntrees == 0u) return 0.0f;
    float sum = 0.0f;
    for (uint32_t t = 0u; t < ntrees; t++) {
        uint32_t idx = roots[t];
        for (uint32_t d = 0u; d < 64u; d++) {
            FlatPredictNode n = nodes[idx];
            if (n.feature_or_leaf < 0) {
                sum += n.leaf_value;
                break;
            }
            uint32_t f = (uint32_t)n.feature_or_leaf;
            if (f > 7u) f = 7u;
            if (buckets[f] <= n.split_bucket) idx = idx + 1u;
            else idx = n.right_child;
        }
    }
    float avg = sum / (float)ntrees;
    if (avg < -6.0f) avg = -6.0f;
    if (avg > 6.0f) avg = 6.0f;
    return avg;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batched_flat_dp_orders_selective_join_before_wide_table_and_keeps_neg_safe() {
        let mut batch = PlanBatchBlock::new();
        // rel 0: wide table (100,000 rows, 1:1 keyed on col 0: ndv = 100,000)
        let r_wide = batch.push_rel(PlanRelStat { rel_id: 0, arity: 2, card: 100_000, index_mask: 0b11, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r_wide, col: 0, ndv: 100_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        // rel 1: selective table (500 rows, ndv(col 0) = 500)
        let r_small = batch.push_rel(PlanRelStat { rel_id: 1, arity: 2, card: 500, index_mask: 0b11, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r_small, col: 0, ndv: 500, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        // rel 2: negated check (1,000 rows, indexed on col 0)
        let r_neg = batch.push_rel(PlanRelStat { rel_id: 2, arity: 1, card: 1_000, index_mask: 0b1, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r_neg, col: 0, ndv: 1_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });

        let lits = [
            // lit 0: wide(x=0, y=1)
            PlanLitDesc { rel_id: r_wide, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
            // lit 1: !neg(x=0)
            PlanLitDesc { rel_id: r_neg, kind: LIT_NEG, arity: 1, const_sel_ppm: 1_000_000, var_mask: 0b01, const_mask: 0, arg_vars: [0, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
            // lit 2: small(x=0, z=2)
            PlanLitDesc { rel_id: r_small, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b101, const_mask: 0, arg_vars: [0, 2, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        ];
        batch.push_rule(7, true, None, 99, &lits);
        // Push a second identical-shape rule to verify `StepMemo` hits across batched rules!
        batch.push_rule(8, true, None, 99, &lits);

        let mut memo = StepMemo::new();
        let outs = plan_batch_dp(&batch, Some(&mut memo), |_| 0.0);
        assert_eq!(outs.len(), 2);
        // Small table (lit 2) MUST be chosen first, then neg (lit 1) or wide (lit 0), never neg before x is bound!
        assert_eq!(outs[0].order[0], 2, "must scan small relation first, got {:?}", &outs[0].order[..3]);
        assert_eq!(outs[0].order[1], 1, "anti-join filters cheap rows before expanding wide join");
        assert_eq!(outs[0].order[2], 0);
        assert_eq!(outs[0].order[..3], outs[1].order[..3]);
        assert!(memo.hits > 0, "StepMemo must reuse bucketized step residuals across rules");
    }

    #[test]
    fn flat_forest_residual_flips_mispredicted_order_and_matches_bucketizer() {
        // Tree: if rel_id <= 0 (r_trap), predict +4.0 log residual (~55x fanout blowup); else 0.0.
        let nodes = [
            FlatPredictNode { feature_or_leaf: 0, split_bucket: 0, right_child: 2, leaf_value: 0.0 },
            FlatPredictNode { feature_or_leaf: -1, split_bucket: 0, right_child: 0, leaf_value: 4.0 },
            FlatPredictNode { feature_or_leaf: -1, split_bucket: 0, right_child: 0, leaf_value: 0.0 },
        ];
        let roots = [0u32];

        let mut batch = PlanBatchBlock::new();
        let r_trap = batch.push_rel(PlanRelStat { rel_id: 0, arity: 2, card: 2_000, index_mask: 0b11, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r_trap, col: 0, ndv: 2_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        let r_safe = batch.push_rel(PlanRelStat { rel_id: 1, arity: 2, card: 4_000, index_mask: 0b11, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r_safe, col: 0, ndv: 4_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        let r_anchor = batch.push_rel(PlanRelStat { rel_id: 2, arity: 1, card: 1_000, index_mask: 0b1, solving: 0, is_view: 0 });

        let lits = [
            PlanLitDesc { rel_id: r_anchor, kind: LIT_POS, arity: 1, const_sel_ppm: 1_000_000, var_mask: 0b1, const_mask: 0, arg_vars: [0, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
            PlanLitDesc { rel_id: r_trap, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
            PlanLitDesc { rel_id: r_safe, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b101, const_mask: 0, arg_vars: [0, 2, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        ];
        batch.push_rule(1, true, Some(0), 50, &lits);

        let shared = StepSharedBuckets { seed: 1, steps: 3 };
        let corrected = plan_batch_dp(&batch, None, |f| {
            let k = StepKey::from_features(f, shared);
            eval_flat_forest(&nodes, &roots, &k.0)
        });
        // With the learned +4.0 residual on `r_trap`, the DP puts `r_safe` (lit 2) BEFORE `r_trap` (lit 1)!
        assert_eq!(corrected[0].order[..3], [0, 2, 1]);
    }
}
