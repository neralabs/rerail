//! Unified main-engine operations & UglyCL execution seed (`OpsRuntime`).
//!
//! Bridges the abstraction-design kernel & execution model (`rerail_delta_exec::{dir, op, program}` +
//! `rerail_delta_device::Gpu` + `rerail_uglycl`) directly into the main engine (`rerail-class-exec`):
//!
//! - **Multi-flavor kernel registration:** Every main-engine operation declares one `Signature` (slots, block kinds,
//!   `ParamsLayout`, 6-axis `Phase` shape, semantic `FactsFn`), registers its hardcoded Rust reference (`Impl::Host`
//!   or `Impl::Twin`), and registers UKL / device versions (`Impl::Ukl`) only after `Registry::check_on` verifies
//!   semantic equivalence against the reference across test cases, tilings, and wide launches (cached once per machine
//!   and device configuration in `rerail_context::machine`).
//! - **CPU vs. GPU execution completely abstracted:** Callers adopt existing `rerail_blocks::Block` / `Frozen` handles
//!   into `Directory` with zero copies, invoke registered operations or UglyCL programs through `OpsRuntime`, and read
//!   only needed output ranges via `Directory::read_range` (zero-copy on CPU/unified memory, range-transfer on discrete
//!   GPUs). No caller ever branches on Metal/CUDA/CPU or duplicates fallback logic.
//! - **UglyCL composition:** All registered main-engine operations are exposed to `rerail_delta_exec::program` as
//!   `rerail_ukl_rows::Declared` kernels, so multi-step / guarded / looping pipelines compose in UglyCL Scheme over
//!   one unified `Runner` and AD-001 batched command queue.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use rerail_blocks::{Block, Frozen};
use rerail_delta_exec::dir::{BlockId, Directory};
use rerail_delta_exec::op::{Case, Checked, Devices, Kernels, OpId, Runner, Signature, Tiling, Version};
use rerail_delta_exec::program::{self, Declarations, Program};
use rerail_delta_twins::Twin;

/// Descriptor of one main-engine operation registered into [`OpsRuntime`].
pub struct MainOp {
    pub sig: &'static Signature,
    pub ref_name: &'static str,
    pub host_phases: Twin,
    pub ukl_name: &'static str,
    pub ukl_source: &'static str,
    pub ukl_entry: &'static str,
    pub ukl_cases: &'static [fn(&mut Directory) -> Case],
}

/// Tilings checked when verifying a UKL version against its Rust reference: whole launch and shuffled tiles.
const CHECK_TILINGS: [Tiling; 2] = [Tiling::WHOLE, Tiling { tile: 3, seed: 7 }];

/// Machine-scoped cache of verified `(device config, op)` equivalence tokens (decision 0442: no global statics).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CheckedKey {
    devices: u32,
    domain: u32,
    in_memory: bool,
    budget: Option<u64>,
    op: &'static str,
}

#[derive(Default)]
struct CheckedOps {
    tokens: Mutex<HashMap<CheckedKey, Checked>>,
}

/// Machine-scoped cache of UglyCL declarations and parsed/type-checked programs for main-engine operations.
#[derive(Default)]
struct ProgramCache {
    decls: OnceLock<&'static Declarations>,
    programs: Mutex<HashMap<(&'static str, &'static str), Arc<Program>>>,
}

/// All main-engine operations currently registered in the unified seed.
pub fn main_ops() -> &'static [MainOp] {
    &[crate::gpu_plan::CONE_PLAN_OP, crate::gpu_plan::PLAN_BATCH_OP]
}

/// Signatures of all registered main-engine operations (plus `uglycl_gate` for UglyCL programs).
fn main_sigs() -> Vec<&'static Signature> {
    let mut sigs = Vec::with_capacity(main_ops().len() + 1);
    sigs.push(&program::GATE);
    for op in main_ops() {
        sigs.push(op.sig);
    }
    sigs
}

/// UglyCL kernel declarations for all registered main-engine operations, built once per machine.
pub fn declarations() -> &'static Declarations {
    let cache = rerail_context::machine::<ProgramCache>();
    cache.decls.get_or_init(|| Box::leak(Box::new(program::declarations(&main_sigs()))))
}

