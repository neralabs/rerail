//! AOT `BUILT` monomorphic join-class fast-path dispatcher (`rerail_join_classes::class::run_site`).
//!
//! Lowers any eligible `PipelinePlan` (whose operators map cleanly onto `rerail_join_classes::parts::Part` and whose
//! part-name sequence is present in `rerail_join_classes::classes::BUILT`) directly into zero-copy views over
//! `HeldRel::rows` and `LocalRel::rows` / `LocalOrder`, executes the pre-compiled monomorphic `jc_*` loop:
//! - Directly into a fresh `Part` via `Emit<ToHead>` (`HeadOut`) when writing to an empty non-lattice head (zero
//!   intermediate `Out` copy, zero second hash table);
//! - Or via `Emit<ToOut>` + batched `LocalRel::push_dense_unique` (for multi-rule/recursive heads, lattice heads,
//!   overflow-checked `Sum` aggregates, or `SinkPlan::Stream`).
//!
//! Supports `Scan<OneRun>`, `Probe`/`Semi`/`Anti` (`ByValue`, `Group`, `Search<KeyLed>`, `Ranged`), `Agg` (`Count`,
//! `Sum`, `Min`, `Max` over `ByValue`, `Group`, `Search<KeyLed>`), `Filter` (`Eq`, `Ne`, `Lt`, `Doc`), and `Map`
//! (`Let`, `DocOf`).

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use rerail_exec::pipeline::{
    AggKind, CHUNK, ChunkBuf, JitRegistry, KeyPlan, OpPlan, ProbeSrc, RangePlan, ScanSrc, SinkPlan, TermPlan,
};
use rerail_exec::plan_at::held::HeldRel;
use rerail_exec::RunAt;
use rerail_join_classes::class::{SLOTS, built, names, run_site};
use rerail_join_classes::parts::{
    AggKeyed, AggSetup, ByValueRead, Dead, EmitSetup, FilterSetup, GroupRead, HeadDedup, HeadOut, HeadTerm, Ids,
    KeyLedRanged, KeyLedRead, KeyLedSearch, Keyed, MapSetup, OneRunRows, Out, Part, ProbeSetup, Run, STEPS_MOST,
    ScanSetup, Scans, Seen, Segs, ToHead, ToOut, Val,
};
use rerail_join_forms::Form;
use rerail_jp_rowprog::{Bind, Read, RowProg, Src};
use rerail_logic_core::code_rule_dsl::facts::rows::{Part as FactsPart, Rows};

use crate::runner::{ConeRuntimeCtx, run_steps};

static AOT_HITS: AtomicU64 = AtomicU64::new(0);
static AOT_ENABLED: AtomicBool = AtomicBool::new(true);

/// Enables or disables AOT `BUILT` fast-path dispatch (enabled by default; toggleable for A/B benchmarks).
pub fn set_enabled(on: bool) {
    AOT_ENABLED.store(on, Ordering::Relaxed);
}

/// Returns whether AOT `BUILT` fast-path dispatch is enabled.
pub fn is_enabled() -> bool {
    AOT_ENABLED.load(Ordering::Relaxed)
}

/// Total number of pipeline executions dispatched through pre-compiled monomorphic `BUILT` classes.
pub fn aot_hits() -> u64 {
    AOT_HITS.load(Ordering::Relaxed)
}

/// Resets the AOT `BUILT` hit counter (useful for benchmarks/tests).
pub fn reset_aot_hits() {
    AOT_HITS.store(0, Ordering::Relaxed);
}

/// Checks whether EVERY active pipeline in `plan` has a compiled monomorphic chain in `rerail_join_classes::class::BUILT`
/// (with at least one probe/agg step and all stored scans/probes), so `runner.rs` only skips Tier 2 Cranelift JIT
/// when `try_run_built` will actually dispatch rather than falling back to the generic interpreter.
pub fn cone_matches_built(
    plan: &rerail_exec::pipeline::ConePlan,
    inputs: &[std::sync::Arc<HeldRel>],
) -> bool {
    let mut active_count = 0usize;
    let mut any_probe = false;
    let mut expected_names: Vec<&'static str> = Vec::with_capacity(8);

    for p in &plan.pipelines {
        if p.ops.is_empty() {
            continue;
        }
        active_count += 1;
        let SinkPlan::Head { out, .. } = &p.sink else {
            return false;
        };
        if out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
            return false;
        }
        match p.ops.first() {
            Some(OpPlan::Scan { src: ScanSrc::Input(i), range: None, .. }) => {
                let rel = &inputs[*i];
                if rel.view.is_some() || rel.k == 0 {
                    return false;
                }
            }
            Some(OpPlan::Scan { src: ScanSrc::HeadFull(_) | ScanSrc::HeadDelta(_), range: None, .. }) => {}
            _ => return false,
        }

        let mut pipe_has_probe = false;
        let mut matched_built = false;
        for allow_by_value in [true, false] {
            expected_names.clear();
            expected_names.push("Scan<OneRun>");
            let mut any_bv = false;
            let mut ok = true;
            for op in &p.ops[1..] {
                match op {
                    OpPlan::Probe { src, form, keys, range, neg, semi, .. } => {
                        if keys.is_empty() || (range.is_some() && *neg) {
                            return false;
                        }
                        if let ProbeSrc::Input(i) = *src {
                            let rel = &inputs[i];
                            if rel.view.is_some() || rel.k == 0 {
                                return false;
                            }
                        }
                        pipe_has_probe = true;
                        let kind_str = if *neg { "Anti" } else if *semi { "Semi" } else { "Probe" };
                        let form_name = if range.is_some() {
                            "Ranged"
                        } else if allow_by_value
                            && keys.len() == 1
                            && let ProbeSrc::Input(i) = *src
                            && inputs[i].ndead == 0
                            && *form == Form::ByValue
                        {
                            any_bv = true;
                            "ByValue"
                        } else {
                            "Search<KeyLed>"
                        };
                        expected_names.push(match (kind_str, form_name) {
                            ("Probe", "ByValue") => "Probe<ByValue>",
                            ("Probe", "Search<KeyLed>") => "Probe<Search<KeyLed>>",
                            ("Probe", "Ranged") => "Probe<Ranged>",
                            ("Semi", "ByValue") => "Semi<ByValue>",
                            ("Semi", "Search<KeyLed>") => "Semi<Search<KeyLed>>",
                            ("Semi", "Ranged") => "Semi<Ranged>",
                            ("Anti", "ByValue") => "Anti<ByValue>",
                            ("Anti", "Search<KeyLed>") => "Anti<Search<KeyLed>>",
                            _ => {
                                ok = false;
                                break;
                            }
                        });
                    }
                    OpPlan::Agg { kind, src, form, keys, .. } => {
                        if keys.is_empty()
                            || !matches!(kind, AggKind::Count | AggKind::Min | AggKind::Max | AggKind::Sum)
                        {
                            return false;
                        }
                        if let ProbeSrc::Input(i) = *src {
                            let rel = &inputs[i];
                            if rel.view.is_some() || rel.k == 0 {
                                return false;
                            }
                        }
                        pipe_has_probe = true;
                        let form_name = if allow_by_value
                            && keys.len() == 1
                            && let ProbeSrc::Input(i) = *src
                            && inputs[i].ndead == 0
                            && *form == Form::ByValue
                        {
                            any_bv = true;
                            "ByValue"
                        } else {
                            "Search<KeyLed>"
                        };
                        expected_names.push(match form_name {
                            "ByValue" => "Agg<ByValue>",
                            "Search<KeyLed>" => "Agg<Search<KeyLed>>",
                            _ => {
                                ok = false;
                                break;
                            }
                        });
                    }
                    OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } | OpPlan::Doc { .. } => {
                        expected_names.push("Filter");
                    }
                    OpPlan::Let { .. } | OpPlan::DocOf { bind: true, .. } => {
                        expected_names.push("Map");
                    }
                    _ => return false,
                }
            }
            if ok && built(&expected_names) {
                matched_built = true;
                break;
            }
            if !any_bv {
                break;
            }
        }
        if !matched_built || !pipe_has_probe {
            return false;
        }
        any_probe = true;
    }

    active_count > 0 && any_probe
}

