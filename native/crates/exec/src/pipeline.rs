//! JIT-compatible chunk pipeline and cone execution IR (`ConePlan`, `PipelinePlan`, `OpPlan`, `SinkPlan`, `FlatChunk`,
//! `JitRegistry`).
//!
//! One plain, hashable IR serves three execution tiers over the same `RunAt` and `LocalRels` runtime:
//! 1. Monomorphic AOT `BUILT` classes (`rerail-join-classes`) for single rules whose shape is pre-compiled;
//! 2. Generic chunk-at-a-time pipeline runner (runs any single rule or multi-rule cone—chains, streamed edges,
//!    diamonds, internal recursion—with per-chunk dispatch and optional step-level JIT kernels `StepJitFn`);
//! 3. Whole-cone JIT (`ConeJitFn`, keyed by `ConePlan::digest`) over the exact same `#[repr(C)] FlatChunk` and
//!    `LocalRels` block/order pointers.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use rerail_join_forms::{Emit, Form};
use rerail_logic_core::code_rule_dsl::logic::analysis::scalars::Kind as ScalarKind;

use crate::rule::{Key, Of, Src, Step, Term};
use crate::spec::Source;
use crate::{CompPlan, Gate, HeadInfo, HeadRole, ProducerWrite, Request, Unfit};

/// Row-id window `[lo..hi)` restricting a root `Scan` for morsel / hybrid CPU+GPU partitioning over shared blocks.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScanWindow {
    pub lo: u32,
    pub hi: u32,
}

impl ScanWindow {
    /// Full unfiltered scan window covering every row.
    pub const ALL: Self = ScanWindow { lo: 0, hi: u32::MAX };

    #[inline]
    pub fn clamp(self, start: u32, end: u32) -> (u32, u32) {
        let lo = start.max(self.lo);
        let hi = end.min(self.hi);
        if lo >= hi { (lo, lo) } else { (lo, hi) }
    }
}

/// Execution placement target produced by `choose_placement` (C-ABI constants shared with GPU UKL planning kernels).
pub const PLACEMENT_CPU: u32 = 0;
pub const PLACEMENT_GPU: u32 = 1;
pub const PLACEMENT_HYBRID: u32 = 2;

/// Flat 32-byte C-ABI operator descriptor for GPU-capable cost estimation & placement planning over shared blocks
/// (`rerail_blocks::vector::Vector<PlanOpDesc>`), matching `abstraction-design` P1–P9.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanOpDesc {
    /// `0=Scan, 1=Probe, 2=Semi, 3=Anti, 4=Filter, 5=Map, 6=Agg, 7=TapeAxis, 8=AstMatch, 9=Other`.
    pub op_tag: u32,
    /// Input / probed relation row count (`0` for non-relation ops).
    pub src_rows: u32,
    /// Estimated selectivity in parts-per-million (`1_000_000` = 1.0x).
    pub sel_ppm: u32,
    /// Operator arity / key count.
    pub arity: u32,
    /// `1` if this operator lowers to a GPU UKL kernel, `0` otherwise.
    pub gpu_capable: u32,
    pub _pad: u32,
    /// Estimated per-input-row work weight.
    pub cost_weight: u64,
}
const _: () = assert!(core::mem::size_of::<PlanOpDesc>() == 32);
// SAFETY: `PlanOpDesc` is `#[repr(C)]` with only integer fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for PlanOpDesc {}

/// Flat C-ABI placement decision computed over `PlanOpDesc` arrays (CPU or GPU planning).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlacementDecision {
    /// `PLACEMENT_CPU` (0), `PLACEMENT_GPU` (1), or `PLACEMENT_HYBRID` (2).
    pub target: u32,
    /// For `PLACEMENT_HYBRID`, GPU executes `[0..split)` and CPU executes `[split..total_rows)` simultaneously.
    pub split: u32,
    pub est_cpu_cost: u64,
    pub est_gpu_cost: u64,
}

/// Measured/learned cost-model parameters for `choose_placement_with` (B3 / C2): replaces hardcoded linear constants
/// (`16_384`, `2_048`, `step_work / 8`) with live wall-time, host-CPU, device-latency, wave-amortization, and
/// machine-load pricing aligned with `rerail_accel::price::Prices::choose_host` and `rerail_forest::cost_model::CostModel`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacementModel {
    /// Fixed GPU command-buffer submission wall latency in microseconds (e.g. ~200 µs on Metal; amortized across
    /// `wave_batch_size` cones when batched via `GpuConeWave`).
    pub gpu_dispatch_us: f64,
    /// Host CPU time consumed by submitting a GPU command buffer, in microseconds (e.g. ~85 µs on Metal).
    pub host_cpu_dispatch_us: f64,
    /// Predicted CPU wall nanoseconds per operator work unit (scaled by `machine_load`).
    pub cpu_ns_per_unit: f64,
    /// Predicted GPU device nanoseconds per operator work unit.
    pub gpu_ns_per_unit: f64,
    /// Live host CPU slowdown factor (`load / cores`, >= 1.0): shifts hybrid split toward GPU under load.
    pub machine_load: f64,
    /// Weight on host CPU time relative to wall time (`Qos::Utility` / `choose_host` pressure).
    pub host_cpu_weight: f64,
    /// Number of independent cones batched into the same GPU wave (`Pass`) to amortize `gpu_dispatch_us`.
    pub wave_batch_size: u32,
    /// Minimum root scan rows before splitting a cone across simultaneous CPU+GPU workers.
    pub hybrid_min_rows: u32,
}

impl Default for PlacementModel {
    fn default() -> Self {
        Self {
            // Calibrated to Metal release measurements (`accel/src/price.rs:36`): 200 µs wall, 85 µs host CPU.
            gpu_dispatch_us: 200.0,
            host_cpu_dispatch_us: 85.0,
            cpu_ns_per_unit: 12.0,
            gpu_ns_per_unit: 1.5,
            machine_load: 1.0,
            host_cpu_weight: 0.25,
            wave_batch_size: 1,
            hybrid_min_rows: 2_048,
        }
    }
}

impl PlacementModel {
    /// Constructs a `PlacementModel` directly from `CostModel` / `Prices` predicted CPU and GPU wall/host-CPU times
    /// (in seconds) for a reference workload of `ref_units` work units under live `machine_load`.
    pub fn from_predictions(
        cpu_wall_s: f64,
        gpu_wall_s: f64,
        gpu_host_cpu_s: f64,
        ref_units: f64,
        machine_load: f64,
        wave_batch_size: u32,
    ) -> Self {
        let units = ref_units.max(1.0);
        let load = machine_load.max(1.0);
        let dispatch_us = (gpu_wall_s * 1e6).min(200.0).max(8.0);
        let gpu_work_us = (gpu_wall_s * 1e6 - dispatch_us).max(1.0);
        Self {
            gpu_dispatch_us: dispatch_us,
            host_cpu_dispatch_us: (gpu_host_cpu_s * 1e6).clamp(1.0, 500.0),
            cpu_ns_per_unit: ((cpu_wall_s * 1e9) / (units * load)).max(0.05),
            gpu_ns_per_unit: ((gpu_work_us * 1e3) / units).max(0.01),
            machine_load: load,
            host_cpu_weight: 0.25,
            wave_batch_size: wave_batch_size.max(1),
            hybrid_min_rows: 2_048,
        }
    }

    /// Computes the equilibrium GPU share `alpha in (0, 1)` where simultaneous CPU+GPU execution finishes both halves
    /// at the same wall time: `dispatch_eff + alpha * gpu_work == (1 - alpha) * cpu_work`.
    pub fn equilibrium_gpu_fraction(&self, total_work_units: f64) -> f32 {
        let batch = f64::from(self.wave_batch_size.max(1));
        let dispatch_us = self.gpu_dispatch_us / batch;
        let cpu_us = total_work_units * self.cpu_ns_per_unit * self.machine_load.max(1.0) * 1e-3;
        let gpu_us = total_work_units * self.gpu_ns_per_unit * 1e-3;
        if cpu_us <= dispatch_us || (cpu_us + gpu_us) <= 0.0 {
            return 0.0;
        }
        ((cpu_us - dispatch_us) / (cpu_us + gpu_us)).clamp(0.0, 1.0) as f32
    }
}

/// Pure flat-array cost & placement planner over `PlanOpDesc` slices parameterized by a live `PlacementModel` (B3/C2).
/// When `gpu_fraction_override` is `None`, dynamically picks CPU, GPU, or the exact equilibrium Hybrid CPU+GPU split!
pub fn choose_placement_with(
    descs: &[PlanOpDesc],
    total_rows: u32,
    gpu_available: bool,
    gpu_fraction_override: Option<f32>,
    model: &PlacementModel,
) -> PlacementDecision {
    let mut cur_rows = u64::from(total_rows);
    let mut work_units = 0u64;
    let mut all_gpu = !descs.is_empty();
    for d in descs {
        if d.gpu_capable == 0 {
            all_gpu = false;
        }
        let step_work = cur_rows.saturating_mul(d.cost_weight.max(1));
        work_units = work_units.saturating_add(step_work);
        cur_rows = cur_rows.saturating_mul(u64::from(d.sel_ppm)) / 1_000_000;
        if cur_rows == 0 && total_rows > 0 {
            cur_rows = 1;
        }
    }
    let batch = f64::from(model.wave_batch_size.max(1));
    let load = model.machine_load.max(1.0);
    // Express predicted costs in nanoseconds (wall + weighted host CPU) as integer C-ABI `u64`s.
    let cpu_wall_ns = (work_units as f64) * model.cpu_ns_per_unit * load;
    let gpu_dispatch_ns = (model.gpu_dispatch_us * 1e3) / batch;
    let gpu_host_ns = (model.host_cpu_dispatch_us * 1e3) / batch;
    let gpu_wall_ns = gpu_dispatch_ns + (work_units as f64) * model.gpu_ns_per_unit;
    let cpu_obj = cpu_wall_ns * (1.0 + model.host_cpu_weight);
    let gpu_obj = gpu_wall_ns + gpu_host_ns * model.host_cpu_weight;
    let cpu_cost = cpu_obj.round().max(0.0) as u64;
    let gpu_cost = gpu_obj.round().max(1.0) as u64;

    if !gpu_available || !all_gpu || total_rows == 0 {
        return PlacementDecision { target: PLACEMENT_CPU, split: 0, est_cpu_cost: cpu_cost, est_gpu_cost: gpu_cost };
    }
    let frac = match gpu_fraction_override {
        Some(f) => f.clamp(0.0, 1.0),
        None => {
            if gpu_cost >= cpu_cost {
                0.0
            } else if total_rows < model.hybrid_min_rows {
                1.0
            } else {
                model.equilibrium_gpu_fraction(work_units as f64)
            }
        }
    };
    if frac <= 0.0 {
        return PlacementDecision { target: PLACEMENT_CPU, split: 0, est_cpu_cost: cpu_cost, est_gpu_cost: gpu_cost };
    }
    if frac >= 0.999 {
        return PlacementDecision { target: PLACEMENT_GPU, split: total_rows, est_cpu_cost: cpu_cost, est_gpu_cost: gpu_cost };
    }
    if total_rows < model.hybrid_min_rows {
        let target = if gpu_cost < cpu_cost { PLACEMENT_GPU } else { PLACEMENT_CPU };
        let split = if target == PLACEMENT_GPU { total_rows } else { 0 };
        return PlacementDecision { target, split, est_cpu_cost: cpu_cost, est_gpu_cost: gpu_cost };
    }
    let split = ((total_rows as f64) * f64::from(frac)).round() as u32;
    let split = split.clamp(1, total_rows.saturating_sub(1));
    PlacementDecision { target: PLACEMENT_HYBRID, split, est_cpu_cost: cpu_cost, est_gpu_cost: gpu_cost }
}

