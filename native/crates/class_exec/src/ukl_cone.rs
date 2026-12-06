//! General `ConePlan` → UKL (`ukl_vec` SSA / Metal / CUDA / OpenCL / WGSL / CPU SIMD) lowering and execution over
//! shared `rerail_blocks` `Facts` blocks, shared-block `LocalOrderBlock`s, and shared `TapeView` blocks.
//!
//! Unlike `join_classes::device` (`parts.uglykl`), which only runs pre-compiled `BUILT` chains in `KERNELS`, this
//! module dynamically lowers ANY eligible `ConePlan` — including:
//! - Multi-stage `SinkPlan::Stream` cones fused into a single UKL kernel (zero intermediate materialization),
//! - General `Filter` (`Eq`, `Ne`, `Lt`, `Doc`, `InSet`), `Map` (`Let`, `DocOf`, integer-arithmetic `Func`),
//! - General `Probe`, `Semi`, `Anti`, and `Agg` (`Count`, `Sum`, `Min`, `Max`, `Exists`, including bounded `Min`/`Max`)
//!   probing directly over shared-block `LocalOrderBlock`s (`Block::device_buffer`) without rebuilding indices,
//! - First-class `TapeAxis` (`Parent`, `FirstChild`, `NextSibling`, `Kind`, `Field`, `Size`, `Start`, `End`,
//!   `Children`, `Descendants`, `Ancestors`) and `AstMatch` (linear & branching `AstInst` VM) via `<ukl/reads/tape.h>`
//!   over shared `TapeView` + `TapeCode` buffers!
//!
//! One generated UKL C source compiles through:
//! - `rerail_gpu::kernels::program` → Metal GPU / CUDA / OpenCL / `RERAIL_GPU=cpu` (`ukl_vec` SSA + Cranelift SIMD),
//! - `rerail_ukl_vec` SSA / `wgsl` / `rerail_ukl::opencl_c_1_2` for multi-backend compilation & verification.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, RwLock, Weak};

use rerail_blocks::rows::RowsW;
use rerail_exec::local::{LocalOrder, LocalOrderBlock, LocalRels};
use rerail_exec::pipeline::{
    AggKind, AstInst, ConePlan, KeyPlan, OpPlan, ProbeSrc, RangePlan, ScanSrc, ScanWindow, SinkPlan, TapeAxisKind,
    TapeHandle, TermPlan,
};
use rerail_exec::plan_at::held::HeldRel;
use rerail_logic_core::code_rule_dsl::facts::rows::{Facts, InBlock, Part as FactsPart};

/// Maximum probe/aggregate relation+order bindings per single generated UKL cone kernel.
pub const MAX_UKL_PROBES: usize = 4;

/// Maximum `AstMatch` private stack depth on GPU/CPU vector threads.
const AST_STACK_CAP: usize = 16;

/// Descriptor of one probe or aggregate binding inside a lowered `UklConeProgram`.
#[derive(Clone, Debug)]
pub struct UklProbeBinding {
    pub slot: usize,
    pub src: ProbeSrc,
    pub key_cols: Vec<usize>,
    pub range_col: Option<usize>,
    pub hashed: bool,
}

/// A compiled/lowered UKL C source program for one flattened `ConePlan` pipeline.
#[derive(Clone, Debug)]
pub struct UklConeProgram {
    pub name: String,
    pub kernel_name: String,
    pub source: String,
    pub scan_src: ScanSrc,
    pub head: usize,
    pub head_k: usize,
    pub probes: Vec<UklProbeBinding>,
    pub tape_idx: Option<usize>,
    pub digest: u64,
}

/// Multi-backend `ukl_vec` SSA compilation summary for a lowered `ConePlan` UKL kernel.
#[derive(Clone, Debug)]
pub struct UklSsaArtifact {
    pub kernel_name: String,
    pub funcs: usize,
    pub ssa_blocks: usize,
    pub ssa_insts: usize,
    pub wgsl_bytes: usize,
}

/// Returns `true` if `name` is an integer arithmetic `OpPlan::Func` supported directly in UKL.
fn is_ukl_int_func(name: &str, arity: usize, texts: bool) -> bool {
    if texts {
        return false;
    }
    match name {
        "abs" | "neg" => arity == 1,
        "add" | "+" | "sub" | "-" | "mul" | "*" | "div" | "/" | "rem" | "mod" | "%" | "min" | "max" | "bitand"
        | "&" | "bitor" | "|" | "bitxor" | "^" | "shl" | "<<" | "shr" | ">>" => arity == 2,
        _ => false,
    }
}

/// Lowers pipeline `root_pi` of `plan` (flattening any `SinkPlan::Stream` chain into one fused kernel) into a
/// portable UKL C source program, or `None` if an operator cannot yet lower to UKL (e.g., text ops, `StrJoin`,
/// `Cat`, `Split`, `Product`/`OrderedJoin`, or more than `MAX_UKL_PROBES` distinct probe bindings).
pub fn lower_cone_to_ukl(plan: &ConePlan, root_pi: usize) -> Option<UklConeProgram> {
    let flat = plan.flatten_streamed_pipeline(root_pi)?;
    let SinkPlan::Head { head, out, .. } = &flat.sink else {
        return None;
    };
    if flat.ops.is_empty() || out.is_empty() || out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
        return None;
    }
    let scan_src = match &flat.ops[0] {
        OpPlan::Scan { src: s @ (ScanSrc::Input(_) | ScanSrc::HeadFull(_) | ScanSrc::HeadDelta(_)), .. } => *s,
        _ => return None,
    };

    // Pass 1: validate every operator and collect probe/order bindings and optional tape index.
    let mut probes: Vec<UklProbeBinding> = Vec::new();
    let mut op_probe_slot: HashMap<usize, usize> = HashMap::new();
    let mut tape_idx: Option<usize> = None;

    for (op_idx, op) in flat.ops.iter().enumerate().skip(1) {
        match op {
            OpPlan::Probe { src, keys, range, .. } => {
                if !matches!(src, ProbeSrc::Input(_) | ProbeSrc::HeadFull(_)) || keys.is_empty() {
                    return None;
                }
                let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let range_col = range.map(|r| r.col);
                let slot = register_probe(&mut probes, *src, key_cols, range_col)?;
                op_probe_slot.insert(op_idx, slot);
            }
            OpPlan::Agg { src, keys, kind, .. } => {
                if !matches!(src, ProbeSrc::Input(_) | ProbeSrc::HeadFull(_))
                    || keys.is_empty()
                    || !matches!(
                        kind,
                        AggKind::Count | AggKind::Sum | AggKind::Min | AggKind::Max | AggKind::Exists
                    )
                {
                    return None;
                }
                let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let slot = register_probe(&mut probes, *src, key_cols, None)?;
                op_probe_slot.insert(op_idx, slot);
            }
            OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } | OpPlan::Doc { .. } => {}
            OpPlan::InSet { set, .. } if set.len() <= 64 => {}
            OpPlan::Let { .. } | OpPlan::DocOf { .. } => {}
            OpPlan::Func { name, args, texts, .. } if is_ukl_int_func(name, args.len(), *texts) => {}
            OpPlan::TapeAxis { tape, .. } => {
                if let Some(prev) = tape_idx {
                    if prev != *tape {
                        return None;
                    }
                } else {
                    tape_idx = Some(*tape);
                }
            }
            OpPlan::AstMatch { tape, program, .. } => {
                if program.is_empty() || program.len() > 256 {
                    return None;
                }
                if let Some(prev) = tape_idx {
                    if prev != *tape {
                        return None;
                    }
                } else {
                    tape_idx = Some(*tape);
                }
            }
            _ => return None,
        }
    }

    // Pass 2: emit portable UKL C source (OpenCL C 1.2 + Metal + CUDA + WGSL + ukl_vec SSA compatible).
    let digest = flat.digest;
    let kernel_name = format!("cone_ukl_{digest:016x}");
    let name = format!("{kernel_name}.uglykl");
    let has_tape = tape_idx.is_some();
    let mut src = String::with_capacity(4096);

    src.push_str("#include <ukl/backend.h>\n");
    src.push_str("#include <ukl/reads/relation.h>\n");
    if has_tape {
        src.push_str("#include <ukl/reads/tape.h>\n");
    }
    src.push('\n');

    // Fixed portable args struct shared between Rust `ConeUklArgs` and every lowered UKL kernel.
    src.push_str(
        "typedef struct ConeUklArgs {\n\
         \x20   uint32_t scan_lo;\n\
         \x20   uint32_t scan_hi;\n\
         \x20   uint32_t out_cap;\n\
         \x20   uint32_t scan_rel_off;\n\
         \x20   uint32_t p0_rel_off;\n\
         \x20   uint32_t p0_ord_hdr;\n\
         \x20   uint32_t p1_rel_off;\n\
         \x20   uint32_t p1_ord_hdr;\n\
         \x20   uint32_t p2_rel_off;\n\
         \x20   uint32_t p2_ord_hdr;\n\
         \x20   uint32_t p3_rel_off;\n\
         \x20   uint32_t p3_ord_hdr;\n\
         \x20   uint32_t tape_node_base;\n\
         \x20   uint32_t tape_codes_len;\n\
         \x20   uint32_t tape_doc_lo;\n\
         \x20   uint32_t tape_doc_hi;\n\
         } ConeUklArgs;\n\
         UKL_REFLECT_STRUCT(ConeUklArgs, scan_lo, scan_hi, out_cap, scan_rel_off, p0_rel_off, p0_ord_hdr, p1_rel_off, p1_ord_hdr, p2_rel_off, p2_ord_hdr, p3_rel_off, p3_ord_hdr, tape_node_base, tape_codes_len, tape_doc_lo, tape_doc_hi)\n\n",
    );

    // Emit shared-block `LocalOrderBlock` search helpers whenever the kernel has probes or aggregates.
    if !probes.is_empty() {
        src.push_str(LOCAL_ORDER_UKL_HELPERS);
    }
    // Emit `TapeCode` & `TapeAxis` / `AstMatch` helpers whenever the kernel reads a tape.
    if has_tape {
        src.push_str(TAPE_UKL_HELPERS);
    }

    // Kernel header via `UKL_DEFINE_KERNEL`.
    writeln!(src, "UKL_DEFINE_KERNEL(cone_ukl, {kernel_name},").unwrap();
    src.push_str("                  ARGS,     ConeUklArgs, args,     ,\n");
    src.push_str("                  ROBUFFER, uint8_t,     scan_blk, \"[*]\",\n");
    for p in &probes {
        let s = p.slot;
        writeln!(src, "                  ROBUFFER, uint8_t,     p{s}_blk,   \"[*]\",")
            .unwrap();
        writeln!(src, "                  ROBUFFER, uint8_t,     p{s}_ord,   \"[*]\",")
            .unwrap();
    }
    if has_tape {
        src.push_str("                  ROBUFFER, uint8_t,     tape_bytes, \"[*]\",\n");
        src.push_str("                  ROBUFFER, uint32_t,    tape_view,  \"[*]\",\n");
        src.push_str("                  ROBUFFER, uint8_t,     tape_codes, \"[*]\",\n");
    }
    src.push_str("                  RWBUFFER, uint32_t,    out_meta, \"[4]\",\n");
    src.push_str("                  RWBUFFER, int64_t,     out_cols, \"[*]\",\n");
    src.push_str("                  GID0,     uint32_t,    gid,      )\n{\n");

    // Bounds check for windowed root scan (`ScanWindow { lo, hi }`).
    src.push_str("    uint32_t row = args.scan_lo + gid;\n");
    src.push_str("    if (row >= args.scan_hi) return;\n");
    src.push_str("    if (clif_rel_dead(scan_blk, args.scan_rel_off, row) != 0u) return;\n");
    if has_tape {
        let tv_words = core::mem::size_of::<rerail_reads::view::TapeView>() / 4;
        writeln!(src, "    uint32_t tv[{tv_words}];").unwrap();
        writeln!(src, "    for (uint32_t _tvi = 0u; _tvi < {tv_words}u; _tvi++) tv[_tvi] = tape_view[_tvi];").unwrap();
    }

    // Declare flat register slots `s0..s{nslots-1}`.
    for s in 0..flat.nslots {
        writeln!(src, "    int64_t s{s} = 0;").unwrap();
    }

    // Emit root Scan consts, tests, range, and binds.
    let OpPlan::Scan { binds, consts, tests, range, .. } = &flat.ops[0] else {
        unreachable!();
    };
    for &(col, val) in consts {
        writeln!(
            src,
            "    if ((int64_t)clif_rel_get(scan_blk, args.scan_rel_off, row, {col}u, (uint64_t)args.scan_rel_off) != {val}ll) return;"
        )
        .unwrap();
    }
    for &(ca, cb) in tests {
        writeln!(
            src,
            "    if ((int64_t)clif_rel_get(scan_blk, args.scan_rel_off, row, {ca}u, (uint64_t)args.scan_rel_off) != (int64_t)clif_rel_get(scan_blk, args.scan_rel_off, row, {cb}u, (uint64_t)args.scan_rel_off)) return;"
        )
        .unwrap();
    }
    for &(col, slot) in binds {
        writeln!(
            src,
            "    s{slot} = (int64_t)clif_rel_get(scan_blk, args.scan_rel_off, row, {col}u, (uint64_t)args.scan_rel_off);"
        )
        .unwrap();
    }
    if let Some(r) = range {
        let rc = r.col;
        writeln!(
            src,
            "    int64_t scan_rv = (int64_t)clif_rel_get(scan_blk, args.scan_rel_off, row, {rc}u, (uint64_t)args.scan_rel_off);"
        )
        .unwrap();
        emit_range_check(&mut src, "    ", "scan_rv", *r, "return;");
    }

    // Emit remaining operators recursively so filters, probes, TapeAxis expansions, AstMatch loops, and Head writes
    // compose cleanly at arbitrary nesting depth!
    let mut ctx = EmitCtx {
        ops: &flat.ops,
        out,
        op_probe_slot: &op_probe_slot,
        uid: 0,
    };
    emit_op_chain(&mut src, &mut ctx, 1, 1)?;
    src.push_str("}\n");

    Some(UklConeProgram {
        name,
        kernel_name,
        source: src,
        scan_src,
        head: *head,
        head_k: out.len(),
        probes,
        tape_idx,
        digest,
    })
}

