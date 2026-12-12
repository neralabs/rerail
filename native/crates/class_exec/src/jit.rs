//! Cranelift JIT backend implementing `rerail_exec::pipeline::JitRegistry`.
//!
//! Two native compilation tiers over the `#[repr(C)] FlatChunk` ABI (zero dependency on `rerail-setfix`):
//! 1. **Tier 1 (`compile_step_run` → `StepJitFn`)**: fuses any contiguous run of in-place operators (`Eq`, `Ne`, `Lt`,
//!    `Doc`, `InSet` (≤16 elements), `Let`, `DocOf`, and checked integer arithmetic `Func`: `add`/`sub`/`mul`/`div`/
//!    `mod`/`min`/`max`) into a single tight Cranelift loop over `FlatChunk`'s 4×64-bit `live` words and contiguous
//!    column buffer, with per-lane SSA register caching and short-circuit exits.
//! 2. **Tier 2 (`compile_cone` → `ConeJitFn`)**: compiles an entire acyclic `ConePlan` (multi-pipeline scan + fused
//!    in-place filter/map/arith + emit + stage advance) into one native function cached by `ConePlan::digest()`,
//!    invoking `JitConeVtable` trampolines for scan/emit/advance with the fused operator body inlined directly.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use rerail_exec::pipeline::{
    AstInst, CHUNK, ConeJitFn, ConePlan, ConeStage, FlatChunk, JitConeVtable, JitRegistry, KeyPlan, LIVE_WORDS,
    OpPlan, ScanSrc, SinkPlan, StepJitFn, TapeAxisKind, TapeCode, TapeHandle, TermPlan,
};
use rerail_reads::view::TapeView;

const _: () = assert!(std::mem::size_of::<TapeCode>() == 8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Min,
    Max,
}

fn arith_op(name: &str, nargs: usize) -> Option<ArithOp> {
    if nargs != 2 {
        return None;
    }
    match name {
        "add" | "rr_add" => Some(ArithOp::Add),
        "sub" | "rr_sub" => Some(ArithOp::Sub),
        "mul" | "rr_mul" => Some(ArithOp::Mul),
        "div" | "rr_div" => Some(ArithOp::Div),
        "mod" => Some(ArithOp::Rem),
        "min" | "rr_min" => Some(ArithOp::Min),
        "max" | "rr_max" => Some(ArithOp::Max),
        _ => None,
    }
}

/// Returns `true` if `op` can be compiled natively into a fused `StepJitFn` over `FlatChunk`.
pub fn is_jit_step_op(op: &OpPlan) -> bool {
    match op {
        OpPlan::Eq { .. }
        | OpPlan::Ne { .. }
        | OpPlan::Lt { .. }
        | OpPlan::Doc { .. }
        | OpPlan::Let { .. }
        | OpPlan::DocOf { .. } => true,
        OpPlan::InSet { set, .. } => set.len() <= 16,
        OpPlan::Func { name, args, .. } => arith_op(name, args.len()).is_some(),
        _ => false,
    }
}

fn step_run_digest(ops: &[OpPlan]) -> u64 {
    let mut h = DefaultHasher::new();
    ops.hash(&mut h);
    h.finish()
}

/// Returns `true` if `plan` is eligible for Tier 2 whole-cone Cranelift compilation (`ConeJitFn` over `JitConeVtable`),
/// supporting acyclic cones with `Scan`, fused SIMD in-place ops (`Eq`/`Ne`/`Lt`/`Doc`/`InSet`/`Let`/`DocOf`/checked
/// arithmetic), `Probe`/`Semi`/`Anti`, inlined `SinkPlan::Stream` chains, and `SinkPlan::Head`.
pub fn is_jit_cone_eligible(plan: &ConePlan) -> bool {
    if !plan.gates.is_empty() || !plan.requests.is_empty() || plan.stages.is_empty() {
        return false;
    }
    let mut any_work = false;
    for stage in &plan.stages {
        let ConeStage::Acyclic { roots } = stage else {
            return false;
        };
        for &pi in roots {
            let mut cur = pi;
            let mut depth = 0usize;
            loop {
                if depth > plan.pipelines.len() {
                    return false;
                }
                let p = &plan.pipelines[cur];
                if p.ops.is_empty() {
                    return false;
                }
                match &p.ops[0] {
                    OpPlan::Scan { src: ScanSrc::Input(_) | ScanSrc::HeadFull(_), .. } if depth == 0 => {}
                    OpPlan::Scan { src: ScanSrc::Streamed, .. } if depth > 0 => {}
                    _ => return false,
                }
                for op in &p.ops[1..] {
                    match op {
                        OpPlan::Probe { .. } | OpPlan::TapeAxis { .. } | OpPlan::AstMatch { .. } => any_work = true,
                        other if is_jit_step_op(other) => any_work = true,
                        _ => return false,
                    }
                }
                match &p.sink {
                    SinkPlan::Head { out, .. } => {
                        if out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
                            return false;
                        }
                        break;
                    }
                    SinkPlan::Stream { consumer, out, .. } => {
                        if out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
                            return false;
                        }
                        any_work = true;
                        cur = *consumer;
                        depth += 1;
                    }
                }
            }
        }
    }
    any_work
}

#[cfg(not(target_family = "wasm"))]
mod native {
    use super::*;
    use std::sync::{Mutex, RwLock};