/// Pure flat-array cost & placement planner over `PlanOpDesc` slices (identical logic on CPU or GPU planning kernel).
pub fn choose_placement(
    descs: &[PlanOpDesc],
    total_rows: u32,
    gpu_available: bool,
    gpu_fraction: f32,
) -> PlacementDecision {
    choose_placement_with(descs, total_rows, gpu_available, Some(gpu_fraction), &PlacementModel::default())
}

/// Chunk width (rows per batch), matching `rerail_join_chunk::CHUNK`.
pub const CHUNK: usize = 256;
/// Number of `u64` live-mask words per chunk (`256 / 64 = 4`).
pub const LIVE_WORDS: usize = CHUNK / 64;

/// C-ABI flat columnar chunk buffer shared between Rust step kernels, step-level JIT (`StepJitFn`), and whole-cone
/// JIT (`ConeJitFn`).
///
/// Column `s`, lane `r` lives at `cols[s * CHUNK + r]`. Lane `r` is active iff `(live[r >> 6] >> (r & 63)) & 1 != 0`.
#[repr(C)]
pub struct FlatChunk {
    pub cols: *mut i64,
    pub live: [u64; LIVE_WORDS],
    pub len: u32,
    pub nslots: u32,
}

impl FlatChunk {
    #[inline]
    pub fn clear(&mut self) {
        self.live = [0; LIVE_WORDS];
        self.len = 0;
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.live == [0; LIVE_WORDS]
    }

    #[inline]
    pub fn is_full(&self) -> bool {
        self.len as usize >= CHUNK
    }

    #[inline]
    pub fn live_count(&self) -> usize {
        self.live.iter().map(|w| w.count_ones() as usize).sum()
    }

    #[inline]
    pub fn set_live_prefix(&mut self, n: usize) {
        debug_assert!(n <= CHUNK);
        self.len = n as u32;
        for wi in 0..LIVE_WORDS {
            let base = wi * 64;
            self.live[wi] = if base >= n {
                0
            } else if base + 64 <= n {
                u64::MAX
            } else {
                (1u64 << (n - base)) - 1
            };
        }
    }

    #[inline]
    pub fn set_live(&mut self, lane: usize) {
        debug_assert!(lane < CHUNK);
        self.live[lane >> 6] |= 1u64 << (lane & 63);
        if lane as u32 >= self.len {
            self.len = lane as u32 + 1;
        }
    }

    #[inline]
    pub fn clear_live(&mut self, lane: usize) {
        debug_assert!(lane < CHUNK);
        self.live[lane >> 6] &= !(1u64 << (lane & 63));
    }

    #[inline]
    pub fn get(&self, slot: usize, lane: usize) -> i64 {
        debug_assert!(slot < self.nslots as usize && lane < CHUNK);
        // SAFETY: `ChunkBuf` backs `cols` with `nslots * CHUNK` initialized `i64`s.
        unsafe { *self.cols.add(slot * CHUNK + lane) }
    }

    #[inline]
    pub fn set(&mut self, slot: usize, lane: usize, val: i64) {
        debug_assert!(slot < self.nslots as usize && lane < CHUNK);
        // SAFETY: `ChunkBuf` backs `cols` with `nslots * CHUNK` initialized `i64`s.
        unsafe { *self.cols.add(slot * CHUNK + lane) = val };
    }

    #[inline]
    pub fn col(&self, slot: usize) -> &[i64] {
        debug_assert!(slot < self.nslots as usize);
        // SAFETY: `ChunkBuf` backs `cols` with `nslots * CHUNK` initialized `i64`s.
        unsafe { std::slice::from_raw_parts(self.cols.add(slot * CHUNK), CHUNK) }
    }

    #[inline]
    pub fn col_mut(&mut self, slot: usize) -> &mut [i64] {
        debug_assert!(slot < self.nslots as usize);
        // SAFETY: `ChunkBuf` backs `cols` with `nslots * CHUNK` initialized `i64`s.
        unsafe { std::slice::from_raw_parts_mut(self.cols.add(slot * CHUNK), CHUNK) }
    }

    #[inline]
    pub fn copy_lane_from(&mut self, dst_lane: usize, src: &FlatChunk, src_lane: usize, slots: usize) {
        debug_assert!(dst_lane < CHUNK && src_lane < CHUNK && slots <= self.nslots as usize && slots <= src.nslots as usize);
        for s in 0..slots {
            self.set(s, dst_lane, src.get(s, src_lane));
        }
        self.set_live(dst_lane);
    }

    #[inline]
    pub fn for_each_live(&self, mut f: impl FnMut(usize)) {
        for (wi, &word) in self.live.iter().enumerate() {
            let mut m = word;
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                f(base + b);
            }
        }
    }
}

thread_local! {
    /// Per-thread pool of reusable `ChunkBuf` backing buffers, avoiding repeated 16–32 KB heap alloc + zero-fill
    /// across pipelines and nested probe steps.
    static CHUNK_POOL: std::cell::RefCell<Vec<Vec<i64>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Safe RAII owner of a `FlatChunk`'s columnar backing storage.
pub struct ChunkBuf {
    data: Vec<i64>,
    chunk: FlatChunk,
}

impl ChunkBuf {
    pub fn new(nslots: usize) -> Self {
        let slots = nslots.max(1);
        let need = slots * CHUNK;
        let mut data = CHUNK_POOL.with(|p| p.borrow_mut().pop()).unwrap_or_default();
        if data.len() < need {
            data.resize(need, 0);
        }
        let chunk = FlatChunk {
            cols: data.as_mut_ptr(),
            live: [0; LIVE_WORDS],
            len: 0,
            nslots: slots as u32,
        };
        ChunkBuf { data, chunk }
    }

    #[inline]
    pub fn as_chunk(&self) -> &FlatChunk {
        &self.chunk
    }

    #[inline]
    pub fn as_chunk_mut(&mut self) -> &mut FlatChunk {
        self.chunk.cols = self.data.as_mut_ptr();
        &mut self.chunk
    }
}

impl Drop for ChunkBuf {
    fn drop(&mut self) {
        const MAX_POOL: usize = 16;
        const MAX_KEEP: usize = 64 * CHUNK;
        let cap = self.data.capacity();
        if cap == 0 || cap > MAX_KEEP {
            return;
        }
        let buf = std::mem::take(&mut self.data);
        let _ = CHUNK_POOL.try_with(|p| {
            let mut pool = p.borrow_mut();
            if pool.len() < MAX_POOL {
                pool.push(buf);
            }
        });
    }
}

/// Step-level JIT kernel C ABI: transforms `chunk` in place (filters, maps, fused row programs) and returns the
/// remaining live lane count (`0` means skip downstream steps).
pub type StepJitFn = unsafe extern "C" fn(step_ctx: *mut u8, chunk: *mut FlatChunk) -> u32;

/// Whole-cone JIT kernel C ABI: executes a compiled `ConePlan` over `cone_ctx` and returns `0` on success.
pub type ConeJitFn = unsafe extern "C" fn(cone_ctx: *mut u8) -> i32;

/// Native continuation invoked by `JitConeVtable::probe_expand` on each filled child chunk after an expanding `Probe`.
pub type JitContFn = unsafe extern "C" fn(vtable: *mut u8, chunk: *mut FlatChunk) -> i32;

/// Non-generic C-ABI vtable passed to Cranelift-compiled whole-cone JIT kernels (`compile_cone`), allowing
/// monomorphized native cone code to drive scans, probes, head emits, and round advancement over any `RunAt` without
/// knowing concrete `R`.
#[repr(C)]
pub struct JitConeVtable {
    /// Opaque pointer to `ConeRuntimeCtx<'_, R>`.
    pub ctx: *mut u8,
    /// Caller-owned reusable `FlatChunk` backed by `ChunkBuf::new(max_slots)`.
    pub chunk: *mut FlatChunk,
    /// Fills `chunk` with up to `CHUNK` rows from root pipeline `pi`'s `Scan` starting at `*cursor` (updating `*cursor`).
    /// Returns the number of live rows placed (`0` when scan is exhausted, `-1` on error).
    pub scan_next: unsafe extern "C" fn(ctx: *mut u8, pi: u32, cursor: *mut u64, chunk: *mut FlatChunk) -> i32,
    /// Executes an in-place `Semi` or `Anti` probe at `(pi, op_idx)` over `chunk`, returning remaining live lane count.
    pub semi_anti: unsafe extern "C" fn(ctx: *mut u8, pi: u32, op_idx: u32, chunk: *mut FlatChunk) -> i32,
    /// Executes an expanding inner `Probe` at `(pi, op_idx)` over `chunk`, invoking `cont(vtable, child_chunk)` on
    /// each filled child chunk. Returns `0` on success, `-1` on error.
    pub probe_expand: unsafe extern "C" fn(
        vtable: *mut u8,
        pi: u32,
        op_idx: u32,
        chunk: *const FlatChunk,
        cont: JitContFn,
    ) -> i32,
    /// Emits all live rows of `chunk` into root pipeline `pi`'s `SinkPlan::Head`. Returns `0` on success, `-1` on error.
    pub emit_head: unsafe extern "C" fn(ctx: *mut u8, pi: u32, chunk: *const FlatChunk) -> i32,
    /// Advances `ctx.locals` after an acyclic stage. Returns `0` on success.
    pub advance_all: unsafe extern "C" fn(ctx: *mut u8) -> i32,
    /// Resolves `TapeHandle` for `tape_id` into `*out`. Returns `1` if found, `0` if absent.
    pub tape_handle: unsafe extern "C" fn(ctx: *mut u8, tape_id: u32, out: *mut TapeHandle) -> i32,
    /// Expands an expanding `OpPlan::TapeAxis` (`Children`/`Descendants`/`Ancestors`) at `(pi, op_idx)` into child
    /// `FlatChunk`s, invoking Cranelift continuation `cont(vtable, child_chunk)` on every filled batch.
    pub tape_expand: unsafe extern "C" fn(
        vtable: *mut u8,
        pi: u32,
        op_idx: u32,
        chunk: *const FlatChunk,
        cont: JitContFn,
    ) -> i32,
    /// Executes a branching `OpPlan::AstMatch` at `(pi, op_idx)` over `TapeView`, emitting matches into child
    /// `FlatChunk`s and invoking Cranelift continuation `cont(vtable, child_chunk)` on every filled batch.
    pub ast_match: unsafe extern "C" fn(
        vtable: *mut u8,
        pi: u32,
        op_idx: u32,
        chunk: *const FlatChunk,
        cont: JitContFn,
    ) -> i32,
}

/// Per-code metadata matching `DeviceCode` / language code tables so `OpPlan::TapeAxis` and `OpPlan::AstMatch` check
/// `kind`, `field`, and `flags` (bit 0 = named) in O(1) on both CPU JIT and GPU UKL without tree-sitter or SQLite.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TapeCode {
    pub kind: u16,
    pub field: u16,
    /// Bit 0 = named, bit 1 = extra, bit 2 = missing, bit 3 = error (matching `rerail_compiler::program`).
    pub flags: u8,
    pub _pad: [u8; 3],
}