fn register_probe(
    probes: &mut Vec<UklProbeBinding>,
    src: ProbeSrc,
    key_cols: Vec<usize>,
    range_col: Option<usize>,
) -> Option<usize> {
    if let Some(existing) = probes.iter().find(|p| p.src == src && p.key_cols == key_cols && p.range_col == range_col) {
        return Some(existing.slot);
    }
    if probes.len() >= MAX_UKL_PROBES {
        return None;
    }
    let slot = probes.len();
    probes.push(UklProbeBinding { slot, src, key_cols, range_col, hashed: false });
    Some(slot)
}

struct EmitCtx<'a> {
    ops: &'a [OpPlan],
    out: &'a [TermPlan],
    op_probe_slot: &'a HashMap<usize, usize>,
    uid: usize,
}

impl<'a> EmitCtx<'a> {
    fn fresh(&mut self) -> usize {
        let id = self.uid;
        self.uid += 1;
        id
    }
}

fn fmt_key(k: KeyPlan) -> String {
    match k {
        KeyPlan::Slot(s) => format!("s{s}"),
        KeyPlan::Const(v) => format!("{v}ll"),
    }
}

fn fmt_term(t: TermPlan) -> Option<String> {
    match t {
        TermPlan::Slot(s) => Some(format!("s{s}")),
        TermPlan::Const(v) => Some(format!("{v}ll")),
        TermPlan::Cat(..) => None,
    }
}

fn indent(depth: usize) -> String {
    "    ".repeat(depth)
}

fn emit_range_check(src: &mut String, pad: &str, var: &str, r: RangePlan, fail: &str) {
    if let Some((lo_k, inc)) = r.lo {
        let lo_e = fmt_key(lo_k);
        let op = if inc { "<" } else { "<=" };
        writeln!(src, "{pad}if ({var} {op} {lo_e}) {fail}").unwrap();
    }
    if let Some((hi_k, inc)) = r.hi {
        let hi_e = fmt_key(hi_k);
        let op = if inc { ">" } else { ">=" };
        writeln!(src, "{pad}if ({var} {op} {hi_e}) {fail}").unwrap();
    }
}