/// Parses, links, and type-checks an UglyCL program against the registered main-engine operations (cached per machine).
pub fn program(text: &'static str, entry: &'static str) -> Result<Arc<Program>, String> {
    let cache = rerail_context::machine::<ProgramCache>();
    let mut map = cache.programs.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = map.get(&(text, entry)) {
        return Ok(Arc::clone(p));
    }
    let sigs = main_sigs();
    let p = Arc::new(Program::new(text, entry, &sigs, declarations())?);
    map.insert((text, entry), Arc::clone(&p));
    Ok(p)
}

/// Declares and registers every main-engine operation into `runner`: its Rust reference always, and its verified
/// UKL version whenever `runner` has an attached device.
fn register_main_ops(runner: &mut Runner) -> Result<(), String> {
    let checked_store = rerail_context::machine::<CheckedOps>();
    for spec in main_ops() {
        let op_id = runner.declare(spec.sig)?;
        runner.register_reference(Version::host(op_id, spec.ref_name, spec.host_phases, spec.sig.shape))?;
        let dev_reg = if let Some(dev) = runner.device() {
            let v = Version::ukl(op_id, spec.ukl_name, spec.ukl_source, spec.ukl_entry, Devices::ALL, spec.sig.shape);
            let key = CheckedKey {
                devices: dev.devices().0,
                domain: dev.domain(),
                in_memory: dev.memory().is_some(),
                budget: dev.budget(),
                op: spec.sig.name,
            };
            let cached = checked_store.tokens.lock().unwrap_or_else(|e| e.into_inner()).get(&key).copied();
            let token = match cached {
                Some(t) => t,
                None => {
                    if spec.ukl_cases.is_empty() {
                        return Err(format!("{}: no check cases for UKL version", spec.sig.name));
                    }
                    let mut last = None;
                    for case in spec.ukl_cases {
                        last = Some(runner.registry().check_on(&v, dev, case, &CHECK_TILINGS)?);
                    }
                    let t = last.expect("at least one case");
                    checked_store.tokens.lock().unwrap_or_else(|e| e.into_inner()).insert(key, t);
                    t
                }
            };
            Some((v, token))
        } else {
            None
        };
        if let Some((v, token)) = dev_reg {
            runner.register(v, token)?;
        }
    }
    Ok(())
}

/// Unified main-engine operations runtime: owns a [`Directory`] and a [`Runner`] wired to the active compute device
/// (or CPU reference twins when no device is present / CPU is selected).
pub struct OpsRuntime {
    runner: Runner,
    dir: Directory,
}

impl OpsRuntime {
    /// Creates a runtime wired to the process's active compute device (Metal / CUDA / HIP / OpenCL / `RERAIL_GPU=cpu`)
    /// when available and not disabled by `RERAIL_OPS_CPU=1`, otherwise falling back transparently to CPU reference
    /// versions.
    pub fn new() -> Result<Self, String> {
        if std::env::var("RERAIL_OPS_CPU").as_deref() == Ok("1") {
            return Self::cpu();
        }
        #[cfg(all(feature = "device", not(target_family = "wasm")))]
        if let Some(gpu) = rerail_delta_device::Gpu::new() {
            return Self::with_device(Box::new(gpu));
        }
        Self::cpu()
    }

    /// Creates a CPU-only runtime running registered Rust reference/native versions with zero device dependency.
    pub fn cpu() -> Result<Self, String> {
        let mut runner = Runner::empty()?;
        register_main_ops(&mut runner)?;
        Ok(OpsRuntime { runner, dir: Directory::default().with_regions() })
    }

    /// Creates a runtime bound to an explicit [`Kernels`] device (e.g. `Gpu::host`, `Gpu::discrete`, `Gpu::new`).
    pub fn with_device(device: Box<dyn Kernels>) -> Result<Self, String> {
        let mut runner = Runner::empty_on(device)?;
        register_main_ops(&mut runner)?;
        let mut dir = Directory::default().with_regions();
        if let Some(mem) = runner.memory() {
            dir = dir.with_memory(mem);
        }
        if let Some(budget) = runner.budget() {
            dir = dir.with_device_budget(budget);
        }
        Ok(OpsRuntime { runner, dir })
    }