    use cranelift_codegen::ir::condcodes::IntCC;
    use cranelift_codegen::ir::{
        AbiParam, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, UserFuncName, Value, types,
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_jit::{ArenaMemoryProvider, JITBuilder, JITModule};
    use cranelift_module::{FuncId, Linkage, Module};

    const CODE_RESERVE: usize = 64 << 20;

    fn cone_uses_inline_tape(plan: &ConePlan) -> bool {
        plan.pipelines.iter().any(|p| {
            p.ops.iter().any(|op| match op {
                OpPlan::TapeAxis { axis, .. } => axis.is_scalar(),
                OpPlan::AstMatch { program, .. } => AstInst::is_linear_program(program),
                _ => false,
            })
        })
    }

    const DEFAULT_SHARED_MIN_ROWS: usize = 65_536;

    struct JitCompiler {
        module: JITModule,
        read_ids: Option<rerail_clif::inline::ReadIds>,
        seq: u64,
    }

    // SAFETY: `JITModule` is only accessed while holding `Mutex<JitCompiler>`, and finalized code pointers live for
    // the lifetime of `CraneliftJit` (`Arc<CraneliftJit>`).
    unsafe impl Send for JitCompiler {}

    /// Cranelift JIT kernel compiler and cache behind `rerail_exec::pipeline::JitRegistry`.
    ///
    /// Cache lookups use read-mostly `RwLock`s separate from the compiler `Mutex` so multi-threaded cache hits never
    /// contend with another thread compiling a new kernel.
    pub struct CraneliftJit {
        step_cache: RwLock<HashMap<u64, StepJitFn>>,
        cone_cache: RwLock<HashMap<u64, ConeJitFn>>,
        compiler: Mutex<JitCompiler>,
        min_rows: usize,
        step_compiles: AtomicU64,
        step_hits: AtomicU64,
        cone_compiles: AtomicU64,
        cone_hits: AtomicU64,
    }

    impl CraneliftJit {
        /// Creates a fresh Cranelift JIT instance (`min_rows = 0`, compiling on every cache miss).
        pub fn new() -> anyhow::Result<Self> {
            Self::with_min_rows(0)
        }

        /// Creates a fresh Cranelift JIT instance that only triggers fresh compiles when estimated scanned rows
        /// reach `min_rows` (already-cached kernels are always reused regardless of row count).
        pub fn with_min_rows(min_rows: usize) -> anyhow::Result<Self> {
            let mut flags = vec![("opt_level", "speed"), ("enable_multi_ret_implicit_sret", "true")];
            if cfg!(target_arch = "x86_64") {
                flags.push(("preserve_frame_pointers", "true"));
            }
            let mut builder = JITBuilder::with_flags(&flags, cranelift_module::default_libcall_names())
                .map_err(|e| anyhow::anyhow!("cranelift JITBuilder: {e}"))?;
            let arena = ArenaMemoryProvider::new_with_size(CODE_RESERVE)
                .map_err(|e| anyhow::anyhow!("cranelift ArenaMemoryProvider: {e}"))?;
            builder.memory_provider(Box::new(arena));
            let module = JITModule::new(builder);
            Ok(CraneliftJit {
                step_cache: RwLock::new(HashMap::new()),
                cone_cache: RwLock::new(HashMap::new()),
                compiler: Mutex::new(JitCompiler { module, read_ids: None, seq: 0 }),
                min_rows,
                step_compiles: AtomicU64::new(0),
                step_hits: AtomicU64::new(0),
                cone_compiles: AtomicU64::new(0),
                cone_hits: AtomicU64::new(0),
            })
        }

        /// Returns a process-wide shared `Arc<CraneliftJit>` gated by `RERAIL_CLASS_JIT_MIN_ROWS` (default 65536) so
        /// tiny/incremental strata skip Cranelift compilation while hot strata compile once and hit the lock-free-read
        /// cache across worker threads.
        pub fn shared() -> Arc<Self> {
            static SHARED: OnceLock<Arc<CraneliftJit>> = OnceLock::new();
            Arc::clone(SHARED.get_or_init(|| {
                let min_rows = std::env::var("RERAIL_CLASS_JIT_MIN_ROWS")
                    .ok()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(DEFAULT_SHARED_MIN_ROWS);
                Arc::new(CraneliftJit::with_min_rows(min_rows).expect("init CraneliftJit"))
            }))
        }

        pub fn compiled_steps(&self) -> u64 {
            self.step_compiles.load(Ordering::Relaxed)
        }

        pub fn step_cache_hits(&self) -> u64 {
            self.step_hits.load(Ordering::Relaxed)
        }

        pub fn compiled_cones(&self) -> u64 {
            self.cone_compiles.load(Ordering::Relaxed)
        }

        pub fn cone_cache_hits(&self) -> u64 {
            self.cone_hits.load(Ordering::Relaxed)
        }

        fn lookup_step(&self, ops: &[OpPlan]) -> Option<StepJitFn> {
            if ops.is_empty() || !ops.iter().all(is_jit_step_op) {
                return None;
            }
            let key = step_run_digest(ops);
            let f = self.step_cache.read().ok()?.get(&key).copied()?;
            self.step_hits.fetch_add(1, Ordering::Relaxed);
            Some(f)
        }

        fn lookup_cone(&self, plan: &ConePlan) -> Option<ConeJitFn> {
            let key = plan.digest;
            let f = self.cone_cache.read().ok()?.get(&key).copied()?;
            self.cone_hits.fetch_add(1, Ordering::Relaxed);
            Some(f)
        }

        fn compile_step_inner(&self, ops: &[OpPlan]) -> Option<StepJitFn> {
            if ops.is_empty() || !ops.iter().all(is_jit_step_op) {
                return None;
            }
            let key = step_run_digest(ops);
            if let Ok(cache) = self.step_cache.read()
                && let Some(&f) = cache.get(&key)
            {
                self.step_hits.fetch_add(1, Ordering::Relaxed);
                return Some(f);
            }
            let mut g = self.compiler.lock().ok()?;
            if let Ok(cache) = self.step_cache.read()
                && let Some(&f) = cache.get(&key)
            {
                self.step_hits.fetch_add(1, Ordering::Relaxed);
                return Some(f);
            }
            let ptr_ty = g.module.target_config().pointer_type();
            let cc = g.module.isa().default_call_conv();
            let mut sig = Signature::new(cc);
            sig.params.push(AbiParam::new(ptr_ty)); // step_ctx: *mut u8
            sig.params.push(AbiParam::new(ptr_ty)); // chunk: *mut FlatChunk
            sig.returns.push(AbiParam::new(types::I32)); // kept: u32

            let name = format!("rr_step_{}_{key:016x}", g.seq);
            g.seq += 1;
            let func_id = g.module.declare_function(&name, Linkage::Export, &sig).ok()?;
            let mut ctx = g.module.make_context();
            ctx.func.signature = sig;
            ctx.func.name = UserFuncName::user(0, func_id.as_u32());

            {
                let mut fb_ctx = FunctionBuilderContext::new();
                let mut f = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
                let entry = f.create_block();
                f.append_block_params_for_function_params(entry);
                f.switch_to_block(entry);
                f.seal_block(entry);

                let chunk_ptr = f.block_params(entry)[1];
                let kept_u32 = emit_fused_ops_body(&mut f, ptr_ty, chunk_ptr, ops);
                f.ins().return_(&[kept_u32]);
                f.finalize();
            }

            g.module.define_function(func_id, &mut ctx).ok()?;
            g.module.clear_context(&mut ctx);
            g.module.finalize_definitions().ok()?;
            let code_ptr = g.module.get_finalized_function(func_id);
            // SAFETY: `sig` matches `unsafe extern "C" fn(*mut u8, *mut FlatChunk) -> u32`.
            let func: StepJitFn = unsafe { std::mem::transmute(code_ptr) };
            if let Ok(mut cache) = self.step_cache.write() {
                cache.insert(key, func);
            }
            self.step_compiles.fetch_add(1, Ordering::Relaxed);
            Some(func)
        }

        fn compile_cone_inner(&self, plan: &ConePlan) -> Option<ConeJitFn> {
            if !is_jit_cone_eligible(plan) {
                return None;
            }
            let key = plan.digest;
            if let Ok(cache) = self.cone_cache.read()
                && let Some(&f) = cache.get(&key)
            {
                self.cone_hits.fetch_add(1, Ordering::Relaxed);
                return Some(f);
            }
            let mut g = self.compiler.lock().ok()?;
            if let Ok(cache) = self.cone_cache.read()
                && let Some(&f) = cache.get(&key)
            {
                self.cone_hits.fetch_add(1, Ordering::Relaxed);
                return Some(f);
            }
            let needs_clif_reads = cone_uses_inline_tape(plan);
            if needs_clif_reads && g.read_ids.is_none() {
                rerail_clif::inline::define_cold(&mut g.module, &mut |m, id, c| {
                    m.define_function(id, c).map_err(Box::new)
                })
                .ok()?;
                g.read_ids = Some(rerail_clif::inline::ReadIds::declare(&mut g.module).ok()?);
            }
            let read_ids = g.read_ids;

            let ptr_ty = g.module.target_config().pointer_type();
            let cc = g.module.isa().default_call_conv();

            // Signature for continuation functions: `extern "C" fn(vtable: *mut u8, chunk: *mut FlatChunk) -> i32`.
            let mut cont_sig = Signature::new(cc);
            cont_sig.params.push(AbiParam::new(ptr_ty));
            cont_sig.params.push(AbiParam::new(ptr_ty));
            cont_sig.returns.push(AbiParam::new(types::I32));

            // Pass 1: Collect every `(pi, start_op)` entry point needed (each root's `(pi, 1)` plus each expanding
            // `Probe`'s `(pi, op_idx + 1)` continuation across the root and any `SinkPlan::Stream` consumers).
            let mut entries: Vec<(usize, usize)> = Vec::new();
            let mut entry_ids: HashMap<(usize, usize), FuncId> = HashMap::new();
            let mut add_entry = |g: &mut JitCompiler, pi: usize, start_op: usize| -> Option<FuncId> {
                if let Some(&id) = entry_ids.get(&(pi, start_op)) {
                    return Some(id);
                }
                let name = format!("rr_cont_{}_{key:016x}_{pi}_{start_op}", g.seq);
                g.seq += 1;
                let id = g.module.declare_function(&name, Linkage::Local, &cont_sig).ok()?;
                entry_ids.insert((pi, start_op), id);
                entries.push((pi, start_op));
                Some(id)
            };

            for stage in &plan.stages {
                let ConeStage::Acyclic { roots } = stage else { unreachable!() };
                for &root_pi in roots {
                    add_entry(&mut g, root_pi, 1)?;
                    let mut cur = root_pi;
                    loop {
                        let p = &plan.pipelines[cur];
                        for (oi, op) in p.ops.iter().enumerate().skip(1) {
                            let is_expanding = match op {
                                OpPlan::Probe { neg: false, semi: false, .. } => true,
                                OpPlan::TapeAxis { axis, .. } => !axis.is_scalar(),
                                OpPlan::AstMatch { program, .. } => !AstInst::is_linear_program(program),
                                _ => false,
                            };
                            if is_expanding {
                                add_entry(&mut g, cur, oi + 1)?;
                            }
                        }
                        match p.sink {
                            SinkPlan::Stream { consumer, .. } => cur = consumer,
                            SinkPlan::Head { .. } => break,
                        }
                    }
                }
            }

            // Pass 2: Define every `(pi, start_op)` continuation function.
            for (pi, start_op) in entries {
                let func_id = entry_ids[&(pi, start_op)];
                let mut ctx = g.module.make_context();
                ctx.func.signature = cont_sig.clone();
                ctx.func.name = UserFuncName::user(0, func_id.as_u32());
                {
                    let mut fb_ctx = FunctionBuilderContext::new();
                    let mut f = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
                    let entry = f.create_block();
                    f.append_block_params_for_function_params(entry);
                    f.switch_to_block(entry);
                    f.seal_block(entry);

                    let vt = f.block_params(entry)[0];
                    let chunk_ptr = f.block_params(entry)[1];
                    emit_pipeline_tail(
                        &mut g.module,
                        &mut f,
                        ptr_ty,
                        cc,
                        plan,
                        &entry_ids,
                        read_ids,
                        vt,
                        chunk_ptr,
                        pi,
                        start_op,
                    );
                    f.finalize();
                }
                if needs_clif_reads {
                    rerail_clif::inline::reads(&mut g.module, &mut ctx).ok()?;
                }
                g.module.define_function(func_id, &mut ctx).ok()?;
                g.module.clear_context(&mut ctx);
            }

            // Pass 3: Define the top-level cone driver `extern "C" fn(vtable: *mut JitConeVtable) -> i32`.
            let mut sig = Signature::new(cc);
            sig.params.push(AbiParam::new(ptr_ty));
            sig.returns.push(AbiParam::new(types::I32));
            let name = format!("rr_cone_{}_{key:016x}", g.seq);
            g.seq += 1;
            let func_id = g.module.declare_function(&name, Linkage::Export, &sig).ok()?;
            let mut ctx = g.module.make_context();
            ctx.func.signature = sig;
            ctx.func.name = UserFuncName::user(0, func_id.as_u32());

            {
                let mut fb_ctx = FunctionBuilderContext::new();
                let mut f = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
                let entry = f.create_block();
                f.append_block_params_for_function_params(entry);
                f.switch_to_block(entry);
                f.seal_block(entry);

                let vt = f.block_params(entry)[0];
                let flags = MemFlags::trusted();

                let off_ctx = std::mem::offset_of!(JitConeVtable, ctx) as i32;
                let off_chunk = std::mem::offset_of!(JitConeVtable, chunk) as i32;
                let off_scan = std::mem::offset_of!(JitConeVtable, scan_next) as i32;
                let off_adv = std::mem::offset_of!(JitConeVtable, advance_all) as i32;

                let ctx_ptr = f.ins().load(ptr_ty, flags, vt, off_ctx);
                let chunk_ptr = f.ins().load(ptr_ty, flags, vt, off_chunk);
                let scan_fn = f.ins().load(ptr_ty, flags, vt, off_scan);
                let adv_fn = f.ins().load(ptr_ty, flags, vt, off_adv);

                let mut scan_sig = Signature::new(cc);
                scan_sig.params.push(AbiParam::new(ptr_ty));
                scan_sig.params.push(AbiParam::new(types::I32));
                scan_sig.params.push(AbiParam::new(ptr_ty));
                scan_sig.params.push(AbiParam::new(ptr_ty));
                scan_sig.returns.push(AbiParam::new(types::I32));
                let scan_sig_ref = f.import_signature(scan_sig);

                let mut adv_sig = Signature::new(cc);
                adv_sig.params.push(AbiParam::new(ptr_ty));
                adv_sig.returns.push(AbiParam::new(types::I32));
                let adv_sig_ref = f.import_signature(adv_sig);

                let cursor_slot = f.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
                let cursor_ptr = f.ins().stack_addr(ptr_ty, cursor_slot, 0);

                let fail_blk = f.create_block();

                for stage in &plan.stages {
                    let ConeStage::Acyclic { roots } = stage else { unreachable!() };
                    for &pi in roots {
                        let root_tail_ref = g.module.declare_func_in_func(entry_ids[&(pi, 1)], f.func);
                        let zero64 = f.ins().iconst(types::I64, 0);
                        f.ins().stack_store(zero64, cursor_slot, 0);

                        let loop_hdr = f.create_block();
                        let loop_body = f.create_block();
                        let loop_done = f.create_block();

                        f.ins().jump(loop_hdr, &[]);
                        f.switch_to_block(loop_hdr);

                        let pi_val = f.ins().iconst(types::I32, pi as i64);
                        let call = f.ins().call_indirect(scan_sig_ref, scan_fn, &[ctx_ptr, pi_val, cursor_ptr, chunk_ptr]);
                        let scanned = f.inst_results(call)[0];
                        let is_err = f.ins().icmp_imm(IntCC::SignedLessThan, scanned, 0);
                        let check_empty = f.create_block();
                        f.ins().brif(is_err, fail_blk, &[], check_empty, &[]);

                        f.switch_to_block(check_empty);
                        f.seal_block(check_empty);
                        let is_done = f.ins().icmp_imm(IntCC::Equal, scanned, 0);
                        f.ins().brif(is_done, loop_done, &[], loop_body, &[]);

                        f.switch_to_block(loop_body);
                        f.seal_block(loop_body);
                        let tcall = f.ins().call(root_tail_ref, &[vt, chunk_ptr]);
                        let trc = f.inst_results(tcall)[0];
                        let tail_err = f.ins().icmp_imm(IntCC::NotEqual, trc, 0);
                        f.ins().brif(tail_err, fail_blk, &[], loop_hdr, &[]);

                        f.seal_block(loop_hdr);
                        f.switch_to_block(loop_done);
                        f.seal_block(loop_done);
                    }
                    let acall = f.ins().call_indirect(adv_sig_ref, adv_fn, &[ctx_ptr]);
                    let arc = f.inst_results(acall)[0];
                    let adv_err = f.ins().icmp_imm(IntCC::NotEqual, arc, 0);
                    let next_stage = f.create_block();
                    f.ins().brif(adv_err, fail_blk, &[], next_stage, &[]);
                    f.switch_to_block(next_stage);
                    f.seal_block(next_stage);
                }

                let ok = f.ins().iconst(types::I32, 0);
                f.ins().return_(&[ok]);

                f.switch_to_block(fail_blk);
                f.seal_block(fail_blk);
                let err = f.ins().iconst(types::I32, -1);
                f.ins().return_(&[err]);

                f.finalize();
            }

            g.module.define_function(func_id, &mut ctx).ok()?;
            g.module.clear_context(&mut ctx);
            g.module.finalize_definitions().ok()?;
            let code_ptr = g.module.get_finalized_function(func_id);
            // SAFETY: `sig` matches `unsafe extern "C" fn(*mut u8) -> i32`.
            let func: ConeJitFn = unsafe { std::mem::transmute(code_ptr) };
            if let Ok(mut cache) = self.cone_cache.write() {
                cache.insert(key, func);
            }
            self.cone_compiles.fetch_add(1, Ordering::Relaxed);
            Some(func)
        }
    }

    /// Emits the body of a continuation `(pi, start_op..)` including fused SIMD in-place runs, `Semi`/`Anti`
    /// trampolines, expanding `Probe` continuations, inlined zero-alias SIMD `SinkPlan::Stream` remaps, and
    /// `SinkPlan::Head` emits. Always terminates the current block with `return_`.
    #[allow(clippy::too_many_arguments)]
    fn emit_pipeline_tail(
        module: &mut JITModule,
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        cc: cranelift_codegen::isa::CallConv,
        plan: &ConePlan,
        entry_ids: &HashMap<(usize, usize), FuncId>,
        read_ids: Option<rerail_clif::inline::ReadIds>,
        vt: Value,
        chunk_ptr: Value,
        start_pi: usize,
        start_op: usize,
    ) {
        let flags = MemFlags::trusted();
        let off_ctx = std::mem::offset_of!(JitConeVtable, ctx) as i32;
        let off_semi = std::mem::offset_of!(JitConeVtable, semi_anti) as i32;
        let off_probe = std::mem::offset_of!(JitConeVtable, probe_expand) as i32;
        let off_emit = std::mem::offset_of!(JitConeVtable, emit_head) as i32;
        let off_tape_expand = std::mem::offset_of!(JitConeVtable, tape_expand) as i32;
        let off_ast_match = std::mem::offset_of!(JitConeVtable, ast_match) as i32;

        let ctx_ptr = f.ins().load(ptr_ty, flags, vt, off_ctx);

        let mut cur_pi = start_pi;
        let mut idx = start_op;

        loop {
            let p = &plan.pipelines[cur_pi];
            let nops = p.ops.len();
            while idx < nops {
                if is_jit_step_op(&p.ops[idx]) {
                    let mut end = idx + 1;
                    while end < nops && is_jit_step_op(&p.ops[end]) {
                        end += 1;
                    }
                    let kept = emit_fused_ops_body(f, ptr_ty, chunk_ptr, &p.ops[idx..end]);
                    let any = f.ins().icmp_imm(IntCC::NotEqual, kept, 0);
                    let next_blk = f.create_block();
                    let ret_zero = f.create_block();
                    f.ins().brif(any, next_blk, &[], ret_zero, &[]);
                    f.switch_to_block(ret_zero);
                    f.seal_block(ret_zero);
                    let z = f.ins().iconst(types::I32, 0);
                    f.ins().return_(&[z]);
                    f.switch_to_block(next_blk);
                    f.seal_block(next_blk);
                    idx = end;
                    continue;
                }
                match &p.ops[idx] {
                    OpPlan::Probe { neg: true, .. } | OpPlan::Probe { semi: true, .. } => {
                        let semi_fn = f.ins().load(ptr_ty, flags, vt, off_semi);
                        let mut sig = Signature::new(cc);
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.returns.push(AbiParam::new(types::I32));
                        let sig_ref = f.import_signature(sig);
                        let pi_v = f.ins().iconst(types::I32, cur_pi as i64);
                        let oi_v = f.ins().iconst(types::I32, idx as i64);
                        let call = f.ins().call_indirect(sig_ref, semi_fn, &[ctx_ptr, pi_v, oi_v, chunk_ptr]);
                        let kept = f.inst_results(call)[0];
                        let any = f.ins().icmp_imm(IntCC::NotEqual, kept, 0);
                        let next_blk = f.create_block();
                        let ret_zero = f.create_block();
                        f.ins().brif(any, next_blk, &[], ret_zero, &[]);
                        f.switch_to_block(ret_zero);
                        f.seal_block(ret_zero);
                        let z = f.ins().iconst(types::I32, 0);
                        f.ins().return_(&[z]);
                        f.switch_to_block(next_blk);
                        f.seal_block(next_blk);
                        idx += 1;
                    }
                    OpPlan::Probe { neg: false, semi: false, .. } => {
                        let probe_fn = f.ins().load(ptr_ty, flags, vt, off_probe);
                        let mut sig = Signature::new(cc);
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.returns.push(AbiParam::new(types::I32));
                        let sig_ref = f.import_signature(sig);
                        let cont_ref = module.declare_func_in_func(entry_ids[&(cur_pi, idx + 1)], f.func);
                        let cont_addr = f.ins().func_addr(ptr_ty, cont_ref);
                        let pi_v = f.ins().iconst(types::I32, cur_pi as i64);
                        let oi_v = f.ins().iconst(types::I32, idx as i64);
                        let call = f.ins().call_indirect(sig_ref, probe_fn, &[vt, pi_v, oi_v, chunk_ptr, cont_addr]);
                        let rc = f.inst_results(call)[0];
                        f.ins().return_(&[rc]);
                        return;
                    }
                    OpPlan::TapeAxis { tape, axis, node, out, bind, kind_filter, field_filter, named_only }
                        if axis.is_scalar() =>
                    {
                        let rids = read_ids.expect("read_ids initialized for tape cone");
                        let kept = emit_inline_tape_axis(
                            f,
                            ptr_ty,
                            cc,
                            &rids,
                            vt,
                            ctx_ptr,
                            chunk_ptr,
                            *tape,
                            *axis,
                            *node,
                            *out,
                            *bind,
                            *kind_filter,
                            *field_filter,
                            *named_only,
                        );
                        let any = f.ins().icmp_imm(IntCC::NotEqual, kept, 0);
                        let next_blk = f.create_block();
                        let ret_zero = f.create_block();
                        f.ins().brif(any, next_blk, &[], ret_zero, &[]);
                        f.switch_to_block(ret_zero);
                        f.seal_block(ret_zero);
                        let z = f.ins().iconst(types::I32, 0);
                        f.ins().return_(&[z]);
                        f.switch_to_block(next_blk);
                        f.seal_block(next_blk);
                        idx += 1;
                    }
                    OpPlan::TapeAxis { .. } => {
                        let exp_fn = f.ins().load(ptr_ty, flags, vt, off_tape_expand);
                        let mut sig = Signature::new(cc);
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.returns.push(AbiParam::new(types::I32));
                        let sig_ref = f.import_signature(sig);
                        let cont_ref = module.declare_func_in_func(entry_ids[&(cur_pi, idx + 1)], f.func);
                        let cont_addr = f.ins().func_addr(ptr_ty, cont_ref);
                        let pi_v = f.ins().iconst(types::I32, cur_pi as i64);
                        let oi_v = f.ins().iconst(types::I32, idx as i64);
                        let call = f.ins().call_indirect(sig_ref, exp_fn, &[vt, pi_v, oi_v, chunk_ptr, cont_addr]);
                        let rc = f.inst_results(call)[0];
                        f.ins().return_(&[rc]);
                        return;
                    }
                    OpPlan::AstMatch { tape, root, program, captures, .. } if AstInst::is_linear_program(program) => {
                        let rids = read_ids.expect("read_ids initialized for ast cone");
                        let kept = emit_inline_linear_ast_match(
                            f, ptr_ty, cc, &rids, vt, ctx_ptr, chunk_ptr, *tape, *root, program, captures,
                        );
                        let any = f.ins().icmp_imm(IntCC::NotEqual, kept, 0);
                        let next_blk = f.create_block();
                        let ret_zero = f.create_block();
                        f.ins().brif(any, next_blk, &[], ret_zero, &[]);
                        f.switch_to_block(ret_zero);
                        f.seal_block(ret_zero);
                        let z = f.ins().iconst(types::I32, 0);
                        f.ins().return_(&[z]);
                        f.switch_to_block(next_blk);
                        f.seal_block(next_blk);
                        idx += 1;
                    }
                    OpPlan::AstMatch { .. } => {
                        let ast_fn = f.ins().load(ptr_ty, flags, vt, off_ast_match);
                        let mut sig = Signature::new(cc);
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(types::I32));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.params.push(AbiParam::new(ptr_ty));
                        sig.returns.push(AbiParam::new(types::I32));
                        let sig_ref = f.import_signature(sig);
                        let cont_ref = module.declare_func_in_func(entry_ids[&(cur_pi, idx + 1)], f.func);
                        let cont_addr = f.ins().func_addr(ptr_ty, cont_ref);
                        let pi_v = f.ins().iconst(types::I32, cur_pi as i64);
                        let oi_v = f.ins().iconst(types::I32, idx as i64);
                        let call = f.ins().call_indirect(sig_ref, ast_fn, &[vt, pi_v, oi_v, chunk_ptr, cont_addr]);
                        let rc = f.inst_results(call)[0];
                        f.ins().return_(&[rc]);
                        return;
                    }
                    _ => unreachable!("checked by is_jit_cone_eligible"),
                }
            }

            // Reached sink of `cur_pi`: either emit to head or remap in-place and fuse directly into `consumer`!
            match &p.sink {
                SinkPlan::Head { .. } => {
                    let emit_fn = f.ins().load(ptr_ty, flags, vt, off_emit);
                    let mut sig = Signature::new(cc);
                    sig.params.push(AbiParam::new(ptr_ty));
                    sig.params.push(AbiParam::new(types::I32));
                    sig.params.push(AbiParam::new(ptr_ty));
                    sig.returns.push(AbiParam::new(types::I32));
                    let sig_ref = f.import_signature(sig);
                    let pi_v = f.ins().iconst(types::I32, cur_pi as i64);
                    let call = f.ins().call_indirect(sig_ref, emit_fn, &[ctx_ptr, pi_v, chunk_ptr]);
                    let rc = f.inst_results(call)[0];
                    f.ins().return_(&[rc]);
                    return;
                }
                SinkPlan::Stream { consumer, out, target_binds, target_consts, target_tests } => {
                    let kept = emit_stream_remap(
                        f,
                        ptr_ty,
                        chunk_ptr,
                        out,
                        target_binds,
                        target_consts,
                        target_tests,
                    );
                    let any = f.ins().icmp_imm(IntCC::NotEqual, kept, 0);
                    let next_blk = f.create_block();
                    let ret_zero = f.create_block();
                    f.ins().brif(any, next_blk, &[], ret_zero, &[]);
                    f.switch_to_block(ret_zero);
                    f.seal_block(ret_zero);
                    let z = f.ins().iconst(types::I32, 0);
                    f.ins().return_(&[z]);
                    f.switch_to_block(next_blk);
                    f.seal_block(next_blk);
                    cur_pi = *consumer;
                    idx = 1;
                }
            }
        }
    }