fn emit_op_chain(src: &mut String, ctx: &mut EmitCtx<'_>, op_idx: usize, depth: usize) -> Option<()> {
    let pad = indent(depth);
    if op_idx >= ctx.ops.len() {
        // SinkPlan::Head: reserve one output row atomically and write columns in column-major layout.
        let id = ctx.fresh();
        writeln!(src, "{pad}uint32_t wr_{id} = ukl_atomic_add(&out_meta[0], 1u);").unwrap();
        writeln!(src, "{pad}if (wr_{id} < args.out_cap) {{").unwrap();
        for (c, &term) in ctx.out.iter().enumerate() {
            let expr = fmt_term(term)?;
            writeln!(
                src,
                "{pad}    out_cols[(uint64_t){c}u * (uint64_t)args.out_cap + (uint64_t)wr_{id}] = {expr};"
            )
            .unwrap();
        }
        writeln!(src, "{pad}}}").unwrap();
        return Some(());
    }

    match &ctx.ops[op_idx] {
        OpPlan::Eq { a, b } => {
            writeln!(src, "{pad}if ({} == {}) {{", fmt_key(*a), fmt_key(*b)).unwrap();
            emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::Ne { a, b } => {
            writeln!(src, "{pad}if ({} != {}) {{", fmt_key(*a), fmt_key(*b)).unwrap();
            emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::Lt { a, b, or_eq } => {
            let cmp = if *or_eq { "<=" } else { "<" };
            writeln!(src, "{pad}if ({} {cmp} {}) {{", fmt_key(*a), fmt_key(*b)).unwrap();
            emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::Doc { a, b, eq } => {
            let cmp = if *eq { "==" } else { "!=" };
            writeln!(
                src,
                "{pad}if ((({} >> 32) {cmp} ({} >> 32))) {{",
                fmt_key(*a),
                fmt_key(*b)
            )
            .unwrap();
            emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::InSet { a, set, want } => {
            let id = ctx.fresh();
            writeln!(src, "{pad}int64_t iv_{id} = {};", fmt_key(*a)).unwrap();
            writeln!(src, "{pad}bool in_{id} = false;").unwrap();
            for &v in set {
                writeln!(src, "{pad}if (iv_{id} == {v}ll) in_{id} = true;").unwrap();
            }
            if *want {
                writeln!(src, "{pad}if (in_{id}) {{").unwrap();
            } else {
                writeln!(src, "{pad}if (!in_{id}) {{").unwrap();
            }
            emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::Let { out, src: k } => {
            writeln!(src, "{pad}s{out} = {};", fmt_key(*k)).unwrap();
            emit_op_chain(src, ctx, op_idx + 1, depth)?;
        }
        OpPlan::DocOf { out, n, bind } => {
            let expr = format!("({} >> 32)", fmt_key(*n));
            if *bind {
                writeln!(src, "{pad}s{out} = {expr};").unwrap();
                emit_op_chain(src, ctx, op_idx + 1, depth)?;
            } else {
                writeln!(src, "{pad}if (s{out} == {expr}) {{").unwrap();
                emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                writeln!(src, "{pad}}}").unwrap();
            }
        }
        OpPlan::Func { name, args, out, bind, .. } => {
            let id = ctx.fresh();
            let (expr, guard) = match (name.as_str(), args.as_slice()) {
                ("abs", [a]) => {
                    let ae = fmt_key(*a);
                    (format!("({ae} < 0ll ? -{ae} : {ae})"), None)
                }
                ("neg", [a]) => (format!("(-{})", fmt_key(*a)), None),
                ("add" | "+", [a, b]) => (format!("({} + {})", fmt_key(*a), fmt_key(*b)), None),
                ("sub" | "-", [a, b]) => (format!("({} - {})", fmt_key(*a), fmt_key(*b)), None),
                ("mul" | "*", [a, b]) => (format!("({} * {})", fmt_key(*a), fmt_key(*b)), None),
                ("div" | "/", [a, b]) => {
                    let be = fmt_key(*b);
                    (format!("({} / {be})", fmt_key(*a)), Some(format!("{be} != 0ll")))
                }
                ("rem" | "mod" | "%", [a, b]) => {
                    let be = fmt_key(*b);
                    (format!("({} % {be})", fmt_key(*a)), Some(format!("{be} != 0ll")))
                }
                ("min", [a, b]) => {
                    let (ae, be) = (fmt_key(*a), fmt_key(*b));
                    (format!("({ae} < {be} ? {ae} : {be})"), None)
                }
                ("max", [a, b]) => {
                    let (ae, be) = (fmt_key(*a), fmt_key(*b));
                    (format!("({ae} > {be} ? {ae} : {be})"), None)
                }
                ("bitand" | "&", [a, b]) => (format!("({} & {})", fmt_key(*a), fmt_key(*b)), None),
                ("bitor" | "|", [a, b]) => (format!("({} | {})", fmt_key(*a), fmt_key(*b)), None),
                ("bitxor" | "^", [a, b]) => (format!("({} ^ {})", fmt_key(*a), fmt_key(*b)), None),
                ("shl" | "<<", [a, b]) => (
                    format!("((int64_t)((uint64_t){} << ((uint64_t){} & 63ull)))", fmt_key(*a), fmt_key(*b)),
                    None,
                ),
                ("shr" | ">>", [a, b]) => (
                    format!("({} >> ((uint64_t){} & 63ull))", fmt_key(*a), fmt_key(*b)),
                    None,
                ),
                _ => return None,
            };
            if let Some(g) = guard {
                writeln!(src, "{pad}if ({g}) {{").unwrap();
                let pad2 = indent(depth + 1);
                writeln!(src, "{pad2}int64_t fnv_{id} = {expr};").unwrap();
                if *bind {
                    writeln!(src, "{pad2}s{out} = fnv_{id};").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                } else {
                    writeln!(src, "{pad2}if (s{out} == fnv_{id}) {{").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 2)?;
                    writeln!(src, "{pad2}}}").unwrap();
                }
                writeln!(src, "{pad}}}").unwrap();
            } else {
                writeln!(src, "{pad}int64_t fnv_{id} = {expr};").unwrap();
                if *bind {
                    writeln!(src, "{pad}s{out} = fnv_{id};").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth)?;
                } else {
                    writeln!(src, "{pad}if (s{out} == fnv_{id}) {{").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                    writeln!(src, "{pad}}}").unwrap();
                }
            }
        }
        OpPlan::Probe { keys, binds, tests, range, neg, semi, .. } => {
            let pslot = *ctx.op_probe_slot.get(&op_idx)?;
            let id = ctx.fresh();
            let nk = keys.len();
            if nk > 8 {
                return None;
            }
            writeln!(src, "{pad}uint32_t kcols_{id}[8];").unwrap();
            writeln!(src, "{pad}int64_t kvals_{id}[8];").unwrap();
            for (ki, &(col, kp)) in keys.iter().enumerate() {
                writeln!(src, "{pad}kcols_{id}[{ki}] = {col}u;").unwrap();
                writeln!(src, "{pad}kvals_{id}[{ki}] = {};", fmt_key(kp)).unwrap();
            }
            writeln!(src, "{pad}uint32_t plo_{id} = 0u, phi_{id} = 0u;").unwrap();
            writeln!(
                src,
                "{pad}lo_probe_range(p{pslot}_blk, args.p{pslot}_rel_off, p{pslot}_ord, args.p{pslot}_ord_hdr, kcols_{id}, kvals_{id}, {nk}u, &plo_{id}, &phi_{id});"
            )
            .unwrap();
            writeln!(src, "{pad}uint32_t pids_off_{id} = ukl_ld_u32(p{pslot}_ord, args.p{pslot}_ord_hdr + 16u);").unwrap();

            if *neg || *semi {
                writeln!(src, "{pad}bool hit_{id} = false;").unwrap();
                writeln!(src, "{pad}for (uint32_t pi_{id} = plo_{id}; pi_{id} < phi_{id}; pi_{id}++) {{").unwrap();
                writeln!(
                    src,
                    "{pad}    uint32_t rid_{id} = ukl_ld_u32(p{pslot}_ord, pids_off_{id} + 4u * pi_{id});"
                )
                .unwrap();
                writeln!(
                    src,
                    "{pad}    if (clif_rel_dead(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}) != 0u) continue;"
                )
                .unwrap();
                for &(ca, cb) in tests {
                    writeln!(
                        src,
                        "{pad}    if ((int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {ca}u, (uint64_t)args.p{pslot}_rel_off) != (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {cb}u, (uint64_t)args.p{pslot}_rel_off)) continue;"
                    )
                    .unwrap();
                }
                if let Some(r) = range {
                    let rc = r.col;
                    writeln!(
                        src,
                        "{pad}    int64_t rv_{id} = (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {rc}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                    emit_range_check(src, &format!("{pad}    "), &format!("rv_{id}"), *r, "continue;");
                }
                writeln!(src, "{pad}    hit_{id} = true;").unwrap();
                writeln!(src, "{pad}    break;").unwrap();
                writeln!(src, "{pad}}}").unwrap();
                if *neg {
                    writeln!(src, "{pad}if (!hit_{id}) {{").unwrap();
                } else {
                    writeln!(src, "{pad}if (hit_{id}) {{").unwrap();
                }
                emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                writeln!(src, "{pad}}}").unwrap();
            } else {
                writeln!(src, "{pad}for (uint32_t pi_{id} = plo_{id}; pi_{id} < phi_{id}; pi_{id}++) {{").unwrap();
                writeln!(
                    src,
                    "{pad}    uint32_t rid_{id} = ukl_ld_u32(p{pslot}_ord, pids_off_{id} + 4u * pi_{id});"
                )
                .unwrap();
                writeln!(
                    src,
                    "{pad}    if (clif_rel_dead(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}) != 0u) continue;"
                )
                .unwrap();
                for &(ca, cb) in tests {
                    writeln!(
                        src,
                        "{pad}    if ((int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {ca}u, (uint64_t)args.p{pslot}_rel_off) != (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {cb}u, (uint64_t)args.p{pslot}_rel_off)) continue;"
                    )
                    .unwrap();
                }
                if let Some(r) = range {
                    let rc = r.col;
                    writeln!(
                        src,
                        "{pad}    int64_t rv_{id} = (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {rc}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                    emit_range_check(src, &format!("{pad}    "), &format!("rv_{id}"), *r, "continue;");
                }
                for &(col, slot) in binds {
                    writeln!(
                        src,
                        "{pad}    s{slot} = (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {col}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                }
                emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                writeln!(src, "{pad}}}").unwrap();
            }
        }
        OpPlan::Agg { keys, tests, col, kind, out, bind, bound, .. } => {
            let pslot = *ctx.op_probe_slot.get(&op_idx)?;
            let id = ctx.fresh();
            let nk = keys.len();
            if nk > 8 {
                return None;
            }
            writeln!(src, "{pad}uint32_t kcols_{id}[8];").unwrap();
            writeln!(src, "{pad}int64_t kvals_{id}[8];").unwrap();
            for (ki, &(kc, kp)) in keys.iter().enumerate() {
                writeln!(src, "{pad}kcols_{id}[{ki}] = {kc}u;").unwrap();
                writeln!(src, "{pad}kvals_{id}[{ki}] = {};", fmt_key(kp)).unwrap();
            }
            writeln!(src, "{pad}uint32_t plo_{id} = 0u, phi_{id} = 0u;").unwrap();
            writeln!(
                src,
                "{pad}lo_probe_range(p{pslot}_blk, args.p{pslot}_rel_off, p{pslot}_ord, args.p{pslot}_ord_hdr, kcols_{id}, kvals_{id}, {nk}u, &plo_{id}, &phi_{id});"
            )
            .unwrap();
            writeln!(src, "{pad}uint32_t pids_off_{id} = ukl_ld_u32(p{pslot}_ord, args.p{pslot}_ord_hdr + 16u);").unwrap();
            writeln!(src, "{pad}int64_t acc_{id} = 0ll;").unwrap();
            writeln!(src, "{pad}bool any_{id} = false;").unwrap();
            if let Some((bk, _)) = bound {
                writeln!(src, "{pad}int64_t bnd_{id} = {};", fmt_key(*bk)).unwrap();
            }
            writeln!(src, "{pad}for (uint32_t pi_{id} = plo_{id}; pi_{id} < phi_{id}; pi_{id}++) {{").unwrap();
            writeln!(
                src,
                "{pad}    uint32_t rid_{id} = ukl_ld_u32(p{pslot}_ord, pids_off_{id} + 4u * pi_{id});"
            )
            .unwrap();
            writeln!(
                src,
                "{pad}    if (clif_rel_dead(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}) != 0u) continue;"
            )
            .unwrap();
            for &(ca, cb) in tests {
                writeln!(
                    src,
                    "{pad}    if ((int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {ca}u, (uint64_t)args.p{pslot}_rel_off) != (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {cb}u, (uint64_t)args.p{pslot}_rel_off)) continue;"
                )
                .unwrap();
            }
            match kind {
                AggKind::Count => {
                    writeln!(src, "{pad}    acc_{id} += 1ll;").unwrap();
                    writeln!(src, "{pad}    any_{id} = true;").unwrap();
                }
                AggKind::Exists => {
                    writeln!(src, "{pad}    acc_{id} = 1ll;").unwrap();
                    writeln!(src, "{pad}    any_{id} = true;").unwrap();
                    writeln!(src, "{pad}    break;").unwrap();
                }
                AggKind::Sum => {
                    let vc = (*col)?;
                    writeln!(
                        src,
                        "{pad}    acc_{id} += (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {vc}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                    writeln!(src, "{pad}    any_{id} = true;").unwrap();
                }
                AggKind::Min => {
                    let vc = (*col)?;
                    writeln!(
                        src,
                        "{pad}    int64_t av_{id} = (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {vc}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                    if let Some((_, strict)) = bound {
                        let cmp = if *strict { "<=" } else { "<" };
                        writeln!(src, "{pad}    if (av_{id} {cmp} bnd_{id}) continue;").unwrap();
                    }
                    writeln!(src, "{pad}    if (!any_{id} || av_{id} < acc_{id}) {{ acc_{id} = av_{id}; any_{id} = true; }}").unwrap();
                }
                AggKind::Max => {
                    let vc = (*col)?;
                    writeln!(
                        src,
                        "{pad}    int64_t av_{id} = (int64_t)clif_rel_get(p{pslot}_blk, args.p{pslot}_rel_off, rid_{id}, {vc}u, (uint64_t)args.p{pslot}_rel_off);"
                    )
                    .unwrap();
                    if let Some((_, strict)) = bound {
                        let cmp = if *strict { ">=" } else { ">" };
                        writeln!(src, "{pad}    if (av_{id} {cmp} bnd_{id}) continue;").unwrap();
                    }
                    writeln!(src, "{pad}    if (!any_{id} || av_{id} > acc_{id}) {{ acc_{id} = av_{id}; any_{id} = true; }}").unwrap();
                }
                _ => return None,
            }
            writeln!(src, "{pad}}}").unwrap();
            let needs_any = matches!(kind, AggKind::Min | AggKind::Max);
            if needs_any {
                writeln!(src, "{pad}if (any_{id}) {{").unwrap();
                let pad2 = indent(depth + 1);
                if *bind {
                    writeln!(src, "{pad2}s{out} = acc_{id};").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                } else {
                    writeln!(src, "{pad2}if (s{out} == acc_{id}) {{").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 2)?;
                    writeln!(src, "{pad2}}}").unwrap();
                }
                writeln!(src, "{pad}}}").unwrap();
            } else if *bind {
                writeln!(src, "{pad}s{out} = acc_{id};").unwrap();
                emit_op_chain(src, ctx, op_idx + 1, depth)?;
            } else {
                writeln!(src, "{pad}if (s{out} == acc_{id}) {{").unwrap();
                emit_op_chain(src, ctx, op_idx + 1, depth + 1)?;
                writeln!(src, "{pad}}}").unwrap();
            }
        }
        OpPlan::TapeAxis { axis, node, out, bind, kind_filter, field_filter, named_only, .. } => {
            let id = ctx.fresh();
            writeln!(src, "{pad}int64_t tn_raw_{id} = {};", fmt_key(*node)).unwrap();
            writeln!(
                src,
                "{pad}uint32_t tloc_{id} = tape_to_local(tv, args.tape_node_base, tn_raw_{id});"
            )
            .unwrap();
            writeln!(src, "{pad}if (tloc_{id} != CLIF_T_NONE) {{").unwrap();
            let pad2 = indent(depth + 1);
            let emit_filter_cond = |cand: &str| -> String {
                let mut conds = Vec::new();
                if let Some(kf) = kind_filter {
                    conds.push(format!("tape_code_kind(tape_bytes, tv, tape_codes, args.tape_codes_len, {cand}) == {kf}u"));
                }
                if let Some(ff) = field_filter {
                    conds.push(format!("tape_code_field(tape_bytes, tv, tape_codes, args.tape_codes_len, {cand}) == {ff}u"));
                }
                if *named_only {
                    conds.push(format!("(tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, {cand}) & 1u) != 0u"));
                }
                if conds.is_empty() { "true".into() } else { conds.join(" && ") }
            };
            if axis.is_scalar() {
                let (expr, ok_cond, pack_node) = match axis {
                    TapeAxisKind::Parent => (
                        format!("clif_tape_parent(tape_bytes, tv, tape_bytes, tloc_{id})"),
                        Some(format!("tres_{id} != CLIF_T_NONE")),
                        true,
                    ),
                    TapeAxisKind::FirstChild => (
                        if *named_only {
                            format!("tape_first_child_named(tape_bytes, tv, tape_codes, args.tape_codes_len, tloc_{id})")
                        } else {
                            format!("clif_tape_first_child(tape_bytes, tv, tape_bytes, tloc_{id})")
                        },
                        Some(format!("tres_{id} != CLIF_T_NONE")),
                        true,
                    ),
                    TapeAxisKind::NextSibling => (
                        if *named_only {
                            format!("tape_next_sibling_named(tape_bytes, tv, tape_codes, args.tape_codes_len, tloc_{id})")
                        } else {
                            format!("clif_tape_next(tape_bytes, tv, tape_bytes, tloc_{id})")
                        },
                        Some(format!("tres_{id} != CLIF_T_NONE")),
                        true,
                    ),
                    TapeAxisKind::Kind => (
                        format!("tape_code_kind(tape_bytes, tv, tape_codes, args.tape_codes_len, tloc_{id})"),
                        None,
                        false,
                    ),
                    TapeAxisKind::Field => (
                        format!("tape_code_field(tape_bytes, tv, tape_codes, args.tape_codes_len, tloc_{id})"),
                        None,
                        false,
                    ),
                    TapeAxisKind::Size => (
                        format!("clif_tape_size(tape_bytes, tv, tape_bytes, tloc_{id})"),
                        None,
                        false,
                    ),
                    TapeAxisKind::Start => (
                        format!("clif_tape_start(tape_bytes, tv, tape_bytes, tloc_{id})"),
                        None,
                        false,
                    ),
                    TapeAxisKind::End => (
                        format!("clif_tape_end(tape_bytes, tv, tape_bytes, tloc_{id})"),
                        None,
                        false,
                    ),
                    _ => unreachable!(),
                };
                writeln!(src, "{pad2}uint32_t tres_{id} = {expr};").unwrap();
                let mut conds = Vec::new();
                if let Some(ok) = ok_cond {
                    conds.push(ok);
                }
                if pack_node && (kind_filter.is_some() || field_filter.is_some() || *named_only) {
                    conds.push(emit_filter_cond(&format!("tres_{id}")));
                }
                let guard = if conds.is_empty() { "true".into() } else { conds.join(" && ") };
                writeln!(src, "{pad2}if ({guard}) {{").unwrap();
                let pad3 = indent(depth + 2);
                if pack_node {
                    writeln!(
                        src,
                        "{pad3}int64_t tval_{id} = (int64_t)(uint64_t)(args.tape_node_base + tres_{id});"
                    )
                    .unwrap();
                } else {
                    writeln!(src, "{pad3}int64_t tval_{id} = (int64_t)(uint64_t)tres_{id};").unwrap();
                }
                if *bind {
                    writeln!(src, "{pad3}s{out} = tval_{id};").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 2)?;
                } else {
                    writeln!(src, "{pad3}if (s{out} == tval_{id}) {{").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 3)?;
                    writeln!(src, "{pad3}}}").unwrap();
                }
                writeln!(src, "{pad2}}}").unwrap();
            } else {
                // Expanding axis: Children / Descendants / Ancestors.
                match axis {
                    TapeAxisKind::Children => {
                        writeln!(
                            src,
                            "{pad2}uint32_t tend_{id} = clif_tape_end_of(tape_bytes, tv, tape_bytes, tloc_{id});"
                        )
                        .unwrap();
                        writeln!(
                            src,
                            "{pad2}for (uint32_t tc_{id} = tloc_{id} + 1u; tc_{id} < tend_{id}; tc_{id} = clif_tape_end_of(tape_bytes, tv, tape_bytes, tc_{id})) {{"
                        )
                        .unwrap();
                    }
                    TapeAxisKind::Descendants => {
                        writeln!(
                            src,
                            "{pad2}uint32_t tend_{id} = clif_tape_end_of(tape_bytes, tv, tape_bytes, tloc_{id});"
                        )
                        .unwrap();
                        writeln!(src, "{pad2}for (uint32_t tc_{id} = tloc_{id} + 1u; tc_{id} < tend_{id}; tc_{id}++) {{").unwrap();
                    }
                    TapeAxisKind::Ancestors => {
                        writeln!(
                            src,
                            "{pad2}for (uint32_t tc_{id} = clif_tape_parent(tape_bytes, tv, tape_bytes, tloc_{id}); tc_{id} != CLIF_T_NONE; tc_{id} = clif_tape_parent(tape_bytes, tv, tape_bytes, tc_{id})) {{"
                        )
                        .unwrap();
                    }
                    _ => unreachable!(),
                }
                let pad3 = indent(depth + 2);
                let fc = emit_filter_cond(&format!("tc_{id}"));
                if fc != "true" {
                    writeln!(src, "{pad3}if (!({fc})) continue;").unwrap();
                }
                writeln!(
                    src,
                    "{pad3}int64_t tval_{id} = (int64_t)(uint64_t)(args.tape_node_base + tc_{id});"
                )
                .unwrap();
                if *bind {
                    writeln!(src, "{pad3}s{out} = tval_{id};").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 2)?;
                } else {
                    writeln!(src, "{pad3}if (s{out} == tval_{id}) {{").unwrap();
                    emit_op_chain(src, ctx, op_idx + 1, depth + 3)?;
                    writeln!(src, "{pad3}}}").unwrap();
                }
                writeln!(src, "{pad2}}}").unwrap();
            }
            writeln!(src, "{pad}}}").unwrap();
        }
        OpPlan::AstMatch { root, program, captures, max_matches, .. } => {
            let id = ctx.fresh();
            writeln!(src, "{pad}int64_t ar_raw_{id} = {};", fmt_key(*root)).unwrap();
            writeln!(
                src,
                "{pad}uint32_t aroot_{id} = tape_to_local(tv, args.tape_node_base, ar_raw_{id});"
            )
            .unwrap();
            writeln!(src, "{pad}if (aroot_{id} != CLIF_T_NONE) {{").unwrap();
            let pad2 = indent(depth + 1);
            if AstInst::is_linear_program(program) {
                // Fast zero-stack straight-line UKL emission for linear AST patterns!
                writeln!(src, "{pad2}uint32_t acur_{id} = aroot_{id};").unwrap();
                writeln!(src, "{pad2}uint32_t asave_{id}[8];").unwrap();
                writeln!(src, "{pad2}uint32_t acap_{id}[16];").unwrap();
                writeln!(src, "{pad2}for (uint32_t z = 0u; z < 8u; z++) asave_{id}[z] = CLIF_T_NONE;").unwrap();
                writeln!(src, "{pad2}for (uint32_t z = 0u; z < 16u; z++) acap_{id}[z] = CLIF_T_NONE;").unwrap();
                writeln!(src, "{pad2}bool aok_{id} = true;").unwrap();
                for inst in program {
                    match *inst {
                        AstInst::Kind(k) => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id} && tape_code_kind(tape_bytes, tv, tape_codes, args.tape_codes_len, acur_{id}) != {k}u) aok_{id} = false;"
                            )
                            .unwrap();
                        }
                        AstInst::Field(f) => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id} && tape_code_field(tape_bytes, tv, tape_codes, args.tape_codes_len, acur_{id}) != {f}u) aok_{id} = false;"
                            )
                            .unwrap();
                        }
                        AstInst::Flags { mask, want } => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id} && (tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, acur_{id}) & {mask}u) != {want}u) aok_{id} = false;"
                            )
                            .unwrap();
                        }
                        AstInst::MinSize(ms) => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id} && clif_tape_size(tape_bytes, tv, tape_bytes, acur_{id}) < {ms}u) aok_{id} = false;"
                            )
                            .unwrap();
                        }
                        AstInst::FirstChild { .. } => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id}) {{ acur_{id} = clif_tape_first_child(tape_bytes, tv, tape_bytes, acur_{id}); if (acur_{id} == CLIF_T_NONE) aok_{id} = false; }}"
                            )
                            .unwrap();
                        }
                        AstInst::NextSibling { .. } => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id}) {{ acur_{id} = clif_tape_next(tape_bytes, tv, tape_bytes, acur_{id}); if (acur_{id} == CLIF_T_NONE) aok_{id} = false; }}"
                            )
                            .unwrap();
                        }
                        AstInst::Parent => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id}) {{ acur_{id} = clif_tape_parent(tape_bytes, tv, tape_bytes, acur_{id}); if (acur_{id} == CLIF_T_NONE) aok_{id} = false; }}"
                            )
                            .unwrap();
                        }
                        AstInst::SaveCursor(r) => {
                            writeln!(src, "{pad2}if (aok_{id}) asave_{id}[{r}u] = acur_{id};").unwrap();
                        }
                        AstInst::RestoreCursor(r) => {
                            writeln!(
                                src,
                                "{pad2}if (aok_{id}) {{ acur_{id} = asave_{id}[{r}u]; if (acur_{id} == CLIF_T_NONE) aok_{id} = false; }}"
                            )
                            .unwrap();
                        }
                        AstInst::Capture(c) => {
                            writeln!(src, "{pad2}if (aok_{id}) acap_{id}[{c}u] = acur_{id};").unwrap();
                        }
                        AstInst::Emit => {}
                        _ => return None,
                    }
                }
                writeln!(src, "{pad2}if (aok_{id}) {{").unwrap();
                let pad3 = indent(depth + 2);
                for &(cap, slot) in captures {
                    writeln!(
                        src,
                        "{pad3}s{slot} = (acap_{id}[{cap}u] == CLIF_T_NONE) ? -1ll : (int64_t)(uint64_t)(args.tape_node_base + acap_{id}[{cap}u]);"
                    )
                    .unwrap();
                }
                emit_op_chain(src, ctx, op_idx + 1, depth + 2)?;
                writeln!(src, "{pad2}}}").unwrap();
            } else {
                // Full branching AST matcher / transducer VM in UKL with private frame stack!
                let limit = if *max_matches == 0 { u32::MAX } else { *max_matches };
                writeln!(src, "{pad2}AstFrame ast_stk_{id}[{AST_STACK_CAP}];").unwrap();
                writeln!(src, "{pad2}uint32_t ast_sp_{id} = 1u;").unwrap();
                writeln!(src, "{pad2}uint32_t ast_emitted_{id} = 0u;").unwrap();
                writeln!(src, "{pad2}ast_stk_{id}[0].pc = 0u;").unwrap();
                writeln!(src, "{pad2}ast_stk_{id}[0].cur = aroot_{id};").unwrap();
                writeln!(src, "{pad2}for (uint32_t z = 0u; z < 8u; z++) ast_stk_{id}[0].saved[z] = CLIF_T_NONE;").unwrap();
                writeln!(src, "{pad2}for (uint32_t z = 0u; z < 16u; z++) ast_stk_{id}[0].caps[z] = CLIF_T_NONE;").unwrap();
                writeln!(src, "{pad2}while (ast_sp_{id} > 0u && ast_emitted_{id} < {limit}u) {{").unwrap();
                let pad3 = indent(depth + 2);
                writeln!(src, "{pad3}ast_sp_{id}--;").unwrap();
                writeln!(src, "{pad3}AstFrame af_{id} = ast_stk_{id}[ast_sp_{id}];").unwrap();
                writeln!(src, "{pad3}bool af_emit_{id} = false;").unwrap();
                writeln!(src, "{pad3}while (af_{id}.pc < {}u) {{", program.len()).unwrap();
                let pad4 = indent(depth + 3);
                writeln!(src, "{pad4}switch (af_{id}.pc) {{").unwrap();
                for (pc, inst) in program.iter().enumerate() {
                    writeln!(src, "{pad4}case {pc}u: {{").unwrap();
                    let pad5 = indent(depth + 4);
                    match *inst {
                        AstInst::Stop => {
                            writeln!(src, "{pad5}af_{id}.pc = {}u; break;", program.len()).unwrap();
                        }
                        AstInst::Kind(k) => {
                            writeln!(
                                src,
                                "{pad5}if (tape_code_kind(tape_bytes, tv, tape_codes, args.tape_codes_len, af_{id}.cur) != {k}u) {{ af_{id}.pc = {}u; break; }} af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::Field(f) => {
                            writeln!(
                                src,
                                "{pad5}if (tape_code_field(tape_bytes, tv, tape_codes, args.tape_codes_len, af_{id}.cur) != {f}u) {{ af_{id}.pc = {}u; break; }} af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::Flags { mask, want } => {
                            writeln!(
                                src,
                                "{pad5}if ((tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, af_{id}.cur) & {mask}u) != {want}u) {{ af_{id}.pc = {}u; break; }} af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::MinSize(ms) => {
                            writeln!(
                                src,
                                "{pad5}if (clif_tape_size(tape_bytes, tv, tape_bytes, af_{id}.cur) < {ms}u) {{ af_{id}.pc = {}u; break; }} af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::FirstChild { named } => {
                            writeln!(
                                src,
                                "{pad5}uint32_t fc = clif_tape_first_child(tape_bytes, tv, tape_bytes, af_{id}.cur);"
                            )
                            .unwrap();
                            if named {
                                writeln!(
                                    src,
                                    "{pad5}while (fc != CLIF_T_NONE && (tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, fc) & 1u) == 0u) fc = clif_tape_next(tape_bytes, tv, tape_bytes, fc);"
                                )
                                .unwrap();
                            }
                            writeln!(
                                src,
                                "{pad5}if (fc == CLIF_T_NONE) {{ af_{id}.pc = {}u; break; }} af_{id}.cur = fc; af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::NextSibling { named } => {
                            writeln!(
                                src,
                                "{pad5}uint32_t nx = clif_tape_next(tape_bytes, tv, tape_bytes, af_{id}.cur);"
                            )
                            .unwrap();
                            if named {
                                writeln!(
                                    src,
                                    "{pad5}while (nx != CLIF_T_NONE && (tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, nx) & 1u) == 0u) nx = clif_tape_next(tape_bytes, tv, tape_bytes, nx);"
                                )
                                .unwrap();
                            }
                            writeln!(
                                src,
                                "{pad5}if (nx == CLIF_T_NONE) {{ af_{id}.pc = {}u; break; }} af_{id}.cur = nx; af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::Parent => {
                            writeln!(
                                src,
                                "{pad5}uint32_t pr = clif_tape_parent(tape_bytes, tv, tape_bytes, af_{id}.cur); if (pr == CLIF_T_NONE) {{ af_{id}.pc = {}u; break; }} af_{id}.cur = pr; af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::EachChild { named } => {
                            writeln!(
                                src,
                                "{pad5}uint32_t ce = clif_tape_end_of(tape_bytes, tv, tape_bytes, af_{id}.cur);"
                            )
                            .unwrap();
                            writeln!(
                                src,
                                "{pad5}for (uint32_t ch = af_{id}.cur + 1u; ch < ce; ch = clif_tape_end_of(tape_bytes, tv, tape_bytes, ch)) {{"
                            )
                            .unwrap();
                            if named {
                                writeln!(
                                    src,
                                    "{pad5}    if ((tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, ch) & 1u) == 0u) continue;"
                                )
                                .unwrap();
                            }
                            writeln!(
                                src,
                                "{pad5}    if (ast_sp_{id} < {AST_STACK_CAP}u) {{ AstFrame nf = af_{id}; nf.cur = ch; nf.pc = {}u; ast_stk_{id}[ast_sp_{id}++] = nf; }}",
                                pc + 1
                            )
                            .unwrap();
                            writeln!(src, "{pad5}}}").unwrap();
                            writeln!(src, "{pad5}af_{id}.pc = {}u; break;", program.len()).unwrap();
                        }
                        AstInst::Descend { named } => {
                            writeln!(
                                src,
                                "{pad5}uint32_t ce = clif_tape_end_of(tape_bytes, tv, tape_bytes, af_{id}.cur);"
                            )
                            .unwrap();
                            writeln!(src, "{pad5}for (uint32_t ch = af_{id}.cur + 1u; ch < ce; ch++) {{").unwrap();
                            if named {
                                writeln!(
                                    src,
                                    "{pad5}    if ((tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, ch) & 1u) == 0u) continue;"
                                )
                                .unwrap();
                            }
                            writeln!(
                                src,
                                "{pad5}    if (ast_sp_{id} < {AST_STACK_CAP}u) {{ AstFrame nf = af_{id}; nf.cur = ch; nf.pc = {}u; ast_stk_{id}[ast_sp_{id}++] = nf; }}",
                                pc + 1
                            )
                            .unwrap();
                            writeln!(src, "{pad5}}}").unwrap();
                            writeln!(src, "{pad5}af_{id}.pc = {}u; break;", program.len()).unwrap();
                        }
                        AstInst::Following { named } => {
                            writeln!(
                                src,
                                "{pad5}for (uint32_t ch = clif_tape_next(tape_bytes, tv, tape_bytes, af_{id}.cur); ch != CLIF_T_NONE; ch = clif_tape_next(tape_bytes, tv, tape_bytes, ch)) {{"
                            )
                            .unwrap();
                            if named {
                                writeln!(
                                    src,
                                    "{pad5}    if ((tape_code_flags(tape_bytes, tv, tape_codes, args.tape_codes_len, ch) & 1u) == 0u) continue;"
                                )
                                .unwrap();
                            }
                            writeln!(
                                src,
                                "{pad5}    if (ast_sp_{id} < {AST_STACK_CAP}u) {{ AstFrame nf = af_{id}; nf.cur = ch; nf.pc = {}u; ast_stk_{id}[ast_sp_{id}++] = nf; }}",
                                pc + 1
                            )
                            .unwrap();
                            writeln!(src, "{pad5}}}").unwrap();
                            writeln!(src, "{pad5}af_{id}.pc = {}u; break;", program.len()).unwrap();
                        }
                        AstInst::SaveCursor(r) => {
                            writeln!(src, "{pad5}if ({r}u < 8u) af_{id}.saved[{r}u] = af_{id}.cur; af_{id}.pc++; break;").unwrap();
                        }
                        AstInst::RestoreCursor(r) => {
                            writeln!(
                                src,
                                "{pad5}if ({r}u >= 8u || af_{id}.saved[{r}u] == CLIF_T_NONE) {{ af_{id}.pc = {}u; break; }} af_{id}.cur = af_{id}.saved[{r}u]; af_{id}.pc++; break;",
                                program.len()
                            )
                            .unwrap();
                        }
                        AstInst::Capture(c) => {
                            writeln!(src, "{pad5}if ({c}u < 16u) af_{id}.caps[{c}u] = af_{id}.cur; af_{id}.pc++; break;").unwrap();
                        }
                        AstInst::Fork { target, .. } => {
                            writeln!(
                                src,
                                "{pad5}if (ast_sp_{id} < {AST_STACK_CAP}u) {{ AstFrame nf = af_{id}; nf.pc = {target}u; ast_stk_{id}[ast_sp_{id}++] = nf; }} af_{id}.pc++; break;"
                            )
                            .unwrap();
                        }
                        AstInst::Goto(target) => {
                            writeln!(src, "{pad5}af_{id}.pc = {target}u; break;").unwrap();
                        }
                        AstInst::Emit => {
                            writeln!(src, "{pad5}af_emit_{id} = true; af_{id}.pc = {}u; break;", program.len()).unwrap();
                        }
                    }
                    writeln!(src, "{pad4}}}").unwrap();
                }
                writeln!(src, "{pad4}default: af_{id}.pc = {}u; break;", program.len()).unwrap();
                writeln!(src, "{pad4}}}").unwrap();
                writeln!(src, "{pad3}}}").unwrap();
                writeln!(src, "{pad3}if (af_emit_{id}) {{").unwrap();
                let pad4b = indent(depth + 3);
                writeln!(src, "{pad4b}ast_emitted_{id}++;").unwrap();
                for &(cap, slot) in captures {
                    writeln!(
                        src,
                        "{pad4b}s{slot} = (af_{id}.caps[{cap}u] == CLIF_T_NONE) ? -1ll : (int64_t)(uint64_t)(args.tape_node_base + af_{id}.caps[{cap}u]);"
                    )
                    .unwrap();
                }
                emit_op_chain(src, ctx, op_idx + 1, depth + 3)?;
                writeln!(src, "{pad3}}}").unwrap();
                writeln!(src, "{pad2}}}").unwrap();
            }
            writeln!(src, "{pad}}}").unwrap();
        }
        _ => return None,
    }
    Some(())
}

/// Portable UKL C helpers for probing a shared-block `LocalOrderBlock` (`LocalOrderHeader` + `ids` + `hashes` +
/// `fences`) zero-copy on Metal, CUDA, OpenCL C 1.2, WGSL, and `ukl_vec` CPU SIMD.
const LOCAL_ORDER_UKL_HELPERS: &str = r#"
UKL_INLINE uint64_t lo_mix(uint64_t h, int64_t v)
{
    uint64_t vu = (uint64_t)v;
    uint32_t x = (uint32_t)h ^ (uint32_t)vu;
    uint32_t y = (uint32_t)(h >> 32u) ^ (uint32_t)(vu >> 32u);
    uint32_t yrot = (y << 16u) | (y >> 16u);
    uint32_t xrot = (x << 16u) | (x >> 16u);
    uint32_t a = (x ^ yrot) * 0x9E3779B1u;
    uint32_t b = (y ^ xrot) * 0x85EBCA77u;
    a ^= a >> 15u;
    b ^= b >> 13u;
    return ((uint64_t)(b ^ (a >> 16u)) << 32u) | (uint64_t)(a ^ (b >> 16u));
}

UKL_INLINE int32_t lo_cmp_row(
    UKL_GLOBAL const uint8_t* rel_blk, uint32_t rel_off,
    uint32_t row_id,
    UKL_PRIVATE const uint32_t* kcols, UKL_PRIVATE const int64_t* kvals, uint32_t nk)
{
    for (uint32_t j = 0u; j < nk; j++) {
        int64_t got = (int64_t)clif_rel_get(rel_blk, rel_off, row_id, kcols[j], (uint64_t)rel_off);
        if (got < kvals[j]) return -1;
        if (got > kvals[j]) return 1;
    }
    return 0;
}

UKL_INLINE void lo_probe_range(
    UKL_GLOBAL const uint8_t* rel_blk, uint32_t rel_off,
    UKL_GLOBAL const uint8_t* ord_blk, uint32_t hdr,
    UKL_PRIVATE const uint32_t* kcols, UKL_PRIVATE const int64_t* kvals, uint32_t nk,
    UKL_PRIVATE uint32_t* out_lo, UKL_PRIVATE uint32_t* out_hi)
{
    uint32_t len = ukl_ld_u32(ord_blk, hdr + 0u);
    if (len == 0u || nk == 0u) { *out_lo = 0u; *out_hi = 0u; return; }
    uint32_t fences_len = ukl_ld_u32(ord_blk, hdr + 4u);
    uint32_t hashed = ukl_ld_u32(ord_blk, hdr + 12u);
    uint32_t ids_off = ukl_ld_u32(ord_blk, hdr + 16u);
    uint32_t lo = 0u;
    uint32_t hi = len;
    if (hashed > 0u) {
        uint32_t hashes_off = ukl_ld_u32(ord_blk, hdr + 20u);
        uint64_t h = 0x243F6A8885A308D3ull;
        for (uint32_t j = 0u; j < hashed; j++) h = lo_mix(h, kvals[j]);
        uint32_t h32 = (uint32_t)(h ^ (h >> 32u));
        uint32_t a = 0u, b = len;
        while (a < b) {
            uint32_t mid = a + ((b - a) >> 1u);
            if (ukl_ld_u32(ord_blk, hashes_off + 4u * mid) < h32) a = mid + 1u; else b = mid;
        }
        lo = a;
        b = len;
        while (a < b) {
            uint32_t mid = a + ((b - a) >> 1u);
            if (ukl_ld_u32(ord_blk, hashes_off + 4u * mid) <= h32) a = mid + 1u; else b = mid;
        }
        hi = a;
    } else if (fences_len > 0u) {
        uint32_t fences_off = ukl_ld_u32(ord_blk, hdr + 24u);
        int64_t k0 = kvals[0];
        uint32_t fl = 0u, fr = fences_len;
        while (fl < fr) {
            uint32_t mid = fl + ((fr - fl) >> 1u);
            if ((int64_t)ukl_ld_u64(ord_blk, fences_off + 8u * mid) < k0) fl = mid + 1u; else fr = mid;
        }
        lo = fl > 0u ? (fl - 1u) * 64u : 0u;
        uint32_t fh = fl;
        fr = fences_len;
        while (fh < fr) {
            uint32_t mid = fh + ((fr - fh) >> 1u);
            if ((int64_t)ukl_ld_u64(ord_blk, fences_off + 8u * mid) <= k0) fh = mid + 1u; else fr = mid;
        }
        uint32_t fhi = fh * 64u;
        hi = fhi < len ? fhi : len;
    }
    uint32_t a = lo, b = hi;
    while (a < b) {
        uint32_t mid = a + ((b - a) >> 1u);
        uint32_t rid = ukl_ld_u32(ord_blk, ids_off + 4u * mid);
        if (lo_cmp_row(rel_blk, rel_off, rid, kcols, kvals, nk) < 0) a = mid + 1u; else b = mid;
    }
    *out_lo = a;
    b = hi;
    while (a < b) {
        uint32_t mid = a + ((b - a) >> 1u);
        uint32_t rid = ukl_ld_u32(ord_blk, ids_off + 4u * mid);
        if (lo_cmp_row(rel_blk, rel_off, rid, kcols, kvals, nk) <= 0) a = mid + 1u; else b = mid;
    }
    *out_hi = a;
}
"#;

/// Portable UKL C helpers for `TapeCode` lookup (`kind: u16, field: u16, flags: u8`, 8 bytes/entry) and branching
/// `AstMatch` stack frames over `<ukl/reads/tape.h>`.
const TAPE_UKL_HELPERS: &str = r#"
UKL_INLINE uint32_t tape_to_local(CLIF_VIEW_SPACE const uint32_t* v, uint32_t node_base, int64_t global)
{
    if (global < 0ll || (uint64_t)global > 0xFFFFFFFFull) return CLIF_T_NONE;
    uint32_t g = (uint32_t)global;
    if (g < node_base) return CLIF_T_NONE;
    uint32_t local = g - node_base;
    return local < clif_view(v, CLIF_T_NODES) ? local : CLIF_T_NONE;
}

UKL_INLINE uint32_t tape_code_kind(
    UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v,
    UKL_GLOBAL const uint8_t* codes, uint32_t codes_len, uint32_t node)
{
    uint32_t c = clif_tape_number(t, v, t, node);
    return c < codes_len ? (uint32_t)ukl_ld_u16(codes, 8u * c) : 0xFFFFu;
}

UKL_INLINE uint32_t tape_code_field(
    UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v,
    UKL_GLOBAL const uint8_t* codes, uint32_t codes_len, uint32_t node)
{
    uint32_t c = clif_tape_number(t, v, t, node);
    return c < codes_len ? (uint32_t)ukl_ld_u16(codes, 8u * c + 2u) : 0u;
}

UKL_INLINE uint32_t tape_code_flags(
    UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v,
    UKL_GLOBAL const uint8_t* codes, uint32_t codes_len, uint32_t node)
{
    uint32_t c = clif_tape_number(t, v, t, node);
    return c < codes_len ? (uint32_t)ukl_ld_u8(codes, 8u * c + 4u) : 0u;
}

UKL_INLINE uint32_t tape_first_child_named(
    UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v,
    UKL_GLOBAL const uint8_t* codes, uint32_t codes_len, uint32_t node)
{
    uint32_t end = clif_tape_end_of(t, v, t, node);
    uint32_t c = clif_tape_first_child(t, v, t, node);
    while (c != CLIF_T_NONE) {
        if ((tape_code_flags(t, v, codes, codes_len, c) & 1u) != 0u) return c;
        c = clif_tape_next_in(t, v, t, c, end);
    }
    return CLIF_T_NONE;
}

UKL_INLINE uint32_t tape_next_sibling_named(
    UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v,
    UKL_GLOBAL const uint8_t* codes, uint32_t codes_len, uint32_t node)
{
    uint32_t p = clif_tape_parent(t, v, t, node);
    if (p == CLIF_T_NONE) return CLIF_T_NONE;
    uint32_t end = clif_tape_end_of(t, v, t, p);
    uint32_t s = clif_tape_next_in(t, v, t, node, end);
    while (s != CLIF_T_NONE) {
        if ((tape_code_flags(t, v, codes, codes_len, s) & 1u) != 0u) return s;
        s = clif_tape_next_in(t, v, t, s, end);
    }
    return CLIF_T_NONE;
}

typedef struct AstFrame {
    uint32_t pc;
    uint32_t cur;
    uint32_t saved[8];
    uint32_t caps[16];
} AstFrame;
"#;

/// Compiles a lowered `UklConeProgram` directly through **`rerail_ukl_vec` SSA** (and WebGPU WGSL when supported),
/// verifying multi-target compilation (`CPU SIMD` via Cranelift SSA + `WebGPU WGSL`) from one IR!
#[cfg(feature = "device")]
pub fn compile_ukl_cone_ssa(prog: &UklConeProgram) -> anyhow::Result<UklSsaArtifact> {
    let path = format!("/<cone>/{}", prog.name);
    let p = rerail_ukl_vec::preprocess().file(&path, prog.source.as_str());
    let program = rerail_ukl_vec::program(&p, &path)
        .map_err(|e| anyhow::anyhow!("ukl_vec lower {}: {e}", prog.name))?;
    let k_idx = program
        .funcs
        .iter()
        .position(|f| f.kernel && f.name == prog.kernel_name)
        .ok_or_else(|| anyhow::anyhow!("kernel {} not found in ukl_vec program", prog.kernel_name))?;
    let vk = rerail_ukl_vec::vector::vectorize(&program, k_idx as u32)
        .map_err(|e| anyhow::anyhow!("ukl_vec vectorize {}: {e}", prog.kernel_name))?;
    let names = |id: u32| {
        if id == u32::MAX {
            prog.kernel_name.clone()
        } else {
            program.funcs[id as usize].name.clone()
        }
    };
    let ssa = rerail_ukl_vec::ssa::build(&vk.tape, program.data(), &names, &|id| {
        program.funcs[id as usize].called
    })
    .map_err(|e| anyhow::anyhow!("ukl_vec ssa {}: {e}", prog.kernel_name))?;
    for f in &ssa.funcs {
        rerail_ukl_vec::ssa::verify(f)
            .map_err(|e| anyhow::anyhow!("ukl_vec ssa verify {}: {e}", f.name))?;
    }
    let ssa_blocks: usize = ssa.funcs.iter().map(|f| f.blocks.len()).sum();
    let ssa_insts: usize = ssa.funcs.iter().map(|f| f.insts.len()).sum();
    let wp = rerail_ukl_vec::wgsl::preprocess(32).file(&path, prog.source.as_str());
    let wgsl_bytes = rerail_ukl_vec::wgsl::kernels(&wp, &path, rerail_ukl_vec::wgsl::Options::default())
        .map(|ks| ks.iter().map(|k| k.wgsl.len()).sum())
        .unwrap_or(0);
    Ok(UklSsaArtifact {
        kernel_name: prog.kernel_name.clone(),
        funcs: ssa.funcs.len(),
        ssa_blocks,
        ssa_insts,
        wgsl_bytes,
    })
}

/// Cache hit/build telemetry for [`UklConeCache`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UklConeCacheStats {
    pub program_hits: u64,
    pub order_hits: u64,
    pub order_builds: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct OrderCacheKey {
    facts_ptr: usize,
    rel_at: usize,
    rows: u32,
    key_cols: Vec<usize>,
    range_col: Option<usize>,
}

/// Samples live host CPU contention (`1m_loadavg / cores`, clamped to `[1.0, 16.0]`) without adding a `libc`
/// dependency; returns `1.0` on non-Unix platforms.
#[cfg(unix)]
fn sample_machine_load() -> f64 {
    unsafe extern "C" {
        fn getloadavg(loadavg: *mut f64, nelem: core::ffi::c_int) -> core::ffi::c_int;
    }
    let mut avg = [0.0f64; 1];
    // SAFETY: `getloadavg` writes at most 1 `f64` into `avg`.
    let got = unsafe { getloadavg(avg.as_mut_ptr(), 1) };
    if got < 1 || !avg[0].is_finite() {
        return 1.0;
    }
    let cores = std::thread::available_parallelism().map_or(1.0, |n| n.get() as f64);
    (avg[0] / cores).clamp(1.0, 16.0)
}

#[cfg(not(unix))]
fn sample_machine_load() -> f64 {
    1.0
}

/// Live EWMA calibration tracker for `rerail_exec::pipeline::PlacementModel` (Step 4): records observed CPU and GPU
/// nanoseconds-per-work-unit and samples live host load (`loadavg / cores`, refreshed every 250 ms) so
/// `RERAIL_CONE_HYBRID=auto` solves the live equilibrium CPU+GPU split ratio automatically.
#[derive(Debug)]
pub struct PlacementTracker {
    cpu_ns_x1000: AtomicU64,
    gpu_ns_x1000: AtomicU64,
    gpu_dispatch_us_x1000: AtomicU64,
    host_cpu_dispatch_us_x1000: AtomicU64,
    seeded_version: AtomicU64,
    cpu_samples: AtomicU64,
    gpu_samples: AtomicU64,
    load_x1000: AtomicU64,
    load_at_ms: AtomicU64,
    epoch: std::time::Instant,
}

impl Default for PlacementTracker {
    fn default() -> Self {
        let d = rerail_exec::pipeline::PlacementModel::default();
        Self {
            cpu_ns_x1000: AtomicU64::new((d.cpu_ns_per_unit * 1000.0) as u64),
            gpu_ns_x1000: AtomicU64::new((d.gpu_ns_per_unit * 1000.0) as u64),
            gpu_dispatch_us_x1000: AtomicU64::new((d.gpu_dispatch_us * 1000.0) as u64),
            host_cpu_dispatch_us_x1000: AtomicU64::new((d.host_cpu_dispatch_us * 1000.0) as u64),
            seeded_version: AtomicU64::new(0),
            cpu_samples: AtomicU64::new(0),
            gpu_samples: AtomicU64::new(0),
            load_x1000: AtomicU64::new((sample_machine_load() * 1000.0).round() as u64),
            load_at_ms: AtomicU64::new(0),
            epoch: std::time::Instant::now(),
        }
    }
}

impl PlacementTracker {
    /// Seeds prior dispatch latencies and per-unit rates from a learned [`rerail_exec::pipeline::PlacementModel`]
    /// (e.g. `PlacementModel::from_predictions` fed by `rerail_accel::cost_model::predict_batch`).
    /// Deduplicated by non-zero `version`; existing live EWMA observations are preserved once recorded.
    pub fn seed_from_model(&self, model: rerail_exec::pipeline::PlacementModel, version: u64) -> bool {
        if version == 0 || self.seeded_version.swap(version, Ordering::Relaxed) == version {
            return false;
        }
        let disp = (model.gpu_dispatch_us.clamp(8.0, 2000.0) * 1000.0).round() as u64;
        let host = (model.host_cpu_dispatch_us.clamp(1.0, 2000.0) * 1000.0).round() as u64;
        self.gpu_dispatch_us_x1000.store(disp, Ordering::Relaxed);
        self.host_cpu_dispatch_us_x1000.store(host, Ordering::Relaxed);
        if self.cpu_samples.load(Ordering::Relaxed) == 0 {
            let c = (model.cpu_ns_per_unit.clamp(0.05, 500.0) * 1000.0).round() as u64;
            self.cpu_ns_x1000.store(c.max(50), Ordering::Relaxed);
        }
        if self.gpu_samples.load(Ordering::Relaxed) == 0 {
            let g = (model.gpu_ns_per_unit.clamp(0.01, 200.0) * 1000.0).round() as u64;
            self.gpu_ns_x1000.store(g.max(10), Ordering::Relaxed);
        }
        true
    }

    /// Last `CostModel` version seeded into this tracker (`0` if unseeded).
    pub fn seeded_version(&self) -> u64 {
        self.seeded_version.load(Ordering::Relaxed)
    }

    /// Updates the EWMA CPU nanoseconds per work unit (`alpha = 0.25`, clamped to `[0.05, 500.0]`).
    pub fn record_cpu(&self, work_units: u64, elapsed_ns: u64) {
        if work_units < 512 || elapsed_ns == 0 {
            return;
        }
        let obs = (((elapsed_ns as f64) / (work_units as f64)).clamp(0.05, 500.0) * 1000.0) as u64;
        let prev = self.cpu_ns_x1000.load(Ordering::Relaxed);
        let next = if self.cpu_samples.fetch_add(1, Ordering::Relaxed) == 0 {
            obs
        } else {
            (prev * 3 + obs) / 4
        };
        self.cpu_ns_x1000.store(next.max(50), Ordering::Relaxed);
    }

    /// Updates the EWMA GPU nanoseconds per work unit (subtracting fixed dispatch floor, `alpha = 0.25`).
    pub fn record_gpu(&self, work_units: u64, elapsed_ns: u64) {
        if work_units < 512 || elapsed_ns == 0 {
            return;
        }
        let dispatch_ns = self.gpu_dispatch_us_x1000.load(Ordering::Relaxed);
        let work_ns = elapsed_ns.saturating_sub(dispatch_ns).max(1_000);
        let obs = (((work_ns as f64) / (work_units as f64)).clamp(0.01, 200.0) * 1000.0) as u64;
        let prev = self.gpu_ns_x1000.load(Ordering::Relaxed);
        let next = if self.gpu_samples.fetch_add(1, Ordering::Relaxed) == 0 {
            obs
        } else {
            (prev * 3 + obs) / 4
        };
        self.gpu_ns_x1000.store(next.max(10), Ordering::Relaxed);
    }

    /// Returns cached live machine load (`loadavg / cores`, >= 1.0), refreshing at most once every 250 ms.
    fn cached_machine_load(&self) -> f64 {
        let now_ms = self.epoch.elapsed().as_millis() as u64;
        let last_ms = self.load_at_ms.load(Ordering::Relaxed);
        if now_ms.saturating_sub(last_ms) >= 250
            && self
                .load_at_ms
                .compare_exchange(last_ms, now_ms, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            let load = sample_machine_load();
            self.load_x1000.store((load * 1000.0).round() as u64, Ordering::Relaxed);
            return load;
        }
        ((self.load_x1000.load(Ordering::Relaxed) as f64) / 1000.0).max(1.0)
    }

    /// Returns a calibrated `PlacementModel` snapshot for `wave_batch_size`.
    pub fn snapshot(&self, wave_batch_size: u32) -> rerail_exec::pipeline::PlacementModel {
        let mut m = rerail_exec::pipeline::PlacementModel::default();
        m.gpu_dispatch_us = (self.gpu_dispatch_us_x1000.load(Ordering::Relaxed) as f64) / 1000.0;
        m.host_cpu_dispatch_us = (self.host_cpu_dispatch_us_x1000.load(Ordering::Relaxed) as f64) / 1000.0;
        m.cpu_ns_per_unit = (self.cpu_ns_x1000.load(Ordering::Relaxed) as f64) / 1000.0;
        m.gpu_ns_per_unit = (self.gpu_ns_x1000.load(Ordering::Relaxed) as f64) / 1000.0;
        m.machine_load = self.cached_machine_load();
        m.wave_batch_size = wave_batch_size.max(1);
        m
    }

    pub fn samples(&self) -> (u64, u64) {
        (self.cpu_samples.load(Ordering::Relaxed), self.gpu_samples.load(Ordering::Relaxed))
    }
}

/// Thread-safe persistent cache for lowered general [`UklConeProgram`]s (keyed by `(cone_digest, root_pi)`) and
/// shared-block [`LocalOrderBlock`]s (keyed by ABA-safe `(Weak<Facts>, rel_at, rows, key_cols, range_col)`),
/// plus live [`PlacementTracker`] EWMA timing feedback for auto-tuned Hybrid CPU+GPU splits.
#[derive(Default)]
pub struct UklConeCache {
    programs: RwLock<HashMap<(u64, usize), Option<Arc<UklConeProgram>>>>,
    compiled_kernels: RwLock<std::collections::HashSet<(u64, usize)>>,
    orders: RwLock<HashMap<OrderCacheKey, (Weak<Facts>, LocalOrderBlock)>>,
    pub(crate) view_hash: std::sync::Mutex<Vec<crate::runner::SharedViewHashSlot>>,
    program_hits: AtomicU64,
    order_hits: AtomicU64,
    order_builds: AtomicU64,
    placement: PlacementTracker,
}

impl UklConeCache {
    /// Creates an isolated empty cache (useful for tests and per-executor isolation).
    pub fn new() -> Self {
        Self::default()
    }

    /// Process-wide shared cache (matching `CraneliftJit::shared()`).
    pub fn shared() -> Arc<Self> {
        static SHARED: OnceLock<Arc<UklConeCache>> = OnceLock::new();
        Arc::clone(SHARED.get_or_init(|| Arc::new(UklConeCache::new())))
    }

    /// Returns whether the UKL GPU kernel for `(plan_digest, root_pi)` has already been compiled on the device
    /// (warm cache hit, ~0 ms compile latency vs ~15 ms cold `MTLCompilerService` compile).
    #[inline]
    pub fn is_kernel_compiled(&self, plan_digest: u64, root_pi: usize) -> bool {
        self.compiled_kernels
            .read()
            .is_ok_and(|g| g.contains(&(plan_digest, root_pi)))
    }

    /// Marks `(plan_digest, root_pi)` as compiled on the device so future chunks/strata reuse it at the warm threshold.
    #[inline]
    pub fn mark_kernel_compiled(&self, plan_digest: u64, root_pi: usize) {
        if let Ok(mut g) = self.compiled_kernels.write() {
            if g.len() > 2048 {
                g.clear();
            }
            g.insert((plan_digest, root_pi));
        }
    }

    /// Lowers `(plan, root_pi)` once per `(plan.digest, root_pi)` and reuses the `Arc<UklConeProgram>` on cache hits.
    pub fn lower_cached(&self, plan: &ConePlan, root_pi: usize) -> Option<Arc<UklConeProgram>> {
        let key = (plan.digest, root_pi);
        if let Ok(guard) = self.programs.read()
            && let Some(entry) = guard.get(&key)
        {
            self.program_hits.fetch_add(1, Ordering::Relaxed);
            return entry.clone();
        }
        let lowered = lower_cone_to_ukl(plan, root_pi).map(Arc::new);
        if let Ok(mut guard) = self.programs.write() {
            if guard.len() > 2048 {
                guard.clear();
            }
            guard.insert(key, lowered.clone());
        }
        lowered
    }

    /// Returns an existing shared-block [`LocalOrderBlock`] for `(ib, key_cols, range_col)` if its `Arc<Facts>` is
    /// still live and identical (ABA-safe via `Weak::upgrade` + `Arc::ptr_eq`), otherwise builds and caches it once.
    pub fn get_or_build_order(
        &self,
        rel: &HeldRel,
        ib: &InBlock,
        key_cols: &[usize],
        range_col: Option<usize>,
    ) -> anyhow::Result<LocalOrderBlock> {
        let mut need_cols = key_cols.to_vec();
        if let Some(rc) = range_col
            && !need_cols.contains(&rc)
        {
            need_cols.push(rc);
        }
        if rel.n == 0 {
            return Ok(LocalOrderBlock::empty(&need_cols));
        }
        let key = OrderCacheKey {
            facts_ptr: Arc::as_ptr(&ib.facts) as usize,
            rel_at: ib.at,
            rows: ib.rows,
            key_cols: key_cols.to_vec(),
            range_col,
        };
        if let Ok(guard) = self.orders.read()
            && let Some((weak, ob)) = guard.get(&key)
            && weak.upgrade().is_some_and(|f| Arc::ptr_eq(&f, &ib.facts))
        {
            self.order_hits.fetch_add(1, Ordering::Relaxed);
            return Ok(ob.clone());
        }
        // Share the exact same `LocalOrder` / `LocalOrderBlock` with CPU `runner`/`aot` via `rel.shared_orders`!
        let (ob, built_new) = if let Some((ord, built)) = rel.get_or_build_order_exact(key_cols, range_col) {
            let ob = ord
                .order_block()
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("missing LocalOrderBlock"))?;
            (ob, built)
        } else {
            let mut cols = need_cols;
            for c in 0..rel.k {
                if !cols.contains(&c) {
                    cols.push(c);
                }
            }
            let mut ord = LocalOrder::key_led_with_keys(cols, key_cols.len());
            ord.sync(&rel.rows, rel.k, rel.n as u32);
            let ob = ord
                .order_block()
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("missing LocalOrderBlock"))?;
            (ob, true)
        };
        if built_new {
            self.order_builds.fetch_add(1, Ordering::Relaxed);
        } else {
            self.order_hits.fetch_add(1, Ordering::Relaxed);
        }
        if let Ok(mut guard) = self.orders.write() {
            // Opportunistically evict entries whose `Facts` block has already been dropped.
            if guard.len() > 1024 {
                guard.retain(|_, (w, _)| w.strong_count() > 0);
            }
            guard.insert(key, (Arc::downgrade(&ib.facts), ob.clone()));
        }
        Ok(ob)
    }

    /// Snapshot of cache hits and builds.
    pub fn stats(&self) -> UklConeCacheStats {
        UklConeCacheStats {
            program_hits: self.program_hits.load(Ordering::Relaxed),
            order_hits: self.order_hits.load(Ordering::Relaxed),
            order_builds: self.order_builds.load(Ordering::Relaxed),
        }
    }

    /// Access the live EWMA [`PlacementTracker`] for auto-tuned `PlacementModel` equilibrium splits.
    pub fn placement_tracker(&self) -> &PlacementTracker {
        &self.placement
    }

    /// Snapshot of the live calibrated `PlacementModel` for `wave_batch_size`.
    pub fn placement_model(&self, wave_batch_size: u32) -> rerail_exec::pipeline::PlacementModel {
        self.placement.snapshot(wave_batch_size)
    }

    /// Seeds the [`PlacementTracker`] from learned `CostModel` predictions (`PlacementModel::from_predictions`).
    pub fn seed_placement_model(&self, model: rerail_exec::pipeline::PlacementModel, version: u64) -> bool {
        self.placement.seed_from_model(model, version)
    }

    /// Clears all cached programs and orders (and resets counters).
    pub fn clear(&self) {
        if let Ok(mut g) = self.programs.write() {
            g.clear();
        }
        if let Ok(mut g) = self.orders.write() {
            g.clear();
        }
        self.program_hits.store(0, Ordering::Relaxed);
        self.order_hits.store(0, Ordering::Relaxed);
        self.order_builds.store(0, Ordering::Relaxed);
    }
}

/// Pre-resolved shared blocks (`Facts` `InBlock`, shared-block `LocalOrderBlock`, and optional `TapeHandle` snapshot)
/// for launching a general `UklConeProgram` on GPU (Metal/CUDA/OpenCL) or CPU SIMD (`RERAIL_GPU=cpu` via `ukl_vec`),
/// completely immutable and thread-safe for simultaneous Hybrid CPU+GPU execution!
pub struct PreparedUklCone {
    pub prog: Arc<UklConeProgram>,
    pub scan_block: InBlock,
    pub scan_rows: u32,
    /// Default scan window (`0..scan_rows` for `Input`/`HeadFull`, `delta.0..delta.1` for `HeadDelta`).
    pub default_window: ScanWindow,
    pub probe_blocks: Vec<(InBlock, LocalOrderBlock)>,
    pub tape: Option<TapeHandle>,
}

// SAFETY: Every `InBlock`, `LocalOrderBlock`, and `TapeHandle` held here is frozen and read-only for the duration
// of concurrent CPU+GPU reads.
unsafe impl Send for PreparedUklCone {}
unsafe impl Sync for PreparedUklCone {}

/// Resolves shared `InBlock`s and builds/reuses shared-block `LocalOrderBlock`s for a general `UklConeProgram`.
/// Returns `Ok(None)` if any input is a `HeldView`, multi-block without link, or `lower_cone_to_ukl` declines.
pub fn prepare_ukl_cone(
    plan: &ConePlan,
    root_pi: usize,
    inputs: &[Arc<HeldRel>],
    locals: Option<&mut LocalRels>,
    input_orders: &mut [Vec<LocalOrder>],
    tape_lookup: impl Fn(usize) -> Option<TapeHandle>,
) -> anyhow::Result<Option<PreparedUklCone>> {
    prepare_ukl_cone_cached(plan, root_pi, inputs, locals, input_orders, None, tape_lookup)
}

/// Like [`prepare_ukl_cone`], reusing cached lowered [`UklConeProgram`]s and shared-block [`LocalOrderBlock`]s from
/// `cache` whenever available (zero codegen + zero order sorting on warm runs).
pub fn prepare_ukl_cone_cached(
    plan: &ConePlan,
    root_pi: usize,
    inputs: &[Arc<HeldRel>],
    locals: Option<&mut LocalRels>,
    input_orders: &mut [Vec<LocalOrder>],
    cache: Option<&UklConeCache>,
    tape_lookup: impl Fn(usize) -> Option<TapeHandle>,
) -> anyhow::Result<Option<PreparedUklCone>> {
    let Some(prog) = (match cache {
        Some(c) => c.lower_cached(plan, root_pi),
        None => lower_cone_to_ukl(plan, root_pi).map(Arc::new),
    }) else {
        return Ok(None);
    };
    let (scan_block, scan_rows, default_window) = match prog.scan_src {
        ScanSrc::Input(idx) => {
            let rel = &inputs[idx];
            if rel.view.is_some() || rel.k == 0 || rel.ndead > 0 {
                return Ok(None);
            }
            let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) else {
                return Ok(None);
            };
            (ib, rel.n as u32, ScanWindow { lo: 0, hi: rel.n as u32 })
        }
        ScanSrc::HeadFull(h) => {
            let Some(loc) = locals.as_deref().and_then(|l| l.get(h)) else {
                return Ok(None);
            };
            if loc.k == 0 || loc.ndead > 0 {
                return Ok(None);
            }
            let Some(ib) = loc.rows.in_one_block_unlinked().filter(|b| b.rows == loc.n) else {
                return Ok(None);
            };
            (ib, loc.n, ScanWindow { lo: 0, hi: loc.n })
        }
        ScanSrc::HeadDelta(h) => {
            let Some(loc) = locals.as_deref().and_then(|l| l.get(h)) else {
                return Ok(None);
            };
            if loc.k == 0 || loc.ndead > 0 {
                return Ok(None);
            }
            let Some(ib) = loc.rows.in_one_block_unlinked().filter(|b| b.rows == loc.n) else {
                return Ok(None);
            };
            (ib, loc.n, ScanWindow { lo: loc.delta.0, hi: loc.delta.1 })
        }
        ScanSrc::Streamed => return Ok(None),
    };

    let mut locals_mut = locals;
    let mut probe_blocks: Vec<(InBlock, LocalOrderBlock)> = Vec::with_capacity(prog.probes.len());
    for pb in &prog.probes {
        let mut need_cols = pb.key_cols.clone();
        if let Some(rc) = pb.range_col
            && !need_cols.contains(&rc)
        {
            need_cols.push(rc);
        }
        match pb.src {
            ProbeSrc::Input(idx) => {
                let rel = &inputs[idx];
                if rel.view.is_some() || rel.k == 0 || rel.ndead > 0 {
                    return Ok(None);
                }
                let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) else {
                    return Ok(None);
                };
                // Build or reuse a shared-block `LocalOrderBlock` over `rel.rows` (zero-copy for both CPU and GPU!).
                let ob = if let Some(c) = cache {
                    c.get_or_build_order(rel, &ib, &pb.key_cols, pb.range_col)?
                } else {
                    let ords = &mut input_orders[idx];
                    let oi = if let Some(pos) = ords
                        .iter()
                        .position(|o| o.hashed == 0 && o.cols.starts_with(&pb.key_cols))
                    {
                        pos
                    } else {
                        let mut cols = need_cols.clone();
                        for c in 0..rel.k {
                            if !cols.contains(&c) {
                                cols.push(c);
                            }
                        }
                        ords.push(LocalOrder::key_led_with_keys(cols, pb.key_cols.len()));
                        ords.len() - 1
                    };
                    ords[oi].sync(&rel.rows, rel.k, rel.n as u32);
                    if rel.n == 0 {
                        LocalOrderBlock::empty(&need_cols)
                    } else {
                        ords[oi]
                            .order_block()
                            .cloned()
                            .ok_or_else(|| anyhow::anyhow!("missing LocalOrderBlock"))?
                    }
                };
                probe_blocks.push((ib, ob));
            }
            ProbeSrc::HeadFull(h) => {
                let Some(loc) = locals_mut.as_deref_mut().and_then(|l| l.get_mut(h)) else {
                    return Ok(None);
                };
                if loc.k == 0 || loc.ndead > 0 || loc.n == 0 {
                    return Ok(None);
                }
                let Some(ib) = loc.rows.in_one_block_unlinked().filter(|b| b.rows == loc.n) else {
                    return Ok(None);
                };
                let oi = loc.ensure_order(&need_cols, false);
                let ob = loc.orders[oi]
                    .order_block()
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("missing LocalOrderBlock for HeadFull({h})"))?;
                probe_blocks.push((ib, ob));
            }
            ProbeSrc::HeadDelta(_) => return Ok(None),
        }
    }

    let tape = if let Some(ti) = prog.tape_idx {
        let Some(th) = tape_lookup(ti) else {
            return Ok(None);
        };
        if th.bytes_ptr.is_null() || th.view.is_null() || th.codes_ptr.is_null() {
            return Ok(None);
        }
        Some(th)
    } else {
        None
    };

    Ok(Some(PreparedUklCone { prog, scan_block, scan_rows, default_window, probe_blocks, tape }))
}