    /// Creates a bare runtime wired to the active compute device (or CPU when none is present) without eagerly
    /// registering static `main_ops()` — used by dynamically lowered UKL operations (`ukl_cone`) that pass an explicit
    /// `Version::ukl_dyn` through [`Self::run_version`].
    pub fn for_dynamic() -> Result<Self, String> {
        if std::env::var("RERAIL_OPS_CPU").as_deref() == Ok("1") {
            let runner = Runner::empty()?;
            return Ok(OpsRuntime { runner, dir: Directory::default().with_regions() });
        }
        #[cfg(all(feature = "device", not(target_family = "wasm")))]
        if let Some(gpu) = rerail_delta_device::Gpu::new() {
            let runner = Runner::empty_on(Box::new(gpu))?;
            let mut dir = Directory::default().with_regions();
            if let Some(mem) = runner.memory() {
                dir = dir.with_memory(mem);
            }
            if let Some(budget) = runner.budget() {
                dir = dir.with_device_budget(budget);
            }
            return Ok(OpsRuntime { runner, dir });
        }
        let runner = Runner::empty()?;
        Ok(OpsRuntime { runner, dir: Directory::default().with_regions() })
    }

    /// Declares an additional operation signature on this runtime's runner and returns its [`OpId`].
    pub fn declare(&mut self, sig: &'static Signature) -> Result<OpId, String> {
        self.runner.declare(sig)
    }

    /// Whether this runtime dispatches UKL versions to a compute device (`false` = Rust reference CPU execution).
    pub fn is_device(&self) -> bool {
        !self.runner.on_cpu()
    }

    pub fn runner(&self) -> &Runner {
        &self.runner
    }

    pub fn dir(&self) -> &Directory {
        &self.dir
    }

    pub fn dir_mut(&mut self) -> &mut Directory {
        &mut self.dir
    }

    /// Zero-copy adoption of an existing open `rerail_blocks::Block`.
    pub fn adopt_open(&mut self, block: Arc<Block>) -> BlockId {
        self.dir.adopt_open(block)
    }

    /// Zero-copy adoption of an existing frozen `rerail_blocks::Frozen` block.
    pub fn adopt_frozen(&mut self, block: Frozen) -> BlockId {
        self.dir.adopt_frozen(block)
    }

    /// Releases a previously adopted or allocated block from the directory.
    pub fn release(&mut self, id: BlockId) {
        self.dir.release(id);
    }

    /// Runs a single registered operation over `slots` and `params` on whichever processor (CPU or device) the runner
    /// owns.
    pub fn run(&self, sig: &'static Signature, slots: &[BlockId], params: &[u8]) -> Result<(), String> {
        self.runner.run(&self.dir, sig, slots, params, Tiling::WHOLE)
    }

    /// Runs an explicit [`Version`] (e.g., a dynamically compiled `Impl::UklDyn` cone kernel or `Impl::NativeCpu`
    /// flavor) through the unified executor (`Directory`, AD-001 batching when open, AD-003 residency, and automatic
    /// `Over::Rerun` capacity growth).
    pub fn run_version(
        &self,
        sig: &'static Signature,
        version: &Version,
        slots: &[BlockId],
        params: &[u8],
    ) -> Result<(), String> {
        self.runner.run_version(&self.dir, sig, version, slots, params, Tiling::WHOLE)
    }

    /// Opens an AD-001 command-buffer batch on the underlying directory so subsequent `run` / `run_version` launches
    /// encode into one shared device command buffer until [`Self::close_batch`].
    pub fn open_batch(&self) {
        self.runner.open_batch(&self.dir);
    }

    /// Flushes and closes the active AD-001 batch, automatically growing and rerunning any launch that overflowed
    /// a `Bound::Capacity(Over::Rerun)` slot.
    pub fn close_batch(&mut self) -> Result<(), String> {
        self.dir.close_batch()
    }