    /// Inlined zero-allocation `SinkPlan::Stream` transition directly on `FlatChunk`: evaluates `target_consts` and
    /// `target_tests`, loads all `target_binds` source columns into SSA registers BEFORE writing any destination slot
    /// (guaranteeing zero slot-swap aliasing), and uses `I64X2` SIMD on dense words / `ctz` on sparse words.
    fn emit_stream_remap(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        chunk_ptr: Value,
        out: &[TermPlan],
        target_binds: &[(usize, usize)],
        target_consts: &[(usize, i64)],
        target_tests: &[(usize, usize)],
    ) -> Value {
        let term_key = |col: usize| -> KeyPlan {
            match out[col] {
                TermPlan::Slot(s) => KeyPlan::Slot(s),
                TermPlan::Const(c) => KeyPlan::Const(c),
                TermPlan::Cat(..) => unreachable!("checked by is_jit_cone_eligible"),
            }
        };
        let flags = MemFlags::trusted();
        let off_cols = std::mem::offset_of!(FlatChunk, cols) as i32;
        let off_live = std::mem::offset_of!(FlatChunk, live) as i32;
        let cols_ptr = f.ins().load(ptr_ty, flags, chunk_ptr, off_cols);

        let kept_var = f.declare_var(types::I64);
        let zero64 = f.ins().iconst(types::I64, 0);
        let one64 = f.ins().iconst(types::I64, 1);
        let neg1_64 = f.ins().iconst(types::I64, -1);
        f.def_var(kept_var, zero64);

        let all_ones_v = f.ins().splat(types::I64X2, neg1_64);
        let m_var = f.declare_var(types::I64);
        let k_var = f.declare_var(types::I64);
        let out_mask_var = f.declare_var(types::I64);

        for wi in 0..LIVE_WORDS {
            let word_off = off_live + (wi * 8) as i32;
            let word = f.ins().load(types::I64, flags, chunk_ptr, word_off);
            let is_zero = f.ins().icmp_imm(IntCC::Equal, word, 0);

            let word_check = f.create_block();
            let dense_blk = f.create_block();
            let sparse_blk = f.create_block();
            let word_store = f.create_block();
            let word_done = f.create_block();
            f.ins().brif(is_zero, word_done, &[], word_check, &[]);

            f.switch_to_block(word_check);
            f.seal_block(word_check);
            let in_cnt = f.ins().popcnt(word);
            let is_dense = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, in_cnt, 16);
            f.ins().brif(is_dense, dense_blk, &[], sparse_blk, &[]);

            // Dense `I64X2` SIMD remap (4 lanes per iteration).
            f.switch_to_block(dense_blk);
            f.seal_block(dense_blk);
            f.def_var(k_var, zero64);
            f.def_var(out_mask_var, zero64);
            let word_base = if wi == 0 {
                cols_ptr
            } else {
                f.ins().iadd_imm(cols_ptr, (wi * 64 * 8) as i64)
            };

            let vec_hdr = f.create_block();
            let vec_body = f.create_block();
            let vec_finish = f.create_block();
            f.ins().jump(vec_hdr, &[]);

            f.switch_to_block(vec_hdr);
            let k_cur = f.use_var(k_var);
            let k_done = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, k_cur, 64);
            f.ins().brif(k_done, vec_finish, &[], vec_body, &[]);