/// Output of one `run_prepared_ukl_cone` dispatch.
pub struct UklConeOut {
    pub part: FactsPart,
    pub rows: u32,
    pub launches: u32,
    pub seconds: f64,
}

#[cfg(feature = "device")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ConeUklArgs {
    scan_lo: u32,
    scan_hi: u32,
    out_cap: u32,
    scan_rel_off: u32,
    p0_rel_off: u32,
    p0_ord_hdr: u32,
    p1_rel_off: u32,
    p1_ord_hdr: u32,
    p2_rel_off: u32,
    p2_ord_hdr: u32,
    p3_rel_off: u32,
    p3_ord_hdr: u32,
    tape_node_base: u32,
    tape_codes_len: u32,
    tape_doc_lo: u32,
    tape_doc_hi: u32,
}

#[cfg(feature = "device")]
rerail_gpu::pod_struct!(ConeUklArgs {
    scan_lo,
    scan_hi,
    out_cap,
    scan_rel_off,
    p0_rel_off,
    p0_ord_hdr,
    p1_rel_off,
    p1_ord_hdr,
    p2_rel_off,
    p2_ord_hdr,
    p3_rel_off,
    p3_ord_hdr,
    tape_node_base,
    tape_codes_len,
    tape_doc_lo,
    tape_doc_hi
});