    /// Runs a checked UglyCL program combining registered main-engine operations (AD-001 batched on device, direct on
    /// CPU).
    pub fn run_program(
        &mut self,
        prog: &Program,
        blocks: &[(&str, BlockId)],
        scalars: &[(&str, i64)],
    ) -> Result<program::Report, String> {
        program::run(&self.runner, &mut self.dir, prog, blocks, scalars)
    }

    /// Reads `at..at + len` bytes of `id` on the host (zero-copy on CPU/unified memory; range download on discrete
    /// GPUs, AD-003).
    pub fn read_range(&self, what: &'static str, id: BlockId, at: usize, len: usize) -> Result<rerail_blocks::region::RangePin, String> {
        self.dir.read_range(what, id, at, len)
    }
}

/// Checks whether a registered main-engine UKL kernel flavor is usable on this machine without requiring callers to
/// touch `rerail_gpu` directly (includes Metal, CUDA, OpenCL, and `RERAIL_GPU=cpu`).
pub fn device_available() -> bool {
    #[cfg(all(feature = "device", not(target_family = "wasm")))]
    {
        if std::env::var("RERAIL_OPS_CPU").as_deref() == Ok("1") {
            return false;
        }
        rerail_delta_device::Gpu::new().is_some()
    }
    #[cfg(not(all(feature = "device", not(target_family = "wasm"))))]
    {
        false
    }
}

/// Checks whether a non-CPU GPU compute device (Metal, CUDA, OpenCL) is available through `OpsRuntime`.
pub fn gpu_device_available() -> bool {
    #[cfg(all(feature = "device", not(target_family = "wasm")))]
    {
        if std::env::var("RERAIL_OPS_CPU").as_deref() == Ok("1") {
            return false;
        }
        rerail_delta_device::Gpu::new().is_some_and(|g| g.devices() != Devices::CPU)
    }
    #[cfg(not(all(feature = "device", not(target_family = "wasm"))))]
    {
        false
    }
}