/// C-ABI shared handle to a document's tape in memory (format 16, 16z, or 17), matching `rerail_reads::view::TapeView`
/// and `rerail_clif::reads` (`Family::Tape`) so Rust, Cranelift CLIF JIT, and GPU UKL read the exact same tape bytes
/// zero-copy.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TapeHandle {
    pub bytes_ptr: *const u8,
    pub bytes_len: usize,
    pub view: *const rerail_reads::view::TapeView,
    pub cache: *const u8,
    pub codes_ptr: *const TapeCode,
    pub codes_len: u32,
    pub node_base: u32,
    pub doc_id: i64,
}

impl Default for TapeHandle {
    fn default() -> Self {
        TapeHandle {
            bytes_ptr: core::ptr::null(),
            bytes_len: 0,
            view: core::ptr::null(),
            cache: core::ptr::null(),
            codes_ptr: core::ptr::null(),
            codes_len: 0,
            node_base: 0,
            doc_id: 0,
        }
    }
}

/// Structural AST axis / property operation executed directly over a shared `TapeView` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TapeAxisKind {
    /// In-place scalar: `tape_parent(node)` (lanes with `NONE` die).
    Parent,
    /// In-place scalar: `tape_first_child(node)` (lanes with `NONE` die).
    FirstChild,
    /// In-place scalar: `tape_next(node)` (lanes with `NONE` die).
    NextSibling,
    /// In-place scalar: `codes[tape_number(node)].kind`.
    Kind,
    /// In-place scalar: `codes[tape_number(node)].field`.
    Field,
    /// In-place scalar: `tape_size(node)`.
    Size,
    /// In-place scalar: `tape_start(node)`.
    Start,
    /// In-place scalar: `tape_end(node)`.
    End,
    /// Expanding: every direct child of `node`.
    Children,
    /// Expanding: every descendant of `node` (`node + 1 .. node + size(node)`).
    Descendants,
    /// Expanding: every ancestor of `node` (climbing `parent` until `NONE`).
    Ancestors,
}

impl TapeAxisKind {
    #[inline]
    pub const fn is_scalar(self) -> bool {
        !matches!(self, TapeAxisKind::Children | TapeAxisKind::Descendants | TapeAxisKind::Ancestors)
    }

    #[inline]
    pub const fn returns_node(self) -> bool {
        matches!(
            self,
            TapeAxisKind::Parent
                | TapeAxisKind::FirstChild
                | TapeAxisKind::NextSibling
                | TapeAxisKind::Children
                | TapeAxisKind::Descendants
                | TapeAxisKind::Ancestors
        )
    }
}

/// Structural AST matcher / transducer VM instruction (1-to-1 with `rerail_compiler::program` packed word opcodes),
/// executing zero-copy over `TapeView` + `TapeCode` and emitting captures directly into `FlatChunk` slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AstInst {
    /// Fail unless `codes[tape_number(cur)].kind == kind`.
    Kind(u16),
    /// Fail unless `codes[tape_number(cur)].field == field`.
    Field(u16),
    /// Fail unless `(codes[tape_number(cur)].flags & mask) == want`.
    Flags { mask: u8, want: u8 },
    /// Fail unless `tape_size(cur) >= min_size`.
    MinSize(u32),
    /// Move cursor to first child (`named`: first named child); fail if none.
    FirstChild { named: bool },
    /// Move cursor to next sibling (`named`: next named sibling); fail if none.
    NextSibling { named: bool },
    /// Move cursor to parent; fail if root.
    Parent,
    /// Non-deterministically branch over every direct child (`named`: named only) of cursor.
    EachChild { named: bool },
    /// Non-deterministically branch over every descendant (`named`: named only) in cursor's subtree.
    Descend { named: bool },
    /// Non-deterministically branch over every following sibling (`named`: named only) of cursor.
    Following { named: bool },
    /// Save current cursor into cursor register `reg` (`0..16`).
    SaveCursor(u8),
    /// Restore current cursor from cursor register `reg` (`0..16`).
    RestoreCursor(u8),
    /// Record current cursor node id into capture register `cap` (`0..16`).
    Capture(u8),
    /// Push branch `target` onto the work stack and continue at `pc + 1`.
    Fork { target: u16, greedy: bool },
    /// Unconditional jump to `target`.
    Goto(u16),
    /// Emit current capture registers into downstream `FlatChunk` slots.
    Emit,
    /// Terminate this thread without emitting.
    Stop,
}

impl AstInst {
    /// Decodes a `rerail_compiler::program` packed `u32` word sequence (`opcode | mode << 8 | operand << 16`)
    /// directly into `AstInst`s so any compiled transducer / AST matcher program executes inside `ConePlan`.
    pub fn from_packed_words(words: &[u32]) -> Result<Vec<AstInst>, u8> {
        let mut out = Vec::with_capacity(words.len());
        for &w in words {
            let op = w as u8;
            let mode = (w >> 8) as u8;
            let operand = (w >> 16) as u16;
            let inst = match op {
                0x00 => AstInst::Stop,
                0x01 => AstInst::Kind(operand),
                0x02 => AstInst::Field(operand),
                0x03 => AstInst::Flags { mask: mode, want: operand as u8 },
                0x05 => AstInst::MinSize(u32::from(operand)),
                0x10 => AstInst::EachChild { named: (mode & 1) != 0 },
                0x11 => AstInst::NextSibling { named: (mode & 1) != 0 },
                0x12 => AstInst::Parent,
                0x13 => AstInst::Descend { named: (mode & 1) != 0 },
                0x14 => AstInst::Following { named: (mode & 1) != 0 },
                0x15 => AstInst::SaveCursor(operand as u8),
                0x16 => AstInst::RestoreCursor(operand as u8),
                0x20 => AstInst::Capture(operand as u8),
                0x30 => AstInst::Fork { target: operand, greedy: (mode & 1) != 0 },
                0x31 => AstInst::Goto(operand),
                0x40 => AstInst::Emit,
                other => return Err(other),
            };
            out.push(inst);
        }
        Ok(out)
    }

    /// Returns `true` if `program` is strictly linear (deterministic, 0-or-1 match per lane, no branching/loops),
    /// making it eligible for direct in-place Cranelift CLIF lowering with inlined `rerail_clif::reads`!
    pub fn is_linear_program(program: &[AstInst]) -> bool {
        if program.is_empty() {
            return false;
        }
        let mut emits = 0usize;
        for (i, inst) in program.iter().enumerate() {
            match *inst {
                AstInst::Kind(_)
                | AstInst::Field(_)
                | AstInst::Flags { .. }
                | AstInst::MinSize(_)
                | AstInst::FirstChild { named: false }
                | AstInst::NextSibling { named: false }
                | AstInst::Parent => {}
                AstInst::SaveCursor(r) | AstInst::RestoreCursor(r) if r < 8 => {}
                AstInst::Capture(c) if c < 16 => {}
                AstInst::Emit if i + 1 == program.len() => emits += 1,
                _ => return false,
            }
        }
        emits == 1
    }
}

/// Optional JIT kernel provider consulted by the generic runner for both individual/fused steps (`step_kernel`,
/// `compile_step_run`) and whole cones (`cone_kernel`, `compile_cone`).
pub trait JitRegistry: Send + Sync {
    /// Pre-registered step kernel lookup by single `OpPlan` digest (used by custom/test registries).
    fn step_kernel(&self, _step_digest: u64) -> Option<(StepJitFn, *mut u8)> {
        None
    }
    /// Pre-registered whole-cone kernel lookup by `ConePlan::digest` (receives `*mut ConeRuntimeCtx`).
    fn cone_kernel(&self, _cone_digest: u64) -> Option<(ConeJitFn, *mut u8)> {
        None
    }
    /// Whether this JIT can compile `op` into a fused in-place `StepJitFn` over `FlatChunk`.
    fn supports_step_op(&self, _op: &OpPlan) -> bool {
        false
    }
    /// Compiles (or retrieves from cache) a fused native `StepJitFn` executing `ops[0..]` in order over `FlatChunk`.
    fn compile_step_run(&self, _ops: &[OpPlan]) -> Option<(StepJitFn, *mut u8)> {
        None
    }
    /// Cache-only lookup for a fused native `StepJitFn` (never triggers compilation).
    fn cached_step_run(&self, _ops: &[OpPlan]) -> Option<(StepJitFn, *mut u8)> {
        None
    }
    /// Compiles (or retrieves from cache) a whole-cone `ConeJitFn` taking `*mut JitConeVtable` as its `cone_ctx`.
    fn compile_cone(&self, _plan: &ConePlan) -> Option<(ConeJitFn, *mut u8)> {
        None
    }
    /// Cache-only lookup for a whole-cone `ConeJitFn` (never triggers compilation).
    fn cached_cone(&self, _plan: &ConePlan) -> Option<(ConeJitFn, *mut u8)> {
        None
    }
    /// Minimum estimated root-scan row count required before triggering a fresh JIT compile on a cache miss
    /// (`0` = always compile on miss; cached kernels are always reused regardless of row count).
    fn min_rows(&self) -> usize {
        0
    }
}

/// Default registry with no compiled JIT images (pure chunk-at-a-time runner).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoJit;

impl JitRegistry for NoJit {}

/// Hashable key wrapper (mirrors `rule::Key`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyPlan {
    Slot(usize),
    Const(i64),
}

impl From<Key> for KeyPlan {
    fn from(k: Key) -> Self {
        match k {
            Key::Slot(s) => KeyPlan::Slot(s),
            Key::Const(c) => KeyPlan::Const(c),
        }
    }
}