/// Executes a `PreparedUklCone` on the active compute device (Metal GPU / CUDA / OpenCL / `RERAIL_GPU=cpu` via
/// `ukl_vec` SSA) over `window`, reading shared `Facts` blocks and shared `LocalOrderBlock`s zero-copy via
/// `Block::device_buffer` and writing output rows into a `FactsPart`.
#[cfg(feature = "device")]
pub fn run_prepared_ukl_cone(
    prep: &PreparedUklCone,
    window: ScanWindow,
) -> anyhow::Result<UklConeOut> {
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, program, read};

    let (lo, hi) = window.clamp(0, prep.scan_rows);
    let head_k = prep.prog.head_k;
    if lo >= hi {
        let part = FactsPart::for_host(head_k, 0).map_err(|e| anyhow::anyhow!("FactsPart::for_host: {e}"))?;
        return Ok(UklConeOut { part, rows: 0, launches: 0, seconds: 0.0 });
    }

    let shared = rerail_gpu::shared::get().ok_or_else(|| anyhow::anyhow!("no compute device available"))?;
    let prog = program(&prep.prog.name, &prep.prog.source)
        .map_err(|e| anyhow::anyhow!("compile {}: {e}", prep.prog.name))?;
    let func = prog
        .function(&prep.prog.kernel_name)
        .map_err(|e| anyhow::anyhow!("function {}: {e}", prep.prog.kernel_name))?;

    // Zero-copy device buffers directly over the shared `rerail_blocks::Block`s!
    let scan_buf = prep
        .scan_block
        .facts
        .block
        .device_buffer(&shared.device)
        .map_err(|e| anyhow::anyhow!("scan block device_buffer: {e}"))?;
    let mut probe_bufs: Vec<(rerail_gpu::device::Buffer, rerail_gpu::device::Buffer)> =
        Vec::with_capacity(prep.probe_blocks.len());
    for (ib, ob) in &prep.probe_blocks {
        let rb = ib
            .facts
            .block
            .device_buffer(&shared.device)
            .map_err(|e| anyhow::anyhow!("probe rel block device_buffer: {e}"))?;
        let obuf = ob
            .block()
            .device_buffer(&shared.device)
            .map_err(|e| anyhow::anyhow!("probe order block device_buffer: {e}"))?;
        probe_bufs.push((rb, obuf));
    }

    // Optional tape buffers (`tape_bytes`, `tape_view`, `tape_codes`).
    let tape_bufs = if let Some(th) = prep.tape {
        // SAFETY: `th` is valid for the duration of this call (guaranteed by caller / `PreparedUklCone`).
        let t_bytes = unsafe { core::slice::from_raw_parts(th.bytes_ptr, th.bytes_len) };
        let t_view_words = unsafe {
            core::slice::from_raw_parts(
                th.view.cast::<u32>(),
                core::mem::size_of::<rerail_reads::view::TapeView>() / 4,
            )
        };
        let t_codes_bytes = unsafe {
            core::slice::from_raw_parts(
                th.codes_ptr.cast::<u8>(),
                (th.codes_len as usize) * core::mem::size_of::<rerail_exec::pipeline::TapeCode>(),
            )
        };
        Some((
            buffer_of(t_bytes).map_err(|e| anyhow::anyhow!("upload tape_bytes: {e}"))?,
            buffer_of(t_view_words).map_err(|e| anyhow::anyhow!("upload tape_view: {e}"))?,
            buffer_of(t_codes_bytes).map_err(|e| anyhow::anyhow!("upload tape_codes: {e}"))?,
        ))
    } else {
        None
    };

    let rel_off = |ib: &InBlock| ib.at as u32;
    let mut args = ConeUklArgs {
        scan_lo: lo,
        scan_hi: hi,
        out_cap: ((hi - lo) * 4).max(1024),
        scan_rel_off: rel_off(&prep.scan_block),
        ..Default::default()
    };
    if let Some((ib, ob)) = prep.probe_blocks.first() {
        args.p0_rel_off = rel_off(ib);
        args.p0_ord_hdr = ob.header_off() as u32;
    }
    if let Some((ib, ob)) = prep.probe_blocks.get(1) {
        args.p1_rel_off = rel_off(ib);
        args.p1_ord_hdr = ob.header_off() as u32;
    }
    if let Some((ib, ob)) = prep.probe_blocks.get(2) {
        args.p2_rel_off = rel_off(ib);
        args.p2_ord_hdr = ob.header_off() as u32;
    }
    if let Some((ib, ob)) = prep.probe_blocks.get(3) {
        args.p3_rel_off = rel_off(ib);
        args.p3_ord_hdr = ob.header_off() as u32;
    }
    if let Some(th) = prep.tape {
        args.tape_node_base = th.node_base;
        args.tape_codes_len = th.codes_len;
        let du = th.doc_id as u64;
        args.tape_doc_lo = du as u32;
        args.tape_doc_hi = (du >> 32) as u32;
    }

    let n_items = (hi - lo) as u64;
    let t0 = std::time::Instant::now();
    let mut launches = 0u32;

    // Single-pass atomic append with automatic exact-size retry if `written > out_cap`.
    let (written, out_cap, out_cols_buf) = loop {
        let out_meta = buffer_of(&[0u32; 4]).map_err(|e| anyhow::anyhow!("upload out_meta: {e}"))?;
        let out_cols = alloc::<i64>((args.out_cap as usize) * head_k)
            .map_err(|e| anyhow::anyhow!("alloc out_cols: {e}"))?;
        let mut q = ComputeQueue::new(&shared.queue);
        let mut ln = launch(&q, func).value("args", &args).buffer("scan_blk", &scan_buf);
        for (s, (rb, ob)) in probe_bufs.iter().enumerate() {
            ln = ln.buffer(&format!("p{s}_blk"), rb).buffer(&format!("p{s}_ord"), ob);
        }
        if let Some((tb, tv, tc)) = &tape_bufs {
            ln = ln.buffer("tape_bytes", tb).buffer("tape_view", tv).buffer("tape_codes", tc);
        }
        ln = ln.buffer("out_meta", &out_meta).buffer("out_cols", &out_cols);
        ln.run(&[n_items.div_ceil(64)], &[64])
            .map_err(|e| anyhow::anyhow!("launch {}: {e}", prep.prog.kernel_name))?;
        q.flush()
            .await_()
            .map_err(|e| anyhow::anyhow!("await {}: {e}", prep.prog.kernel_name))?;
        launches += 1;

        let count = read::<u32>(&out_meta, 1)[0];
        if count <= args.out_cap {
            break (count, args.out_cap, out_cols);
        }
        args.out_cap = count;
    };

    let seconds = t0.elapsed().as_secs_f64();
    let n = written as usize;
    let part = FactsPart::for_host(head_k, n).map_err(|e| anyhow::anyhow!("FactsPart::for_host: {e}"))?;
    if n > 0 {
        let total_cells = (out_cap as usize) * head_k;
        let raw = read::<i64>(&out_cols_buf, total_cells);
        for c in 0..head_k {
            let base = c * (out_cap as usize);
            for r in 0..n {
                // SAFETY: `for_host(head_k, n)` reserved and claimed `0..n` rows; we are sole owner.
                unsafe { part.rel().rows.put(r as u32, c, raw[base + r]) };
            }
        }
    }
    Ok(UklConeOut { part, rows: written, launches, seconds })
}