            f.switch_to_block(vec_body);
            f.seal_block(vec_body);
            let k_bytes = f.ins().ishl_imm(k_cur, 3);
            let pair0_base = f.ins().iadd(word_base, k_bytes);
            let pair1_base = f.ins().iadd_imm(pair0_base, 16);

            let remap_pair = |f: &mut FunctionBuilder<'_>, pbase: Value| -> Value {
                let mut cache: HashMap<usize, Value> = HashMap::new();
                let mut active = all_ones_v;
                for &(c, val) in target_consts {
                    let va = load_key_v(f, pbase, term_key(c), &mut cache);
                    let vb = load_key_v(f, pbase, KeyPlan::Const(val), &mut cache);
                    let m = f.ins().icmp(IntCC::Equal, va, vb);
                    active = f.ins().band(active, m);
                }
                for &(a, b) in target_tests {
                    let va = load_key_v(f, pbase, term_key(a), &mut cache);
                    let vb = load_key_v(f, pbase, term_key(b), &mut cache);
                    let m = f.ins().icmp(IntCC::Equal, va, vb);
                    active = f.ins().band(active, m);
                }
                // Load ALL source vectors into SSA registers before storing ANY destination slot (no aliasing!).
                let loaded: Vec<(usize, Value)> = target_binds
                    .iter()
                    .map(|&(col, dst)| (dst, load_key_v(f, pbase, term_key(col), &mut cache)))
                    .collect();
                for (dst, v) in loaded {
                    let off = (dst * CHUNK * 8) as i32;
                    f.ins().store(MemFlags::trusted(), v, pbase, off);
                }
                let hi32 = f.ins().vhigh_bits(types::I32, active);
                f.ins().uextend(types::I64, hi32)
            };

            let b0 = remap_pair(f, pair0_base);
            let b1 = remap_pair(f, pair1_base);
            let b1_hi = f.ins().ishl_imm(b1, 2);
            let bits4 = f.ins().bor(b0, b1_hi);
            let shifted = f.ins().ishl(bits4, k_cur);
            let prev_mask = f.use_var(out_mask_var);
            let next_mask = f.ins().bor(prev_mask, shifted);
            f.def_var(out_mask_var, next_mask);

            let k_next = f.ins().iadd_imm(k_cur, 4);
            f.def_var(k_var, k_next);
            f.ins().jump(vec_hdr, &[]);

            f.seal_block(vec_hdr);
            f.switch_to_block(vec_finish);
            f.seal_block(vec_finish);
            let vec_mask = f.use_var(out_mask_var);
            let masked = f.ins().band(vec_mask, word);
            f.def_var(out_mask_var, masked);
            f.ins().jump(word_store, &[]);

            // Sparse scalar `ctz` remap.
            f.switch_to_block(sparse_blk);
            f.seal_block(sparse_blk);
            f.def_var(m_var, word);
            f.def_var(out_mask_var, zero64);

            let lane_hdr = f.create_block();
            let lane_body = f.create_block();
            let lane_next = f.create_block();
            f.ins().jump(lane_hdr, &[]);

            f.switch_to_block(lane_hdr);
            let m_cur = f.use_var(m_var);
            let m_empty = f.ins().icmp_imm(IntCC::Equal, m_cur, 0);
            f.ins().brif(m_empty, word_store, &[], lane_body, &[]);

            f.switch_to_block(lane_body);
            f.seal_block(lane_body);
            let bit = f.ins().ctz(m_cur);
            let m_minus_1 = f.ins().iadd_imm(m_cur, -1);
            let m_rem = f.ins().band(m_cur, m_minus_1);
            f.def_var(m_var, m_rem);

            let lane = if wi == 0 { bit } else { f.ins().iadd_imm(bit, (wi * 64) as i64) };
            let lane_bytes = f.ins().ishl_imm(lane, 3);
            let lane_base = f.ins().iadd(cols_ptr, lane_bytes);
            let mut cache: HashMap<usize, Value> = HashMap::new();

            for &(c, val) in target_consts {
                let va = load_key(f, lane_base, term_key(c), &mut cache);
                let vb = load_key(f, lane_base, KeyPlan::Const(val), &mut cache);
                let cond = f.ins().icmp(IntCC::Equal, va, vb);
                branch_keep(f, cond, lane_next);
            }
            for &(a, b) in target_tests {
                let va = load_key(f, lane_base, term_key(a), &mut cache);
                let vb = load_key(f, lane_base, term_key(b), &mut cache);
                let cond = f.ins().icmp(IntCC::Equal, va, vb);
                branch_keep(f, cond, lane_next);
            }
            let loaded: Vec<(usize, Value)> = target_binds
                .iter()
                .map(|&(col, dst)| (dst, load_key(f, lane_base, term_key(col), &mut cache)))
                .collect();
            for (dst, v) in loaded {
                let off = (dst * CHUNK * 8) as i32;
                f.ins().store(MemFlags::trusted(), v, lane_base, off);
            }
            let bit_mask = f.ins().ishl(one64, bit);
            let prev = f.use_var(out_mask_var);
            let updated = f.ins().bor(prev, bit_mask);
            f.def_var(out_mask_var, updated);
            f.ins().jump(lane_next, &[]);

            f.switch_to_block(lane_next);
            f.seal_block(lane_next);
            f.ins().jump(lane_hdr, &[]);

            f.seal_block(lane_hdr);
            f.switch_to_block(word_store);
            f.seal_block(word_store);
            let final_mask = f.use_var(out_mask_var);
            f.ins().store(flags, final_mask, chunk_ptr, word_off);
            let cnt = f.ins().popcnt(final_mask);
            let kept_so_far = f.use_var(kept_var);
            let kept_next = f.ins().iadd(kept_so_far, cnt);
            f.def_var(kept_var, kept_next);
            f.ins().jump(word_done, &[]);

            f.switch_to_block(word_done);
            f.seal_block(word_done);
        }

        let total64 = f.use_var(kept_var);
        f.ins().ireduce(types::I32, total64)
    }

    impl JitRegistry for CraneliftJit {
        fn supports_step_op(&self, op: &OpPlan) -> bool {
            is_jit_step_op(op)
        }

        fn compile_step_run(&self, ops: &[OpPlan]) -> Option<(StepJitFn, *mut u8)> {
            self.compile_step_inner(ops).map(|f| (f, std::ptr::null_mut()))
        }

        fn cached_step_run(&self, ops: &[OpPlan]) -> Option<(StepJitFn, *mut u8)> {
            self.lookup_step(ops).map(|f| (f, std::ptr::null_mut()))
        }

        fn compile_cone(&self, plan: &ConePlan) -> Option<(ConeJitFn, *mut u8)> {
            self.compile_cone_inner(plan).map(|f| (f, std::ptr::null_mut()))
        }

        fn cached_cone(&self, plan: &ConePlan) -> Option<(ConeJitFn, *mut u8)> {
            self.lookup_cone(plan).map(|f| (f, std::ptr::null_mut()))
        }

        fn min_rows(&self) -> usize {
            self.min_rows
        }
    }

    /// Emits a SIMD-aware native loop executing all fused in-place `ops` over `FlatChunk`'s 4×64-bit `live` words:
    /// - **Dense words (`popcnt(word) >= 16`)**: branchless `I64X2` SIMD loop processing 4 lanes per iteration
    ///   (2× `I64X2` NEON/SSE2 vectors) and packing surviving bits via `vhigh_bits`.
    /// - **Sparse words (`popcnt(word) < 16`)**: `ctz` bit-skip scalar loop touching only active lanes.
    ///
    /// Returns an `I32` `Value` holding the total number of surviving live lanes across the chunk.
    fn emit_fused_ops_body(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        chunk_ptr: Value,
        ops: &[OpPlan],
    ) -> Value {
        let flags = MemFlags::trusted();
        let off_cols = std::mem::offset_of!(FlatChunk, cols) as i32;
        let off_live = std::mem::offset_of!(FlatChunk, live) as i32;
        let cols_ptr = f.ins().load(ptr_ty, flags, chunk_ptr, off_cols);

        let kept_var = f.declare_var(types::I64);
        let zero64 = f.ins().iconst(types::I64, 0);
        let one64 = f.ins().iconst(types::I64, 1);
        let neg1_64 = f.ins().iconst(types::I64, -1);
        f.def_var(kept_var, zero64);

        let zero_v = f.ins().splat(types::I64X2, zero64);
        let all_ones_v = f.ins().splat(types::I64X2, neg1_64);

        let m_var = f.declare_var(types::I64);
        let k_var = f.declare_var(types::I64);
        let out_mask_var = f.declare_var(types::I64);

        for wi in 0..LIVE_WORDS {
            let word_off = off_live + (wi * 8) as i32;
            let word = f.ins().load(types::I64, flags, chunk_ptr, word_off);
            let is_zero = f.ins().icmp_imm(IntCC::Equal, word, 0);

            let word_check = f.create_block();
            let dense_blk = f.create_block();
            let sparse_blk = f.create_block();
            let word_store = f.create_block();
            let word_done = f.create_block();
            f.ins().brif(is_zero, word_done, &[], word_check, &[]);

            f.switch_to_block(word_check);
            f.seal_block(word_check);
            let in_cnt = f.ins().popcnt(word);
            let is_dense = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, in_cnt, 16);
            f.ins().brif(is_dense, dense_blk, &[], sparse_blk, &[]);

            // --- Dense SIMD path: 4 lanes per iteration (2 x I64X2), zero inner branches ---
            f.switch_to_block(dense_blk);
            f.seal_block(dense_blk);
            f.def_var(k_var, zero64);
            f.def_var(out_mask_var, zero64);
            let word_base = if wi == 0 {
                cols_ptr
            } else {
                f.ins().iadd_imm(cols_ptr, (wi * 64 * 8) as i64)
            };

            let vec_hdr = f.create_block();
            let vec_body = f.create_block();
            let vec_finish = f.create_block();
            f.ins().jump(vec_hdr, &[]);

            f.switch_to_block(vec_hdr);
            let k_cur = f.use_var(k_var);
            let k_done = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, k_cur, 64);
            f.ins().brif(k_done, vec_finish, &[], vec_body, &[]);

            f.switch_to_block(vec_body);
            f.seal_block(vec_body);
            let k_bytes = f.ins().ishl_imm(k_cur, 3);
            let pair0_base = f.ins().iadd(word_base, k_bytes);
            let pair1_base = f.ins().iadd_imm(pair0_base, 16);

            let b0 = emit_simd_pair(f, pair0_base, ops, all_ones_v, zero_v, zero64, one64, neg1_64);
            let b1 = emit_simd_pair(f, pair1_base, ops, all_ones_v, zero_v, zero64, one64, neg1_64);
            let b1_hi = f.ins().ishl_imm(b1, 2);
            let bits4 = f.ins().bor(b0, b1_hi);
            let shifted = f.ins().ishl(bits4, k_cur);
            let prev_mask = f.use_var(out_mask_var);
            let next_mask = f.ins().bor(prev_mask, shifted);
            f.def_var(out_mask_var, next_mask);

            let k_next = f.ins().iadd_imm(k_cur, 4);
            f.def_var(k_var, k_next);
            f.ins().jump(vec_hdr, &[]);

            f.seal_block(vec_hdr);
            f.switch_to_block(vec_finish);
            f.seal_block(vec_finish);
            let vec_mask = f.use_var(out_mask_var);
            let masked = f.ins().band(vec_mask, word);
            f.def_var(out_mask_var, masked);
            f.ins().jump(word_store, &[]);

            // --- Sparse scalar path: ctz bit-skip loop touching only live lanes ---
            f.switch_to_block(sparse_blk);
            f.seal_block(sparse_blk);
            f.def_var(m_var, word);
            f.def_var(out_mask_var, zero64);

            let lane_hdr = f.create_block();
            let lane_body = f.create_block();
            let lane_next = f.create_block();

            f.ins().jump(lane_hdr, &[]);

            f.switch_to_block(lane_hdr);
            let m_cur = f.use_var(m_var);
            let m_empty = f.ins().icmp_imm(IntCC::Equal, m_cur, 0);
            f.ins().brif(m_empty, word_store, &[], lane_body, &[]);

            f.switch_to_block(lane_body);
            f.seal_block(lane_body);
            let bit = f.ins().ctz(m_cur);
            let m_minus_1 = f.ins().iadd_imm(m_cur, -1);
            let m_rem = f.ins().band(m_cur, m_minus_1);
            f.def_var(m_var, m_rem);

            let lane = if wi == 0 { bit } else { f.ins().iadd_imm(bit, (wi * 64) as i64) };
            let lane_bytes = f.ins().ishl_imm(lane, 3);
            let lane_base = f.ins().iadd(cols_ptr, lane_bytes);

            // Per-lane SSA cache: repeated reads of the same slot stay in a CPU register!
            let mut slot_cache: HashMap<usize, Value> = HashMap::new();
            let mut failed_always = false;

            for op in ops {
                if failed_always {
                    break;
                }
                match op {
                    OpPlan::Eq { a, b } => {
                        let va = load_key(f, lane_base, *a, &mut slot_cache);
                        let vb = load_key(f, lane_base, *b, &mut slot_cache);
                        let cond = f.ins().icmp(IntCC::Equal, va, vb);
                        branch_keep(f, cond, lane_next);
                    }
                    OpPlan::Ne { a, b } => {
                        let va = load_key(f, lane_base, *a, &mut slot_cache);
                        let vb = load_key(f, lane_base, *b, &mut slot_cache);
                        let cond = f.ins().icmp(IntCC::NotEqual, va, vb);
                        branch_keep(f, cond, lane_next);
                    }
                    OpPlan::Lt { a, b, or_eq } => {
                        let va = load_key(f, lane_base, *a, &mut slot_cache);
                        let vb = load_key(f, lane_base, *b, &mut slot_cache);
                        let cc = if *or_eq { IntCC::SignedLessThanOrEqual } else { IntCC::SignedLessThan };
                        let cond = f.ins().icmp(cc, va, vb);
                        branch_keep(f, cond, lane_next);
                    }
                    OpPlan::Doc { a, b, eq } => {
                        let va = load_key(f, lane_base, *a, &mut slot_cache);
                        let vb = load_key(f, lane_base, *b, &mut slot_cache);
                        let da = f.ins().sshr_imm(va, 32);
                        let db = f.ins().sshr_imm(vb, 32);
                        let cc = if *eq { IntCC::Equal } else { IntCC::NotEqual };
                        let cond = f.ins().icmp(cc, da, db);
                        branch_keep(f, cond, lane_next);
                    }
                    OpPlan::InSet { a, set, want } => {
                        if set.is_empty() {
                            if *want {
                                f.ins().jump(lane_next, &[]);
                                failed_always = true;
                            }
                        } else {
                            let va = load_key(f, lane_base, *a, &mut slot_cache);
                            let mut any = f.ins().icmp_imm(IntCC::Equal, va, set[0]);
                            for &sv in &set[1..] {
                                let eq = f.ins().icmp_imm(IntCC::Equal, va, sv);
                                any = f.ins().bor(any, eq);
                            }
                            if *want {
                                branch_keep(f, any, lane_next);
                            } else {
                                let not_any = f.ins().icmp_imm(IntCC::Equal, any, 0);
                                branch_keep(f, not_any, lane_next);
                            }
                        }
                    }
                    OpPlan::Let { out, src } => {
                        let v = load_key(f, lane_base, *src, &mut slot_cache);
                        store_slot(f, lane_base, *out, v, &mut slot_cache);
                    }
                    OpPlan::DocOf { out, n, bind } => {
                        let vn = load_key(f, lane_base, *n, &mut slot_cache);
                        let doc = f.ins().sshr_imm(vn, 32);
                        if *bind {
                            store_slot(f, lane_base, *out, doc, &mut slot_cache);
                        } else {
                            let cur = load_slot(f, lane_base, *out, &mut slot_cache);
                            let cond = f.ins().icmp(IntCC::Equal, cur, doc);
                            branch_keep(f, cond, lane_next);
                        }
                    }
                    OpPlan::Func { name, args, out, bind, .. } => {
                        let aop = arith_op(name, args.len()).expect("checked is_jit_step_op");
                        let va = load_key(f, lane_base, args[0], &mut slot_cache);
                        let vb = load_key(f, lane_base, args[1], &mut slot_cache);
                        let res = match aop {
                            ArithOp::Add => {
                                let (v, ovf) = f.ins().sadd_overflow(va, vb);
                                let ok = f.ins().icmp_imm(IntCC::Equal, ovf, 0);
                                branch_keep(f, ok, lane_next);
                                v
                            }
                            ArithOp::Sub => {
                                let (v, ovf) = f.ins().ssub_overflow(va, vb);
                                let ok = f.ins().icmp_imm(IntCC::Equal, ovf, 0);
                                branch_keep(f, ok, lane_next);
                                v
                            }
                            ArithOp::Mul => {
                                let (v, ovf) = f.ins().smul_overflow(va, vb);
                                let ok = f.ins().icmp_imm(IntCC::Equal, ovf, 0);
                                branch_keep(f, ok, lane_next);
                                v
                            }
                            ArithOp::Div | ArithOp::Rem => {
                                if !matches!(args[1], KeyPlan::Const(c) if c != 0 && c != -1) {
                                    let b_zero = f.ins().icmp_imm(IntCC::Equal, vb, 0);
                                    let a_min = f.ins().icmp_imm(IntCC::Equal, va, i64::MIN);
                                    let b_neg1 = f.ins().icmp_imm(IntCC::Equal, vb, -1);
                                    let min_div = f.ins().band(a_min, b_neg1);
                                    let bad = f.ins().bor(b_zero, min_div);
                                    let ok = f.ins().icmp_imm(IntCC::Equal, bad, 0);
                                    branch_keep(f, ok, lane_next);
                                }
                                if aop == ArithOp::Div {
                                    f.ins().sdiv(va, vb)
                                } else {
                                    f.ins().srem(va, vb)
                                }
                            }
                            ArithOp::Min => f.ins().smin(va, vb),
                            ArithOp::Max => f.ins().smax(va, vb),
                        };
                        if *bind {
                            store_slot(f, lane_base, *out, res, &mut slot_cache);
                        } else {
                            let cur = load_slot(f, lane_base, *out, &mut slot_cache);
                            let cond = f.ins().icmp(IntCC::Equal, cur, res);
                            branch_keep(f, cond, lane_next);
                        }
                    }
                    _ => unreachable!("is_jit_step_op checked"),
                }
            }

            if !failed_always {
                let bit_mask = f.ins().ishl(one64, bit);
                let prev = f.use_var(out_mask_var);
                let updated = f.ins().bor(prev, bit_mask);
                f.def_var(out_mask_var, updated);
                f.ins().jump(lane_next, &[]);
            }

            f.switch_to_block(lane_next);
            f.seal_block(lane_next);
            f.ins().jump(lane_hdr, &[]);

            f.seal_block(lane_hdr);
            f.switch_to_block(word_store);
            f.seal_block(word_store);
            let final_mask = f.use_var(out_mask_var);
            f.ins().store(flags, final_mask, chunk_ptr, word_off);
            let cnt = f.ins().popcnt(final_mask);
            let kept_so_far = f.use_var(kept_var);
            let kept_next = f.ins().iadd(kept_so_far, cnt);
            f.def_var(kept_var, kept_next);
            f.ins().jump(word_done, &[]);

            f.switch_to_block(word_done);
            f.seal_block(word_done);
        }

        let total64 = f.use_var(kept_var);
        f.ins().ireduce(types::I32, total64)
    }

    /// Evaluates all `ops` branchlessly on a contiguous 2-lane `I64X2` vector starting at `pair_base`, returning an
    /// `I64` whose low 2 bits indicate which of the 2 lanes survived.
    #[allow(clippy::too_many_arguments)]
    fn emit_simd_pair(
        f: &mut FunctionBuilder<'_>,
        pair_base: Value,
        ops: &[OpPlan],
        all_ones_v: Value,
        zero_v: Value,
        zero64: Value,
        one64: Value,
        neg1_64: Value,
    ) -> Value {
        let mut cache: HashMap<usize, Value> = HashMap::new();
        let mut active = all_ones_v;

        for op in ops {
            match op {
                OpPlan::Eq { a, b } => {
                    let va = load_key_v(f, pair_base, *a, &mut cache);
                    let vb = load_key_v(f, pair_base, *b, &mut cache);
                    let m = f.ins().icmp(IntCC::Equal, va, vb);
                    active = f.ins().band(active, m);
                }
                OpPlan::Ne { a, b } => {
                    let va = load_key_v(f, pair_base, *a, &mut cache);
                    let vb = load_key_v(f, pair_base, *b, &mut cache);
                    let m = f.ins().icmp(IntCC::NotEqual, va, vb);
                    active = f.ins().band(active, m);
                }
                OpPlan::Lt { a, b, or_eq } => {
                    let va = load_key_v(f, pair_base, *a, &mut cache);
                    let vb = load_key_v(f, pair_base, *b, &mut cache);
                    let cc = if *or_eq { IntCC::SignedLessThanOrEqual } else { IntCC::SignedLessThan };
                    let m = f.ins().icmp(cc, va, vb);
                    active = f.ins().band(active, m);
                }
                OpPlan::Doc { a, b, eq } => {
                    let va = load_key_v(f, pair_base, *a, &mut cache);
                    let vb = load_key_v(f, pair_base, *b, &mut cache);
                    let da = f.ins().sshr_imm(va, 32);
                    let db = f.ins().sshr_imm(vb, 32);
                    let cc = if *eq { IntCC::Equal } else { IntCC::NotEqual };
                    let m = f.ins().icmp(cc, da, db);
                    active = f.ins().band(active, m);
                }
                OpPlan::InSet { a, set, want } => {
                    if set.is_empty() {
                        if *want {
                            active = zero_v;
                        }
                    } else {
                        let va = load_key_v(f, pair_base, *a, &mut cache);
                        let c0 = f.ins().iconst(types::I64, set[0]);
                        let s0 = f.ins().splat(types::I64X2, c0);
                        let mut any = f.ins().icmp(IntCC::Equal, va, s0);
                        for &sv in &set[1..] {
                            let ci = f.ins().iconst(types::I64, sv);
                            let si = f.ins().splat(types::I64X2, ci);
                            let eq = f.ins().icmp(IntCC::Equal, va, si);
                            any = f.ins().bor(any, eq);
                        }
                        if !*want {
                            any = f.ins().bnot(any);
                        }
                        active = f.ins().band(active, any);
                    }
                }
                OpPlan::Let { out, src } => {
                    let v = load_key_v(f, pair_base, *src, &mut cache);
                    store_slot_v(f, pair_base, *out, v, &mut cache);
                }
                OpPlan::DocOf { out, n, bind } => {
                    let vn = load_key_v(f, pair_base, *n, &mut cache);
                    let doc = f.ins().sshr_imm(vn, 32);
                    if *bind {
                        store_slot_v(f, pair_base, *out, doc, &mut cache);
                    } else {
                        let cur = load_slot_v(f, pair_base, *out, &mut cache);
                        let m = f.ins().icmp(IntCC::Equal, cur, doc);
                        active = f.ins().band(active, m);
                    }
                }
                OpPlan::Func { name, args, out, bind, .. } => {
                    let aop = arith_op(name, args.len()).expect("checked is_jit_step_op");
                    let va = load_key_v(f, pair_base, args[0], &mut cache);
                    let vb = load_key_v(f, pair_base, args[1], &mut cache);
                    let res = match aop {
                        ArithOp::Add => {
                            let sum = f.ins().iadd(va, vb);
                            let x1 = f.ins().bxor(va, sum);
                            let x2 = f.ins().bxor(vb, sum);
                            let ovf = f.ins().band(x1, x2);
                            let ok = f.ins().icmp(IntCC::SignedGreaterThanOrEqual, ovf, zero_v);
                            active = f.ins().band(active, ok);
                            sum
                        }
                        ArithOp::Sub => {
                            let diff = f.ins().isub(va, vb);
                            let x1 = f.ins().bxor(va, vb);
                            let x2 = f.ins().bxor(va, diff);
                            let ovf = f.ins().band(x1, x2);
                            let ok = f.ins().icmp(IntCC::SignedGreaterThanOrEqual, ovf, zero_v);
                            active = f.ins().band(active, ok);
                            diff
                        }
                        ArithOp::Min => {
                            let cond = f.ins().icmp(IntCC::SignedLessThan, va, vb);
                            f.ins().bitselect(cond, va, vb)
                        }
                        ArithOp::Max => {
                            let cond = f.ins().icmp(IntCC::SignedGreaterThan, va, vb);
                            f.ins().bitselect(cond, va, vb)
                        }
                        ArithOp::Mul => {
                            let a0 = f.ins().extractlane(va, 0);
                            let b0 = f.ins().extractlane(vb, 0);
                            let (p0, o0) = f.ins().smul_overflow(a0, b0);
                            let ok0 = f.ins().select(o0, zero64, neg1_64);
                            let a1 = f.ins().extractlane(va, 1);
                            let b1 = f.ins().extractlane(vb, 1);
                            let (p1, o1) = f.ins().smul_overflow(a1, b1);
                            let ok1 = f.ins().select(o1, zero64, neg1_64);
                            let pv = f.ins().splat(types::I64X2, p0);
                            let pv = f.ins().insertlane(pv, p1, 1);
                            let okv = f.ins().splat(types::I64X2, ok0);
                            let okv = f.ins().insertlane(okv, ok1, 1);
                            active = f.ins().band(active, okv);
                            pv
                        }
                        ArithOp::Div | ArithOp::Rem => {
                            let const_safe = matches!(args[1], KeyPlan::Const(c) if c != 0 && c != -1);
                            let a0 = f.ins().extractlane(va, 0);
                            let b0 = f.ins().extractlane(vb, 0);
                            let a1 = f.ins().extractlane(va, 1);
                            let b1 = f.ins().extractlane(vb, 1);
                            let (q0, q1, okv) = if const_safe {
                                let q0 = if aop == ArithOp::Div { f.ins().sdiv(a0, b0) } else { f.ins().srem(a0, b0) };
                                let q1 = if aop == ArithOp::Div { f.ins().sdiv(a1, b1) } else { f.ins().srem(a1, b1) };
                                (q0, q1, all_ones_v)
                            } else {
                                let (q0, ok0) = safe_div_rem_lane(f, aop, a0, b0, zero64, one64, neg1_64);
                                let (q1, ok1) = safe_div_rem_lane(f, aop, a1, b1, zero64, one64, neg1_64);
                                let okv = f.ins().splat(types::I64X2, ok0);
                                let okv = f.ins().insertlane(okv, ok1, 1);
                                (q0, q1, okv)
                            };
                            let qv = f.ins().splat(types::I64X2, q0);
                            let qv = f.ins().insertlane(qv, q1, 1);
                            active = f.ins().band(active, okv);
                            qv
                        }
                    };
                    if *bind {
                        store_slot_v(f, pair_base, *out, res, &mut cache);
                    } else {
                        let cur = load_slot_v(f, pair_base, *out, &mut cache);
                        let m = f.ins().icmp(IntCC::Equal, cur, res);
                        active = f.ins().band(active, m);
                    }
                }
                _ => unreachable!("is_jit_step_op checked"),
            }
        }

        let hi32 = f.ins().vhigh_bits(types::I32, active);
        f.ins().uextend(types::I64, hi32)
    }

    #[inline]
    fn safe_div_rem_lane(
        f: &mut FunctionBuilder<'_>,
        aop: ArithOp,
        a: Value,
        b: Value,
        zero64: Value,
        one64: Value,
        neg1_64: Value,
    ) -> (Value, Value) {
        let b_zero = f.ins().icmp_imm(IntCC::Equal, b, 0);
        let a_min = f.ins().icmp_imm(IntCC::Equal, a, i64::MIN);
        let b_neg1 = f.ins().icmp_imm(IntCC::Equal, b, -1);
        let min_div = f.ins().band(a_min, b_neg1);
        let bad = f.ins().bor(b_zero, min_div);
        let safe_b = f.ins().select(bad, one64, b);
        let q = if aop == ArithOp::Div { f.ins().sdiv(a, safe_b) } else { f.ins().srem(a, safe_b) };
        let ok = f.ins().select(bad, zero64, neg1_64);
        (q, ok)
    }

    #[inline]
    fn load_slot_v(
        f: &mut FunctionBuilder<'_>,
        pair_base: Value,
        slot: usize,
        cache: &mut HashMap<usize, Value>,
    ) -> Value {
        if let Some(&v) = cache.get(&slot) {
            return v;
        }
        let off = (slot * CHUNK * 8) as i32;
        let v = f.ins().load(types::I64X2, MemFlags::trusted(), pair_base, off);
        cache.insert(slot, v);
        v
    }

    #[inline]
    fn load_key_v(
        f: &mut FunctionBuilder<'_>,
        pair_base: Value,
        k: KeyPlan,
        cache: &mut HashMap<usize, Value>,
    ) -> Value {
        match k {
            KeyPlan::Slot(s) => load_slot_v(f, pair_base, s, cache),
            KeyPlan::Const(c) => {
                let sc = f.ins().iconst(types::I64, c);
                f.ins().splat(types::I64X2, sc)
            }
        }
    }

    #[inline]
    fn store_slot_v(
        f: &mut FunctionBuilder<'_>,
        pair_base: Value,
        slot: usize,
        val: Value,
        cache: &mut HashMap<usize, Value>,
    ) {
        let off = (slot * CHUNK * 8) as i32;
        f.ins().store(MemFlags::trusted(), val, pair_base, off);
        cache.insert(slot, val);
    }

    #[inline]
    fn load_slot(
        f: &mut FunctionBuilder<'_>,
        lane_base: Value,
        slot: usize,
        cache: &mut HashMap<usize, Value>,
    ) -> Value {
        if let Some(&v) = cache.get(&slot) {
            return v;
        }
        let off = (slot * CHUNK * 8) as i32;
        let v = f.ins().load(types::I64, MemFlags::trusted(), lane_base, off);
        cache.insert(slot, v);
        v
    }

    #[inline]
    fn load_key(
        f: &mut FunctionBuilder<'_>,
        lane_base: Value,
        k: KeyPlan,
        cache: &mut HashMap<usize, Value>,
    ) -> Value {
        match k {
            KeyPlan::Slot(s) => load_slot(f, lane_base, s, cache),
            KeyPlan::Const(c) => f.ins().iconst(types::I64, c),
        }
    }

    #[inline]
    fn store_slot(
        f: &mut FunctionBuilder<'_>,
        lane_base: Value,
        slot: usize,
        val: Value,
        cache: &mut HashMap<usize, Value>,
    ) {
        let off = (slot * CHUNK * 8) as i32;
        f.ins().store(MemFlags::trusted(), val, lane_base, off);
        cache.insert(slot, val);
    }

    #[inline]
    fn branch_keep(f: &mut FunctionBuilder<'_>, cond: Value, drop_blk: cranelift_codegen::ir::Block) {
        let cont = f.create_block();
        f.ins().brif(cond, cont, &[], drop_blk, &[]);
        f.switch_to_block(cont);
        f.seal_block(cont);
    }

    /// Loaded `TapeHandle` pointers and bounds kept in SSA registers across a 256-lane chunk loop.
    #[derive(Clone, Copy)]
    struct TapeRegs {
        bytes: Value,
        view: Value,
        cache: Value,
        codes: Value,
        codes_len: Value, // I32
        node_base: Value, // I32
        nodes: Value,     // I32
    }

    #[inline]
    fn call_tape_read(
        f: &mut FunctionBuilder<'_>,
        rids: &rerail_clif::inline::ReadIds,
        t: TapeRegs,
        name: &str,
        local: Value,
        extra: &[Value],
    ) -> Value {
        let callee = rids.func_ref(name, f.func);
        let mut args = [t.bytes, t.view, t.cache, local, local];
        let argc = 4 + extra.len();
        for (i, &v) in extra.iter().enumerate() {
            args[4 + i] = v;
        }
        let call = f.ins().call(callee, &args[..argc]);
        f.inst_results(call)[0]
    }

    /// Resolves `TapeHandle` once per chunk into SSA registers; jumps to `missing_blk` if unavailable.
    fn emit_load_tape_handle(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        cc: cranelift_codegen::isa::CallConv,
        vt: Value,
        ctx_ptr: Value,
        tape_id: usize,
        missing_blk: cranelift_codegen::ir::Block,
    ) -> TapeRegs {
        let flags = MemFlags::trusted();
        let off_th = std::mem::offset_of!(JitConeVtable, tape_handle) as i32;
        let th_fn = f.ins().load(ptr_ty, flags, vt, off_th);
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(ptr_ty));
        sig.params.push(AbiParam::new(types::I32));
        sig.params.push(AbiParam::new(ptr_ty));
        sig.returns.push(AbiParam::new(types::I32));
        let sig_ref = f.import_signature(sig);

        let slot = f.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            std::mem::size_of::<TapeHandle>() as u32,
            3,
        ));
        let slot_ptr = f.ins().stack_addr(ptr_ty, slot, 0);
        let tid_v = f.ins().iconst(types::I32, tape_id as i64);
        let call = f.ins().call_indirect(sig_ref, th_fn, &[ctx_ptr, tid_v, slot_ptr]);
        let found = f.inst_results(call)[0];
        let is_found = f.ins().icmp_imm(IntCC::NotEqual, found, 0);
        branch_keep(f, is_found, missing_blk);

        let bytes = f.ins().load(ptr_ty, flags, slot_ptr, std::mem::offset_of!(TapeHandle, bytes_ptr) as i32);
        let view = f.ins().load(ptr_ty, flags, slot_ptr, std::mem::offset_of!(TapeHandle, view) as i32);
        let cache = f.ins().load(ptr_ty, flags, slot_ptr, std::mem::offset_of!(TapeHandle, cache) as i32);
        let codes = f.ins().load(ptr_ty, flags, slot_ptr, std::mem::offset_of!(TapeHandle, codes_ptr) as i32);
        let codes_len = f.ins().load(types::I32, flags, slot_ptr, std::mem::offset_of!(TapeHandle, codes_len) as i32);
        let node_base = f.ins().load(types::I32, flags, slot_ptr, std::mem::offset_of!(TapeHandle, node_base) as i32);

        let bytes_ok = f.ins().icmp_imm(IntCC::NotEqual, bytes, 0);
        let view_ok = f.ins().icmp_imm(IntCC::NotEqual, view, 0);
        let both_ok = f.ins().band(bytes_ok, view_ok);
        branch_keep(f, both_ok, missing_blk);

        let nodes = f.ins().load(types::I32, flags, view, std::mem::offset_of!(TapeView, nodes) as i32);
        TapeRegs { bytes, view, cache, codes, codes_len, node_base, nodes }
    }

    /// Converts global `I64` node id to document-local `I32`, branching to `drop_blk` if out of bounds.
    fn emit_to_local(
        f: &mut FunctionBuilder<'_>,
        t: TapeRegs,
        global_i64: Value,
        drop_blk: cranelift_codegen::ir::Block,
    ) -> Value {
        let base64 = f.ins().uextend(types::I64, t.node_base);
        let ge_base = f.ins().icmp(IntCC::SignedGreaterThanOrEqual, global_i64, base64);
        branch_keep(f, ge_base, drop_blk);
        let diff64 = f.ins().isub(global_i64, base64);
        let nodes64 = f.ins().uextend(types::I64, t.nodes);
        let lt_nodes = f.ins().icmp(IntCC::UnsignedLessThan, diff64, nodes64);
        branch_keep(f, lt_nodes, drop_blk);
        f.ins().ireduce(types::I32, diff64)
    }

    /// Loads `(kind: I32, field: I32, flags: I32)` for `local` from `t.codes[tape_number(local)]` (0 if OOB).
    fn emit_read_code(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        rids: &rerail_clif::inline::ReadIds,
        t: TapeRegs,
        local: Value,
    ) -> (Value, Value, Value) {
        let num = call_tape_read(f, rids, t, "tape_number", local, &[]);
        let has_ptr = f.ins().icmp_imm(IntCC::NotEqual, t.codes, 0);
        let in_rng = f.ins().icmp(IntCC::UnsignedLessThan, num, t.codes_len);
        let ok = f.ins().band(has_ptr, in_rng);

        let load_blk = f.create_block();
        let zero_blk = f.create_block();
        let join_blk = f.create_block();
        f.append_block_param(join_blk, types::I32);
        f.append_block_param(join_blk, types::I32);
        f.append_block_param(join_blk, types::I32);
        f.ins().brif(ok, load_blk, &[], zero_blk, &[]);

        f.switch_to_block(load_blk);
        f.seal_block(load_blk);
        let num_p = f.ins().uextend(ptr_ty, num);
        let off = f.ins().ishl_imm(num_p, 3); // size_of::<TapeCode>() == 8
        let addr = f.ins().iadd(t.codes, off);
        let ro = MemFlags::trusted().with_readonly();
        let kind = f.ins().uload16(types::I32, ro, addr, std::mem::offset_of!(TapeCode, kind) as i32);
        let field = f.ins().uload16(types::I32, ro, addr, std::mem::offset_of!(TapeCode, field) as i32);
        let cflags = f.ins().uload8(types::I32, ro, addr, std::mem::offset_of!(TapeCode, flags) as i32);
        f.ins().jump(join_blk, &[kind.into(), field.into(), cflags.into()]);

        f.switch_to_block(zero_blk);
        f.seal_block(zero_blk);
        let z = f.ins().iconst(types::I32, 0);
        f.ins().jump(join_blk, &[z.into(), z.into(), z.into()]);

        f.switch_to_block(join_blk);
        f.seal_block(join_blk);
        let ps = f.block_params(join_blk);
        (ps[0], ps[1], ps[2])
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_check_code_filters(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        rids: &rerail_clif::inline::ReadIds,
        t: TapeRegs,
        local: Value,
        kind_filter: Option<u16>,
        field_filter: Option<u16>,
        named_only: bool,
        drop_blk: cranelift_codegen::ir::Block,
    ) -> Option<(Value, Value, Value)> {
        if kind_filter.is_none() && field_filter.is_none() && !named_only {
            return None;
        }
        let (k, fld, flg) = emit_read_code(f, ptr_ty, rids, t, local);
        if named_only {
            let bit = f.ins().band_imm(flg, 1);
            let is_n = f.ins().icmp_imm(IntCC::NotEqual, bit, 0);
            branch_keep(f, is_n, drop_blk);
        }
        if let Some(want_k) = kind_filter {
            let ok = f.ins().icmp_imm(IntCC::Equal, k, i64::from(want_k));
            branch_keep(f, ok, drop_blk);
        }
        if let Some(want_f) = field_filter {
            let ok = f.ins().icmp_imm(IntCC::Equal, fld, i64::from(want_f));
            branch_keep(f, ok, drop_blk);
        }
        Some((k, fld, flg))
    }

    /// Emits a native in-place Cranelift loop for scalar `OpPlan::TapeAxis` (`Parent`, `FirstChild`, `NextSibling`,
    /// `Kind`, `Field`, `Size`, `Start`, `End`) directly calling `rerail_clif::reads` (which `rerail_clif::inline::reads`
    /// inlines into machine code). Returns `I32` count of surviving lanes.
    #[allow(clippy::too_many_arguments)]
    fn emit_inline_tape_axis(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        cc: cranelift_codegen::isa::CallConv,
        rids: &rerail_clif::inline::ReadIds,
        vt: Value,
        ctx_ptr: Value,
        chunk_ptr: Value,
        tape_id: usize,
        axis: TapeAxisKind,
        node: KeyPlan,
        out: usize,
        bind: bool,
        kind_filter: Option<u16>,
        field_filter: Option<u16>,
        named_only: bool,
    ) -> Value {
        let flags = MemFlags::trusted();
        let off_cols = std::mem::offset_of!(FlatChunk, cols) as i32;
        let off_live = std::mem::offset_of!(FlatChunk, live) as i32;
        let zero64 = f.ins().iconst(types::I64, 0);
        let one64 = f.ins().iconst(types::I64, 1);

        let missing_blk = f.create_block();
        let done_blk = f.create_block();
        f.append_block_param(done_blk, types::I32);

        let t = emit_load_tape_handle(f, ptr_ty, cc, vt, ctx_ptr, tape_id, missing_blk);
        let cols_ptr = f.ins().load(ptr_ty, flags, chunk_ptr, off_cols);

        let kept_var = f.declare_var(types::I64);
        f.def_var(kept_var, zero64);
        let m_var = f.declare_var(types::I64);
        let out_mask_var = f.declare_var(types::I64);

        for wi in 0..LIVE_WORDS {
            let word_off = off_live + (wi * 8) as i32;
            let word = f.ins().load(types::I64, flags, chunk_ptr, word_off);
            let is_zero = f.ins().icmp_imm(IntCC::Equal, word, 0);
            let word_run = f.create_block();
            let word_store = f.create_block();
            let word_done = f.create_block();
            f.ins().brif(is_zero, word_done, &[], word_run, &[]);

            f.switch_to_block(word_run);
            f.seal_block(word_run);
            f.def_var(m_var, word);
            f.def_var(out_mask_var, zero64);

            let lane_hdr = f.create_block();
            let lane_body = f.create_block();
            let lane_next = f.create_block();
            f.ins().jump(lane_hdr, &[]);

            f.switch_to_block(lane_hdr);
            let m_cur = f.use_var(m_var);
            let m_empty = f.ins().icmp_imm(IntCC::Equal, m_cur, 0);
            f.ins().brif(m_empty, word_store, &[], lane_body, &[]);

            f.switch_to_block(lane_body);
            f.seal_block(lane_body);
            let bit = f.ins().ctz(m_cur);
            let m_minus_1 = f.ins().iadd_imm(m_cur, -1);
            let m_rem = f.ins().band(m_cur, m_minus_1);
            f.def_var(m_var, m_rem);

            let lane = if wi == 0 { bit } else { f.ins().iadd_imm(bit, (wi * 64) as i64) };
            let lane_bytes = f.ins().ishl_imm(lane, 3);
            let lane_base = f.ins().iadd(cols_ptr, lane_bytes);
            let mut cache: HashMap<usize, Value> = HashMap::new();

            let global_in = load_key(f, lane_base, node, &mut cache);
            let local = emit_to_local(f, t, global_in, lane_next);

            let res_i64 = match axis {
                TapeAxisKind::Parent => {
                    let p = call_tape_read(f, rids, t, "tape_parent", local, &[]);
                    let not_none = f.ins().icmp_imm(IntCC::NotEqual, p, rerail_clif::reads::NONE);
                    branch_keep(f, not_none, lane_next);
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, p, kind_filter, field_filter, named_only, lane_next);
                    let g = f.ins().iadd(p, t.node_base);
                    f.ins().uextend(types::I64, g)
                }
                TapeAxisKind::FirstChild => {
                    let c0 = call_tape_read(f, rids, t, "tape_first_child", local, &[]);
                    let c = if !named_only {
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, c0, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        c0
                    } else {
                        let end = call_tape_read(f, rids, t, "tape_end_of", local, &[]);
                        let c_var = f.declare_var(types::I32);
                        f.def_var(c_var, c0);
                        let fc_hdr = f.create_block();
                        let fc_chk = f.create_block();
                        let fc_step = f.create_block();
                        let fc_hit = f.create_block();
                        f.ins().jump(fc_hdr, &[]);
                        f.switch_to_block(fc_hdr);
                        let cur = f.use_var(c_var);
                        let is_none = f.ins().icmp_imm(IntCC::Equal, cur, rerail_clif::reads::NONE);
                        f.ins().brif(is_none, lane_next, &[], fc_chk, &[]);
                        f.switch_to_block(fc_chk);
                        f.seal_block(fc_chk);
                        let (_, _, flg) = emit_read_code(f, ptr_ty, rids, t, cur);
                        let nb = f.ins().band_imm(flg, 1);
                        let is_named = f.ins().icmp_imm(IntCC::NotEqual, nb, 0);
                        f.ins().brif(is_named, fc_hit, &[], fc_step, &[]);
                        f.switch_to_block(fc_step);
                        f.seal_block(fc_step);
                        let nxt = call_tape_read(f, rids, t, "tape_next_in", cur, &[end]);
                        f.def_var(c_var, nxt);
                        f.ins().jump(fc_hdr, &[]);
                        f.seal_block(fc_hdr);
                        f.switch_to_block(fc_hit);
                        f.seal_block(fc_hit);
                        f.use_var(c_var)
                    };
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, c, kind_filter, field_filter, false, lane_next);
                    let g = f.ins().iadd(c, t.node_base);
                    f.ins().uextend(types::I64, g)
                }
                TapeAxisKind::NextSibling => {
                    let s = if !named_only {
                        let s0 = call_tape_read(f, rids, t, "tape_next", local, &[]);
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, s0, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        s0
                    } else {
                        let p = call_tape_read(f, rids, t, "tape_parent", local, &[]);
                        let has_p = f.ins().icmp_imm(IntCC::NotEqual, p, rerail_clif::reads::NONE);
                        branch_keep(f, has_p, lane_next);
                        let end = call_tape_read(f, rids, t, "tape_end_of", p, &[]);
                        let s0 = call_tape_read(f, rids, t, "tape_next_in", local, &[end]);
                        let s_var = f.declare_var(types::I32);
                        f.def_var(s_var, s0);
                        let ns_hdr = f.create_block();
                        let ns_chk = f.create_block();
                        let ns_step = f.create_block();
                        let ns_hit = f.create_block();
                        f.ins().jump(ns_hdr, &[]);
                        f.switch_to_block(ns_hdr);
                        let cur = f.use_var(s_var);
                        let is_none = f.ins().icmp_imm(IntCC::Equal, cur, rerail_clif::reads::NONE);
                        f.ins().brif(is_none, lane_next, &[], ns_chk, &[]);
                        f.switch_to_block(ns_chk);
                        f.seal_block(ns_chk);
                        let (_, _, flg) = emit_read_code(f, ptr_ty, rids, t, cur);
                        let nb = f.ins().band_imm(flg, 1);
                        let is_named = f.ins().icmp_imm(IntCC::NotEqual, nb, 0);
                        f.ins().brif(is_named, ns_hit, &[], ns_step, &[]);
                        f.switch_to_block(ns_step);
                        f.seal_block(ns_step);
                        let nxt = call_tape_read(f, rids, t, "tape_next_in", cur, &[end]);
                        f.def_var(s_var, nxt);
                        f.ins().jump(ns_hdr, &[]);
                        f.seal_block(ns_hdr);
                        f.switch_to_block(ns_hit);
                        f.seal_block(ns_hit);
                        f.use_var(s_var)
                    };
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, s, kind_filter, field_filter, false, lane_next);
                    let g = f.ins().iadd(s, t.node_base);
                    f.ins().uextend(types::I64, g)
                }
                TapeAxisKind::Kind => {
                    let (k, _, _) = emit_check_code_filters(
                        f, ptr_ty, rids, t, local, kind_filter, field_filter, named_only, lane_next,
                    )
                    .unwrap_or_else(|| emit_read_code(f, ptr_ty, rids, t, local));
                    f.ins().uextend(types::I64, k)
                }
                TapeAxisKind::Field => {
                    let (_, fld, _) = emit_check_code_filters(
                        f, ptr_ty, rids, t, local, kind_filter, field_filter, named_only, lane_next,
                    )
                    .unwrap_or_else(|| emit_read_code(f, ptr_ty, rids, t, local));
                    f.ins().uextend(types::I64, fld)
                }
                TapeAxisKind::Size => {
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, local, kind_filter, field_filter, named_only, lane_next);
                    let sz = call_tape_read(f, rids, t, "tape_size", local, &[]);
                    f.ins().uextend(types::I64, sz)
                }
                TapeAxisKind::Start => {
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, local, kind_filter, field_filter, named_only, lane_next);
                    let st = call_tape_read(f, rids, t, "tape_start", local, &[]);
                    f.ins().uextend(types::I64, st)
                }
                TapeAxisKind::End => {
                    let _ = emit_check_code_filters(f, ptr_ty, rids, t, local, kind_filter, field_filter, named_only, lane_next);
                    let en = call_tape_read(f, rids, t, "tape_end", local, &[]);
                    f.ins().uextend(types::I64, en)
                }
                _ => unreachable!("scalar axis only"),
            };

            if bind {
                store_slot(f, lane_base, out, res_i64, &mut cache);
            } else {
                let cur = load_slot(f, lane_base, out, &mut cache);
                let eq = f.ins().icmp(IntCC::Equal, cur, res_i64);
                branch_keep(f, eq, lane_next);
            }

            let bit_mask = f.ins().ishl(one64, bit);
            let prev = f.use_var(out_mask_var);
            let updated = f.ins().bor(prev, bit_mask);
            f.def_var(out_mask_var, updated);
            f.ins().jump(lane_next, &[]);

            f.switch_to_block(lane_next);
            f.seal_block(lane_next);
            f.ins().jump(lane_hdr, &[]);

            f.seal_block(lane_hdr);
            f.switch_to_block(word_store);
            f.seal_block(word_store);
            let final_mask = f.use_var(out_mask_var);
            f.ins().store(flags, final_mask, chunk_ptr, word_off);
            let cnt = f.ins().popcnt(final_mask);
            let kept_so_far = f.use_var(kept_var);
            let kept_next = f.ins().iadd(kept_so_far, cnt);
            f.def_var(kept_var, kept_next);
            f.ins().jump(word_done, &[]);

            f.switch_to_block(word_done);
            f.seal_block(word_done);
        }

        let total64 = f.use_var(kept_var);
        let total32 = f.ins().ireduce(types::I32, total64);
        f.ins().jump(done_blk, &[total32.into()]);

        f.switch_to_block(missing_blk);
        f.seal_block(missing_blk);
        for wi in 0..LIVE_WORDS {
            f.ins().store(flags, zero64, chunk_ptr, off_live + (wi * 8) as i32);
        }
        let z32 = f.ins().iconst(types::I32, 0);
        f.ins().jump(done_blk, &[z32.into()]);

        f.switch_to_block(done_blk);
        f.seal_block(done_blk);
        f.block_params(done_blk)[0]
    }

    /// Compiles a deterministic linear `OpPlan::AstMatch` program straight into in-place Cranelift CLIF over
    /// `FlatChunk`, inlining hot `rerail_clif::reads` directly into registers with zero VM loop and zero child buffer!
    #[allow(clippy::too_many_arguments)]
    fn emit_inline_linear_ast_match(
        f: &mut FunctionBuilder<'_>,
        ptr_ty: types::Type,
        cc: cranelift_codegen::isa::CallConv,
        rids: &rerail_clif::inline::ReadIds,
        vt: Value,
        ctx_ptr: Value,
        chunk_ptr: Value,
        tape_id: usize,
        root: KeyPlan,
        program: &[AstInst],
        captures: &[(u8, usize)],
    ) -> Value {
        let flags = MemFlags::trusted();
        let off_cols = std::mem::offset_of!(FlatChunk, cols) as i32;
        let off_live = std::mem::offset_of!(FlatChunk, live) as i32;
        let zero64 = f.ins().iconst(types::I64, 0);
        let one64 = f.ins().iconst(types::I64, 1);

        let missing_blk = f.create_block();
        let done_blk = f.create_block();
        f.append_block_param(done_blk, types::I32);

        let t = emit_load_tape_handle(f, ptr_ty, cc, vt, ctx_ptr, tape_id, missing_blk);
        let cols_ptr = f.ins().load(ptr_ty, flags, chunk_ptr, off_cols);

        let kept_var = f.declare_var(types::I64);
        f.def_var(kept_var, zero64);
        let m_var = f.declare_var(types::I64);
        let out_mask_var = f.declare_var(types::I64);

        for wi in 0..LIVE_WORDS {
            let word_off = off_live + (wi * 8) as i32;
            let word = f.ins().load(types::I64, flags, chunk_ptr, word_off);
            let is_zero = f.ins().icmp_imm(IntCC::Equal, word, 0);
            let word_run = f.create_block();
            let word_store = f.create_block();
            let word_done = f.create_block();
            f.ins().brif(is_zero, word_done, &[], word_run, &[]);

            f.switch_to_block(word_run);
            f.seal_block(word_run);
            f.def_var(m_var, word);
            f.def_var(out_mask_var, zero64);

            let lane_hdr = f.create_block();
            let lane_body = f.create_block();
            let lane_next = f.create_block();
            f.ins().jump(lane_hdr, &[]);

            f.switch_to_block(lane_hdr);
            let m_cur = f.use_var(m_var);
            let m_empty = f.ins().icmp_imm(IntCC::Equal, m_cur, 0);
            f.ins().brif(m_empty, word_store, &[], lane_body, &[]);

            f.switch_to_block(lane_body);
            f.seal_block(lane_body);
            let bit = f.ins().ctz(m_cur);
            let m_minus_1 = f.ins().iadd_imm(m_cur, -1);
            let m_rem = f.ins().band(m_cur, m_minus_1);
            f.def_var(m_var, m_rem);

            let lane = if wi == 0 { bit } else { f.ins().iadd_imm(bit, (wi * 64) as i64) };
            let lane_bytes = f.ins().ishl_imm(lane, 3);
            let lane_base = f.ins().iadd(cols_ptr, lane_bytes);
            let mut cache: HashMap<usize, Value> = HashMap::new();

            let global_root = load_key(f, lane_base, root, &mut cache);
            let mut cur = emit_to_local(f, t, global_root, lane_next);
            let none32 = f.ins().iconst(types::I32, rerail_clif::reads::NONE);
            let neg1_64 = f.ins().iconst(types::I64, -1);
            let mut saved = [none32; 8];
            let mut caps = [neg1_64; 16];
            // Cache `(kind, field, flags)` for the current cursor so back-to-back Kind+Field+Flags read tape_number ONCE!
            let mut cur_code: Option<(Value, Value, Value)> = None;

            for &inst in program {
                match inst {
                    AstInst::Kind(want_k) => {
                        let (k, _, _) = *cur_code.get_or_insert_with(|| emit_read_code(f, ptr_ty, rids, t, cur));
                        let ok = f.ins().icmp_imm(IntCC::Equal, k, i64::from(want_k));
                        branch_keep(f, ok, lane_next);
                    }
                    AstInst::Field(want_f) => {
                        let (_, fld, _) = *cur_code.get_or_insert_with(|| emit_read_code(f, ptr_ty, rids, t, cur));
                        let ok = f.ins().icmp_imm(IntCC::Equal, fld, i64::from(want_f));
                        branch_keep(f, ok, lane_next);
                    }
                    AstInst::Flags { mask, want } => {
                        let (_, _, flg) = *cur_code.get_or_insert_with(|| emit_read_code(f, ptr_ty, rids, t, cur));
                        let masked = f.ins().band_imm(flg, i64::from(mask));
                        let ok = f.ins().icmp_imm(IntCC::Equal, masked, i64::from(want));
                        branch_keep(f, ok, lane_next);
                    }
                    AstInst::MinSize(ms) => {
                        let sz = call_tape_read(f, rids, t, "tape_size", cur, &[]);
                        let ok = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, sz, i64::from(ms));
                        branch_keep(f, ok, lane_next);
                    }
                    AstInst::FirstChild { named: false } => {
                        let nxt = call_tape_read(f, rids, t, "tape_first_child", cur, &[]);
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, nxt, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        cur = nxt;
                        cur_code = None;
                    }
                    AstInst::NextSibling { named: false } => {
                        let nxt = call_tape_read(f, rids, t, "tape_next", cur, &[]);
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, nxt, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        cur = nxt;
                        cur_code = None;
                    }
                    AstInst::Parent => {
                        let nxt = call_tape_read(f, rids, t, "tape_parent", cur, &[]);
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, nxt, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        cur = nxt;
                        cur_code = None;
                    }
                    AstInst::SaveCursor(reg) => {
                        saved[reg as usize] = cur;
                    }
                    AstInst::RestoreCursor(reg) => {
                        let s = saved[reg as usize];
                        let ok = f.ins().icmp_imm(IntCC::NotEqual, s, rerail_clif::reads::NONE);
                        branch_keep(f, ok, lane_next);
                        cur = s;
                        cur_code = None;
                    }
                    AstInst::Capture(cap) => {
                        let g = f.ins().iadd(cur, t.node_base);
                        caps[cap as usize] = f.ins().uextend(types::I64, g);
                    }
                    AstInst::Emit => {
                        for &(cap_reg, dst_slot) in captures {
                            store_slot(f, lane_base, dst_slot, caps[cap_reg as usize], &mut cache);
                        }
                    }
                    _ => unreachable!("checked by is_linear_program"),
                }
            }

            let bit_mask = f.ins().ishl(one64, bit);
            let prev = f.use_var(out_mask_var);
            let updated = f.ins().bor(prev, bit_mask);
            f.def_var(out_mask_var, updated);
            f.ins().jump(lane_next, &[]);

            f.switch_to_block(lane_next);
            f.seal_block(lane_next);
            f.ins().jump(lane_hdr, &[]);

            f.seal_block(lane_hdr);
            f.switch_to_block(word_store);
            f.seal_block(word_store);
            let final_mask = f.use_var(out_mask_var);
            f.ins().store(flags, final_mask, chunk_ptr, word_off);
            let cnt = f.ins().popcnt(final_mask);
            let kept_so_far = f.use_var(kept_var);
            let kept_next = f.ins().iadd(kept_so_far, cnt);
            f.def_var(kept_var, kept_next);
            f.ins().jump(word_done, &[]);

            f.switch_to_block(word_done);
            f.seal_block(word_done);
        }

        let total64 = f.use_var(kept_var);
        let total32 = f.ins().ireduce(types::I32, total64);
        f.ins().jump(done_blk, &[total32.into()]);

        f.switch_to_block(missing_blk);
        f.seal_block(missing_blk);
        for wi in 0..LIVE_WORDS {
            f.ins().store(flags, zero64, chunk_ptr, off_live + (wi * 8) as i32);
        }
        let z32 = f.ins().iconst(types::I32, 0);
        f.ins().jump(done_blk, &[z32.into()]);

        f.switch_to_block(done_blk);
        f.seal_block(done_blk);
        f.block_params(done_blk)[0]
    }
}

#[cfg(not(target_family = "wasm"))]
pub use native::CraneliftJit;

#[cfg(target_family = "wasm")]
pub struct CraneliftJit;

#[cfg(target_family = "wasm")]
impl CraneliftJit {
    pub fn new() -> anyhow::Result<Self> {
        Ok(CraneliftJit)
    }
    pub fn with_min_rows(_min_rows: usize) -> anyhow::Result<Self> {
        Ok(CraneliftJit)
    }
    pub fn shared() -> Arc<Self> {
        Arc::new(CraneliftJit)
    }
    pub fn compiled_steps(&self) -> u64 {
        0
    }
    pub fn step_cache_hits(&self) -> u64 {
        0
    }
    pub fn compiled_cones(&self) -> u64 {
        0
    }
    pub fn cone_cache_hits(&self) -> u64 {
        0
    }
}

#[cfg(target_family = "wasm")]
impl JitRegistry for CraneliftJit {}