/// Hashable head term wrapper (mirrors `rule::Term`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TermPlan {
    Slot(usize),
    Const(i64),
    Cat(usize, usize),
}

impl From<Term> for TermPlan {
    fn from(t: Term) -> Self {
        match t {
            Term::Slot(s) => TermPlan::Slot(s),
            Term::Const(c) => TermPlan::Const(c),
            Term::Cat(a, b) => TermPlan::Cat(a, b),
        }
    }
}

/// Hashable argument kind wrapper (mirrors `rule::Of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OfPlan {
    Text,
    Number,
}

impl From<Of> for OfPlan {
    fn from(o: Of) -> Self {
        match o {
            Of::Text => OfPlan::Text,
            Of::Number => OfPlan::Number,
        }
    }
}

/// Hashable aggregate kind (mirrors `ScalarKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AggKind {
    Count,
    Sum,
    Min,
    Max,
    Product,
    OrderedJoin,
    Exists,
}

impl From<ScalarKind> for AggKind {
    fn from(k: ScalarKind) -> Self {
        match k {
            ScalarKind::Count => AggKind::Count,
            ScalarKind::Sum => AggKind::Sum,
            ScalarKind::Min => AggKind::Min,
            ScalarKind::Max => AggKind::Max,
            ScalarKind::Product => AggKind::Product,
            ScalarKind::OrderedJoin => AggKind::OrderedJoin,
            ScalarKind::Exists => AggKind::Exists,
        }
    }
}

/// Range constraint on an atom column (low and/or high bound, each inclusive or strict).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RangePlan {
    pub col: usize,
    pub lo: Option<(KeyPlan, bool)>,
    pub hi: Option<(KeyPlan, bool)>,
}

/// Where a scan reads rows from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScanSrc {
    /// External input index in `ConePlan::inputs`.
    Input(usize),
    /// Cone/component head relation `h` read whole (`0..n`).
    HeadFull(usize),
    /// Cone/component head relation `h` read over its semi-naive round delta (`lo..hi`).
    HeadDelta(usize),
    /// Streamed directly chunk-by-chunk from an upstream producer's `SinkPlan::Stream`.
    Streamed,
}

/// Where a probe/aggregate reads rows from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProbeSrc {
    /// External input index in `ConePlan::inputs`.
    Input(usize),
    /// Cone/component head relation `h` read whole.
    HeadFull(usize),
    /// Cone/component head relation `h` read over its semi-naive round delta (`lo..hi`).
    HeadDelta(usize),
}

/// One physical operator in a `PipelinePlan` (plain, hashable, JIT-lowerable data — zero closures).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OpPlan {
    Scan {
        src: ScanSrc,
        form: Form,
        /// `(source_col, dst_slot)` columns bound from each scanned row.
        binds: Vec<(usize, usize)>,
        /// `(source_col, expected_value)` constant filters on the scanned row.
        consts: Vec<(usize, i64)>,
        /// `(col_a, col_b)` intra-row column equalities.
        tests: Vec<(usize, usize)>,
        range: Option<RangePlan>,
    },
    Probe {
        src: ProbeSrc,
        form: Form,
        /// `(probe_col, key_value)` lookup keys.
        keys: Vec<(usize, KeyPlan)>,
        /// `(source_col, dst_slot)` columns bound on match.
        binds: Vec<(usize, usize)>,
        /// `(col_a, col_b)` intra-row column equalities on the probed row.
        tests: Vec<(usize, usize)>,
        range: Option<RangePlan>,
        neg: bool,
        semi: bool,
    },
    Eq { a: KeyPlan, b: KeyPlan },
    Ne { a: KeyPlan, b: KeyPlan },
    Lt { a: KeyPlan, b: KeyPlan, or_eq: bool },
    Doc { a: KeyPlan, b: KeyPlan, eq: bool },
    InSet { a: KeyPlan, set: Vec<i64>, want: bool },
    Let { out: usize, src: KeyPlan },
    DocOf { out: usize, n: KeyPlan, bind: bool },
    Cat { out: usize, a: KeyPlan, b: KeyPlan, bind: bool },
    Split { whole: KeyPlan, a: Option<usize>, b: Option<usize>, ka: KeyPlan, kb: KeyPlan, last: bool },
    Func { name: String, kinds: Vec<OfPlan>, args: Vec<KeyPlan>, out: usize, bind: bool, texts: bool },
    TextTest { op: String, s: KeyPlan, p: KeyPlan, want: bool },
    Agg {
        src: ProbeSrc,
        form: Form,
        keys: Vec<(usize, KeyPlan)>,
        tests: Vec<(usize, usize)>,
        col: Option<usize>,
        kind: AggKind,
        out: usize,
        bind: bool,
        bound: Option<(KeyPlan, bool)>,
    },
    StrJoin {
        src: ProbeSrc,
        keys: Vec<(usize, KeyPlan)>,
        tests: Vec<(usize, usize)>,
        x: (usize, bool),
        by: Vec<(usize, bool)>,
        sep: i64,
        out: usize,
        bind: bool,
    },
    /// First-class structural AST axis / property read directly over a shared `TapeView` block (in-place for scalar
    /// axes, expanding for `Children`/`Descendants`/`Ancestors`; inlines `rerail_clif::reads` in Tier 2 JIT).
    TapeAxis {
        tape: usize,
        axis: TapeAxisKind,
        node: KeyPlan,
        out: usize,
        bind: bool,
        kind_filter: Option<u16>,
        field_filter: Option<u16>,
        named_only: bool,
    },
    /// First-class compiled AST matcher / transducer program executing zero-copy over `TapeView` and streaming
    /// captures directly into `FlatChunk` slots (linear patterns compile to inlined CLIF in Tier 2 JIT; branching
    /// patterns stream through a stack VM into Cranelift continuations).
    AstMatch {
        tape: usize,
        root: KeyPlan,
        program: Vec<AstInst>,
        captures: Vec<(u8, usize)>,
        max_matches: u32,
    },
}

impl OpPlan {
    /// Content digest for step-level JIT cache lookup (`JitRegistry::step_kernel`).
    pub fn digest(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.hash(&mut h);
        h.finish()
    }

    /// Whether this operator is a pure lane-preserving in-place filter/map (eligible for `StepJitFn`).
    pub fn is_in_place(&self) -> bool {
        matches!(
            self,
            OpPlan::Eq { .. }
                | OpPlan::Ne { .. }
                | OpPlan::Lt { .. }
                | OpPlan::Doc { .. }
                | OpPlan::InSet { .. }
                | OpPlan::Let { .. }
                | OpPlan::DocOf { .. }
        )
    }
}

/// Where a pipeline's output rows go.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SinkPlan {
    /// Write distinct rows into `LocalRels[head]` (`HeadRole::Exit` or `HeadRole::Local`).
    Head {
        head: usize,
        out: Vec<TermPlan>,
        emit: Emit,
    },
    /// Stream output chunks directly into downstream pipeline `consumer` (for `HeadRole::Streamed` internal cone
    /// relations): maps each head term `out[col]` into `consumer`'s scan `binds` / `consts` / `tests` with zero
    /// intermediate materialization.
    Stream {
        consumer: usize,
        out: Vec<TermPlan>,
        target_binds: Vec<(usize, usize)>,
        target_consts: Vec<(usize, i64)>,
        target_tests: Vec<(usize, usize)>,
    },
}

/// One executable pipeline (either a root rule or a streamed consumer stage inside a cone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelinePlan {
    pub id: usize,
    pub rule: usize,
    pub head: usize,
    pub delta: Option<usize>,
    pub nslots: usize,
    pub ops: Vec<OpPlan>,
    pub step_digests: Vec<u64>,
    pub sink: SinkPlan,
    pub digest: u64,
}

impl PipelinePlan {
    pub fn finalize(mut self) -> Self {
        self.step_digests = self.ops.iter().map(OpPlan::digest).collect();
        let mut h = DefaultHasher::new();
        self.nslots.hash(&mut h);
        self.ops.hash(&mut h);
        self.sink.hash(&mut h);
        self.digest = h.finish();
        self
    }
}

/// One topological execution stage inside a `ConePlan`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ConeStage {
    /// Non-recursive stage: execute each root pipeline once (streamed consumers fire inline chunk-by-chunk).
    Acyclic { roots: Vec<usize> },
    /// Recursive SCC: execute `seeds` once, advance rounds (`lo..hi`), then iterate `steps` until fixpoint.
    Recursive { heads: Vec<usize>, seeds: Vec<usize>, steps: Vec<usize> },
}

/// Plain, hashable execution plan for a single stratum OR a multi-stratum cone, shared by the generic chunk runner,
/// AOT `BUILT` fast-path, step-level JIT, and whole-cone JIT.
#[derive(Clone, Debug)]
pub struct ConePlan {
    pub name: String,
    pub heads: Vec<HeadInfo>,
    pub inputs: Vec<Source>,
    pub first_orders: Vec<Vec<usize>>,
    pub producer_writes: Vec<ProducerWrite>,
    pub gates: Vec<Gate>,
    pub requests: Vec<Request>,
    pub pipelines: Vec<PipelinePlan>,
    pub stages: Vec<ConeStage>,
    pub digest: u64,
}