#[cfg(not(feature = "device"))]
pub fn run_prepared_ukl_cone(
    prep: &PreparedUklCone,
    _window: ScanWindow,
) -> anyhow::Result<UklConeOut> {
    let part = FactsPart::for_host(prep.prog.head_k, 0).map_err(|e| anyhow::anyhow!("FactsPart::for_host: {e}"))?;
    Ok(UklConeOut { part, rows: 0, launches: 0, seconds: 0.0 })
}

/// Multi-root command-buffer wave batcher for general [`PreparedUklCone`] pipelines: encodes N independent UKL cone
/// dispatches (multi-root acyclic cones or recursive SCC rounds) into **ONE** shared `ComputeQueue` flush/await so
/// Metal's ~200 µs submission overhead is amortized across the entire wave!
pub struct UklConeWave<'a> {
    items: Vec<(&'a PreparedUklCone, ScanWindow)>,
}

impl<'a> Default for UklConeWave<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> UklConeWave<'a> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, prep: &'a PreparedUklCone, window: ScanWindow) {
        self.items.push((prep, window));
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Encodes all non-empty items into a single GPU command buffer (`ComputeQueue::flush().await_()`), retrying only
    /// items whose emitted count exceeded their initial `out_cap`.
    #[cfg(feature = "device")]
    pub fn run(self) -> anyhow::Result<Vec<UklConeOut>> {
        use rerail_gpu::device::ComputeQueue;
        use rerail_gpu::kernels::{alloc, buffer_of, launch, program, read};

        if self.items.is_empty() {
            return Ok(Vec::new());
        }
        if self.items.len() == 1 {
            let (prep, win) = self.items[0];
            return Ok(vec![run_prepared_ukl_cone(prep, win)?]);
        }

        let shared = rerail_gpu::shared::get().ok_or_else(|| anyhow::anyhow!("no compute device available"))?;
        let t0 = std::time::Instant::now();

        struct PendingItem {
            idx: usize,
            head_k: usize,
            args: ConeUklArgs,
            scan_buf: rerail_gpu::device::Buffer,
            probe_bufs: Vec<(rerail_gpu::device::Buffer, rerail_gpu::device::Buffer)>,
            tape_bufs: Option<(
                rerail_gpu::device::Buffer,
                rerail_gpu::device::Buffer,
                rerail_gpu::device::Buffer,
            )>,
            out_meta: rerail_gpu::device::Buffer,
            out_cols: rerail_gpu::device::Buffer,
            n_items: u64,
        }

        let mut results: Vec<Option<UklConeOut>> = (0..self.items.len()).map(|_| None).collect();
        let mut pending: Vec<PendingItem> = Vec::with_capacity(self.items.len());
        let mut funcs: Vec<&'static rerail_gpu::device::ComputeFunction> = Vec::with_capacity(self.items.len());

        for (idx, &(prep, window)) in self.items.iter().enumerate() {
            let (lo, hi) = window.clamp(0, prep.scan_rows);
            let head_k = prep.prog.head_k;
            if lo >= hi {
                let part = FactsPart::for_host(head_k, 0).map_err(|e| anyhow::anyhow!("FactsPart::for_host: {e}"))?;
                results[idx] = Some(UklConeOut { part, rows: 0, launches: 0, seconds: 0.0 });
                continue;
            }
            let prog = program(&prep.prog.name, &prep.prog.source)
                .map_err(|e| anyhow::anyhow!("compile {}: {e}", prep.prog.name))?;
            let func = prog
                .function(&prep.prog.kernel_name)
                .map_err(|e| anyhow::anyhow!("function {}: {e}", prep.prog.kernel_name))?;
            let scan_buf = prep
                .scan_block
                .facts
                .block
                .device_buffer(&shared.device)
                .map_err(|e| anyhow::anyhow!("scan block device_buffer: {e}"))?;
            let mut probe_bufs = Vec::with_capacity(prep.probe_blocks.len());
            for (ib, ob) in &prep.probe_blocks {
                let rb = ib
                    .facts
                    .block
                    .device_buffer(&shared.device)
                    .map_err(|e| anyhow::anyhow!("probe rel block device_buffer: {e}"))?;
                let obuf = ob
                    .block()
                    .device_buffer(&shared.device)
                    .map_err(|e| anyhow::anyhow!("probe order block device_buffer: {e}"))?;
                probe_bufs.push((rb, obuf));
            }
            let tape_bufs = if let Some(th) = prep.tape {
                let t_bytes = unsafe { core::slice::from_raw_parts(th.bytes_ptr, th.bytes_len) };
                let t_view_words = unsafe {
                    core::slice::from_raw_parts(
                        th.view.cast::<u32>(),
                        core::mem::size_of::<rerail_reads::view::TapeView>() / 4,
                    )
                };
                let t_codes_bytes = unsafe {
                    core::slice::from_raw_parts(
                        th.codes_ptr.cast::<u8>(),
                        (th.codes_len as usize) * core::mem::size_of::<rerail_exec::pipeline::TapeCode>(),
                    )
                };
                Some((
                    buffer_of(t_bytes).map_err(|e| anyhow::anyhow!("upload tape_bytes: {e}"))?,
                    buffer_of(t_view_words).map_err(|e| anyhow::anyhow!("upload tape_view: {e}"))?,
                    buffer_of(t_codes_bytes).map_err(|e| anyhow::anyhow!("upload tape_codes: {e}"))?,
                ))
            } else {
                None
            };
            let rel_off = |ib: &InBlock| ib.at as u32;
            let mut args = ConeUklArgs {
                scan_lo: lo,
                scan_hi: hi,
                out_cap: ((hi - lo) * 4).max(1024),
                scan_rel_off: rel_off(&prep.scan_block),
                ..Default::default()
            };
            if let Some((ib, ob)) = prep.probe_blocks.first() {
                args.p0_rel_off = rel_off(ib);
                args.p0_ord_hdr = ob.header_off() as u32;
            }
            if let Some((ib, ob)) = prep.probe_blocks.get(1) {
                args.p1_rel_off = rel_off(ib);
                args.p1_ord_hdr = ob.header_off() as u32;
            }
            if let Some((ib, ob)) = prep.probe_blocks.get(2) {
                args.p2_rel_off = rel_off(ib);
                args.p2_ord_hdr = ob.header_off() as u32;
            }
            if let Some((ib, ob)) = prep.probe_blocks.get(3) {
                args.p3_rel_off = rel_off(ib);
                args.p3_ord_hdr = ob.header_off() as u32;
            }
            if let Some(th) = prep.tape {
                args.tape_node_base = th.node_base;
                args.tape_codes_len = th.codes_len;
                let du = th.doc_id as u64;
                args.tape_doc_lo = du as u32;
                args.tape_doc_hi = (du >> 32) as u32;
            }
            let out_meta = buffer_of(&[0u32; 4]).map_err(|e| anyhow::anyhow!("upload out_meta: {e}"))?;
            let out_cols = alloc::<i64>((args.out_cap as usize) * head_k)
                .map_err(|e| anyhow::anyhow!("alloc out_cols: {e}"))?;
            pending.push(PendingItem {
                idx,
                head_k,
                args,
                scan_buf,
                probe_bufs,
                tape_bufs,
                out_meta,
                out_cols,
                n_items: (hi - lo) as u64,
            });
            funcs.push(func);
        }

        if !pending.is_empty() {
            // Single batched command buffer encoding ALL pipelines in this wave!
            let mut q = ComputeQueue::new(&shared.queue);
            for (item, &func) in pending.iter().zip(&funcs) {
                let mut ln = launch(&q, func).value("args", &item.args).buffer("scan_blk", &item.scan_buf);
                for (s, (rb, ob)) in item.probe_bufs.iter().enumerate() {
                    ln = ln.buffer(&format!("p{s}_blk"), rb).buffer(&format!("p{s}_ord"), ob);
                }
                if let Some((tb, tv, tc)) = &item.tape_bufs {
                    ln = ln.buffer("tape_bytes", tb).buffer("tape_view", tv).buffer("tape_codes", tc);
                }
                ln = ln.buffer("out_meta", &item.out_meta).buffer("out_cols", &item.out_cols);
                ln.run(&[item.n_items.div_ceil(64)], &[64])
                    .map_err(|e| anyhow::anyhow!("wave launch: {e}"))?;
            }
            q.flush().await_().map_err(|e| anyhow::anyhow!("wave await: {e}"))?;

            let wave_secs = t0.elapsed().as_secs_f64();
            let per_item_secs = wave_secs / (pending.len() as f64);

            for (mut item, func) in pending.into_iter().zip(funcs) {
                let mut launches = 1u32;
                let mut count = read::<u32>(&item.out_meta, 1)[0];
                if count > item.args.out_cap {
                    // Exact-size single retry for this overflowing item.
                    item.args.out_cap = count;
                    item.out_meta = buffer_of(&[0u32; 4]).map_err(|e| anyhow::anyhow!("upload out_meta: {e}"))?;
                    item.out_cols = alloc::<i64>((count as usize) * item.head_k)
                        .map_err(|e| anyhow::anyhow!("alloc out_cols: {e}"))?;
                    let mut rq = ComputeQueue::new(&shared.queue);
                    let mut ln = launch(&rq, func).value("args", &item.args).buffer("scan_blk", &item.scan_buf);
                    for (s, (rb, ob)) in item.probe_bufs.iter().enumerate() {
                        ln = ln.buffer(&format!("p{s}_blk"), rb).buffer(&format!("p{s}_ord"), ob);
                    }
                    if let Some((tb, tv, tc)) = &item.tape_bufs {
                        ln = ln.buffer("tape_bytes", tb).buffer("tape_view", tv).buffer("tape_codes", tc);
                    }
                    ln = ln.buffer("out_meta", &item.out_meta).buffer("out_cols", &item.out_cols);
                    ln.run(&[item.n_items.div_ceil(64)], &[64])
                        .map_err(|e| anyhow::anyhow!("wave retry launch: {e}"))?;
                    rq.flush().await_().map_err(|e| anyhow::anyhow!("wave retry await: {e}"))?;
                    count = read::<u32>(&item.out_meta, 1)[0];
                    launches += 1;
                }
                let n = count as usize;
                let part = FactsPart::for_host(item.head_k, n)
                    .map_err(|e| anyhow::anyhow!("FactsPart::for_host: {e}"))?;
                if n > 0 {
                    let out_cap = item.args.out_cap as usize;
                    let raw = read::<i64>(&item.out_cols, out_cap * item.head_k);
                    for c in 0..item.head_k {
                        let base = c * out_cap;
                        for r in 0..n {
                            unsafe { part.rel().rows.put(r as u32, c, raw[base + r]) };
                        }
                    }
                }
                results[item.idx] = Some(UklConeOut {
                    part,
                    rows: count,
                    launches,
                    seconds: per_item_secs,
                });
            }
        }

        Ok(results.into_iter().map(|r| r.expect("wave item result")).collect())
    }

    #[cfg(not(feature = "device"))]
    pub fn run(self) -> anyhow::Result<Vec<UklConeOut>> {
        self.items.into_iter().map(|(p, w)| run_prepared_ukl_cone(p, w)).collect()
    }
}
