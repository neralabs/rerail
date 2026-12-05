//! AOT `BUILT` monomorphic join-class fast-path dispatcher (`rerail_join_classes::class::run_site`).
//!
//! Lowers any eligible `PipelinePlan` (whose operators map cleanly onto `rerail_join_classes::parts::Part` and whose
//! part-name sequence is present in `rerail_join_classes::classes::BUILT`) directly into zero-copy views over
//! `HeldRel::rows` and `LocalRel::rows` / `LocalOrder`, executes the pre-compiled monomorphic `jc_*` loop into an
//! `Out` buffer, and drains it into `LocalRel` (or streams chunks into `SinkPlan::Stream`).
//!
//! Anything outside `BUILT` (or using `HeldView`, `Cat`/`Split`/`Func`/`Agg`/`StrJoin`, ranged probes, or non-initial
//! `HeadDelta` probes) returns `Ok(false)` immediately so the generic/JIT chunk runner executes it.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use rerail_exec::local::LocalOrder;
use rerail_exec::pipeline::{
    CHUNK, ChunkBuf, JitRegistry, KeyPlan, OpPlan, ProbeSrc, ScanSrc, SinkPlan, TermPlan,
};
use rerail_exec::plan_at::held::HeldRel;
use rerail_exec::RunAt;
use rerail_join_classes::class::{SLOTS, built, names, run_site};
use rerail_join_classes::parts::{
    ByValueRead, Dead, EmitSetup, FilterSetup, GroupRead, Ids, KeyLedRead, KeyLedSearch, Keyed, OneRunRows, Out, Part,
    ProbeSetup, Run, STEPS_MOST, ScanSetup, Scans, Segs, ToOut, Val,
};
use rerail_join_forms::Form;
use rerail_jp_rowprog::{Bind, Read, RowProg, Src};
use rerail_logic_core::code_rule_dsl::facts::rows::Rows;

use crate::runner::{ConeRuntimeCtx, run_steps};

static AOT_HITS: AtomicU64 = AtomicU64::new(0);
static AOT_ENABLED: AtomicBool = AtomicBool::new(true);

/// Enables or disables AOT `BUILT` fast-path dispatch (enabled by default; toggleable for A/B benchmarks).
pub fn set_enabled(on: bool) {
    AOT_ENABLED.store(on, Ordering::Relaxed);
}

/// Total number of pipeline executions dispatched through pre-compiled monomorphic `BUILT` classes.
pub fn aot_hits() -> u64 {
    AOT_HITS.load(Ordering::Relaxed)
}