impl ConePlan {
    /// Lowers a `CompPlan` into a `ConePlan`:
    /// - deduplicates external input `Source`s across all rules,
    /// - lowers every `RulePlan` into a `PipelinePlan` using its planned `WriterPlan::layouts`,
    /// - rewires eligible `HeadRole::Streamed` heads into `SinkPlan::Stream` (upgrading multi-reader or keyed
    ///   streamed heads automatically to `HeadRole::Local` so execution is always exact),
    /// - builds topological `ConeStage`s (`Acyclic` / `Recursive`) and computes the stable `digest`.
    pub fn from_comp_plan(name: impl Into<String>, cp: &CompPlan<'_>) -> Result<ConePlan, Unfit> {
        let mut heads = cp.heads.to_vec();
        let mut inputs: Vec<Source> = Vec::new();
        let mut intern_input = |s: &Source| -> usize {
            if let Some(i) = inputs.iter().position(|x| x == s) {
                i
            } else {
                inputs.push(s.clone());
                inputs.len() - 1
            }
        };

        let mut pipelines: Vec<PipelinePlan> = Vec::new();
        for rp in cp.planned {
            // Skip `is_whole` paired plans (the semi-naive loop uses delta steps on `HeadDelta` directly).
            if rp.is_whole {
                continue;
            }
            let Some(wp) = cp.orders.writers.get(rp.writer) else {
                return Err(Unfit::Unbuilt { rule: rp.rule, names: "missing writer plan".into() });
            };
            let layout_of = |step_idx: usize| -> Option<&crate::StepRead> {
                wp.layouts.iter().find(|(s, _)| *s == step_idx).map(|(_, l)| l)
            };
            let tail = crate::rule::tail(&rp.analysed.steps, &rp.compiled.out);
            let mut ops: Vec<OpPlan> = Vec::new();
            let mut first_atom = true;

            for (i, st) in rp.analysed.steps.iter().enumerate() {
                match st {
                    Step::Unused { .. } => {}
                    Step::Atom { src, neg, keys, binds, tests } => {
                        let range = rp.analysed.ranges.get(i).copied().flatten().map(|r| RangePlan {
                            col: r.col,
                            lo: r.lo.map(|(k, inc)| (KeyPlan::from(k), inc)),
                            hi: r.hi.map(|(k, inc)| (KeyPlan::from(k), inc)),
                        });
                        let is_scan = first_atom && !*neg && keys.iter().all(|(_, k)| matches!(k, Key::Const(_)));
                        if is_scan {
                            first_atom = false;
                            let scan_src = match src {
                                Src::In(n) => {
                                    let s = rp.srcs.get(*n).and_then(Option::as_ref).ok_or_else(|| Unfit::Form {
                                        rule: rp.rule,
                                        unfit: rerail_join_forms::Unfit { step: i, part: "Scan", why: "missing input source" },
                                    })?;
                                    ScanSrc::Input(intern_input(s))
                                }
                                Src::Full(h) | Src::FullMulti(h, _) => ScanSrc::HeadFull(*h),
                                Src::Delta(h) => ScanSrc::HeadDelta(*h),
                            };
                            let form = match layout_of(i) {
                                Some(sr) if sr.ranged => Form::RangedScan,
                                _ => Form::OneRun,
                            };
                            let consts: Vec<(usize, i64)> = keys
                                .iter()
                                .filter_map(|&(c, k)| match k {
                                    Key::Const(v) => Some((c, v)),
                                    Key::Slot(_) => None,
                                })
                                .collect();
                            ops.push(OpPlan::Scan {
                                src: scan_src,
                                form,
                                binds: binds.clone(),
                                consts,
                                tests: tests.clone(),
                                range,
                            });
                        } else {
                            first_atom = false;
                            let probe_src = match src {
                                Src::In(n) => {
                                    let s = rp.srcs.get(*n).and_then(Option::as_ref).ok_or_else(|| Unfit::Form {
                                        rule: rp.rule,
                                        unfit: rerail_join_forms::Unfit { step: i, part: "Probe", why: "missing input source" },
                                    })?;
                                    ProbeSrc::Input(intern_input(s))
                                }
                                Src::Full(h) | Src::FullMulti(h, _) => ProbeSrc::HeadFull(*h),
                                Src::Delta(h) => ProbeSrc::HeadDelta(*h),
                            };
                            let form = match layout_of(i) {
                                Some(sr) => match sr.form {
                                    Ok(Form::SearchKeyLed) if sr.merge => Form::MergeKeyLed,
                                    Ok(f) => f,
                                    Err(_) if sr.rows.is_err() => Form::ViewSource,
                                    Err(_) => Form::All,
                                },
                                None => Form::All,
                            };
                            let semi = !*neg && binds.is_empty() && i >= tail;
                            ops.push(OpPlan::Probe {
                                src: probe_src,
                                form,
                                keys: keys.iter().map(|&(c, k)| (c, KeyPlan::from(k))).collect(),
                                binds: binds.clone(),
                                tests: tests.clone(),
                                range,
                                neg: *neg,
                                semi,
                            });
                        }
                    }
                    Step::Eq { a, b } => ops.push(OpPlan::Eq { a: (*a).into(), b: (*b).into() }),
                    Step::Ne { a, b } => ops.push(OpPlan::Ne { a: (*a).into(), b: (*b).into() }),
                    Step::Lt { a, b, or_eq } => ops.push(OpPlan::Lt { a: (*a).into(), b: (*b).into(), or_eq: *or_eq }),
                    Step::Doc { a, b, eq } => ops.push(OpPlan::Doc { a: (*a).into(), b: (*b).into(), eq: *eq }),
                    Step::In { a, set, want } => ops.push(OpPlan::InSet { a: (*a).into(), set: set.clone(), want: *want }),
                    Step::Let { a, b } => ops.push(OpPlan::Let { out: *a, src: (*b).into() }),
                    Step::DocOf { out, n, bind } => ops.push(OpPlan::DocOf { out: *out, n: (*n).into(), bind: *bind }),
                    Step::Cat { out, a, b, bind } => ops.push(OpPlan::Cat { out: *out, a: (*a).into(), b: (*b).into(), bind: *bind }),
                    Step::Split { whole, a, b, ka, kb, last } => ops.push(OpPlan::Split {
                        whole: (*whole).into(),
                        a: *a,
                        b: *b,
                        ka: (*ka).into(),
                        kb: (*kb).into(),
                        last: *last,
                    }),
                    Step::Func { name, kinds, args, out, bind, texts, .. } => ops.push(OpPlan::Func {
                        name: name.clone(),
                        kinds: kinds.iter().copied().map(OfPlan::from).collect(),
                        args: args.iter().copied().map(KeyPlan::from).collect(),
                        out: *out,
                        bind: *bind,
                        texts: *texts,
                    }),
                    Step::Test { op, s, p, want, .. } => ops.push(OpPlan::TextTest {
                        op: op.clone(),
                        s: (*s).into(),
                        p: (*p).into(),
                        want: *want,
                    }),
                    Step::Scalar { src, keys, tests, col, kind, out, bind, bound, .. } => {
                        let probe_src = match src {
                            Src::In(n) => {
                                let s = rp.srcs.get(*n).and_then(Option::as_ref).ok_or_else(|| Unfit::Form {
                                    rule: rp.rule,
                                    unfit: rerail_join_forms::Unfit { step: i, part: "Agg", why: "missing input source" },
                                })?;
                                ProbeSrc::Input(intern_input(s))
                            }
                            Src::Full(h) | Src::FullMulti(h, _) => ProbeSrc::HeadFull(*h),
                            Src::Delta(h) => ProbeSrc::HeadDelta(*h),
                        };
                        let form = layout_of(i).and_then(|sr| sr.form.ok()).unwrap_or(Form::All);
                        ops.push(OpPlan::Agg {
                            src: probe_src,
                            form,
                            keys: keys.iter().map(|&(c, k)| (c, KeyPlan::from(k))).collect(),
                            tests: tests.clone(),
                            col: *col,
                            kind: (*kind).into(),
                            out: *out,
                            bind: *bind,
                            bound: bound.map(|(k, inc)| (KeyPlan::from(k), inc)),
                        });
                    }
                    Step::StrJoin { src, keys, tests, x, by, sep, out, bind } => {
                        let probe_src = match src {
                            Src::In(n) => {
                                let s = rp.srcs.get(*n).and_then(Option::as_ref).ok_or_else(|| Unfit::Form {
                                    rule: rp.rule,
                                    unfit: rerail_join_forms::Unfit { step: i, part: "StrJoin", why: "missing input source" },
                                })?;
                                ProbeSrc::Input(intern_input(s))
                            }
                            Src::Full(h) | Src::FullMulti(h, _) => ProbeSrc::HeadFull(*h),
                            Src::Delta(h) => ProbeSrc::HeadDelta(*h),
                        };
                        ops.push(OpPlan::StrJoin {
                            src: probe_src,
                            keys: keys.iter().map(|&(c, k)| (c, KeyPlan::from(k))).collect(),
                            tests: tests.clone(),
                            x: *x,
                            by: by.clone(),
                            sep: *sep,
                            out: *out,
                            bind: *bind,
                        });
                    }
                }
            }

            let out: Vec<TermPlan> = rp.compiled.out.iter().copied().map(TermPlan::from).collect();
            let id = pipelines.len();
            pipelines.push(
                PipelinePlan {
                    id,
                    rule: rp.rule,
                    head: rp.head,
                    delta: rp.delta,
                    nslots: rp.compiled.nslots,
                    ops,
                    step_digests: Vec::new(),
                    sink: SinkPlan::Head { head: rp.head, out, emit: wp.emit },
                    digest: 0,
                }
                .finalize(),
            );
        }

        // Wire `HeadRole::Streamed` internal heads: eligible iff non-recursive, has exactly one consumer pipeline
        // whose first op is an unkeyed `Scan` of `HeadFull(h)` with no range, and no other probe/agg reads `h`.
        let mut streamed_consumers: Vec<bool> = vec![false; pipelines.len()];
        for h in 0..heads.len() {
            if heads[h].role != HeadRole::Streamed {
                continue;
            }
            if cp.recursive.get(h).copied().unwrap_or(false) {
                heads[h].role = HeadRole::Local;
                continue;
            }
            let mut scan_consumers: Vec<usize> = Vec::new();
            let mut other_reads = false;
            for (pi, p) in pipelines.iter().enumerate() {
                for (oi, op) in p.ops.iter().enumerate() {
                    match op {
                        OpPlan::Scan { src: ScanSrc::HeadFull(r), range, .. } if *r == h => {
                            if oi == 0 && range.is_none() {
                                scan_consumers.push(pi);
                            } else {
                                other_reads = true;
                            }
                        }
                        OpPlan::Scan { src: ScanSrc::HeadDelta(r), .. } if *r == h => other_reads = true,
                        OpPlan::Probe { src: ProbeSrc::HeadFull(r) | ProbeSrc::HeadDelta(r), .. }
                        | OpPlan::Agg { src: ProbeSrc::HeadFull(r) | ProbeSrc::HeadDelta(r), .. }
                        | OpPlan::StrJoin { src: ProbeSrc::HeadFull(r) | ProbeSrc::HeadDelta(r), .. }
                            if *r == h =>
                        {
                            other_reads = true;
                        }
                        _ => {}
                    }
                }
            }
            if scan_consumers.len() == 1 && !other_reads {
                let consumer = scan_consumers[0];
                let (target_binds, target_consts, target_tests) = match &mut pipelines[consumer].ops[0] {
                    OpPlan::Scan { src, binds, consts, tests, .. } => {
                        *src = ScanSrc::Streamed;
                        (binds.clone(), consts.clone(), tests.clone())
                    }
                    _ => unreachable!(),
                };
                pipelines[consumer] = pipelines[consumer].clone().finalize();
                streamed_consumers[consumer] = true;
                for p in &mut pipelines {
                    if let SinkPlan::Head { head, out, .. } = &p.sink
                        && *head == h
                    {
                        p.sink = SinkPlan::Stream {
                            consumer,
                            out: out.clone(),
                            target_binds: target_binds.clone(),
                            target_consts: target_consts.clone(),
                            target_tests: target_tests.clone(),
                        };
                        *p = p.clone().finalize();
                    }
                }
            } else {
                heads[h].role = HeadRole::Local;
            }
        }

        // Collapse single-producer `SinkPlan::Stream` chains directly into ONE flat `PipelinePlan` via slot remapping:
        // turns multi-stratum streamed cones (e.g. `s0 -> s1 -> s2 -> s3`) into a single pipeline with zero
        // inter-pipeline `ChunkBuf` re-packing, making the entire fused chain eligible for monomorphic AOT `BUILT`
        // dispatch and whole-chain JIT!
        loop {
            let mut merged_any = false;
            let mut direct_refs = vec![0usize; pipelines.len()];
            for p in &pipelines {
                if let SinkPlan::Stream { consumer, .. } = p.sink {
                    direct_refs[consumer] += 1;
                }
            }
            for pi in 0..pipelines.len() {
                let (consumer, out, target_binds, target_consts, target_tests) = match &pipelines[pi].sink {
                    SinkPlan::Stream { consumer, out, target_binds, target_consts, target_tests }
                        if direct_refs[*consumer] == 1 && *consumer != pi =>
                    {
                        (*consumer, out.clone(), target_binds.clone(), target_consts.clone(), target_tests.clone())
                    }
                    _ => continue,
                };
                if pipelines[pi].delta.is_some() || pipelines[consumer].delta.is_some() {
                    continue;
                }
                if !out.iter().all(|t| matches!(t, TermPlan::Slot(_))) {
                    continue;
                }
                if let Some(inlined) = inline_stream_consumer(
                    &pipelines[pi],
                    &pipelines[consumer],
                    &out,
                    &target_binds,
                    &target_consts,
                    &target_tests,
                ) {
                    pipelines[pi] = inlined;
                    // Clear the now-dead consumer's sink so it holds no dangling Stream refs.
                    pipelines[consumer].ops.clear();
                    pipelines[consumer].step_digests.clear();
                    pipelines[consumer].sink = SinkPlan::Head {
                        head: pipelines[consumer].head,
                        out: Vec::new(),
                        emit: Emit::Collect,
                    };
                    streamed_consumers[consumer] = true;
                    merged_any = true;
                    break;
                }
            }
            if !merged_any {
                break;
            }
        }

        // Helper: collect all head indices read along a root pipeline's `SinkPlan::Stream` chain, and its final head.
        let chain_deps_and_head = |root: usize| -> (Vec<usize>, usize) {
            let mut deps = Vec::new();
            let mut cur = root;
            let mut guard = 0usize;
            loop {
                let p = &pipelines[cur];
                for op in &p.ops {
                    match op {
                        OpPlan::Scan { src: ScanSrc::HeadFull(h) | ScanSrc::HeadDelta(h), .. } => deps.push(*h),
                        OpPlan::Probe { src: ProbeSrc::HeadFull(h) | ProbeSrc::HeadDelta(h), .. }
                        | OpPlan::Agg { src: ProbeSrc::HeadFull(h) | ProbeSrc::HeadDelta(h), .. }
                        | OpPlan::StrJoin { src: ProbeSrc::HeadFull(h) | ProbeSrc::HeadDelta(h), .. } => deps.push(*h),
                        _ => {}
                    }
                }
                match p.sink {
                    SinkPlan::Stream { consumer, .. } if guard < pipelines.len() => {
                        cur = consumer;
                        guard += 1;
                    }
                    SinkPlan::Head { head, .. } => return (deps, head),
                    _ => return (deps, p.head),
                }
            }
        };

        // Topologically orders a list of acyclic root pipelines so any producer of a materialized head runs before any
        // root whose own ops OR downstream `SinkPlan::Stream` chain reads that head.
        let topo_order_roots = |roots: Vec<usize>| -> Vec<usize> {
            if roots.len() <= 1 {
                return roots;
            }
            let n = roots.len();
            let info: Vec<(Vec<usize>, usize)> = roots.iter().map(|&r| chain_deps_and_head(r)).collect();
            let mut indeg = vec![0usize; n];
            let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
            for i in 0..n {
                let produced = info[i].1;
                for j in 0..n {
                    if i != j && info[j].0.contains(&produced) {
                        adj[i].push(j);
                        indeg[j] += 1;
                    }
                }
            }
            let mut ready: std::collections::BinaryHeap<std::cmp::Reverse<usize>> =
                (0..n).filter(|&i| indeg[i] == 0).map(std::cmp::Reverse).collect();
            let mut ordered = Vec::with_capacity(n);
            while let Some(std::cmp::Reverse(u)) = ready.pop() {
                ordered.push(roots[u]);
                for &v in &adj[u] {
                    indeg[v] -= 1;
                    if indeg[v] == 0 {
                        ready.push(std::cmp::Reverse(v));
                    }
                }
            }
            if ordered.len() < n {
                // Fallback if a cycle slipped into acyclic list: preserve remaining in original order.
                for r in roots {
                    if !ordered.contains(&r) {
                        ordered.push(r);
                    }
                }
            }
            ordered
        };

        // Partition pipelines into a topological sequence of `ConeStage`s (`Acyclic` and `Recursive`), one `Recursive`
        // stage per strongly connected component (SCC) of heads. A fused cone may span multiple dependent recursive
        // strata (e.g. `walk`/`miss` -> `builtin_ref` -> `lsym`/`sym_of`): placing each SCC in its own topological
        // stage guarantees upstream recursive SCCs (and delta-driven consumers like `miss` reading `delta(walk)`)
        // reach fixpoint before any downstream SCC's seeds read them.
        let n_heads = heads.len();
        let active_roots: Vec<usize> = (0..pipelines.len()).filter(|&i| !streamed_consumers[i]).collect();
        let mut h_adj: Vec<Vec<usize>> = vec![Vec::new(); n_heads];
        let mut add_edge = |u: usize, v: usize| {
            if u < n_heads && v < n_heads && u != v && !h_adj[u].contains(&v) {
                h_adj[u].push(v);
            }
        };
        let mut pipes_by_head: Vec<Vec<usize>> = vec![Vec::new(); n_heads];
        for &pi in &active_roots {
            let (deps, terminal_head) = chain_deps_and_head(pi);
            if terminal_head < n_heads {
                pipes_by_head[terminal_head].push(pi);
            }
            for dep in deps {
                add_edge(dep, terminal_head);
            }
            // A non-recursive head driven by `delta(d)` (e.g. `miss` reading `HeadDelta(walk)`) must execute inside
            // `d`'s `ConeStage::Recursive` loop while `d`'s round deltas are live.
            if let Some(d) = pipelines[pi].delta {
                add_edge(d, terminal_head);
                add_edge(terminal_head, d);
            }
        }
        // Keep gated heads in one recursive stage with their `quiet`/`src`/`done` dependencies.
        for g in cp.gates {
            let mut group: Vec<usize> = g.quiet.to_vec();
            group.push(g.done);
            if let Some(s) = g.src {
                group.push(s);
            }
            group.extend_from_slice(&g.after);
            for &a in &group {
                for &b in &group {
                    add_edge(a, b);
                }
            }
        }

        // Tarjan's SCC over `0..n_heads` -> returns SCCs in reverse topological order (sinks first).
        let mut index_counter = 0usize;
        let mut indices: Vec<Option<usize>> = vec![None; n_heads];
        let mut lowlink: Vec<usize> = vec![0; n_heads];
        let mut on_stack: Vec<bool> = vec![false; n_heads];
        let mut stack: Vec<usize> = Vec::new();
        let mut sccs: Vec<Vec<usize>> = Vec::new();
        struct Tarjan<'a> {
            adj: &'a [Vec<usize>],
            index_counter: &'a mut usize,
            indices: &'a mut [Option<usize>],
            lowlink: &'a mut [usize],
            on_stack: &'a mut [bool],
            stack: &'a mut Vec<usize>,
            sccs: &'a mut Vec<Vec<usize>>,
        }
        fn strongconnect(v: usize, t: &mut Tarjan<'_>) {
            t.indices[v] = Some(*t.index_counter);
            t.lowlink[v] = *t.index_counter;
            *t.index_counter += 1;
            t.stack.push(v);
            t.on_stack[v] = true;
            for &w in &t.adj[v] {
                if t.indices[w].is_none() {
                    strongconnect(w, t);
                    t.lowlink[v] = t.lowlink[v].min(t.lowlink[w]);
                } else if t.on_stack[w] {
                    t.lowlink[v] = t.lowlink[v].min(t.indices[w].unwrap());
                }
            }
            if t.lowlink[v] == t.indices[v].unwrap() {
                let mut comp = Vec::new();
                while let Some(w) = t.stack.pop() {
                    t.on_stack[w] = false;
                    comp.push(w);
                    if w == v {
                        break;
                    }
                }
                comp.sort_unstable();
                t.sccs.push(comp);
            }
        }
        {
            let mut t = Tarjan {
                adj: &h_adj,
                index_counter: &mut index_counter,
                indices: &mut indices,
                lowlink: &mut lowlink,
                on_stack: &mut on_stack,
                stack: &mut stack,
                sccs: &mut sccs,
            };
            for v in 0..n_heads {
                if t.indices[v].is_none() {
                    strongconnect(v, &mut t);
                }
            }
        }
        // Reverse Tarjan order -> topological order (producers before consumers).
        sccs.reverse();