#[derive(Clone, Copy)]
enum ProbePlanKind {
    ByValue { inp_idx: usize, key_col: u16 },
    #[allow(dead_code)]
    Group { inp_idx: usize, idx_num: usize },
    InputLying { inp_idx: usize },
    InputOrder { inp_idx: usize, ord_idx: usize },
    LocalOrder { head: usize, ord_idx: usize },
}

fn segs_of(rows: &Rows) -> Segs<'_> {
    let mut s = Segs::new();
    for (first, row, cols) in rows.segs() {
        s = s.part_read(first, row, cols);
    }
    s
}

#[inline]
fn to_val(k: KeyPlan) -> Val {
    match k {
        KeyPlan::Slot(s) => Val::Slot(s),
        KeyPlan::Const(v) => Val::Const(v),
    }
}

#[inline]
fn to_read(k: KeyPlan) -> Read {
    match k {
        KeyPlan::Slot(s) => Read { src: Src::Slot(s), doc: false },
        KeyPlan::Const(v) => Read { src: Src::Const(v), doc: false },
    }
}

#[inline]
fn to_doc_read(k: KeyPlan) -> Read {
    match k {
        KeyPlan::Slot(s) => Read { src: Src::Slot(s), doc: true },
        KeyPlan::Const(v) => Read { src: Src::Const(v), doc: true },
    }
}