/// Resets the AOT `BUILT` hit counter (useful for benchmarks/tests).
pub fn reset_aot_hits() {
    AOT_HITS.store(0, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
enum ProbePlanKind {
    ByValue { inp_idx: usize, key_col: u16 },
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

/// Builds a `FilterSetup` for a single binary comparison (`Eq`, `Ne`, `Lt`, `Le`).
fn build_filter(a: KeyPlan, b: KeyPlan, cmp: u32) -> FilterSetup {
    let prog = RowProg {
        cols: vec![to_read(a)],
        pars: vec![to_read(b)],
        ops: vec![[0, 0, 0x8000_0000, cmp | (64 << 8)]],
        last: Some(0),
        ..RowProg::default()
    };
    FilterSetup::new(prog)
}

/// Builds the column list (`[key_cols..., extra_cols...]`) and `RowProg` for a `Probe` / `Semi` / `Anti` op.
fn build_probe_cols_prog(
    keys: &[(usize, KeyPlan)],
    binds: &[(usize, usize)],
    tests: &[(usize, usize)],
) -> (Vec<(Val, usize)>, Vec<usize>, RowProg) {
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
    (kv, all_cols, prog)
}

/// Returns `true` if `rel.lying` is a single sorted run covering `0..rel.n` whose leading columns answer `key_cols`.
fn single_lying_answers(rel: &HeldRel, key_cols: &[usize]) -> bool {
    if rel.lying.len() != 1 || key_cols.is_empty() {
        return false;
    }
    let (lo, hi, ref ord) = rel.lying[0];
    lo == 0
        && hi as usize == rel.n
        && ord.len() >= key_cols.len()
        && key_cols.iter().all(|c| ord[..key_cols.len()].contains(c))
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
    // Check sink terms: AOT Out transfers raw i64 slots/consts (no Cat string interning in sink).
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

    // Step 2: Validate every subsequent op and prepare/sync any `LocalOrder`s BEFORE taking immutable borrows of `ctx`.
    let mut probe_plans: Vec<Option<ProbePlanKind>> = Vec::with_capacity(p.ops.len());
    probe_plans.push(None); // op 0 is Scan
    let mut expected_names: Vec<&'static str> = Vec::with_capacity(p.ops.len());
    expected_names.push("Scan<OneRun>");

    // Clone minimal op metadata for pre-syncing orders without holding an immutable borrow of `ctx.plan` while mutating
    // `ctx.input_orders` / `ctx.locals` (note `ctx.plan` is `&ConePlan`, disjoint from `ctx.input_orders`/`ctx.locals`).
    for op in &p.ops[1..] {
        match op {
            OpPlan::Probe { src, form, keys, range: None, neg, semi, .. } => {
                if keys.is_empty() {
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
                let (pk, form_name) = match *src {
                    ProbeSrc::Input(inp_idx) => {
                        let rel = &ctx.inputs[inp_idx];
                        if rel.view.is_some() || rel.k == 0 {
                            return Ok(false);
                        }
                        if rel.n == 0 {
                            // Empty input: inner/semi yields 0 rows immediately; anti passes all rows (handle via generic
                            // or short-circuit inner/semi right now!).
                            if kind_str != "Anti" {
                                return Ok(true);
                            }
                            return Ok(false);
                        }
                        // Prefer ByValue (`NODE_ROWS`) if present.
                        let by_val = *form == Form::ByValue
                            && key_cols.len() == 1
                            && rel.ndead == 0
                            && rel
                                .rows
                                .in_one_block_unlinked()
                                .filter(|b| b.rows as usize == rel.n)
                                .is_some_and(|ib| {
                                    ib.relation()
                                        .find_node_index(rerail_blocks::relation::NODE_ROWS, key_cols[0] as u16, ib.rows)
                                        .is_some()
                                });
                        if by_val {
                            (ProbePlanKind::ByValue { inp_idx, key_col: key_cols[0] as u16 }, "ByValue")
                        } else {
                            // Next prefer Group (block hash index) if present.
                            let c16: Vec<u16> = key_cols.iter().map(|&c| c as u16).collect();
                            let grp = (*form == Form::Group && rel.ndead == 0)
                                .then(|| {
                                    rel.rows
                                        .in_one_block_unlinked()
                                        .filter(|b| b.rows as usize == rel.n)
                                        .and_then(|ib| ib.relation().find_index_from(&c16, 0, ib.rows))
                                })
                                .flatten();
                            if let Some(idx_num) = grp {
                                (ProbePlanKind::Group { inp_idx, idx_num }, "Group")
                            } else if single_lying_answers(rel, &key_cols) {
                                // Ensure fence keys (`FENCE = 64` stride) are built once for this lying run.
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
                                (ProbePlanKind::InputLying { inp_idx }, "Search<KeyLed>")
                            } else {
                                // Ensure/sync a fenced key-led `LocalOrder` on this input.
                                let orders = &mut ctx.input_orders[inp_idx];
                                let ord_idx = if let Some(oi) =
                                    orders.iter().position(|o| o.hashed == 0 && o.answers(&key_cols))
                                {
                                    oi
                                } else {
                                    let mut cols = key_cols.clone();
                                    for c in 0..rel.k {
                                        if !cols.contains(&c) {
                                            cols.push(c);
                                        }
                                    }
                                    let mut o = LocalOrder::key_led_with_keys(cols, key_cols.len());
                                    o.sync(&rel.rows, rel.k, rel.n as u32);
                                    orders.push(o);
                                    orders.len() - 1
                                };
                                (ProbePlanKind::InputOrder { inp_idx, ord_idx }, "Search<KeyLed>")
                            }
                        }
                    }
                    ProbeSrc::HeadFull(h) => {
                        let in_rec = ctx.in_recursive;
                        let Some(loc) = ctx.locals.get_mut(h) else {
                            if kind_str != "Anti" {
                                return Ok(true);
                            }
                            return Ok(false);
                        };
                        if loc.k == 0 {
                            return Ok(false);
                        }
                        let limit = if in_rec { loc.round_start } else { loc.n };
                        if limit == 0 {
                            if kind_str != "Anti" {
                                return Ok(true);
                            }
                            return Ok(false);
                        }
                        let ord_idx = loc.ensure_order_upto(&key_cols, false, limit);
                        if loc.orders[ord_idx].upto > limit {
                            return Ok(false);
                        }
                        (ProbePlanKind::LocalOrder { head: h, ord_idx }, "Search<KeyLed>")
                    }
                    ProbeSrc::HeadDelta(h) => {
                        // Only use full LocalOrder when delta covers 0..limit; later semi-naive rounds with HeadDelta
                        // probes fall back to the generic runner (which filters by id_range).
                        let in_rec = ctx.in_recursive;
                        let Some(loc) = ctx.locals.get_mut(h) else {
                            if kind_str != "Anti" {
                                return Ok(true);
                            }
                            return Ok(false);
                        };
                        let limit = if in_rec { loc.round_start } else { loc.n };
                        if loc.k == 0 || loc.delta != (0, limit) {
                            return Ok(false);
                        }
                        if limit == 0 {
                            if kind_str != "Anti" {
                                return Ok(true);
                            }
                            return Ok(false);
                        }
                        let ord_idx = loc.ensure_order_upto(&key_cols, false, limit);
                        if loc.orders[ord_idx].upto > limit {
                            return Ok(false);
                        }
                        (ProbePlanKind::LocalOrder { head: h, ord_idx }, "Search<KeyLed>")
                    }
                };
                probe_plans.push(Some(pk));
                expected_names.push(match (kind_str, form_name) {
                    ("Probe", "ByValue") => "Probe<ByValue>",
                    ("Probe", "Group") => "Probe<Group>",
                    ("Probe", "Search<KeyLed>") => "Probe<Search<KeyLed>>",
                    ("Semi", "ByValue") => "Semi<ByValue>",
                    ("Semi", "Group") => "Semi<Group>",
                    ("Semi", "Search<KeyLed>") => "Semi<Search<KeyLed>>",
                    ("Anti", "ByValue") => "Anti<ByValue>",
                    ("Anti", "Group") => "Anti<Group>",
                    ("Anti", "Search<KeyLed>") => "Anti<Search<KeyLed>>",
                    _ => return Ok(false),
                });
            }
            OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } => {
                probe_plans.push(None);
                expected_names.push("Filter");
            }
            _ => return Ok(false),
        }
    }

    // Fast pre-check against `BUILT` before allocating any `Part` setups!
    if !built(&expected_names) {
        return Ok(false);
    }

    // Compute distinct emit slots for `Out`.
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

    // Execute the monomorphic BUILT class in a block scope so all immutable borrows of `ctx` end before draining `out`.
    let out = Out::new(emit_slots.len(), (scan_hi - scan_lo).clamp(16, 4096) as usize);
    let ran_ok = {
        let mut parts: Vec<Part<'_>> = Vec::with_capacity(p.ops.len());
        // Track slots bound so far so every Probe carries only live slots.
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
                OpPlan::Probe { keys, binds, tests, neg, semi, .. } => {
                    let pk = probe_plans[op_i].expect("checked");
                    let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                    if *neg || *semi {
                        let (kv, all_cols, prog) = build_probe_cols_prog(keys, &[], tests);
                        let keyed = build_keyed(ctx, pk, &in_blocks[op_i], &group_seen[op_i], &key_cols, kv, all_cols, prog, None)?;
                        parts.push(if *neg { Part::Anti(keyed) } else { Part::Semi(keyed) });
                    } else {
                        let (kv, all_cols, prog) = build_probe_cols_prog(keys, binds, tests);
                        let carry = bound_slots.clone();
                        let keyed = build_keyed(ctx, pk, &in_blocks[op_i], &group_seen[op_i], &key_cols, kv, all_cols, prog, Some(carry))?;
                        for &(_, s) in binds {
                            if !bound_slots.contains(&s) {
                                bound_slots.push(s);
                            }
                        }
                        parts.push(Part::Probe(keyed));
                    }
                }
                OpPlan::Eq { a, b } => parts.push(Part::Filter(build_filter(*a, *b, 0))),
                OpPlan::Ne { a, b } => parts.push(Part::Filter(build_filter(*a, *b, 1))),
                OpPlan::Lt { a, b, or_eq } => parts.push(Part::Filter(build_filter(*a, *b, if *or_eq { 3 } else { 2 }))),
                _ => return Ok(false),
            }
        }

        debug_assert_eq!(names(&parts), expected_names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        let counts: [Cell<u64>; STEPS_MOST] = Default::default();
        let emit = EmitSetup::<ToOut> { slots: emit_slots.clone(), out: &out };
        run_site(&parts, &counts, &(), &emit)
    };

    if !ran_ok {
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
            let mut row = [0i64; 32];
            let mut dyn_row = if k > 32 { vec![0i64; k] } else { Vec::new() };
            let mut at = 0usize;
            while at < total {
                let len = (total - at).min(CHUNK);
                for c in 0..n_emit_cols {
                    out.read(c, at, &mut col_bufs[c][..len]);
                }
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
                for c in 0..n_emit_cols {
                    out.read(c, at, &mut col_bufs[c][..len]);
                }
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
) -> anyhow::Result<Keyed<'a, SLOTS>> {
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
        ProbePlanKind::InputLying { inp_idx } => {
            let rel = &ctx.inputs[inp_idx];
            let (lo, hi, ref ord) = rel.lying[0];
            let perm = make_perm(ord, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let fences: &[i64] = ctx.input_lying_fences[inp_idx].first().map_or(&[], Vec::as_slice);
            let run = Run { ids: Ids::Rows(lo, hi), fences, prints: &[], printed: 0 };
            let read = KeyLedRead::new(run, ord.clone(), perm, all_cols, segs_of(&rel.rows), Dead::bits(&rel.dead));
            let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
            Keyed::Search(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
        ProbePlanKind::InputOrder { inp_idx, ord_idx } => {
            let rel = &ctx.inputs[inp_idx];
            let ord = &ctx.input_orders[inp_idx][ord_idx];
            let perm = make_perm(&ord.cols, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let run = Run {
                ids: Ids::List(&ord.ids),
                fences: &ord.fences,
                prints: &ord.prints,
                printed: ord.printed,
            };
            let read = KeyLedRead::new(run, ord.cols.clone(), perm, all_cols, segs_of(&rel.rows), Dead::bits(&rel.dead));
            let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
            Keyed::Search(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
        ProbePlanKind::LocalOrder { head, ord_idx } => {
            let loc = ctx.locals.get(head).expect("local head");
            let ord = &loc.orders[ord_idx];
            let perm = make_perm(&ord.cols, key_cols).ok_or_else(|| anyhow::anyhow!("perm mismatch"))?;
            let run = Run {
                ids: Ids::List(&ord.ids),
                fences: &ord.fences,
                prints: &ord.prints,
                printed: ord.printed,
            };
            let read = KeyLedRead::new(run, ord.cols.clone(), perm, all_cols, segs_of(&loc.rows), Dead::bits(&loc.dead));
            let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
            Keyed::Search(match carry {
                Some(c) => probe.carrying(c),
                None => probe,
            })
        }
    };
    Ok(keyed)
}