        let mut stages: Vec<ConeStage> = Vec::new();
        let mut pending_acyclic: Vec<usize> = Vec::new();
        for comp in sccs {
            let mut comp_pipes: Vec<usize> = Vec::new();
            for &h in &comp {
                comp_pipes.extend_from_slice(&pipes_by_head[h]);
            }
            if comp_pipes.is_empty() {
                continue;
            }
            comp_pipes.sort_unstable();
            let comp_has_gate = cp.gates.iter().any(|g| {
                comp.contains(&g.done)
                    || g.src.is_some_and(|s| comp.contains(&s))
                    || g.quiet.iter().any(|q| comp.contains(q))
                    || g.after.iter().any(|a| comp.contains(a))
            });
            let comp_has_req = cp.requests.iter().any(|r| comp.contains(&r.rel));
            let is_rec = comp.len() > 1
                || comp.iter().any(|&h| cp.recursive.get(h).copied().unwrap_or(false))
                || comp_pipes.iter().any(|&pi| pipelines[pi].delta.is_some())
                || comp_has_gate
                || comp_has_req;
            if !is_rec {
                pending_acyclic.extend(comp_pipes);
            } else {
                if !pending_acyclic.is_empty() {
                    let roots = topo_order_roots(std::mem::take(&mut pending_acyclic));
                    stages.push(ConeStage::Acyclic { roots });
                }
                let mut seeds = Vec::new();
                let mut steps = Vec::new();
                for pi in comp_pipes {
                    let p = &pipelines[pi];
                    let (_, terminal_head) = chain_deps_and_head(pi);
                    let gated_after =
                        cp.gates.iter().any(|g| g.after.contains(&p.head) || g.after.contains(&terminal_head));
                    if gated_after || p.delta.is_some() {
                        steps.push(pi);
                    } else {
                        seeds.push(pi);
                    }
                }
                stages.push(ConeStage::Recursive { heads: comp, seeds, steps });
            }
        }
        if !pending_acyclic.is_empty() {
            let roots = topo_order_roots(pending_acyclic);
            stages.push(ConeStage::Acyclic { roots });
        }