/// Suppresses dead-code warnings when inspecting `Impl` variants in downstream tests.
pub fn is_ukl_version(v: &Version) -> bool {
    v.imp.is_ukl()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::kind;
    use rerail_blocks::gens::BODY_AT;
    use rerail_exec::gpu_plan::{
        FlatPredictNode, JoinAtomDesc, PlanBatchBlock, PlanBlock, PlanColStat, PlanLitDesc, PlanRelStat,
        RelPlanStats, plan_batch_dp, plan_block_cpu,
    };

    const COMPOSED_UGLYCL: &str = r#"
(define (plan-composed plan plan-scr rels cols lits rules nodes roots batch-scr out
                       hdr-off n-rels n-cols n-lits n-rules n-nodes n-trees body-at)
  (cone_plan #:plan plan #:scratch plan-scr #:hdr_off hdr-off #:_pad 0)
  (plan_batch #:rels rels #:cols cols #:lits lits #:rules rules
              #:nodes nodes #:roots roots #:scratch batch-scr #:out out
              #:n_rels n-rels #:n_cols n-cols #:n_lits n-lits #:n_rules n-rules
              #:n_nodes n-nodes #:n_trees n-trees #:body_at body-at #:_pad 0))
"#;

    #[test]
    fn ops_runtime_cpu_and_device_parity_for_cone_plan_and_plan_batch() {
        let rels = [
            RelPlanStats { rows: 10_000, ndv: [10_000, 1_000, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 1, ..Default::default() },
            RelPlanStats { rows: 100, ndv: [100, 25, 0, 0], sq: [0; 4], fd_mask: 0, indexed_col_mask: 3, ..Default::default() },
        ];
        let atoms = [
            JoinAtomDesc { rel_idx: 0, arity: 2, flags: 0, cost_weight: 1, sel_ppm: 1_000_000, const_col_mask: 0, col_var: [0, 1, 255, 255, 255, 255, 255, 255], var_mask: 0b11, fd_col_mask: 0, _pad: 0 },
            JoinAtomDesc { rel_idx: 1, arity: 2, flags: 0, cost_weight: 1, sel_ppm: 1_000_000, const_col_mask: 0, col_var: [1, 2, 255, 255, 255, 255, 255, 255], var_mask: 0b110, fd_col_mask: 0, _pad: 0 },
        ];
        let pb_ref = PlanBlock::build(&rels, &atoms, &[], 0, 1_000, false, 0.0);
        let want_one = plan_block_cpu(&pb_ref);

        let mut cpu_rt = OpsRuntime::cpu().expect("cpu OpsRuntime");
        let pb_cpu = PlanBlock::build(&rels, &atoms, &[], 0, 1_000, false, 0.0);
        let got_cpu = crate::gpu_plan::plan_block_on(&mut cpu_rt, &pb_cpu).expect("cone_plan on cpu OpsRuntime");
        assert_eq!(got_cpu, want_one);

        let mut auto_rt = OpsRuntime::new().expect("default OpsRuntime");
        let pb_auto = PlanBlock::build(&rels, &atoms, &[], 0, 1_000, false, 0.0);
        let got_auto = crate::gpu_plan::plan_block_on(&mut auto_rt, &pb_auto).expect("cone_plan on default OpsRuntime");
        assert_eq!(got_auto, want_one);

        // Also test composing BOTH main-engine operations in one UglyCL program (runs in one AD-001 batch on device).
        let mut batch = PlanBatchBlock::new();
        let r0 = batch.push_rel(PlanRelStat { rel_id: 0, arity: 2, card: 20_000, index_mask: 1, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r0, col: 0, ndv: 20_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        batch.push_col(PlanColStat { rel_id: r0, col: 1, ndv: 500, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        let r1 = batch.push_rel(PlanRelStat { rel_id: 1, arity: 2, card: 40, index_mask: 3, solving: 0, is_view: 0 });
        batch.push_col(PlanColStat { rel_id: r1, col: 0, ndv: 40, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        batch.push_col(PlanColStat { rel_id: r1, col: 1, ndv: 40, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
        let lits = [
            PlanLitDesc { rel_id: r0, kind: 0, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, 65535, 65535, 65535, 65535, 65535, 65535] },
            PlanLitDesc { rel_id: r1, kind: 0, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b110, const_mask: 0, arg_vars: [1, 2, 65535, 65535, 65535, 65535, 65535, 65535] },
        ];
        batch.push_rule(7, true, None, 0, &lits);
        let nodes: [FlatPredictNode; 0] = [];
        let roots: [u32; 0] = [];
        let want_batch = plan_batch_dp(&batch, None, |_| 0.0);

        let prog = program(COMPOSED_UGLYCL, "plan-composed").expect("check composed UglyCL");
        let pb_comp = PlanBlock::build(&rels, &atoms, &[], 0, 1_000, false, 0.0);
        let plan_id = auto_rt.adopt_open(Arc::clone(pb_comp.block()));
        let plan_scr = auto_rt.dir_mut().make(kind::SCRATCH, 8192);
        let write_pod = |rt: &mut OpsRuntime, bytes: &[u8]| -> BlockId {
            let id = rt.dir_mut().make(kind::SCRATCH, bytes.len().max(8));
            if !bytes.is_empty() {
                let b = rt.dir().block(id).expect("just made");
                let mut pin = rerail_blocks::region::pin_block(&b, "test input", true).expect("unused");
                pin.bytes_mut().expect("write")[BODY_AT..BODY_AT + bytes.len()].copy_from_slice(bytes);
            }
            id
        };
        let as_bytes = |ptr: *const u8, len: usize| unsafe { core::slice::from_raw_parts(ptr, len) };
        let rels_id = write_pod(&mut auto_rt, as_bytes(batch.rels.as_ptr().cast(), core::mem::size_of_val(&*batch.rels)));
        let cols_id = write_pod(&mut auto_rt, as_bytes(batch.cols.as_ptr().cast(), core::mem::size_of_val(&*batch.cols)));
        let lits_id = write_pod(&mut auto_rt, as_bytes(batch.lits.as_ptr().cast(), core::mem::size_of_val(&*batch.lits)));
        let rules_id = write_pod(&mut auto_rt, as_bytes(batch.rules.as_ptr().cast(), core::mem::size_of_val(&*batch.rules)));
        let nodes_id = write_pod(&mut auto_rt, &[]);
        let roots_id = write_pod(&mut auto_rt, &[]);
        let batch_scr = auto_rt.dir_mut().make(kind::SCRATCH, 24_576);
        let out_id = auto_rt.dir_mut().make(kind::SCRATCH, 8 + 64);

        let report = auto_rt
            .run_program(
                &prog,
                &[
                    ("plan", plan_id),
                    ("plan-scr", plan_scr),
                    ("rels", rels_id),
                    ("cols", cols_id),
                    ("lits", lits_id),
                    ("rules", rules_id),
                    ("nodes", nodes_id),
                    ("roots", roots_id),
                    ("batch-scr", batch_scr),
                    ("out", out_id),
                ],
                &[
                    ("hdr-off", pb_comp.header_off() as i64),
                    ("n-rels", batch.rels.len() as i64),
                    ("n-cols", batch.cols.len() as i64),
                    ("n-lits", batch.lits.len() as i64),
                    ("n-rules", batch.rules.len() as i64),
                    ("n-nodes", nodes.len() as i64),
                    ("n-trees", roots.len() as i64),
                    ("body-at", BODY_AT as i64),
                ],
            )
            .expect("run composed UglyCL");
        assert_eq!(report.launches, 2);

        let res_pin = auto_rt
            .read_range("composed cone_plan", plan_id, pb_comp.header().result_off as usize, 64)
            .expect("read cone_plan result");
        let got_comp: rerail_exec::gpu_plan::GpuPlanResult =
            unsafe { core::ptr::read_unaligned(res_pin.bytes().as_ptr().cast()) };
        assert_eq!(got_comp, want_one);

        let out_pin = auto_rt.read_range("composed plan_batch", out_id, BODY_AT, 72).expect("read plan_batch");
        let got_rule_id = u32::from_le_bytes(out_pin.bytes()[8..12].try_into().unwrap());
        let got_lit_count = u32::from_le_bytes(out_pin.bytes()[12..16].try_into().unwrap());
        let got_first = u32::from_le_bytes(out_pin.bytes()[16..20].try_into().unwrap()) as u16;
        let got_second = u32::from_le_bytes(out_pin.bytes()[20..24].try_into().unwrap()) as u16;
        assert_eq!(got_rule_id, want_batch[0].rule_id);
        assert_eq!(got_lit_count, want_batch[0].lit_count);
        assert_eq!([got_first, got_second], [want_batch[0].order[0], want_batch[0].order[1]]);
    }

    #[test]
    fn native_cpu_version_checks_and_runs_through_runner() {
        use rerail_blocks::gens::Table;
        use rerail_delta_exec::op::{
            Across, Found, Independence, Mode, NativeCpu, Output, ParamsLayout, Phase, SlotSpec,
        };
        use rerail_delta_twins::{Ctx, Tile, TwinPhase, params};

        params!(pub struct ScaleP {
            pub n: u32,
        });

        fn twin_items(ctx: &Ctx<'_, '_, '_>) -> u32 {
            u32::from_le_bytes(ctx.params[0..4].try_into().unwrap())
        }
        fn twin_run(ctx: &mut Ctx<'_, '_, '_>, tile: Tile) {
            let src = ctx.slots[0].bytes().to_vec();
            let dst = ctx.slots[1].bytes_mut().expect("writable out");
            for i in tile.lo..tile.hi {
                let at = BODY_AT + (i as usize) * 8;
                let v = i64::from_le_bytes(src[at..at + 8].try_into().unwrap());
                dst[at..at + 8].copy_from_slice(&(v * 3 + 1).to_le_bytes());
            }
        }
        fn extract_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
            if slot != 1 || bytes.len() < BODY_AT + 16 * 8 {
                return Vec::new();
            }
            let mut rows = Vec::with_capacity(16);
            for i in 0..16usize {
                let at = BODY_AT + i * 8;
                let v = i64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
                rows.push(vec![i as i64, v]);
            }
            rows
        }

        static SLOTS: &[SlotSpec] = &[
            SlotSpec { name: "in", mode: Mode::Read, kind: kind::SCRATCH },
            SlotSpec { name: "out", mode: Mode::Write, kind: kind::SCRATCH },
        ];
        static SHAPE: &[Phase] = &[Phase::lanes("scale", Found::Fixed, Across::Nothing, Output::InPlace, &[])];
        static SIG: &Signature = &Signature::new(
            "test_native_scale",
            SLOTS,
            ParamsLayout::of::<ScaleP>(),
            SHAPE,
            Independence::Along("item"),
            extract_facts,
        );
        static TWIN: &[TwinPhase] = &[TwinPhase { name: "scale", items: twin_items, run: twin_run, again: None }];

        struct SpecializedScale {
            factor: i64,
            bias: i64,
        }
        impl NativeCpu for SpecializedScale {
            fn items(&self, _phase: usize, ctx: &Ctx<'_, '_, '_>) -> u32 {
                u32::from_le_bytes(ctx.params[0..4].try_into().unwrap())
            }
            fn run(&self, _phase: usize, ctx: &mut Ctx<'_, '_, '_>, tile: Tile) {
                let src = ctx.slots[0].bytes().to_vec();
                let dst = ctx.slots[1].bytes_mut().expect("writable out");
                for i in tile.lo..tile.hi {
                    let at = BODY_AT + (i as usize) * 8;
                    let v = i64::from_le_bytes(src[at..at + 8].try_into().unwrap());
                    dst[at..at + 8].copy_from_slice(&(v * self.factor + self.bias).to_le_bytes());
                }
            }
        }

        let mk_case = |dir: &mut Directory| -> Case {
            let n = 16usize;
            let inp = dir.make(kind::SCRATCH, n * 8);
            let out = dir.make(kind::SCRATCH, n * 8);
            {
                let b = dir.block(inp).unwrap();
                let mut pin = rerail_blocks::region::pin_block(&b, "init", true).unwrap();
                let buf = pin.bytes_mut().unwrap();
                for i in 0..n {
                    buf[BODY_AT + i * 8..BODY_AT + (i + 1) * 8].copy_from_slice(&((i as i64) - 5).to_le_bytes());
                }
            }
            Case { slots: vec![inp, out], params: (n as u32).to_le_bytes().to_vec() }
        };

        let mut runner = Runner::empty().expect("empty runner");
        let rop = runner.declare(SIG).expect("declare on runner");
        runner.register_reference(Version::twin(rop, "twin", TWIN, SHAPE)).expect("ref");

        // A buggy NativeCpu implementation must be rejected by Registry::check.
        let bad = Version::native_cpu(rop, "bad_jit", Arc::new(SpecializedScale { factor: 2, bias: 1 }), SHAPE);
        assert!(runner.registry().check(&bad, &mk_case, &CHECK_TILINGS).is_err(), "wrong NativeCpu must fail equivalence check");

        // A semantically equivalent NativeCpu implementation passes check (tilings + wide) and runs via Runner!
        let good = Version::native_cpu(rop, "good_jit", Arc::new(SpecializedScale { factor: 3, bias: 1 }), SHAPE);
        let token = runner.registry().check(&good, &mk_case, &CHECK_TILINGS).expect("matching NativeCpu must pass check");
        runner.register(good, token).expect("register verified NativeCpu");

        let mut dir = Directory::default().with_regions();
        let case = mk_case(&mut dir);
        runner.run(&dir, SIG, &case.slots, &case.params, Tiling::WHOLE).expect("run NativeCpu via Runner");
        let pin = dir.read_range("check out", case.slots[1], BODY_AT, 16 * 8).expect("read out");
        for i in 0..16usize {
            let got = i64::from_le_bytes(pin.bytes()[i * 8..i * 8 + 8].try_into().unwrap());
            assert_eq!(got, ((i as i64) - 5) * 3 + 1);
        }
    }

    #[test]
    fn ukl_cone_native_cpu_and_device_check_on_parity() {
        use rerail_blocks::vector::Vector;
        use rerail_exec::pipeline::{
            AggKind, ConePlan, ConeStage, KeyPlan, OfPlan, OpPlan, PipelinePlan, ProbeSrc, ScanSrc, ScanWindow,
            SinkPlan, TermPlan,
        };
        use rerail_exec::plan_at::held::HeldRel;
        use rerail_exec::spec::Source;
        use rerail_exec::{HeadInfo, HeadRole};
        use rerail_join_forms::{Emit, Form};
        use rerail_logic_core::code_rule_dsl::facts::rows::{Life, Rows};

        let mk_held = |name: &str, rows: &[[i64; 2]]| -> Arc<HeldRel> {
            let mut r = Rows::living(2, Life::Run);
            let flat: Vec<i64> = rows.iter().flat_map(|row| row.iter().copied()).collect();
            r.extend_from_slice(&flat);
            let n = rows.len();
            Arc::new(HeldRel {
                name: Some(name.to_owned()),
                k: 2,
                base: true,
                types: vec![b'i'; 2],
                rows: r.freeze(n),
                n,
                ndead: 0,
                dead: Vector::new(),
                lying: vec![(0, n as u32, vec![0, 1])],
                kept: Vec::new(),
                sketches: Vec::new(),
                view: None,
                keyed: None,
                from: None,
                start: None,
                shared_orders: Arc::default(),
            })
        };

        let src_rows: Vec<[i64; 2]> = (0..32i64).map(|i| [i % 8, i * 3 + 1]).collect();
        let lkp_rows: Vec<[i64; 2]> = (0..16i64).map(|i| [i % 8, i + 10]).collect();
        let inputs = vec![mk_held("src", &src_rows), mk_held("lkp", &lkp_rows)];

        // Cone: scan src(s0, s1) -> agg sum of lkp(s0, col 1) -> s2 -> func add(s1, s2) -> s3 -> emit (s0, s3).
        let p0 = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 4,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Agg {
                    src: ProbeSrc::Input(1),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    tests: vec![],
                    col: Some(1),
                    kind: AggKind::Sum,
                    out: 2,
                    bind: true,
                    bound: None,
                },
                OpPlan::Func {
                    name: "add".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    args: vec![KeyPlan::Slot(1), KeyPlan::Slot(2)],
                    out: 3,
                    bind: true,
                    texts: false,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(3)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let plan = ConePlan {
            name: "ukl_cone_check_on_test".into(),
            inputs: vec![Source::Native("src".into()), Source::Native("lkp".into())],
            heads: vec![HeadInfo {
                name: "out".into(),
                k: 2,
                types: vec![b'i'; 2],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p0],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0xDEAD_C0DE_0042,
        };

        let mut orders = vec![Vec::new(); inputs.len()];
        let prep = crate::ukl_cone::prepare_ukl_cone(&plan, 0, &inputs, None, &mut orders, |_| None)
            .expect("prepare_ukl_cone")
            .expect("eligible cone");

        // 1) Run via `UklConeSession::cpu()` (`Impl::NativeCpu`) and `UklConeSession::new()` (device if available).
        let mut cpu_sess = crate::ukl_cone::UklConeSession::cpu().expect("cpu session");
        let cpu_out = cpu_sess.run_wave(&[(&prep, ScanWindow::ALL)]).expect("cpu wave").pop().unwrap();
        let mut auto_sess = crate::ukl_cone::UklConeSession::new().expect("auto session");
        let auto_out = auto_sess.run_wave(&[(&prep, ScanWindow::ALL)]).expect("auto wave").pop().unwrap();
        assert_eq!(cpu_out.rows, 32);
        assert_eq!(auto_out.rows, 32);

        let collect = |out: &crate::ukl_cone::UklConeOut| {
            let mut rows: Vec<[i64; 2]> = (0..out.rows)
                .map(|r| [out.part.rel().get(r, 0), out.part.rel().get(r, 1)])
                .collect();
            rows.sort();
            rows
        };
        assert_eq!(collect(&cpu_out), collect(&auto_out), "NativeCpu and UklDyn outputs must match bit-for-bit");

        // 2) When a device is present, verify `Impl::UklDyn` against `Impl::NativeCpu` via `Registry::check_on`!
        #[cfg(feature = "device")]
        crate::ukl_cone::verify_ukl_cone_equivalence(&prep, ScanWindow::ALL)
            .expect("Registry::check_on(UklDyn vs NativeCpu) must pass across tilings and wide launches");
    }
}