/// Builds a `ScanSetup<OneRun>` over `rows` (`lo..hi`, `dead`) with optional `consts`, `tests`, and `binds`.
fn build_scan<'a>(
    rows: &'a Rows,
    lo: u32,
    hi: u32,
    dead: &'a [u64],
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
) -> ScanSetup<'a, rerail_join_classes::parts::OneRun> {
    let segs = segs_of(rows);
    let one = OneRunRows::new(segs, lo, hi, Dead::bits(dead));
    if consts.is_empty() && tests.is_empty() {
        return ScanSetup::binding_over(one, binds);
    }
    let mut rel_cols: Vec<usize> = Vec::new();
    let mut col_idx = |rc: usize| -> usize {
        if let Some(i) = rel_cols.iter().position(|&c| c == rc) {
            i
        } else {
            rel_cols.push(rc);
            rel_cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(a, b) in tests {
        let ca = col_idx(a);
        let cb = col_idx(b);
        prog.tests.push((ca, cb));
    }
    for &(rc, val) in consts {
        let ci = col_idx(rc);
        let c_slot = prog.cols.len() as u32;
        prog.cols.push(Read { src: Src::Col(ci), doc: false });
        let p_slot = prog.pars.len() as u32;
        prog.pars.push(Read { src: Src::Const(val), doc: false });
        let cmp_op = prog.ops.len() as u32;
        // op 0 = cmp, cmp 0 = Eq, width 64 bits.
        prog.ops.push([0, c_slot, p_slot | 0x8000_0000, 64 << 8]);
        prog.last = Some(match prog.last {
            None => cmp_op,
            Some(prev) => {
                let and_op = prog.ops.len() as u32;
                prog.ops.push([3, prev, cmp_op, 0]);
                and_op
            }
        });
    }
    for &(rc, slot) in binds {
        let ci = col_idx(rc);
        prog.binds.push((Bind::Read(Read { src: Src::Col(ci), doc: false }), slot));
    }
    ScanSetup::over(one, rel_cols, prog)
}

/// Builds a `FilterSetup` for a single binary comparison (`Eq`, `Ne`, `Lt`, `Le`, or `Doc`).
fn build_filter(a: Read, b: Read, cmp: u32) -> FilterSetup {
    let prog = RowProg {
        cols: vec![a],
        pars: vec![b],
        ops: vec![[0, 0, 0x8000_0000, cmp | (64 << 8)]],
        last: Some(0),
        ..RowProg::default()
    };
    FilterSetup::new(prog)
}

type ProbeColsProg = (Vec<(Val, usize)>, Vec<usize>, RowProg, Option<usize>);

/// Builds the column list (`[key_cols..., extra_cols...]`) and `RowProg` for a `Probe` / `Semi` / `Anti` / `Agg` op.
fn build_probe_cols_prog(
    keys: &[(usize, KeyPlan)],
    binds: &[(usize, usize)],
    tests: &[(usize, usize)],
    extra_col: Option<usize>,
) -> ProbeColsProg {
    let mut all_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let kv: Vec<(Val, usize)> = keys.iter().map(|&(c, k)| (to_val(k), c)).collect();
    let mut at = |rc: usize| -> usize {
        if let Some(i) = all_cols.iter().position(|&c| c == rc) {
            i
        } else {
            all_cols.push(rc);
            all_cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(a, b) in tests {
        let ca = at(a);
        let cb = at(b);
        prog.tests.push((ca, cb));
    }
    for &(rc, slot) in binds {
        let ci = at(rc);
        prog.binds.push((Bind::Read(Read { src: Src::Col(ci), doc: false }), slot));
    }
    let extra_idx = extra_col.map(&mut at);
    (kv, all_cols, prog, extra_idx)
}

/// Returns `true` if `rel.lying` is a single sorted run covering `0..rel.n` whose leading columns answer `key_cols`
/// (and if `range_col` is `Some(rc)`, column at `key_cols.len()` equals `rc`).
fn single_lying_answers(rel: &HeldRel, key_cols: &[usize], range_col: Option<usize>) -> bool {
    if rel.lying.len() != 1 || key_cols.is_empty() {
        return false;
    }
    let (lo, hi, ref ord) = rel.lying[0];
    if lo != 0 || hi as usize != rel.n || ord.len() < key_cols.len() {
        return false;
    }
    if !key_cols.iter().all(|c| ord[..key_cols.len()].contains(c)) {
        return false;
    }
    if let Some(rc) = range_col
        && ord.get(key_cols.len()) != Some(&rc)
    {
        return false;
    }
    true
}

/// Builds a `perm` mapping each leading `order[t]` (`t < key_cols.len()`) to its index in `key_cols`.
fn make_perm(order: &[usize], key_cols: &[usize]) -> Option<Vec<usize>> {
    if order.len() < key_cols.len() || key_cols.is_empty() {
        return None;
    }
    let mut perm = Vec::with_capacity(key_cols.len());
    for &oc in &order[..key_cols.len()] {
        let q = key_cols.iter().position(|&kc| kc == oc)?;
        perm.push(q);
    }
    Some(perm)
}

/// Resolves the physical probe plan for `src` and syncs any needed `LocalOrder` or `input_lying_fences`.
/// Returns `Ok(Some((kind, form_name)))`, `Ok(None)` if this probe cannot run AOT, or `Err(true)` if an empty
/// relation short-circuits the whole pipeline to 0 rows.
fn plan_probe<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    src: ProbeSrc,
    form: Form,
    key_cols: &[usize],
    range_col: Option<usize>,
    empty_short_circuits: bool,
    allow_by_value: bool,
) -> Result<Option<(ProbePlanKind, &'static str)>, bool> {
    let want_ranged = range_col.is_some();
    match src {
        ProbeSrc::Input(inp_idx) => {
            let rel = &ctx.inputs[inp_idx];
            if rel.view.is_some() || rel.k == 0 {
                return Ok(None);
            }
            if rel.n == 0 {
                return if empty_short_circuits { Err(true) } else { Ok(None) };
            }
            if !want_ranged && allow_by_value && key_cols.len() == 1 && rel.ndead == 0 {
                if let Some(ib) = rel
                    .rows
                    .in_one_block_unlinked()
                    .filter(|b| b.rows as usize == rel.n && b.relation().base_rows == 0)
                {
                    let c0 = key_cols[0] as u16;
                    let has_bv = ib
                        .relation()
                        .find_node_index(rerail_blocks::relation::NODE_ROWS, c0, ib.rows)
                        .is_some()
                        || (form == Form::ByValue && ib.own_node_rows(c0).is_some());
                    if has_bv {
                        return Ok(Some((ProbePlanKind::ByValue { inp_idx, key_col: c0 }, "ByValue")));
                    }
                }
            }
            if single_lying_answers(rel, key_cols, range_col) {
                let fences_slot = &mut ctx.input_lying_fences[inp_idx];
                if fences_slot.is_empty() {
                    let (rlo, rhi, ref ord) = rel.lying[0];
                    let c0 = ord[0];
                    let nrun = (rhi - rlo) as usize;
                    let mut f = Vec::with_capacity(nrun.div_ceil(rerail_blocks::order::FENCE));
                    let mut pos = 0usize;
                    while pos < nrun {
                        f.push(rel.rows.get(rlo + pos as u32, c0));
                        pos += rerail_blocks::order::FENCE;
                    }
                    fences_slot.push(f);
                }
                return Ok(Some((
                    ProbePlanKind::InputLying { inp_idx },
                    if want_ranged { "Ranged" } else { "Search<KeyLed>" },
                )));
            }
            let orders = &mut ctx.input_orders[inp_idx];
            let ord_idx = if let Some(oi) = orders.iter().position(|o| {
                o.hashed == 0
                    && o.answers(key_cols)
                    && range_col.is_none_or(|rc| o.cols.get(key_cols.len()) == Some(&rc))
            }) {
                oi
            } else {
                let Some(o) = rel.get_or_build_order(key_cols, range_col, false) else {
                    return Ok(None);
                };
                orders.push(o);
                orders.len() - 1
            };
            Ok(Some((
                ProbePlanKind::InputOrder { inp_idx, ord_idx },
                if want_ranged { "Ranged" } else { "Search<KeyLed>" },
            )))
        }
        ProbeSrc::HeadFull(h) => {
            let in_rec = ctx.in_recursive;
            let Some(loc) = ctx.locals.get_mut(h) else {
                return if empty_short_circuits { Err(true) } else { Ok(None) };
            };
            if loc.k == 0 {
                return Ok(None);
            }
            let limit = if in_rec { loc.round_start } else { loc.n };
            if limit == 0 {
                return if empty_short_circuits { Err(true) } else { Ok(None) };
            }
            let ord_idx = if let Some(rc) = range_col {
                if key_cols.contains(&rc) {
                    return Ok(None);
                }
                let mut need = key_cols.to_vec();
                need.push(rc);
                let oi = loc.ensure_order_upto(&need, false, limit);
                if loc.orders[oi].upto > limit || loc.orders[oi].cols.get(key_cols.len()) != Some(&rc) {
                    return Ok(None);
                }
                oi
            } else {
                let oi = loc.ensure_order_upto(key_cols, false, limit);
                if loc.orders[oi].upto > limit {
                    return Ok(None);
                }
                oi
            };
            if loc.orders[ord_idx].upto > limit {
                return Ok(None);
            }
            Ok(Some((
                ProbePlanKind::LocalOrder { head: h, ord_idx },
                if want_ranged { "Ranged" } else { "Search<KeyLed>" },
            )))
        }
        ProbeSrc::HeadDelta(h) => {
            let in_rec = ctx.in_recursive;
            let Some(loc) = ctx.locals.get_mut(h) else {
                return if empty_short_circuits { Err(true) } else { Ok(None) };
            };
            let limit = if in_rec { loc.round_start } else { loc.n };
            if loc.k == 0 || loc.delta != (0, limit) {
                return Ok(None);
            }
            if limit == 0 {
                return if empty_short_circuits { Err(true) } else { Ok(None) };
            }
            let ord_idx = if let Some(rc) = range_col {
                if key_cols.contains(&rc) {
                    return Ok(None);
                }
                let mut need = key_cols.to_vec();
                need.push(rc);
                let oi = loc.ensure_order_upto(&need, false, limit);
                if loc.orders[oi].upto > limit || loc.orders[oi].cols.get(key_cols.len()) != Some(&rc) {
                    return Ok(None);
                }
                oi
            } else {
                let oi = loc.ensure_order_upto(key_cols, false, limit);
                if loc.orders[oi].upto > limit {
                    return Ok(None);
                }
                oi
            };
            if loc.orders[ord_idx].upto > limit {
                return Ok(None);
            }
            Ok(Some((
                ProbePlanKind::LocalOrder { head: h, ord_idx },
                if want_ranged { "Ranged" } else { "Search<KeyLed>" },
            )))
        }
    }
}

fn agg_over(a: &AggKeyed<'_, SLOTS>) -> bool {
    match a {
        AggKeyed::Search(s) => s.over.get(),
        AggKeyed::Merge(s) => s.over.get(),
        AggKeyed::Ranged(s) => s.over.get(),
        AggKeyed::Group(s) => s.over.get(),
        AggKeyed::ByValue(s) => s.over.get(),
    }
}

/// Checks if `p` can run via a pre-compiled monomorphic `BUILT` class in `rerail_join_classes::classes::BUILT`.
/// If so, executes it directly over `ctx`'s zero-copy relations, drains output to `p.sink`, and returns `Ok(true)`.
/// Otherwise returns `Ok(false)` without mutating head outputs.
pub fn try_run_built<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    pi: usize,
    jit: &dyn JitRegistry,
) -> anyhow::Result<bool> {
    if !AOT_ENABLED.load(Ordering::Relaxed) {
        return Ok(false);
    }
    let p = &ctx.plan.pipelines[pi];
    if p.ops.is_empty() || p.ops.len() > STEPS_MOST || p.nslots > SLOTS {
        return Ok(false);
    }
    // Check sink terms: AOT emits raw i64 slots/consts (no Cat string interning in sink).
    let sink_out: &[TermPlan] = match &p.sink {
        SinkPlan::Head { out, .. } | SinkPlan::Stream { out, .. } => out,
    };
    if sink_out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
        return Ok(false);
    }

    // Step 1: Validate op 0 (Scan) and ensure it's a stored relation (no HeldView, no Range, k > 0).
    let (scan_src, scan_lo, scan_hi) = match &p.ops[0] {
        OpPlan::Scan { src, range: None, .. } => match *src {
            ScanSrc::Input(i) => {
                let rel = &ctx.inputs[i];
                if rel.view.is_some() || rel.k == 0 {
                    return Ok(false);
                }
                if rel.n == 0 {
                    return Ok(true);
                }
                (ScanSrc::Input(i), 0u32, rel.n as u32)
            }
            ScanSrc::HeadFull(h) => {
                let Some(loc) = ctx.locals.get(h) else { return Ok(true) };
                if loc.k == 0 {
                    return Ok(false);
                }
                let limit = if ctx.in_recursive { loc.round_start } else { loc.n };
                if limit == 0 {
                    return Ok(true);
                }
                (ScanSrc::HeadFull(h), 0u32, limit)
            }
            ScanSrc::HeadDelta(h) => {
                let Some(loc) = ctx.locals.get(h) else { return Ok(true) };
                if loc.k == 0 {
                    return Ok(false);
                }
                let (lo, hi) = loc.delta;
                if hi <= lo {
                    return Ok(true);
                }
                (ScanSrc::HeadDelta(h), lo, hi)
            }
            ScanSrc::Streamed => return Ok(false),
        },
        _ => return Ok(false),
    };

    let (scan_lo, scan_hi) = ctx.scan_window.clamp(scan_lo, scan_hi);
    if scan_hi <= scan_lo {
        return Ok(true);
    }

    // Step 2: Validate every subsequent op and prepare/sync any `LocalOrder`s BEFORE taking immutable borrows of `ctx`.
    // Try with `ByValue` first; if the resulting chain mixes `ByValue` and `Search<KeyLed>` in a shape absent from
    // `BUILT`, retry with `Search<KeyLed>` everywhere so monomorphic AOT still dispatches.
    let mut probe_plans: Vec<Option<ProbePlanKind>> = Vec::with_capacity(p.ops.len());
    let mut expected_names: Vec<&'static str> = Vec::with_capacity(p.ops.len());
    let mut has_sum_agg = false;
    let mut matched_built = false;

    for allow_by_value in [true, false] {
        probe_plans.clear();
        expected_names.clear();
        probe_plans.push(None); // op 0 is Scan
        expected_names.push("Scan<OneRun>");
        has_sum_agg = false;
        let mut any_by_value = false;
        let mut ok = true;

        for op in &p.ops[1..] {
            match op {
                OpPlan::Probe { src, form, keys, range, neg, semi, .. } => {
                    if keys.is_empty() || (range.is_some() && *neg) {
                        return Ok(false);
                    }
                    let kind_str = if *neg {
                        "Anti"
                    } else if *semi {
                        "Semi"
                    } else {
                        "Probe"
                    };
                    let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                    let range_col = range.map(|r| r.col);
                    let (pk, form_name) = match plan_probe(ctx, *src, *form, &key_cols, range_col, kind_str != "Anti", allow_by_value) {
                        Ok(Some(v)) => v,
                        Ok(None) | Err(false) => return Ok(false),
                        Err(true) => return Ok(true),
                    };
                    if form_name == "ByValue" {
                        any_by_value = true;
                    }
                    probe_plans.push(Some(pk));
                    expected_names.push(match (kind_str, form_name) {
                        ("Probe", "ByValue") => "Probe<ByValue>",
                        ("Probe", "Group") => "Probe<Group>",
                        ("Probe", "Search<KeyLed>") => "Probe<Search<KeyLed>>",
                        ("Probe", "Ranged") => "Probe<Ranged>",
                        ("Semi", "ByValue") => "Semi<ByValue>",
                        ("Semi", "Group") => "Semi<Group>",
                        ("Semi", "Search<KeyLed>") => "Semi<Search<KeyLed>>",
                        ("Semi", "Ranged") => "Semi<Ranged>",
                        ("Anti", "ByValue") => "Anti<ByValue>",
                        ("Anti", "Group") => "Anti<Group>",
                        ("Anti", "Search<KeyLed>") => "Anti<Search<KeyLed>>",
                        _ => {
                            ok = false;
                            break;
                        }
                    });
                }
                OpPlan::Agg { kind, src, form, keys, .. } => {
                    if keys.is_empty() {
                        return Ok(false);
                    }
                    match kind {
                        AggKind::Count | AggKind::Min | AggKind::Max => {}
                        AggKind::Sum => has_sum_agg = true,
                        _ => return Ok(false),
                    }
                    let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                    let (pk, form_name) = match plan_probe(ctx, *src, *form, &key_cols, None, false, allow_by_value) {
                        Ok(Some(v)) => v,
                        Ok(None) | Err(_) => return Ok(false),
                    };
                    if form_name == "ByValue" {
                        any_by_value = true;
                    }
                    probe_plans.push(Some(pk));
                    expected_names.push(match form_name {
                        "ByValue" => "Agg<ByValue>",
                        "Group" => "Agg<Group>",
                        "Search<KeyLed>" => "Agg<Search<KeyLed>>",
                        _ => {
                            ok = false;
                            break;
                        }
                    });
                }
                OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } | OpPlan::Doc { .. } => {
                    probe_plans.push(None);
                    expected_names.push("Filter");
                }
                OpPlan::Let { .. } | OpPlan::DocOf { bind: true, .. } => {
                    probe_plans.push(None);
                    expected_names.push("Map");
                }
                _ => return Ok(false),
            }
        }
        if ok && built(&expected_names) {
            matched_built = true;
            break;
        }
        if !any_by_value {
            break;
        }
    }

    if !matched_built {
        return Ok(false);
    }

    // Compute distinct emit slots for `ToOut` (and `HeadTerm`s for direct `ToHead`).
    let mut emit_slots: Vec<usize> = Vec::new();
    let mut term_at: Vec<Option<usize>> = Vec::with_capacity(sink_out.len());
    for term in sink_out {
        match *term {
            TermPlan::Slot(s) => {
                let idx = if let Some(i) = emit_slots.iter().position(|&x| x == s) {
                    i
                } else {
                    emit_slots.push(s);
                    emit_slots.len() - 1
                };
                term_at.push(Some(idx));
            }
            TermPlan::Const(_) => term_at.push(None),
            TermPlan::Cat(..) => return Ok(false),
        }
    }
    if emit_slots.is_empty() {
        emit_slots.push(0);
    }

    // Step 3: Materialize `InBlock` handles and `Cell<[u64; 2]>` counters with lifetimes spanning `parts`.
    let mut in_blocks: Vec<Option<rerail_logic_core::code_rule_dsl::facts::rows::InBlock>> =
        vec![None; p.ops.len()];
    for (idx, pk) in probe_plans.iter().enumerate() {
        if let Some(ProbePlanKind::ByValue { inp_idx, .. } | ProbePlanKind::Group { inp_idx, .. }) = pk {
            let ib = ctx.inputs[*inp_idx].rows.in_one_block_unlinked();
            if ib.is_none() {
                return Ok(false);
            }
            in_blocks[idx] = ib;
        }
    }
    let group_seen: Vec<Cell<[u64; 2]>> = (0..p.ops.len()).map(|_| Cell::new([0, 0])).collect();

    // Direct `Emit<ToHead>` (`HeadOut`) when writing into an empty non-lattice head with no overflow-risk `Sum` agg:
    // eliminates the `Out` buffer allocation, the chunk readback copy, and the second dedup hash table!
    let direct_head = match &p.sink {
        SinkPlan::Head { head, out: terms, .. } if !has_sum_agg && !terms.is_empty() => {
            if ctx.locals.get(*head).is_some_and(|l| l.n == 0 && !l.is_lattice() && l.k == terms.len()) {
                let init_cap = (scan_hi - scan_lo).clamp(64, 4096) as usize;
                FactsPart::for_writes_with_room(terms.len(), init_cap, 0).ok().map(|part| {
                    let head_terms: Vec<HeadTerm> = terms
                        .iter()
                        .map(|t| match *t {
                            TermPlan::Slot(s) => HeadTerm::Slot(s),
                            TermPlan::Const(v) => HeadTerm::Const(v),
                            TermPlan::Cat(..) => unreachable!(),
                        })
                        .collect();
                    (*head, part, head_terms)
                })
            } else {
                None
            }
        }
        _ => None,
    };

    if let Some((head, part, head_terms)) = direct_head {
        let mut seen = Seen::default();
        let room = ctx.locals.get(head).map_or(usize::MAX, |l| l.row_cap as usize);
        let (ran_ok, written, was_full) = {
            let parts = build_parts(ctx, pi, scan_src, scan_lo, scan_hi, &probe_plans, &in_blocks, &group_seen)?;
            debug_assert_eq!(names(&parts), expected_names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
            let counts: [Cell<u64>; STEPS_MOST] = Default::default();
            let head_out = HeadOut::new(
                head_terms,
                &part.facts().block,
                &part.rel().rows,
                0,
                &mut seen,
                None,
                HeadDedup::Tabled,
                false,
                room,
            );
            let emit_setup = EmitSetup::<ToHead> { slots: emit_slots, out: &head_out };
            let ok = run_site(&parts, &counts, &(), &emit_setup);
            (ok, head_out.len(), head_out.full())
        };
        if !ran_ok {
            return Ok(false);
        }
        if written > 0 {
            // SAFETY: `HeadOut` reserved and wrote rows `0..written` into `part`.
            unsafe { part.written_more(written) };
            if let Some(loc) = ctx.locals.get_mut(head) {
                loc.append_fresh_part(part, written);
            }
        }
        if was_full
            && let Some(loc) = ctx.locals.get_mut(head)
        {
            loc.capped = true;
        }
        if let SinkPlan::Head { emit, .. } = &p.sink {
            ctx.at.count().run(*emit);
        }
        AOT_HITS.fetch_add(1, Ordering::Relaxed);
        return Ok(true);
    }

    // Standard `Emit<ToOut>` path (multi-rule / recursive heads, lattice heads, `Sum` aggs, or `SinkPlan::Stream`).
    let out = Out::new(emit_slots.len(), (scan_hi - scan_lo).clamp(16, 4096) as usize);
    let (ran_ok, any_over) = {
        let parts = build_parts(ctx, pi, scan_src, scan_lo, scan_hi, &probe_plans, &in_blocks, &group_seen)?;
        debug_assert_eq!(names(&parts), expected_names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        let counts: [Cell<u64>; STEPS_MOST] = Default::default();
        let emit = EmitSetup::<ToOut> { slots: emit_slots.clone(), out: &out };
        let ok = run_site(&parts, &counts, &(), &emit);
        let over = has_sum_agg && parts.iter().any(|pt| matches!(pt, Part::Agg(a) if agg_over(a)));
        (ok, over)
    };

    if !ran_ok || any_over {
        return Ok(false);
    }

    AOT_HITS.fetch_add(1, Ordering::Relaxed);

    // Step 4: Drain `out` in contiguous CHUNK-sized column batches directly into `p.sink`.
    let total = out.len();
    if total == 0 {
        if let SinkPlan::Head { emit, .. } = &p.sink {
            ctx.at.count().run(*emit);
        }
        return Ok(true);
    }

    let n_emit_cols = emit_slots.len();
    let mut col_bufs: Vec<[i64; CHUNK]> = vec![[0i64; CHUNK]; n_emit_cols];

    match &p.sink {
        SinkPlan::Head { head, out: terms, emit } => {
            let head = *head;
            let k = terms.len();
            let is_lat = ctx.locals.get(head).is_some_and(rerail_exec::local::LocalRel::is_lattice);
            if !is_lat && k > 0 {
                // Batched columnar dedup + single `Rows::extend_from_slice` per chunk.
                let mut const_cols: Vec<(usize, [i64; CHUNK])> = Vec::new();
                for (ci, term) in terms.iter().enumerate() {
                    if let TermPlan::Const(v) = *term {
                        const_cols.push((ci, [v; CHUNK]));
                    }
                }
                let mut at = 0usize;
                while at < total {
                    let len = (total - at).min(CHUNK);
                    for (c, buf) in col_bufs.iter_mut().enumerate().take(n_emit_cols) {
                        out.read(c, at, &mut buf[..len]);
                    }
                    let mut slices: Vec<&[i64]> = Vec::with_capacity(k);
                    let mut cc_pos = 0usize;
                    for slot in term_at.iter().take(k) {
                        if let Some(ei) = *slot {
                            slices.push(&col_bufs[ei][..len]);
                        } else {
                            slices.push(&const_cols[cc_pos].1[..len]);
                            cc_pos += 1;
                        }
                    }
                    if let Some(loc) = ctx.locals.get_mut(head) {
                        loc.push_dense_unique(&slices, len);
                    }
                    at += len;
                }
            } else {
                let mut row = [0i64; 32];
                let mut dyn_row = if k > 32 { vec![0i64; k] } else { Vec::new() };
                let mut at = 0usize;
                while at < total {
                    let len = (total - at).min(CHUNK);
                    for (c, buf) in col_bufs.iter_mut().enumerate().take(n_emit_cols) {
                        out.read(c, at, &mut buf[..len]);
                    }
                    #[allow(clippy::needless_range_loop)]
                    for r in 0..len {
                        let dst_row: &mut [i64] = if k <= 32 { &mut row[..k] } else { &mut dyn_row[..k] };
                        for (ci, term) in terms.iter().enumerate() {
                            dst_row[ci] = match (term, term_at[ci]) {
                                (_, Some(ei)) => col_bufs[ei][r],
                                (TermPlan::Const(v), None) => *v,
                                _ => 0,
                            };
                        }
                        if is_lat {
                            let at_ref = &*ctx.at;
                            if let Some(loc) = ctx.locals.get_mut(head) {
                                loc.fold_row(dst_row, &|c| at_ref.text(c));
                            }
                        } else if let Some(loc) = ctx.locals.get_mut(head) {
                            loc.push_unique(dst_row);
                        }
                    }
                    at += len;
                }
            }
            ctx.at.count().run(*emit);
        }
        SinkPlan::Stream { consumer, out: terms, target_binds, target_consts, target_tests } => {
            let consumer = *consumer;
            let c_slots = ctx.plan.pipelines[consumer].nslots;
            let k = terms.len();
            let mut next = ChunkBuf::new(c_slots);
            let mut out_lane = 0usize;
            let mut row = [0i64; 32];
            let mut dyn_row = if k > 32 { vec![0i64; k] } else { Vec::new() };
            let mut at = 0usize;
            while at < total {
                let len = (total - at).min(CHUNK);
                for (c, buf) in col_bufs.iter_mut().enumerate().take(n_emit_cols) {
                    out.read(c, at, &mut buf[..len]);
                }
                #[allow(clippy::needless_range_loop)]
                for r in 0..len {
                    let dst_row: &mut [i64] = if k <= 32 { &mut row[..k] } else { &mut dyn_row[..k] };
                    for (ci, term) in terms.iter().enumerate() {
                        dst_row[ci] = match (term, term_at[ci]) {
                            (_, Some(ei)) => col_bufs[ei][r],
                            (TermPlan::Const(v), None) => *v,
                            _ => 0,
                        };
                    }
                    if !target_consts.iter().all(|&(c, v)| dst_row[c] == v) {
                        continue;
                    }
                    if !target_tests.iter().all(|&(a, b)| dst_row[a] == dst_row[b]) {
                        continue;
                    }
                    let dst = next.as_chunk_mut();
                    for &(col, slot) in target_binds {
                        dst.set(slot, out_lane, dst_row[col]);
                    }
                    dst.set_live(out_lane);
                    out_lane += 1;
                    if out_lane == CHUNK {
                        run_steps(ctx, consumer, 1, next.as_chunk_mut(), jit)?;
                        next.as_chunk_mut().clear();
                        out_lane = 0;
                    }
                }
                at += len;
            }
            if out_lane > 0 {
                run_steps(ctx, consumer, 1, next.as_chunk_mut(), jit)?;
            }
        }
    }

    Ok(true)
}

#[allow(clippy::too_many_arguments)]
fn build_parts<'a, R: RunAt + ?Sized>(
    ctx: &'a ConeRuntimeCtx<'_, R>,
    pi: usize,
    scan_src: ScanSrc,
    scan_lo: u32,
    scan_hi: u32,
    probe_plans: &[Option<ProbePlanKind>],
    in_blocks: &'a [Option<rerail_logic_core::code_rule_dsl::facts::rows::InBlock>],
    group_seen: &'a [Cell<[u64; 2]>],
) -> anyhow::Result<Vec<Part<'a>>> {
    let p = &ctx.plan.pipelines[pi];
    let mut parts: Vec<Part<'_>> = Vec::with_capacity(p.ops.len());
    let mut bound_slots: Vec<usize> = Vec::new();

    // Op 0: Scan<OneRun>
    if let OpPlan::Scan { binds, consts, tests, .. } = &p.ops[0] {
        let scan = match scan_src {
            ScanSrc::Input(i) => {
                let rel = &ctx.inputs[i];
                build_scan(&rel.rows, scan_lo, scan_hi, &rel.dead, binds, consts, tests)
            }
            ScanSrc::HeadFull(h) | ScanSrc::HeadDelta(h) => {
                let loc = ctx.locals.get(h).expect("checked");
                build_scan(&loc.rows, scan_lo, scan_hi, &loc.dead, binds, consts, tests)
            }
            ScanSrc::Streamed => unreachable!(),
        };
        for &(_, s) in binds {
            if !bound_slots.contains(&s) {
                bound_slots.push(s);
            }
        }
        parts.push(Part::Scan(Scans::OneRun(scan)));
    }

    // Ops 1..
    for (op_i, op) in p.ops.iter().enumerate().skip(1) {
        match op {
            OpPlan::Probe { keys, binds, tests, range, neg, semi, .. } => {
                let pk = probe_plans[op_i].expect("checked");
                let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                if *neg || *semi {
                    let (kv, all_cols, prog, _) = build_probe_cols_prog(keys, &[], tests, None);
                    let keyed = build_keyed(
                        ctx,
                        pk,
                        &in_blocks[op_i],
                        &group_seen[op_i],
                        &key_cols,
                        kv,
                        all_cols,
                        prog,
                        None,
                        *range,
                    )?;
                    parts.push(if *neg { Part::Anti(keyed) } else { Part::Semi(keyed) });
                } else {
                    let (kv, all_cols, prog, _) = build_probe_cols_prog(keys, binds, tests, None);
                    let carry = bound_slots.clone();
                    let keyed = build_keyed(
                        ctx,
                        pk,
                        &in_blocks[op_i],
                        &group_seen[op_i],
                        &key_cols,
                        kv,
                        all_cols,
                        prog,
                        Some(carry),
                        *range,
                    )?;
                    for &(_, s) in binds {
                        if !bound_slots.contains(&s) {
                            bound_slots.push(s);
                        }
                    }
                    parts.push(Part::Probe(keyed));
                }
            }
            OpPlan::Agg { kind, keys, col, tests, bound, out, bind, .. } => {
                let pk = probe_plans[op_i].expect("checked");
                let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let agg_kind_u32 = match kind {
                    AggKind::Count => 0u32,
                    AggKind::Sum => 1u32,
                    AggKind::Min => 2u32,
                    AggKind::Max => 3u32,
                    _ => anyhow::bail!("unsupported agg kind"),
                };
                let extra = if agg_kind_u32 == 0 { None } else { *col };
                let (kv, all_cols, prog, col_idx) = build_probe_cols_prog(keys, &[], tests, extra);
                let agg_bound = bound.map(|(k, strict)| (to_val(k), strict));
                let agg_part = build_agg_keyed(
                    ctx,
                    pk,
                    &in_blocks[op_i],
                    &group_seen[op_i],
                    &key_cols,
                    kv,
                    all_cols,
                    prog,
                    agg_kind_u32,
                    col_idx,
                    *bind,
                    *out,
                    agg_bound,
                )?;
                if *bind && !bound_slots.contains(out) {
                    bound_slots.push(*out);
                }
                parts.push(Part::Agg(agg_part));
            }
            OpPlan::Eq { a, b } => parts.push(Part::Filter(build_filter(to_read(*a), to_read(*b), 0))),
            OpPlan::Ne { a, b } => parts.push(Part::Filter(build_filter(to_read(*a), to_read(*b), 1))),
            OpPlan::Lt { a, b, or_eq } => {
                parts.push(Part::Filter(build_filter(to_read(*a), to_read(*b), if *or_eq { 3 } else { 2 })))
            }
            OpPlan::Doc { a, b, eq } => {
                parts.push(Part::Filter(build_filter(to_doc_read(*a), to_doc_read(*b), if *eq { 0 } else { 1 })))
            }
            OpPlan::Let { out, src } => {
                if !bound_slots.contains(out) {
                    bound_slots.push(*out);
                }
                parts.push(Part::Map(MapSetup { binds: vec![(to_read(*src), *out)] }));
            }
            OpPlan::DocOf { out, n, bind: true } => {
                if !bound_slots.contains(out) {
                    bound_slots.push(*out);
                }
                parts.push(Part::Map(MapSetup { binds: vec![(to_doc_read(*n), *out)] }));
            }
            _ => anyhow::bail!("unsupported op in AOT build_parts"),
        }
    }

    Ok(parts)
}