        let mut h = DefaultHasher::new();
        for p in &pipelines {
            p.digest.hash(&mut h);
        }
        stages.hash(&mut h);
        let digest = h.finish();

        Ok(ConePlan {
            name: name.into(),
            heads,
            inputs,
            first_orders: cp.orders.heads.clone(),
            producer_writes: cp.orders.writes.clone(),
            gates: cp.gates.to_vec(),
            requests: cp.requests.to_vec(),
            pipelines,
            stages,
            digest,
        })
    }

    /// Flattens a single-producer `SinkPlan::Stream` chain starting at pipeline `pi` into one fused `PipelinePlan`
    /// ending at `SinkPlan::Head` (returning a clone of `pipelines[pi]` if it already ends at `SinkPlan::Head`).
    pub fn flatten_streamed_pipeline(&self, pi: usize) -> Option<PipelinePlan> {
        let mut cur = self.pipelines.get(pi)?.clone();
        let mut hops = 0usize;
        while let SinkPlan::Stream { consumer, out, target_binds, target_consts, target_tests } = &cur.sink {
            hops += 1;
            if hops > self.pipelines.len() {
                return None;
            }
            let cons = self.pipelines.get(*consumer)?;
            cur = inline_stream_consumer(&cur, cons, out, target_binds, target_consts, target_tests)?;
        }
        Some(cur)
    }

    /// Lowers pipeline `pi` (flattening any `SinkPlan::Stream` tail) into a flat C-ABI `PlanOpDesc` array in a
    /// `rerail_blocks::vector::Vector` for GPU-capable cost estimation and CPU/GPU/Hybrid placement (`choose_placement`).
    pub fn plan_descriptors(
        &self,
        pi: usize,
        input_rows: &[u32],
    ) -> rerail_blocks::vector::Vector<PlanOpDesc> {
        let mut out = rerail_blocks::vector::Vector::new();
        let Some(p) = self.flatten_streamed_pipeline(pi).or_else(|| self.pipelines.get(pi).cloned()) else {
            return out;
        };
        let rows_of_scan = |src: ScanSrc| match src {
            ScanSrc::Input(i) => input_rows.get(i).copied().unwrap_or(0),
            _ => 0,
        };
        let rows_of_probe = |src: ProbeSrc| match src {
            ProbeSrc::Input(i) => input_rows.get(i).copied().unwrap_or(0),
            _ => 0,
        };
        for op in &p.ops {
            let d = match op {
                OpPlan::Scan { src, binds, consts, tests, range, .. } => PlanOpDesc {
                    op_tag: 0,
                    src_rows: rows_of_scan(*src),
                    sel_ppm: if consts.is_empty() && tests.is_empty() && range.is_none() {
                        1_000_000
                    } else {
                        500_000
                    },
                    arity: binds.len() as u32,
                    gpu_capable: u32::from(matches!(src, ScanSrc::Input(_) | ScanSrc::HeadFull(_))),
                    _pad: 0,
                    cost_weight: 2,
                },
                OpPlan::Probe { src, keys, neg, semi, .. } => PlanOpDesc {
                    op_tag: if *neg { 3 } else if *semi { 2 } else { 1 },
                    src_rows: rows_of_probe(*src),
                    sel_ppm: if *neg { 750_000 } else if *semi { 500_000 } else { 1_000_000 },
                    arity: keys.len() as u32,
                    gpu_capable: u32::from(matches!(src, ProbeSrc::Input(_) | ProbeSrc::HeadFull(_)) && !keys.is_empty()),
                    _pad: 0,
                    cost_weight: 12,
                },
                OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } | OpPlan::Doc { .. } => PlanOpDesc {
                    op_tag: 4,
                    src_rows: 0,
                    sel_ppm: 500_000,
                    arity: 2,
                    gpu_capable: 1,
                    _pad: 0,
                    cost_weight: 2,
                },
                OpPlan::InSet { set, .. } => PlanOpDesc {
                    op_tag: 4,
                    src_rows: 0,
                    sel_ppm: 300_000,
                    arity: set.len() as u32,
                    gpu_capable: u32::from(set.len() <= 64),
                    _pad: 0,
                    cost_weight: 3,
                },
                OpPlan::Let { .. } | OpPlan::DocOf { .. } => PlanOpDesc {
                    op_tag: 5,
                    src_rows: 0,
                    sel_ppm: 1_000_000,
                    arity: 1,
                    gpu_capable: 1,
                    _pad: 0,
                    cost_weight: 2,
                },
                OpPlan::Func { name, args, texts, .. } => {
                    let int_arith = !*texts
                        && matches!(
                            name.as_str(),
                            "add" | "+" | "sub" | "-" | "mul" | "*" | "div" | "/" | "rem" | "mod" | "%"
                                | "min" | "max" | "abs" | "neg" | "bitand" | "&" | "bitor" | "|"
                                | "bitxor" | "^" | "shl" | "<<" | "shr" | ">>"
                        );
                    PlanOpDesc {
                        op_tag: 5,
                        src_rows: 0,
                        sel_ppm: 1_000_000,
                        arity: args.len() as u32,
                        gpu_capable: u32::from(int_arith),
                        _pad: 0,
                        cost_weight: 3,
                    }
                }
                OpPlan::Agg { src, keys, kind, .. } => PlanOpDesc {
                    op_tag: 6,
                    src_rows: rows_of_probe(*src),
                    sel_ppm: 1_000_000,
                    arity: keys.len() as u32,
                    gpu_capable: u32::from(
                        matches!(src, ProbeSrc::Input(_) | ProbeSrc::HeadFull(_))
                            && !keys.is_empty()
                            && matches!(
                                kind,
                                AggKind::Count | AggKind::Sum | AggKind::Min | AggKind::Max | AggKind::Exists
                            ),
                    ),
                    _pad: 0,
                    cost_weight: 16,
                },
                OpPlan::TapeAxis { .. } => PlanOpDesc {
                    op_tag: 7,
                    src_rows: 0,
                    sel_ppm: 500_000,
                    arity: 1,
                    gpu_capable: 1,
                    _pad: 0,
                    cost_weight: 10,
                },
                OpPlan::AstMatch { captures, .. } => PlanOpDesc {
                    op_tag: 8,
                    src_rows: 0,
                    sel_ppm: 250_000,
                    arity: captures.len() as u32,
                    gpu_capable: 1,
                    _pad: 0,
                    cost_weight: 24,
                },
                _ => PlanOpDesc {
                    op_tag: 9,
                    src_rows: 0,
                    sel_ppm: 500_000,
                    arity: 0,
                    gpu_capable: 0,
                    _pad: 0,
                    cost_weight: 8,
                },
            };
            out.push(d);
        }
        out
    }
}