fn build_keyled_read<'a, R: RunAt + ?Sized>(
    ctx: &'a ConeRuntimeCtx<'_, R>,
    pk: ProbePlanKind,
    key_cols: &[usize],
    all_cols: Vec<usize>,
) -> anyhow::Result<KeyLedRead<'a>> {
    match pk {
        ProbePlanKind::InputLying { inp_idx } => {
            let rel = &ctx.inputs[inp_idx];
            let (lo, hi, ref ord) = rel.lying[0];
            let perm = make_perm(ord, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let fences: &[i64] = ctx.input_lying_fences[inp_idx].first().map_or(&[], Vec::as_slice);
            let run = Run { ids: Ids::Rows(lo, hi), fences, prints: &[], printed: 0 };
            Ok(KeyLedRead::new(run, ord.clone(), perm, all_cols, segs_of(&rel.rows), Dead::bits(&rel.dead)))
        }
        ProbePlanKind::InputOrder { inp_idx, ord_idx } => {
            let rel = &ctx.inputs[inp_idx];
            let ord = &ctx.input_orders[inp_idx][ord_idx];
            let perm = make_perm(&ord.cols, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let run = Run {
                ids: Ids::List(ord.ids()),
                fences: ord.fences(),
                prints: ord.prints(),
                printed: ord.printed,
            };
            Ok(KeyLedRead::new(run, ord.cols.clone(), perm, all_cols, segs_of(&rel.rows), Dead::bits(&rel.dead)))
        }
        ProbePlanKind::LocalOrder { head, ord_idx } => {
            let loc = ctx.locals.get(head).expect("local head");
            let ord = &loc.orders[ord_idx];
            let perm = make_perm(&ord.cols, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let run = Run {
                ids: Ids::List(ord.ids()),
                fences: ord.fences(),
                prints: ord.prints(),
                printed: ord.printed,
            };
            Ok(KeyLedRead::new(run, ord.cols.clone(), perm, all_cols, segs_of(&loc.rows), Dead::bits(&loc.dead)))
        }
        _ => anyhow::bail!("expected key-led probe plan"),
    }
}

#[allow(clippy::too_many_arguments)]
fn build_keyed<'a, R: RunAt + ?Sized>(
    ctx: &'a ConeRuntimeCtx<'_, R>,
    pk: ProbePlanKind,
    in_block: &'a Option<rerail_logic_core::code_rule_dsl::facts::rows::InBlock>,
    group_seen: &'a Cell<[u64; 2]>,
    key_cols: &[usize],
    kv: Vec<(Val, usize)>,
    all_cols: Vec<usize>,
    prog: RowProg,
    carry: Option<Vec<usize>>,
    range: Option<RangePlan>,
) -> anyhow::Result<Keyed<'a, SLOTS>> {
    if let Some(r) = range {
        let read = build_keyled_read(ctx, pk, key_cols, all_cols)?;
        let mut ends: Vec<Val> = Vec::with_capacity(2);
        let lo_spec = r.lo.map(|(k, inc)| {
            let idx = ends.len();
            ends.push(to_val(k));
            (idx, inc)
        });
        let hi_spec = r.hi.map(|(k, inc)| {
            let idx = ends.len();
            ends.push(to_val(k));
            (idx, inc)
        });
        let ranged = KeyLedRanged::new(read, r.col, lo_spec, hi_spec);
        let probe = ProbeSetup::over(ranged, kv, prog).bounded(ends);
        return Ok(Keyed::Ranged(match carry {
            Some(c) => probe.carrying(c),
            None => probe,
        }));
    }
    let keyed = match pk {
        ProbePlanKind::ByValue { inp_idx, key_col } => {
            let rel = &ctx.inputs[inp_idx];
            let ib = in_block.as_ref().expect("in_block");
            let ix = ib
                .relation()
                .find_node_index(rerail_blocks::relation::NODE_ROWS, key_col, ib.rows)
                .ok_or_else(|| anyhow::anyhow!("missing NODE_ROWS index"))?;
            let ni = ib.relation().node_index(ix);
            let segs = segs_of(&rel.rows);
            let probe = ProbeSetup::over(ByValueRead::new(ni, all_cols, segs), kv, prog);
            Keyed::ByValue(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
        ProbePlanKind::Group { inp_idx, idx_num } => {
            let rel = &ctx.inputs[inp_idx];
            let ib = in_block.as_ref().expect("in_block");
            let r = ib.relation();
            let probe = ProbeSetup::over(GroupRead::new(r, Some(idx_num), &all_cols, &rel.dead, group_seen), kv, prog);
            Keyed::Group(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
        ProbePlanKind::InputLying { .. } | ProbePlanKind::InputOrder { .. } | ProbePlanKind::LocalOrder { .. } => {
            let read = build_keyled_read(ctx, pk, key_cols, all_cols)?;
            let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
            Keyed::Search(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
    };
    Ok(keyed)
}

#[allow(clippy::too_many_arguments)]
fn build_agg_keyed<'a, R: RunAt + ?Sized>(
    ctx: &'a ConeRuntimeCtx<'_, R>,
    pk: ProbePlanKind,
    in_block: &'a Option<rerail_logic_core::code_rule_dsl::facts::rows::InBlock>,
    group_seen: &'a Cell<[u64; 2]>,
    key_cols: &[usize],
    kv: Vec<(Val, usize)>,
    all_cols: Vec<usize>,
    prog: RowProg,
    kind: u32,
    col: Option<usize>,
    bind: bool,
    slot: usize,
    bound: Option<(Val, bool)>,
) -> anyhow::Result<AggKeyed<'a, SLOTS>> {
    match pk {
        ProbePlanKind::ByValue { inp_idx, key_col } => {
            let rel = &ctx.inputs[inp_idx];
            let ib = in_block.as_ref().expect("in_block");
            let ix = ib
                .relation()
                .find_node_index(rerail_blocks::relation::NODE_ROWS, key_col, ib.rows)
                .ok_or_else(|| anyhow::anyhow!("missing NODE_ROWS index"))?;
            let ni = ib.relation().node_index(ix);
            let probe = ProbeSetup::over(ByValueRead::new(ni, all_cols, segs_of(&rel.rows)), kv, prog);
            Ok(AggKeyed::ByValue(AggSetup {
                probe,
                kind,
                col,
                bind,
                slot,
                over: Default::default(),
                bound,
                folds: Default::default(),
            }))
        }
        ProbePlanKind::Group { inp_idx, idx_num } => {
            let rel = &ctx.inputs[inp_idx];
            let ib = in_block.as_ref().expect("in_block");
            let probe = ProbeSetup::over(
                GroupRead::new(ib.relation(), Some(idx_num), &all_cols, &rel.dead, group_seen),
                kv,
                prog,
            );
            Ok(AggKeyed::Group(AggSetup {
                probe,
                kind,
                col,
                bind,
                slot,
                over: Default::default(),
                bound,
                folds: Default::default(),
            }))
        }
        ProbePlanKind::InputLying { .. } | ProbePlanKind::InputOrder { .. } | ProbePlanKind::LocalOrder { .. } => {
            let read = build_keyled_read(ctx, pk, key_cols, all_cols)?;
            let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
            Ok(AggKeyed::Search(AggSetup {
                probe,
                kind,
                col,
                bind,
                slot,
                over: Default::default(),
                bound,
                folds: Default::default(),
            }))
        }
    }
}