/// Inlines a single-producer streamed `consumer` pipeline directly onto the tail of `producer` by remapping
/// `consumer`'s slots onto `producer`'s output slots (plus fresh slots for consumer-bound variables).
fn inline_stream_consumer(
    producer: &PipelinePlan,
    consumer: &PipelinePlan,
    out: &[TermPlan],
    target_binds: &[(usize, usize)],
    target_consts: &[(usize, i64)],
    target_tests: &[(usize, usize)],
) -> Option<PipelinePlan> {
    // Build slot mapping for every consumer slot `0..consumer.nslots`.
    let mut slot_map: Vec<Option<usize>> = vec![None; consumer.nslots];
    for &(col, c_slot) in target_binds {
        let TermPlan::Slot(p_slot) = *out.get(col)? else {
            return None;
        };
        if let Some(prev) = slot_map.get(c_slot).copied().flatten() {
            if prev != p_slot {
                return None;
            }
        }
        if c_slot >= slot_map.len() {
            return None;
        }
        slot_map[c_slot] = Some(p_slot);
    }
    let mut next_slot = producer.nslots;
    for entry in &mut slot_map {
        if entry.is_none() {
            *entry = Some(next_slot);
            next_slot += 1;
        }
    }
    let map_slot = |s: usize| -> usize { slot_map[s].expect("mapped") };
    let map_key = |k: KeyPlan| -> KeyPlan {
        match k {
            KeyPlan::Slot(s) => KeyPlan::Slot(map_slot(s)),
            KeyPlan::Const(v) => KeyPlan::Const(v),
        }
    };
    let map_range = |r: RangePlan| -> RangePlan {
        RangePlan {
            col: r.col,
            lo: r.lo.map(|(k, inc)| (map_key(k), inc)),
            hi: r.hi.map(|(k, inc)| (map_key(k), inc)),
        }
    };
    let out_slot = |col: usize| -> Option<KeyPlan> {
        match *out.get(col)? {
            TermPlan::Slot(s) => Some(KeyPlan::Slot(s)),
            TermPlan::Const(v) => Some(KeyPlan::Const(v)),
            TermPlan::Cat(..) => None,
        }
    };

    let mut ops = producer.ops.clone();
    // Emit any constant/equality checks that `consumer`'s leading Scan had.
    for &(col, val) in target_consts {
        ops.push(OpPlan::Eq { a: out_slot(col)?, b: KeyPlan::Const(val) });
    }
    for &(a, b) in target_tests {
        ops.push(OpPlan::Eq { a: out_slot(a)?, b: out_slot(b)? });
    }

    // Append consumer's ops[1..] with all slots remapped.
    for op in consumer.ops.iter().skip(1) {
        let mapped = match op {
            OpPlan::Scan { .. } => return None,
            OpPlan::Probe { src, form, keys, binds, tests, range, neg, semi } => OpPlan::Probe {
                src: *src,
                form: *form,
                keys: keys.iter().map(|&(c, k)| (c, map_key(k))).collect(),
                binds: binds.iter().map(|&(c, s)| (c, map_slot(s))).collect(),
                tests: tests.clone(),
                range: range.map(map_range),
                neg: *neg,
                semi: *semi,
            },
            OpPlan::Eq { a, b } => OpPlan::Eq { a: map_key(*a), b: map_key(*b) },
            OpPlan::Ne { a, b } => OpPlan::Ne { a: map_key(*a), b: map_key(*b) },
            OpPlan::Lt { a, b, or_eq } => OpPlan::Lt { a: map_key(*a), b: map_key(*b), or_eq: *or_eq },
            OpPlan::Doc { a, b, eq } => OpPlan::Doc { a: map_key(*a), b: map_key(*b), eq: *eq },
            OpPlan::InSet { a, set, want } => OpPlan::InSet { a: map_key(*a), set: set.clone(), want: *want },
            OpPlan::Let { out, src } => OpPlan::Let { out: map_slot(*out), src: map_key(*src) },
            OpPlan::DocOf { out, n, bind } => OpPlan::DocOf { out: map_slot(*out), n: map_key(*n), bind: *bind },
            OpPlan::Cat { out, a, b, bind } => {
                OpPlan::Cat { out: map_slot(*out), a: map_key(*a), b: map_key(*b), bind: *bind }
            }
            OpPlan::Split { whole, a, b, ka, kb, last } => OpPlan::Split {
                whole: map_key(*whole),
                a: a.map(map_slot),
                b: b.map(map_slot),
                ka: map_key(*ka),
                kb: map_key(*kb),
                last: *last,
            },
            OpPlan::Func { name, args, kinds, texts, out, bind } => OpPlan::Func {
                name: name.clone(),
                args: args.iter().map(|&k| map_key(k)).collect(),
                kinds: kinds.clone(),
                texts: *texts,
                out: map_slot(*out),
                bind: *bind,
            },
            OpPlan::TextTest { op, s, p, want } => {
                OpPlan::TextTest { op: op.clone(), s: map_key(*s), p: map_key(*p), want: *want }
            }
            OpPlan::Agg { src, form, keys, tests, col, kind, out, bind, bound } => OpPlan::Agg {
                src: *src,
                form: *form,
                keys: keys.iter().map(|&(c, k)| (c, map_key(k))).collect(),
                tests: tests.clone(),
                col: *col,
                kind: *kind,
                out: map_slot(*out),
                bind: *bind,
                bound: bound.map(|(k, inc)| (map_key(k), inc)),
            },
            OpPlan::StrJoin { src, keys, tests, x, by, sep, out, bind } => OpPlan::StrJoin {
                src: *src,
                keys: keys.iter().map(|&(c, k)| (c, map_key(k))).collect(),
                tests: tests.clone(),
                x: *x,
                by: by.clone(),
                sep: *sep,
                out: map_slot(*out),
                bind: *bind,
            },
            OpPlan::TapeAxis { tape, axis, node, out, bind, kind_filter, field_filter, named_only } => {
                OpPlan::TapeAxis {
                    tape: *tape,
                    axis: *axis,
                    node: map_key(*node),
                    out: map_slot(*out),
                    bind: *bind,
                    kind_filter: *kind_filter,
                    field_filter: *field_filter,
                    named_only: *named_only,
                }
            }
            OpPlan::AstMatch { tape, root, program, captures, max_matches } => OpPlan::AstMatch {
                tape: *tape,
                root: map_key(*root),
                program: program.clone(),
                captures: captures.iter().map(|&(cap, s)| (cap, map_slot(s))).collect(),
                max_matches: *max_matches,
            },
        };
        ops.push(mapped);
    }

    let map_term = |t: TermPlan| -> TermPlan {
        match t {
            TermPlan::Slot(s) => TermPlan::Slot(map_slot(s)),
            TermPlan::Const(v) => TermPlan::Const(v),
            TermPlan::Cat(a, b) => TermPlan::Cat(map_slot(a), map_slot(b)),
        }
    };
    let sink = match &consumer.sink {
        SinkPlan::Head { head, out, emit } => SinkPlan::Head {
            head: *head,
            out: out.iter().copied().map(map_term).collect(),
            emit: *emit,
        },
        SinkPlan::Stream { consumer: next_c, out, target_binds, target_consts, target_tests } => SinkPlan::Stream {
            consumer: *next_c,
            out: out.iter().copied().map(map_term).collect(),
            target_binds: target_binds.clone(),
            target_consts: target_consts.clone(),
            target_tests: target_tests.clone(),
        },
    };

    Some(
        PipelinePlan {
            id: producer.id,
            rule: producer.rule,
            head: consumer.head,
            delta: None,
            nslots: next_slot,
            ops,
            step_digests: Vec::new(),
            sink,
            digest: 0,
        }
        .finalize(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan_at::{ColumnSketch, InputAt, KeptOrder, Limits, Part, PlanAt, ReadFacts, Switches, ViewAt, lying_of, plan_component_with_roles};
    use crate::spec::{Arg, ComponentSpec, Est, HeadTok, JoinItem, Line as SLine, Source as SSource, Start as SStart, Tok};
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{Relation, RelationW, Spec as RelSpec};
    use rerail_blocks::rows::RowsW;
    use std::collections::HashMap;

    #[test]
    fn flat_chunk_round_trip_and_jit_abi() {
        let mut buf = ChunkBuf::new(3);
        let c = buf.as_chunk_mut();
        c.set(0, 0, 10);
        c.set(1, 0, 20);
        c.set_live(0);
        c.set(0, 5, 100);
        c.set(1, 5, 200);
        c.set_live(5);
        assert_eq!(c.live_count(), 2);

        // Simulate a step-level JIT kernel filtering slot 0 >= 50 via C ABI.
        unsafe extern "C" fn filter_ge_50(_ctx: *mut u8, chunk: *mut FlatChunk) -> u32 {
            let c = unsafe { &mut *chunk };
            let mut kept = 0u32;
            for wi in 0..LIVE_WORDS {
                let mut m = c.live[wi];
                let mut out = 0u64;
                let base = wi * 64;
                while m != 0 {
                    let b = m.trailing_zeros() as usize;
                    m &= m - 1;
                    if c.get(0, base + b) >= 50 {
                        out |= 1u64 << b;
                        kept += 1;
                    }
                }
                c.live[wi] = out;
            }
            kept
        }

        let k: StepJitFn = filter_ge_50;
        let kept = unsafe { k(std::ptr::null_mut(), buf.as_chunk_mut()) };
        assert_eq!(kept, 1);
        assert_eq!(buf.as_chunk().live_count(), 1);
        assert_eq!(buf.as_chunk().get(1, 5), 200);
    }

    #[test]
    fn cone_plan_rewires_streamed_internal_head_and_computes_stable_digest() {
        struct MemPlan<'b> {
            block: &'b Block,
            rels: HashMap<String, &'b Relation>,
        }
        impl<'b> MemPlan<'b> {
            fn add_rel(&mut self, name: &str, rows: &[[i64; 2]]) {
                let spec = RelSpec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
                let r = Relation::try_create(self.block, &spec, None).expect("rel");
                let n = rows.len() as u32;
                assert!(r.rows.try_reserve(self.block, u64::from(n)));
                unsafe {
                    r.rows.claim_reserved(n);
                    for (i, row) in rows.iter().enumerate() {
                        r.rows.put(i as u32, 0, row[0]);
                        r.rows.put(i as u32, 1, row[1]);
                    }
                    assert!(r.try_set_known(self.block, &[(0, n, &[0, 1])]));
                }
                self.rels.insert(name.to_owned(), r);
            }
        }
        impl PlanAt for MemPlan<'_> {
            fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
                let Source::Native(n) = s else { return None };
                Some(vec![Part::whole(self.rels.get(n)?)])
            }
            fn view(&self, _: &Source) -> Option<ViewAt> { None }
            fn lying(&self, s: &Source) -> Option<crate::orders::Lying> { Some(lying_of(&self.relation(s)?)) }
            fn dead(&self, _: &Source) -> bool { false }
            fn sketch(&self, _: &Source, _: usize) -> Option<ColumnSketch> { None }
            fn atom(&mut self, _: &str) -> i64 { 0 }
            fn text(&self, _: i64) -> String { String::new() }
            fn is_text(&self, _: i64, _: &str) -> bool { false }
            fn one_row(&self, _: &Source, _: &[usize]) -> bool { false }
            fn input(&self, s: &Source) -> Option<InputAt> {
                let Source::Native(n) = s else { return None };
                let _ = self.rels.get(n)?;
                Some(InputAt { name: Some(n.clone()), k: 2, base: true })
            }
            fn read_facts(&self, s: &Source, _: &[usize]) -> Option<ReadFacts> {
                let Source::Native(n) = s else { return None };
                let r = self.rels.get(n)?;
                Some(ReadFacts { distinct: r.rows.len().max(1) as f64, produced: false })
            }
            fn kept(&self, _: &Source) -> Vec<KeptOrder> { Vec::new() }
            fn recorded(&self, _: &str, _: usize, _: &[usize]) -> Option<crate::orders::Seen> { None }
            fn device_fn(&self, _: &str) -> Option<crate::rule::DeviceFn> { None }
            fn device_text(&self, _: &str) -> bool { false }
            fn switches(&self) -> Switches {
                Switches { row_programs: true, view_tests: true, keyed: true, latest: true, by_value: false }
            }
        }

        let block = Block::anon(kind::FACTS, 16 << 20).with_free_list();
        let mut at = MemPlan { block: &block, rels: HashMap::new() };
        at.add_rel("a", &[[1, 10], [2, 20]]);
        at.add_rel("b", &[[10, 100], [20, 200]]);
        // mid(x, y) :- a(x, y).    [HeadRole::Streamed]
        // out(x, z) :- mid(x, y), b(y, z). [HeadRole::Exit]
        let r0 = crate::spec::JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: SSource::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
            ],
            from: rerail_blocks::vector::Vector::new(),
            plan_steps: 0,
        };
        let r1 = crate::spec::JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: SSource::Full(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Atom { neg: false, src: SSource::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
            ],
            from: rerail_blocks::vector::Vector::new(),
            plan_steps: 0,
        };
        let cs = ComponentSpec {
            name: "cone_stream".into(),
            lines: vec![
                SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed { head: 0, join: r0.encode(), est: Est(rerail_blocks::vector![2.0]) },
                SLine::Seed { head: 1, join: r1.encode(), est: Est(rerail_blocks::vector![2.0]) },
            ],
        };
        let limits = Limits { slots: 24, steps: 32, witness_probes: 3, stage_keys: 8, stage_tests: 8 };
        let planned = plan_component_with_roles(&cs.encode(), &mut at, limits, Some(&[HeadRole::Streamed, HeadRole::Exit])).expect("plan");
        let cone = ConePlan::from_comp_plan("cone_stream", &planned.as_comp_plan()).expect("cone plan");
        assert_eq!(cone.heads[0].role, HeadRole::Streamed);
        // Single-producer streamed head `mid` is inlined directly into pipeline 0: `[Scan(a), Probe(b)] -> Head(out)`!
        assert_eq!(cone.pipelines[0].ops.len(), 2, "inlined stream chain has Scan + Probe");
        assert!(matches!(cone.pipelines[0].sink, SinkPlan::Head { head: 1, .. }), "inlined producer emits directly to exit head 1");
        assert_eq!(cone.stages, vec![ConeStage::Acyclic { roots: vec![0] }]);
        assert_ne!(cone.digest, 0);
        assert_eq!(cone.pipelines[0].step_digests.len(), cone.pipelines[0].ops.len());
    }
}
