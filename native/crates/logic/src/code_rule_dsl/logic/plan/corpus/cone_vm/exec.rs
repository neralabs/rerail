//! Per-document compiled-cone VM executor (`Executor` implementation for `CompiledCone`).

use super::ir::*;
use super::store::{AggIndexData, RelStore, SmallKey, StoreKind, SymInterner};
use super::tape::{DocTape, DocTapeBuf, NO_ID, NONE, TapeCodeCache};
use crate::code_rule_dsl::facts::vtab::syntax::cones::{ExecCall, Executor};
use crate::code_rule_dsl::facts::vtab::syntax::Batch;
use crate::code_rule_dsl::facts::vtab::syntax::forms::FormRows;
use crate::code_rule_dsl::logic::profile::CarriedExt;
use crate::code_rule_dsl::logic::program_image::CmpOp;
use crate::code_rule_dsl::logic::strings;
use crate::code_rule_dsl::logic::strings::functions as sfn;
use rusqlite::types::Value as SqlVal;
use rustc_hash::FxHashMap;
use std::any::Any;
use std::sync::Arc;

/// Number of batch executions of compiled `cone_vm` executors (checked by oracle parity tests).
pub static CONE_VM_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Fast zero-alloc matcher evaluator for dynamic `StrTest` patterns (`glob`, `iglob`, `rx`, `irx`, `word`, `iword`):
/// L1 shard-local map keyed by `(op_tag, pattern_sym_id)` (zero locks, zero allocs), backed by L2 cross-batch cache
/// on `CompiledCone` so external globs/regexes (e.g. `references_include`) compile ONCE across all 65 chunks!
#[inline]
fn eval_dynamic_str_test(cone: &CompiledCone, op: &str, sid: u32, pid: u32, syms: &mut SymInterner) -> bool {
    let op_tag: u8 = match op {
        "glob" => 1,
        "iglob" => 2,
        "rx" => 3,
        "irx" => 4,
        "word" => 5,
        "iword" => 6,
        _ => 0,
    };
    if op_tag != 0 {
        let key = (op_tag, pid);
        if let Some(opt) = syms.dyn_matchers.get(&key) {
            return opt.as_ref().is_some_and(|m| m.is_match(syms.get(sid)));
        }
        let pat = syms.get(pid);
        let shared = {
            let guard = cone.dyn_matchers.read().unwrap();
            guard.get(&(op_tag, pat.to_owned())).cloned()
        };
        let compiled = match shared {
            Some(opt) => opt,
            None => {
                let pats: Vec<String> = pat.split(strings::SET_SEP).map(str::to_owned).collect();
                let m = CompiledMatcher::compile(op, &pats).ok();
                let mut guard = cone.dyn_matchers.write().unwrap();
                if guard.len() < 4096 {
                    guard.insert((op_tag, pat.to_owned()), m.clone());
                }
                m
            }
        };
        let hit = compiled.as_ref().is_some_and(|m| m.is_match(syms.get(sid)));
        syms.dyn_matchers.insert(key, compiled);
        return hit;
    }
    strings::test(op, syms.get(sid), syms.get(pid))
}

/// Output of one document inside a rayon shard (local node IDs, shard-local sym IDs).
struct DocOut {
    doc_idx: usize,
    /// Packed `nrows * width` values per exit in `CompiledCone::exit_rel_ids` order.
    exits: Vec<Vec<i64>>,
}

/// Output of one rayon shard sharing a single `SymInterner` (minimizes interning & allocations!).
struct ShardOut {
    syms: Vec<String>,
    docs: Vec<DocOut>,
}

/// Batch value produced by `CompiledCone::run` and cached in `Batch::cone_value` / `cones::HELD`.
pub struct ConeValue {
    shards: Vec<ShardOut>,
}

/// External batch input decoded once per batch (strings resolved in one batch call).
enum ExtRows {
    /// Partitioned by `file_key` (e.g. `doc`, `pkg`, `unpackaged`, `tape_error`, `*_rr_dk`).
    ByDoc(FxHashMap<i64, Vec<Vec<i64>>>),
    /// Partitioned by `doc_idx` in O(rows) via `Batch::cell_at`, with `ColType::Node` already mapped to local ID!
    ByDocIdx(Vec<Vec<Vec<i64>>>),
    /// Shared across all documents (e.g. `builtin`, `strtest_*`, `references_*`, global symbol exports):
    /// populated ONCE per worker shard!
    Global(Vec<Vec<i64>>),
}

struct BatchExternal {
    rel_id: usize,
    cols: Vec<ColType>,
    /// Batch-local strings referenced by `ColType::Sym` cells in `rows`.
    strs: Vec<String>,
    rows: ExtRows,
}

/// Per-worker execution scratch disjoint from `tape_buf` and `stores`.
struct ExecScratch {
    syms: SymInterner,
    pending: Vec<i64>,
    regs: Vec<i64>,
}

/// Reusable per-worker scratch buffers across documents in a shard (eliminates per-doc Vec/RelStore allocations!).
struct WorkerState<'a> {
    tape_cache: TapeCodeCache<'a>,
    tape_buf: DocTapeBuf,
    stores: Vec<RelStore>,
    is_static_rel: Vec<bool>,
    delta_ranges: Vec<(usize, usize)>,
    scratch: ExecScratch,
    tape_ns: u64,
    stratum_ns: Option<Vec<u64>>,
    stratum_rows: Option<Vec<u64>>,
}

impl<'a> WorkerState<'a> {
    fn new(cone: &'a CompiledCone, externals: &[BatchExternal], prof: bool) -> Self {
        let mut syms = SymInterner::default();
        for s in cone.const_strs.iter().skip(1) {
            let id = syms.intern(s);
            debug_assert!((id as usize) < cone.const_strs.len());
        }
        let mut stores: Vec<RelStore> = cone
            .rels
            .iter()
            .map(|rm| RelStore::new(rm.cols.len(), rm.store_kind, 0))
            .collect();
        let mut is_static_rel = vec![false; cone.rels.len()];
        // Populate immutable static fact tables ONCE per worker (Sym IDs already match 0..const_strs.len()!).
        for sf in &cone.static_facts {
            is_static_rel[sf.rel_id] = true;
            let st = &mut stores[sf.rel_id];
            for row in &sf.rows {
                st.insert(row);
            }
        }
        // Populate global external inputs ONCE per worker (zero per-doc re-insertion!).
        let mut row_buf = [0i64; 16];
        for ext in externals {
            let ExtRows::Global(rows) = &ext.rows else { continue };
            is_static_rel[ext.rel_id] = true;
            let st = &mut stores[ext.rel_id];
            let w = ext.cols.len();
            for src_row in rows {
                if w <= row_buf.len() {
                    for (c, &ct) in ext.cols.iter().enumerate() {
                        let v = src_row[c];
                        row_buf[c] = if ct == ColType::Sym { i64::from(syms.intern(&ext.strs[v as usize])) } else { v };
                    }
                    st.insert(&row_buf[..w]);
                } else {
                    let mut vrow = Vec::with_capacity(w);
                    for (c, &ct) in ext.cols.iter().enumerate() {
                        let v = src_row[c];
                        vrow.push(if ct == ColType::Sym { i64::from(syms.intern(&ext.strs[v as usize])) } else { v });
                    }
                    st.insert(&vrow);
                }
            }
        }
        let delta_ranges = vec![(0, 0); stores.len()];
        WorkerState {
            tape_cache: TapeCodeCache::new(&cone.tape_schema, &cone.code_tables),
            tape_buf: DocTapeBuf::default(),
            stores,
            is_static_rel,
            delta_ranges,
            scratch: ExecScratch { syms, pending: Vec::with_capacity(1024), regs: vec![0i64; 64] },
            tape_ns: 0,
            stratum_ns: prof.then(|| vec![0u64; cone.strata.len()]),
            stratum_rows: prof.then(|| vec![0u64; cone.strata.len()]),
        }
    }
}

/// Decodes all external batch reads ONCE per batch, resolving symbol atoms in one call per external.
fn load_batch_externals(cone: &CompiledCone, call: &ExecCall<'_>) -> Result<Vec<BatchExternal>, String> {
    let batch = call.batch();
    let ndocs = batch.docs.len();
    let mut out = Vec::with_capacity(cone.externals.len());
    for ext in &cone.externals {
        let Some(src) = call.read_opt(&ext.name) else {
            continue;
        };
        let nrows = src.len();
        if nrows == 0 {
            continue;
        }
        let w = ext.cols.len();
        // Collect all unique symbol atoms in this external source.
        let has_sym = ext.cols.contains(&ColType::Sym);
        let mut atom_to_idx: FxHashMap<i64, i64> = FxHashMap::default();
        let mut unique_atoms: Vec<i64> = Vec::new();
        if has_sym {
            for r in 0..nrows {
                for (c, &ct) in ext.cols.iter().enumerate() {
                    if ct == ColType::Sym {
                        let a = src.value(r, c);
                        let next_id = unique_atoms.len() as i64;
                        if atom_to_idx.entry(a).or_insert_with(|| {
                            unique_atoms.push(a);
                            next_id
                        }) == &next_id
                        {}
                    }
                }
            }
        }
        let strs = if unique_atoms.is_empty() {
            Vec::new()
        } else {
            (call.call.texts)(&unique_atoms)?
        };

        let build_row = |r: usize| -> Vec<i64> {
            let mut row = Vec::with_capacity(w);
            for (c, &ct) in ext.cols.iter().enumerate() {
                let v = src.value(r, c);
                if ct == ColType::Sym {
                    row.push(atom_to_idx[&v]);
                } else {
                    row.push(v);
                }
            }
            row
        };

        let rows = if let Some(nc) = ext.node_col {
            // Partition single-node external input by `doc_idx` in O(rows) via `batch.cell_at`, pre-converting the
            // node column to its local node ID!
            let mut by_doc: Vec<Vec<Vec<i64>>> = vec![Vec::new(); ndocs];
            let mut memo = 0u32;
            for r in 0..nrows {
                let raw_n = src.value(r, nc);
                let Some((di, low)) = batch.cell_at(raw_n, &mut memo) else { continue };
                if di >= ndocs {
                    continue;
                }
                let p = &batch.docs[di];
                let Some(local) = p.local_of(low) else { continue };
                if local >= p.len() {
                    continue;
                }
                let mut row = build_row(r);
                row[nc] = i64::from(local);
                by_doc[di].push(row);
            }
            ExtRows::ByDocIdx(by_doc)
        } else if let Some(dc) = ext.doc_col {
            let mut map: FxHashMap<i64, Vec<Vec<i64>>> = FxHashMap::default();
            for r in 0..nrows {
                let dk = src.value(r, dc);
                map.entry(dk).or_default().push(build_row(r));
            }
            ExtRows::ByDoc(map)
        } else {
            let mut all = Vec::with_capacity(nrows);
            for r in 0..nrows {
                all.push(build_row(r));
            }
            ExtRows::Global(all)
        };
        out.push(BatchExternal { rel_id: ext.rel_id, cols: ext.cols.clone(), strs, rows });
    }
    Ok(out)
}

/// Runs a `CompiledCone` on one document `doc_idx`, returning its exit rows.
fn run_doc(
    cone: &CompiledCone,
    batch: &Batch,
    doc_idx: usize,
    externals: &[BatchExternal],
    ws: &mut WorkerState<'_>,
) -> DocOut {
    let p = &batch.docs[doc_idx];
    let doc_key = i64::from(batch.docs.key(doc_idx));
    let prof_on = ws.stratum_ns.is_some();
    let t_tape = prof_on.then(std::time::Instant::now);
    let tape = DocTape::read_into(&mut ws.tape_buf, batch, doc_idx, p, doc_key, &cone.tape_schema, &mut ws.tape_cache);
    if let Some(t0) = t_tape {
        ws.tape_ns += t0.elapsed().as_nanos() as u64;
    }

    // Reset reusable per-document stores in O(|rows|) time (static fact tables stay populated!).
    let tape_n = tape.n;
    for (rid, st) in ws.stores.iter_mut().enumerate() {
        if !ws.is_static_rel[rid] {
            st.reset(tape_n);
        }
    }

    // Populate per-document external inputs (`ExtRows::Global` was already populated once per worker!).
    let mut row_buf = [0i64; 16];
    for ext in externals {
        let (rows_slice, node_already_local): (&[Vec<i64>], bool) = match &ext.rows {
            ExtRows::ByDoc(map) => match map.get(&tape.file_key) {
                Some(v) => (v.as_slice(), false),
                None => continue,
            },
            ExtRows::ByDocIdx(by_doc) => {
                let v = &by_doc[doc_idx];
                if v.is_empty() {
                    continue;
                }
                (v.as_slice(), true)
            }
            ExtRows::Global(_) => continue,
        };
        let st = &mut ws.stores[ext.rel_id];
        let w = ext.cols.len();
        for src_row in rows_slice {
            let mut valid = true;
            for (c, &ct) in ext.cols.iter().enumerate() {
                let v = src_row[c];
                let mapped = match ct {
                    ColType::Sym => i64::from(ws.scratch.syms.intern(&ext.strs[v as usize])),
                    ColType::Node if node_already_local => v,
                    ColType::Node => match p.local_of(v as u32) {
                        Some(l) if (l as usize) < tape_n => i64::from(l),
                        _ => {
                            valid = false;
                            break;
                        }
                    },
                    ColType::Int => v,
                };
                if c < row_buf.len() {
                    row_buf[c] = mapped;
                }
            }
            if valid {
                if w <= row_buf.len() {
                    st.insert(&row_buf[..w]);
                } else {
                    let mut vrow = Vec::with_capacity(w);
                    for (c, &ct) in ext.cols.iter().enumerate() {
                        let v = src_row[c];
                        vrow.push(match ct {
                            ColType::Sym => i64::from(ws.scratch.syms.intern(&ext.strs[v as usize])),
                            ColType::Node if node_already_local => v,
                            ColType::Node => i64::from(p.local_of(v as u32).unwrap_or(0)),
                            ColType::Int => v,
                        });
                    }
                    st.insert(&vrow);
                }
            }
        }
    }

    // Execute all strata in topological order (disjoint field borrows of `ws` — zero moves/allocations!).
    let stores = &mut ws.stores;
    let delta_ranges = &mut ws.delta_ranges;
    let scratch = &mut ws.scratch;
    for (si, stratum) in cone.strata.iter().enumerate() {
        let req_kinds = &cone.stratum_req_kinds[si];
        if !req_kinds.is_empty() && req_kinds.iter().all(|&k| tape.nodes_of_kind(k).is_empty()) {
            continue;
        }
        let req_rels = &cone.stratum_req_rels[si];
        if !req_rels.is_empty() && req_rels.iter().all(|&r| stores[r].is_empty()) {
            continue;
        }
        let t0 = if prof_on { Some(std::time::Instant::now()) } else { None };
        match stratum {
            StratumPlan::NonRecursive { rules, .. } => {
                for rule in rules {
                    run_rule_ops(cone, rule, &rule.ops, &tape, stores, delta_ranges, scratch);
                }
            }
            StratumPlan::Recursive { heads, seed_rules, rec_rules } => {
                for rule in seed_rules {
                    run_rule_ops(cone, rule, &rule.ops, &tape, stores, delta_ranges, scratch);
                }
                let mut d_start: Vec<usize> = vec![0; heads.len()];
                loop {
                    let mut any_new = false;
                    for (hi, &h) in heads.iter().enumerate() {
                        let end = stores[h].len();
                        delta_ranges[h] = (d_start[hi], end);
                        if d_start[hi] < end {
                            any_new = true;
                        }
                        d_start[hi] = end;
                    }
                    if !any_new {
                        break;
                    }
                    for rule in rec_rules {
                        for (d_rel, d_ops) in &rule.delta_variants {
                            let (lo, hi) = delta_ranges[*d_rel];
                            if lo >= hi {
                                continue;
                            }
                            run_rule_ops(cone, rule, d_ops, &tape, stores, delta_ranges, scratch);
                        }
                    }
                }
                for &h in heads {
                    delta_ranges[h] = (0, 0);
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                run_keyed_walk(cone, kw, &tape, stores, delta_ranges, scratch);
            }
        }
        if let (Some(t0), Some(ns)) = (t0, ws.stratum_ns.as_mut()) {
            ns[si] += t0.elapsed().as_nanos() as u64;
            if let Some(rc) = ws.stratum_rows.as_mut() {
                let heads: &[usize] = match stratum {
                    StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
                    StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
                };
                for &h in heads {
                    rc[si] += stores[h].len() as u64;
                }
            }
        }
    }

    // Extract ONLY exit relations (zero-copy `std::mem::take` for packed rows)!
    let sparse_local = tape.sparse_local;
    let mut exits = Vec::with_capacity(cone.exit_rel_ids.len());
    for &rid in &cone.exit_rel_ids {
        let st = &mut stores[rid];
        if st.kind == StoreKind::NodeBits {
            let mut packed = Vec::with_capacity(st.node_list.len());
            if sparse_local.is_empty() {
                for &n in &st.node_list {
                    packed.push(i64::from(n));
                }
            } else {
                for &n in &st.node_list {
                    packed.push(i64::from(sparse_local[n as usize]));
                }
            }
            exits.push(packed);
        } else if st.width == 0 {
            exits.push(if st.has_empty_row { vec![1] } else { Vec::new() });
        } else {
            let mut rows = std::mem::take(&mut st.rows);
            if !sparse_local.is_empty() && !rows.is_empty() {
                let cols = &cone.rels[rid].cols;
                let w = cols.len();
                if cols.contains(&ColType::Node) {
                    for row in rows.chunks_exact_mut(w) {
                        for (c, &ct) in cols.iter().enumerate() {
                            if ct == ColType::Node {
                                row[c] = i64::from(sparse_local[row[c] as usize]);
                            }
                        }
                    }
                }
            }
            exits.push(rows);
        }
    }
    DocOut { doc_idx, exits }
}

/// Stage B Specializer #1: Tight in-register keyed functional-parent walk loop (e.g., `walk` LEGB chain!).
fn run_keyed_walk(
    cone: &CompiledCone,
    kw: &KeyedWalkPlan,
    tape: &DocTape<'_>,
    stores: &mut [RelStore],
    delta_ranges: &[(usize, usize)],
    ws: &mut ExecScratch,
) {
    // 1. Run seed rules for `walk_rel`.
    for sr in &kw.seed_rules {
        run_rule_ops(cone, sr, &sr.ops, tape, stores, delta_ranges, ws);
    }
    let seed_len = stores[kw.walk_rel].len();
    if seed_len == 0 || stores[kw.step_rel].is_empty() {
        for pr in &kw.post_rules {
            run_rule_ops(cone, pr, &pr.ops, tape, stores, delta_ranges, ws);
        }
        return;
    }

    // 2. Build O(1) array step table `step_one[from] = to` (plus rare overflow `step_extra` if non-functional).
    let step_st = &stores[kw.step_rel];
    let step_w = step_st.width;
    let step_n = step_st.len();
    let mut step_one = vec![NONE; tape.n];
    let mut step_extra: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    for r in 0..step_n {
        let row = &step_st.rows[r * step_w..(r + 1) * step_w];
        let from = row[kw.step_from_col] as u32;
        let to = row[kw.step_to_col] as u32;
        if (from as usize) < tape.n {
            if step_one[from as usize] == NONE {
                step_one[from as usize] = to;
            } else {
                step_extra.entry(from).or_default().push(to);
            }
        }
    }

    // 3. Snapshot seed rows and chase parent chains in registers with zero semi-naive rounds!
    let walk_w = stores[kw.walk_rel].width;
    let seeds: Vec<i64> = if matches!(stores[kw.walk_rel].kind, StoreKind::NodeBits) {
        stores[kw.walk_rel].node_list.iter().map(|&n| i64::from(n)).collect()
    } else {
        stores[kw.walk_rel].rows.clone()
    };
    let mut cur_row = vec![0i64; walk_w];
    let mut gbuf = [0i64; 16];
    let mut worklist: Vec<Vec<i64>> = Vec::new();
    let max_depth = tape.n + 1;

    // Collect new rows into `ws.pending` (keeping `stores` immutable for zero-cost guard lookups) and dedup against
    // `seen` (`stores[kw.walk_rel]` is updated cleanly after the walk loop, or via `split_at_mut` if we want inline
    // dedup). Even better: temporarily swap out `stores[kw.walk_rel]` into a local `walk_st` so we can mutate
    // `walk_st` AND read EVERY guard store in `&stores` with ZERO aliasing and ZERO copies!
    let mut walk_st = std::mem::replace(
        &mut stores[kw.walk_rel],
        RelStore::new(0, StoreKind::Table, 0),
    );
    let can_step = |row: &[i64], stores: &[RelStore], gbuf: &mut [i64; 16]| -> bool {
        kw.step_guards.iter().any(|clause| {
            clause.pos_guards.iter().all(|(rid, cols)| {
                let st = &stores[*rid];
                if st.is_empty() {
                    return false;
                }
                for (i, &wc) in cols.iter().enumerate() {
                    gbuf[i] = row[wc];
                }
                st.contains_exact(&gbuf[..cols.len()])
            }) && clause.neg_guards.iter().all(|(rid, cols)| {
                let st = &stores[*rid];
                if st.is_empty() {
                    return true;
                }
                for (i, &wc) in cols.iter().enumerate() {
                    gbuf[i] = row[wc];
                }
                !st.contains_exact(&gbuf[..cols.len()])
            })
        })
    };

    for s_idx in 0..seed_len {
        cur_row.copy_from_slice(&seeds[s_idx * walk_w..(s_idx + 1) * walk_w]);
        let mut depth = 0usize;
        loop {
            if depth >= max_depth || !can_step(&cur_row, stores, &mut gbuf) {
                break;
            }
            depth += 1;
            let cur_s = cur_row[kw.state_col] as u32;
            if (cur_s as usize) >= tape.n {
                break;
            }
            let next_s = step_one[cur_s as usize];
            if next_s == NONE {
                break;
            }
            if !step_extra.is_empty()
                && let Some(extras) = step_extra.get(&cur_s)
            {
                for &ex in extras {
                    let mut branch = cur_row.clone();
                    branch[kw.state_col] = i64::from(ex);
                    if walk_st.insert(&branch) {
                        worklist.push(branch);
                    }
                }
            }
            cur_row[kw.state_col] = i64::from(next_s);
            if !walk_st.insert(&cur_row) {
                break;
            }
        }
        while let Some(mut branch) = worklist.pop() {
            let mut bdepth = 0usize;
            loop {
                if bdepth >= max_depth || !can_step(&branch, stores, &mut gbuf) {
                    break;
                }
                bdepth += 1;
                let cur_s = branch[kw.state_col] as u32;
                if (cur_s as usize) >= tape.n {
                    break;
                }
                let next_s = step_one[cur_s as usize];
                if next_s == NONE {
                    break;
                }
                if let Some(extras) = step_extra.get(&cur_s) {
                    for &ex in extras {
                        let mut b2 = branch.clone();
                        b2[kw.state_col] = i64::from(ex);
                        if walk_st.insert(&b2) {
                            worklist.push(b2);
                        }
                    }
                }
                branch[kw.state_col] = i64::from(next_s);
                if !walk_st.insert(&branch) {
                    break;
                }
            }
        }
    }
    stores[kw.walk_rel] = walk_st;

    for pr in &kw.post_rules {
        run_rule_ops(cone, pr, &pr.ops, tape, stores, delta_ranges, ws);
    }
}

/// Ensures every lazy `KeyIndex` and `AggIndex` referenced by `ops` is up-to-date BEFORE entering the inner loop,
/// allowing `stores` to be borrowed immutably (`&[RelStore]`) during execution!
fn prepare_indexes(ops: &[Op], stores: &mut [RelStore]) {
    for op in ops {
        match op {
            Op::ProbeRel { rel_id, delta_only: false, key_cols, eq_checks, .. } => {
                let st = &mut stores[*rel_id];
                if st.is_empty() || st.kind == StoreKind::NodeBits {
                    continue;
                }
                if key_cols.len() == st.width && eq_checks.is_empty() {
                    // Exact full-row check uses `contains_exact` directly — no KeyIndex needed!
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                st.ensure_index(key_cols);
            }
            Op::AntiRel { rel_id, key_cols, .. } => {
                let st = &mut stores[*rel_id];
                if st.is_empty() || st.kind == StoreKind::NodeBits || key_cols.is_empty() {
                    continue;
                }
                if key_cols.len() == st.width {
                    // Exact full-row lookup uses `contains_exact` directly — no index needed!
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                st.ensure_index(key_cols);
            }
            Op::AggRel { rel_id, index_key, .. } => {
                stores[*rel_id].ensure_agg_index(index_key);
            }
            Op::AggStrJoin { rel_id, key_cols, .. } => {
                let st = &mut stores[*rel_id];
                if st.is_empty() || key_cols.is_empty() {
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                st.ensure_index(key_cols);
            }
            _ => {}
        }
    }
}

/// Executes one compiled rule (or semi-naive delta variant) and flushes newly produced head rows into `stores[head_rel]`.
fn run_rule_ops(
    cone: &CompiledCone,
    rule: &RulePlan,
    ops: &[Op],
    tape: &DocTape<'_>,
    stores: &mut [RelStore],
    delta_ranges: &[(usize, usize)],
    ws: &mut ExecScratch,
) {
    // Fast skip: if any positive ScanRel/ProbeRel reads an empty relation, this rule yields 0 rows!
    for op in ops {
        match op {
            Op::ScanRel { rel_id, delta_only, .. } | Op::ProbeRel { rel_id, delta_only, .. } => {
                if *delta_only {
                    let (lo, hi) = delta_ranges[*rel_id];
                    if lo >= hi {
                        return;
                    }
                } else if stores[*rel_id].is_empty() {
                    return;
                }
            }
            Op::ScanKind { kind_id, .. } => {
                if tape.nodes_of_kind(*kind_id).is_empty() {
                    return;
                }
            }
            _ => {}
        }
    }

    prepare_indexes(ops, stores);
    if ws.regs.len() < rule.n_regs {
        ws.regs.resize(rule.n_regs, 0);
    }
    ws.pending.clear();

    eval_step(cone, ops, 0, &rule.head_args, tape, stores, delta_ranges, &mut ws.regs, &mut ws.syms, &mut ws.pending);

    let head_st = &mut stores[rule.head_rel];
    let w = head_st.width;
    if w == 0 {
        if !ws.pending.is_empty() {
            head_st.insert(&[]);
        }
    } else {
        for chunk in ws.pending.chunks_exact(w) {
            head_st.insert(chunk);
        }
    }
}

#[inline]
fn read_rc(rc: RegOrConst, regs: &[i64]) -> i64 {
    match rc {
        RegOrConst::Reg(r) => regs[r as usize],
        RegOrConst::Const(c) => c,
    }
}

#[inline]
fn apply_col_bind(cb: ColBind, val: i64, regs: &mut [i64]) -> bool {
    match cb {
        ColBind::Wild => true,
        ColBind::Bind(r) => {
            regs[r as usize] = val;
            true
        }
        ColBind::Check(rc) | ColBind::Key(rc) => val == read_rc(rc, regs),
    }
}

#[inline]
fn apply_sym_bind(cb: ColBind, s: &str, regs: &mut [i64], syms: &mut SymInterner) -> bool {
    match cb {
        ColBind::Wild => true,
        ColBind::Bind(r) => {
            regs[r as usize] = i64::from(syms.intern(s));
            true
        }
        ColBind::Check(rc) | ColBind::Key(rc) => {
            let expected = read_rc(rc, regs) as u32;
            syms.get(expected) == s
        }
    }
}

#[inline]
fn make_small_key(srcs: &[RegOrConst], regs: &[i64]) -> SmallKey {
    match srcs {
        [a] => SmallKey::One(read_rc(*a, regs)),
        [a, b] => SmallKey::Two(read_rc(*a, regs), read_rc(*b, regs)),
        [a, b, c] => SmallKey::Three(read_rc(*a, regs), read_rc(*b, regs), read_rc(*c, regs)),
        _ => SmallKey::Many(srcs.iter().map(|&rc| read_rc(rc, regs)).collect()),
    }
}

#[inline]
fn eval_expr(cone: &CompiledCone, expr: &Expr, tape: &DocTape<'_>, regs: &[i64], syms: &mut SymInterner) -> Option<i64> {
    match expr {
        Expr::Reg(r) => Some(regs[*r as usize]),
        Expr::ConstInt(n) => Some(*n),
        Expr::ConstSym(id) => Some(i64::from(*id)),
        Expr::DocOf => Some(tape.doc_key),
        Expr::TextLen(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| tape.text(n).chars().count() as i64)
        }
        Expr::NodeText(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| i64::from(syms.intern(tape.text(n))))
        }
        Expr::NodeName(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_name", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeStr(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_str", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeValue(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_value", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeOpAt(node_e, idx_e) => {
            let n = eval_expr(cone, node_e, tape, regs, syms)? as u32;
            let i = eval_expr(cone, idx_e, tape, regs, syms)?;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_op_at", Some(i))?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeOrder(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| tape.node_order(n))
        }
        Expr::DotCat(a, b) => {
            let aid = eval_expr(cone, a, tape, regs, syms)? as u32;
            let bid = eval_expr(cone, b, tape, regs, syms)? as u32;
            let astr = syms.get(aid);
            if astr.is_empty() {
                Some(i64::from(bid))
            } else {
                let bstr = syms.get(bid);
                let mut joined = String::with_capacity(astr.len() + 1 + bstr.len());
                joined.push_str(astr);
                joined.push('.');
                joined.push_str(bstr);
                Some(i64::from(syms.intern(&joined)))
            }
        }
        Expr::Concat(parts) => {
            let mut ids = [0u32; 8];
            let mut buf = String::new();
            if parts.len() <= 8 {
                for (i, p) in parts.iter().enumerate() {
                    ids[i] = eval_expr(cone, p, tape, regs, syms)? as u32;
                }
                for &id in &ids[..parts.len()] {
                    buf.push_str(syms.get(id));
                }
            } else {
                let mut v = Vec::with_capacity(parts.len());
                for p in parts {
                    v.push(eval_expr(cone, p, tape, regs, syms)? as u32);
                }
                for id in v {
                    buf.push_str(syms.get(id));
                }
            }
            Some(i64::from(syms.intern(&buf)))
        }
        Expr::InSymSet(subj, set) => {
            let id = eval_expr(cone, subj, tape, regs, syms)? as u32;
            Some(i64::from(set.contains(&id)))
        }
        Expr::StrTest { op, subject, pattern, prefilter } => {
            let sid = eval_expr(cone, subject, tape, regs, syms)? as u32;
            if !prefilter.is_empty() {
                for pf in prefilter {
                    let Some(pf_id) = eval_expr(cone, pf, tape, regs, syms) else {
                        return Some(0);
                    };
                    let pf_s = syms.get(pf_id as u32);
                    if !pf_s.is_empty()
                        && !pf_s.bytes().any(|b| {
                            matches!(
                                b,
                                b'.' | b'?'
                                    | b'*'
                                    | b'+'
                                    | b'('
                                    | b')'
                                    | b'['
                                    | b']'
                                    | b'{'
                                    | b'}'
                                    | b'|'
                                    | b'^'
                                    | b'$'
                                    | b'\\'
                            )
                        })
                        && !syms.get(sid).contains(pf_s)
                    {
                        return Some(0);
                    }
                }
            }
            let pid = eval_expr(cone, pattern, tape, regs, syms)? as u32;
            let hit = if op == "equals" {
                sid == pid
            } else {
                eval_dynamic_str_test(cone, op, sid, pid, syms)
            };
            Some(i64::from(hit))
        }
        Expr::StrTestConst { matcher, subject } => {
            let sid = eval_expr(cone, subject, tape, regs, syms)? as u32;
            Some(i64::from(matcher.is_match(syms.get(sid))))
        }
        Expr::Call { name, args, ret } => {
            let mut text_ids = [0u32; 8];
            let mut n_texts = 0usize;
            let mut nums = [0i64; 8];
            let mut n_nums = 0usize;
            for (arg_e, is_text) in args {
                let v = eval_expr(cone, arg_e, tape, regs, syms)?;
                if *is_text {
                    text_ids[n_texts] = v as u32;
                    n_texts += 1;
                } else {
                    nums[n_nums] = v;
                    n_nums += 1;
                }
            }
            let mut text_refs = [""; 8];
            for i in 0..n_texts {
                text_refs[i] = syms.get(text_ids[i]);
            }
            let val = sfn::eval(name, &text_refs[..n_texts], &nums[..n_nums]);
            match (val, ret) {
                (SqlVal::Null, _) => None,
                (SqlVal::Integer(i), _) => Some(i),
                (SqlVal::Text(s), ColType::Sym) => Some(i64::from(syms.intern(&s))),
                (SqlVal::Text(s), _) => s.parse::<i64>().ok(),
                _ => None,
            }
        }
    }
}

/// Recursive nested-loop VM step evaluator.
#[allow(clippy::too_many_arguments)]
fn eval_step(
    cone: &CompiledCone,
    ops: &[Op],
    pc: usize,
    head_args: &[Expr],
    tape: &DocTape<'_>,
    stores: &[RelStore],
    delta_ranges: &[(usize, usize)],
    regs: &mut [i64],
    syms: &mut SymInterner,
    pending: &mut Vec<i64>,
) {
    if pc >= ops.len() {
        // Emit head tuple!
        if head_args.is_empty() {
            pending.push(1);
            return;
        }
        let start = pending.len();
        for ha in head_args {
            let Some(v) = eval_expr(cone, ha, tape, regs, syms) else {
                pending.truncate(start);
                return;
            };
            pending.push(v);
        }
        return;
    }

    match &ops[pc] {
        Op::EvalBind { dst, expr } => {
            let Some(v) = eval_expr(cone, expr, tape, regs, syms) else { return };
            regs[*dst as usize] = v;
            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
        }
        Op::BindSymSet { dst, syms: sym_ids } => {
            for &sid in sym_ids {
                regs[*dst as usize] = i64::from(sid);
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::Cmp { l, op, r, ty } => {
            let Some(lv) = eval_expr(cone, l, tape, regs, syms) else { return };
            let Some(rv) = eval_expr(cone, r, tape, regs, syms) else { return };
            let ok = if *ty == ColType::Sym && !matches!(op, CmpOp::Eq | CmpOp::Ne) {
                let ls = syms.get(lv as u32);
                let rs = syms.get(rv as u32);
                match op {
                    CmpOp::Lt => ls < rs,
                    CmpOp::Le => ls <= rs,
                    CmpOp::Gt => ls > rs,
                    CmpOp::Ge => ls >= rs,
                    _ => unreachable!(),
                }
            } else {
                match op {
                    CmpOp::Eq => lv == rv,
                    CmpOp::Ne => lv != rv,
                    CmpOp::Lt => lv < rv,
                    CmpOp::Le => lv <= rv,
                    CmpOp::Gt => lv > rv,
                    CmpOp::Ge => lv >= rv,
                }
            };
            if ok {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ScanKind { kind_id, node_reg } => {
            for &n in tape.nodes_of_kind(*kind_id) {
                regs[*node_reg as usize] = i64::from(n);
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ScanKindVar { kind_reg, node_reg } => {
            let sid = regs[*kind_reg as usize] as usize;
            if sid < cone.const_sym_kind_id.len() && cone.const_sym_kind_id[sid] != NO_ID {
                let kid = cone.const_sym_kind_id[sid];
                for &n in tape.nodes_of_kind(kid) {
                    regs[*node_reg as usize] = i64::from(n);
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            } else {
                let target = syms.get(sid as u32).to_owned();
                if let Some(&kid) = cone.tape_schema.kind_index.get(&target) {
                    for &n in tape.nodes_of_kind(kid) {
                        regs[*node_reg as usize] = i64::from(n);
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                } else {
                    for l in 0..tape.n {
                        if tape.kind_name[l] == target {
                            regs[*node_reg as usize] = l as i64;
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                    }
                }
            }
        }
        Op::ScanField { field_id, field_bind, parent_bind, child_bind } => {
            for c in 0..tape.n {
                let p = tape.par[c];
                if p == NONE {
                    continue;
                }
                if let Some(fid) = *field_id {
                    if tape.field_id[c] != fid {
                        continue;
                    }
                } else {
                    let fname = tape.field_name[c];
                    if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                        continue;
                    }
                }
                if apply_col_bind(*parent_bind, i64::from(p), regs)
                    && apply_col_bind(*child_bind, c as i64, regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::ScanChild { parent_bind, child_bind, idx_bind } => {
            for c in 0..tape.n {
                if !tape.counts_in_place[c] || tape.par[c] == NONE {
                    continue;
                }
                if apply_col_bind(*idx_bind, i64::from(tape.idx[c]), regs)
                    && apply_col_bind(*parent_bind, i64::from(tape.par[c]), regs)
                    && apply_col_bind(*child_bind, c as i64, regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::ScanText { node_reg, sym_src } => {
            let target = syms.get(read_rc(*sym_src, regs) as u32).to_owned();
            let tlen = target.len() as u32;
            for l in 0..tape.n {
                if tape.stop[l] - tape.start[l] == tlen && tape.text(l as u32) == target {
                    regs[*node_reg as usize] = l as i64;
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::NearestFromAnc { anc_reg, ks, node_reg } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n {
                let a_end = tape.end[ai];
                let near = &tape.near_ks[*ks];
                let mut cur = ai + 1;
                while cur < tape.n && tape.tid[cur] < a_end {
                    if near[cur] == a {
                        regs[*node_reg as usize] = cur as i64;
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                    cur += 1;
                }
            }
        }
        Op::ScanNearest { ks, node_reg, anc_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            let near = &tape.near_ks[*ks];
            for (l, &a) in near.iter().enumerate() {
                if a != NONE {
                    regs[*node_reg as usize] = l as i64;
                    if apply_col_bind(*anc_bind, i64::from(a), regs) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
            }
        }
        Op::ScanInsideKs { ks, node_reg, anc_bind } => {
            let near = &tape.near_ks[*ks];
            if matches!(anc_bind, ColBind::Wild) {
                for (l, &a) in near.iter().enumerate() {
                    if a != NONE {
                        regs[*node_reg as usize] = l as i64;
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
            } else {
                for (l, &first_a) in near.iter().enumerate() {
                    let mut cur = first_a;
                    while cur != NONE {
                        regs[*node_reg as usize] = l as i64;
                        if apply_col_bind(*anc_bind, i64::from(cur), regs) {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                        cur = near[cur as usize];
                    }
                }
            }
        }
        Op::ScanHasKs { ks, node_bind, anc_bind } => {
            for l in 0..tape.n {
                if !tape.in_ks(l as u32, *ks) {
                    continue;
                }
                if !apply_col_bind(*node_bind, l as i64, regs) {
                    continue;
                }
                let mut cur = tape.par[l];
                while cur != NONE {
                    if apply_col_bind(*anc_bind, i64::from(cur), regs) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::NearChildFromAnc { anc_reg, ks, node_reg, child_bind, field_id, field_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n {
                let a_end = tape.end[ai];
                let near = &tape.near_ks[*ks];
                let near_c = &tape.near_child_ks[*ks];
                let mut cur = ai + 1;
                while cur < tape.n && tape.tid[cur] < a_end {
                    if near[cur] == a {
                        let c = near_c[cur];
                        if c != NONE && (c as usize) != cur {
                            let ci = c as usize;
                            let f_ok = if let Some(fid) = *field_id {
                                tape.field_id[ci] == fid
                            } else if matches!(field_bind, ColBind::Wild) {
                                if !tape.field_name.is_empty() { !tape.field_name[ci].is_empty() } else { tape.field_id[ci] != NO_ID }
                            } else {
                                !tape.field_name[ci].is_empty() && apply_sym_bind(*field_bind, tape.field_name[ci], regs, syms)
                            };
                            if f_ok && apply_col_bind(*child_bind, i64::from(c), regs) {
                                regs[*node_reg as usize] = cur as i64;
                                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                            }
                        }
                    }
                    cur += 1;
                }
            }
        }
        Op::InsideKsFromAnc { anc_reg, ks, node_reg } => {
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n && tape.in_ks(a, *ks) {
                let a_end = tape.end[ai];
                let mut cur = ai + 1;
                while cur < tape.n && tape.tid[cur] < a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    cur += 1;
                }
            }
        }
        Op::ScanAllNodes { doc_bind, node_reg, kind_bind, start_bind, stop_bind } => {
            if !apply_col_bind(*doc_bind, tape.doc_key, regs) {
                return;
            }
            for l in 0..tape.n {
                if let Some(nr) = *node_reg {
                    regs[nr as usize] = l as i64;
                }
                if !matches!(kind_bind, ColBind::Wild) && !apply_sym_bind(*kind_bind, tape.kind_name[l], regs, syms) {
                    continue;
                }
                if !apply_col_bind(*start_bind, i64::from(tape.start[l]), regs) {
                    continue;
                }
                if !apply_col_bind(*stop_bind, i64::from(tape.stop[l]), regs) {
                    continue;
                }
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::CheckKind { node_reg, kind_id, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let hit = n < tape.n && tape.kind_id[n] == *kind_id;
            if hit != *neg {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ReadKindSym { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n && apply_sym_bind(*sym_bind, tape.kind_name[n], regs, syms) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ReadNode { node_reg, doc_bind, kind_bind, start_bind, stop_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n
                && apply_col_bind(*doc_bind, tape.doc_key, regs)
                && (matches!(kind_bind, ColBind::Wild) || apply_sym_bind(*kind_bind, tape.kind_name[n], regs, syms))
                && apply_col_bind(*start_bind, i64::from(tape.start[n]), regs)
                && apply_col_bind(*stop_bind, i64::from(tape.stop[n]), regs)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::NodeOrder { node_reg, ord_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n && apply_col_bind(*ord_bind, tape.node_order(n), regs) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::NodeStart { node_reg, start_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n && apply_col_bind(*start_bind, i64::from(tape.start[n]), regs) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ScanNodeStart { node_bind, start_bind } => {
            for l in 0..tape.n {
                if apply_col_bind(*node_bind, l as i64, regs) && apply_col_bind(*start_bind, i64::from(tape.start[l]), regs) {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::DocOfNode { doc_bind } => {
            if apply_col_bind(*doc_bind, tape.file_key, regs) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::CheckNotGuest => {
            if !tape.is_guest {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::TextOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n && apply_sym_bind(*sym_bind, tape.text(n), regs, syms) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiText { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match sym_src {
                    None => true,
                    Some(src) => tape.text(n) == syms.get(read_rc(*src, regs) as u32),
                };
            if !hit {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::NameOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_name", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiNodeName { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_name", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::OpAtOfNode { node_reg, idx_src, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            let idx = read_rc(*idx_src, regs);
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_op_at", Some(idx))
                && !s.is_empty()
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiOpAt { node_reg, idx_src, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let idx = read_rc(*idx_src, regs);
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_op_at", Some(idx)) {
                    None => false,
                    Some(s) if s.is_empty() => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::StrOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_str", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiStrOfNode { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_str", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ValueOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_value", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiValueOfNode { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tid[n as usize], "rr_node_value", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::FieldFromParent { parent_reg, field_id, field_bind, child_bind } => {
            let p = regs[*parent_reg as usize] as u32;
            if (p as usize) >= tape.n {
                return;
            }
            for &c in tape.children(p) {
                let ci = c as usize;
                if let Some(fid) = *field_id {
                    if tape.field_id[ci] != fid {
                        continue;
                    }
                } else {
                    let fname = tape.field_name[ci];
                    if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                        continue;
                    }
                }
                if apply_col_bind(*child_bind, i64::from(c), regs) {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::FieldFromChild { child_reg, field_id, field_bind, parent_bind } => {
            let c = regs[*child_reg as usize] as usize;
            if c >= tape.n {
                return;
            }
            let p = tape.par[c];
            if p == NONE {
                return;
            }
            if let Some(fid) = *field_id {
                if tape.field_id[c] != fid {
                    return;
                }
            } else {
                let fname = tape.field_name[c];
                if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                    return;
                }
            }
            if apply_col_bind(*parent_bind, i64::from(p), regs) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiField { parent_reg, child_reg, field_id, field_check } => {
            let exists = if let Some(cr) = *child_reg {
                let c = regs[cr as usize] as usize;
                if c >= tape.n || tape.par[c] == NONE {
                    false
                } else {
                    let p_ok = parent_reg.is_none_or(|pr| i64::from(tape.par[c]) == regs[pr as usize]);
                    let f_ok = if let Some(fid) = *field_id {
                        tape.field_id[c] == fid
                    } else if let Some(fc) = *field_check {
                        let fname = tape.field_name[c];
                        !fname.is_empty() && syms.get(read_rc(fc, regs) as u32) == fname
                    } else {
                        tape.field_id[c] != NO_ID || (!tape.field_name.is_empty() && !tape.field_name[c].is_empty())
                    };
                    p_ok && f_ok
                }
            } else if let Some(pr) = *parent_reg {
                let p = regs[pr as usize] as u32;
                (p as usize) < tape.n
                    && tape.children(p).iter().any(|&c| {
                        let ci = c as usize;
                        if let Some(fid) = *field_id {
                            tape.field_id[ci] == fid
                        } else if let Some(fc) = *field_check {
                            let fname = tape.field_name[ci];
                            !fname.is_empty() && syms.get(read_rc(fc, regs) as u32) == fname
                        } else {
                            tape.field_id[ci] != NO_ID || (!tape.field_name.is_empty() && !tape.field_name[ci].is_empty())
                        }
                    })
            } else {
                false
            };
            if !exists {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::ChildFromParent { parent_reg, child_bind, idx_bind } => {
            let p = regs[*parent_reg as usize] as u32;
            if (p as usize) >= tape.n {
                return;
            }
            for &c in tape.children(p) {
                let ci = c as usize;
                if !tape.counts_in_place[ci] {
                    continue;
                }
                if apply_col_bind(*idx_bind, i64::from(tape.idx[ci]), regs)
                    && apply_col_bind(*child_bind, i64::from(c), regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::ChildFromChild { child_reg, parent_bind, idx_bind } => {
            let c = regs[*child_reg as usize] as usize;
            if c < tape.n && tape.counts_in_place[c] && tape.par[c] != NONE
                && apply_col_bind(*parent_bind, i64::from(tape.par[c]), regs)
                && apply_col_bind(*idx_bind, i64::from(tape.idx[c]), regs)
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiChild { parent_reg, child_reg, idx_check } => {
            let exists = if let Some(cr) = *child_reg {
                let c = regs[cr as usize] as usize;
                c < tape.n
                    && tape.counts_in_place[c]
                    && tape.par[c] != NONE
                    && parent_reg.is_none_or(|pr| i64::from(tape.par[c]) == regs[pr as usize])
                    && idx_check.is_none_or(|ic| i64::from(tape.idx[c]) == read_rc(ic, regs))
            } else if let Some(pr) = *parent_reg {
                let p = regs[pr as usize] as u32;
                (p as usize) < tape.n
                    && tape.children(p).iter().any(|&c| {
                        let ci = c as usize;
                        tape.counts_in_place[ci]
                            && idx_check.is_none_or(|ic| i64::from(tape.idx[ci]) == read_rc(ic, regs))
                    })
            } else {
                false
            };
            if !exists {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::Nearest { node_reg, ks, anc_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let a = tape.near_of(*ks, n);
            if *neg {
                let hit = a != NONE && match *anc_bind {
                    ColBind::Wild => true,
                    ColBind::Check(rc) | ColBind::Key(rc) => i64::from(a) == read_rc(rc, regs),
                    ColBind::Bind(_) => true,
                };
                if !hit {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            } else if a != NONE && apply_col_bind(*anc_bind, i64::from(a), regs) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::NearChild { node_reg, ks, anc_bind, child_bind, field_id, field_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let (a, c) = (tape.near_of(*ks, n), tape.near_child_of(*ks, n));
            // `rr_near_child` requires `n` strictly below `c` (so `c != n as u32`) AND `c` has a field!
            let has_row = a != NONE && c != NONE && (c as usize) != n && {
                let ci = c as usize;
                if let Some(fid) = *field_id {
                    tape.field_id[ci] == fid
                } else if !tape.field_name.is_empty() {
                    !tape.field_name[ci].is_empty()
                } else {
                    tape.field_id[ci] != NO_ID
                }
            };
            if *neg {
                let hit = has_row
                    && match *anc_bind {
                        ColBind::Wild => true,
                        ColBind::Check(rc) | ColBind::Key(rc) => i64::from(a) == read_rc(rc, regs),
                        ColBind::Bind(_) => true,
                    }
                    && match *child_bind {
                        ColBind::Wild => true,
                        ColBind::Check(rc) | ColBind::Key(rc) => i64::from(c) == read_rc(rc, regs),
                        ColBind::Bind(_) => true,
                    }
                    && (field_id.is_some()
                        || matches!(field_bind, ColBind::Wild)
                        || match *field_bind {
                            ColBind::Check(rc) | ColBind::Key(rc) => {
                                syms.get(read_rc(rc, regs) as u32) == tape.field_name[c as usize]
                            }
                            _ => true,
                        });
                if !hit {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            } else if has_row
                && apply_col_bind(*anc_bind, i64::from(a), regs)
                && apply_col_bind(*child_bind, i64::from(c), regs)
                && (field_id.is_some()
                    || matches!(field_bind, ColBind::Wild)
                    || apply_sym_bind(*field_bind, tape.field_name[c as usize], regs, syms))
            {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::InsideKs { node_reg, ks, anc_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            if n >= tape.n || tape.ks_is_absent(*ks) {
                if *neg {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
                return;
            }
            if *neg {
                let mut cur = tape.near_ks[*ks][n];
                let mut hit = false;
                while cur != NONE {
                    let ok = match *anc_bind {
                        ColBind::Wild => true,
                        ColBind::Check(rc) | ColBind::Key(rc) => i64::from(cur) == read_rc(rc, regs),
                        ColBind::Bind(_) => true,
                    };
                    if ok {
                        hit = true;
                        break;
                    }
                    cur = tape.near_ks[*ks][cur as usize];
                }
                if !hit {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            } else {
                let mut cur = tape.near_ks[*ks][n];
                while cur != NONE {
                    if apply_col_bind(*anc_bind, i64::from(cur), regs) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                    cur = tape.near_ks[*ks][cur as usize];
                }
            }
        }
        Op::HasKs { node_reg, anc_reg, ks, other_bind, neg } => {
            if *neg {
                let hit = match (*node_reg, *anc_reg) {
                    (Some(nr), Some(ar)) => {
                        let n = regs[nr as usize] as u32;
                        let a = regs[ar as usize] as u32;
                        tape.in_ks(n, *ks) && tape.within(n, a)
                    }
                    (Some(nr), None) => {
                        let n = regs[nr as usize] as u32;
                        (n as usize) < tape.n && tape.in_ks(n, *ks) && tape.par[n as usize] != NONE
                    }
                    (None, Some(ar)) => {
                        let a = regs[ar as usize] as usize;
                        if a >= tape.n {
                            false
                        } else {
                            let a_end = tape.end[a];
                            let mut cur = a + 1;
                            let mut found = false;
                            while cur < tape.n && tape.tid[cur] < a_end {
                                if tape.in_ks(cur as u32, *ks) {
                                    found = true;
                                    break;
                                }
                                cur += 1;
                            }
                            found
                        }
                    }
                    (None, None) => false,
                };
                if !hit {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            } else if let Some(nr) = *node_reg {
                let n = regs[nr as usize] as u32;
                if (n as usize) < tape.n && tape.in_ks(n, *ks) {
                    let mut cur = tape.par[n as usize];
                    while cur != NONE {
                        if apply_col_bind(*other_bind, i64::from(cur), regs) {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                        cur = tape.par[cur as usize];
                    }
                }
            } else if let Some(ar) = *anc_reg {
                let a = regs[ar as usize] as usize;
                if a < tape.n {
                    let a_end = tape.end[a];
                    let mut cur = a + 1;
                    while cur < tape.n && tape.tid[cur] < a_end {
                        if tape.in_ks(cur as u32, *ks) && apply_col_bind(*other_bind, cur as i64, regs) {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                        cur += 1;
                    }
                }
            }
        }
        Op::CheckWithin { node_reg, anc_reg, neg } => {
            let n = regs[*node_reg as usize] as u32;
            let a = regs[*anc_reg as usize] as u32;
            if tape.within(n, a) != *neg {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::WithinAncestors { node_reg, anc_reg } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n {
                let mut cur = tape.par[n];
                while cur != NONE {
                    regs[*anc_reg as usize] = i64::from(cur);
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::WithinDescendants { anc_reg, node_reg } => {
            let a = regs[*anc_reg as usize] as usize;
            if a < tape.n {
                let a_end = tape.end[a];
                let mut cur = a + 1;
                while cur < tape.n && tape.tid[cur] < a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    cur += 1;
                }
            }
        }
        Op::CheckPrecedes { a_reg, b_reg, neg } => {
            let a = regs[*a_reg as usize] as usize;
            let b = regs[*b_reg as usize] as usize;
            let hit = a < tape.n
                && b < tape.n
                && tape.par[a] != NONE
                && tape.par[a] == tape.par[b]
                && tape.counts_in_place[a]
                && tape.counts_in_place[b]
                && tape.idx[a] < tape.idx[b];
            if hit != *neg {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::SplitDot { q_bind, m_bind, x_bind, neg } => {
            match (*q_bind, *m_bind, *x_bind) {
                (ColBind::Check(qrc) | ColBind::Key(qrc), _, _) => {
                    let q_str = syms.get(read_rc(qrc, regs) as u32).to_owned();
                    let split = q_str.rsplit_once('.');
                    if *neg {
                        let hit = split.is_some_and(|(m, x)| {
                            (matches!(m_bind, ColBind::Wild)
                                || matches!(*m_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.get(read_rc(rc, regs) as u32) == m))
                                && (matches!(x_bind, ColBind::Wild)
                                    || matches!(*x_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.get(read_rc(rc, regs) as u32) == x))
                        });
                        if !hit {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                    } else if let Some((m, x)) = split
                        && apply_sym_bind(*m_bind, m, regs, syms)
                        && apply_sym_bind(*x_bind, x, regs, syms)
                    {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
                (_, ColBind::Check(mrc) | ColBind::Key(mrc), ColBind::Check(xrc) | ColBind::Key(xrc)) => {
                    let m_str = syms.get(read_rc(mrc, regs) as u32);
                    let x_str = syms.get(read_rc(xrc, regs) as u32);
                    let valid = !x_str.contains('.');
                    if *neg {
                        let hit = valid && {
                            let joined = format!("{m_str}.{x_str}");
                            matches!(q_bind, ColBind::Wild)
                                || matches!(*q_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.get(read_rc(rc, regs) as u32) == joined)
                        };
                        if !hit {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                    } else if valid {
                        let joined = format!("{m_str}.{x_str}");
                        if apply_sym_bind(*q_bind, &joined, regs, syms) {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                    }
                }
                _ => {}
            }
        }
        Op::DotSplit { whole_src, a_bind, b_bind } => {
            let w_str = syms.get(read_rc(*whole_src, regs) as u32).to_owned();
            // 1. Empty prefix: `("", w_str)`.
            if apply_sym_bind(*a_bind, "", regs, syms) && apply_sym_bind(*b_bind, &w_str, regs, syms) {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
            // 2. Every `.` with a non-empty prefix before it (`p > 0`).
            for (p, ch) in w_str.bytes().enumerate() {
                if ch == b'.' && p > 0 {
                    let a = &w_str[..p];
                    let b = &w_str[p + 1..];
                    if apply_sym_bind(*a_bind, a, regs, syms) && apply_sym_bind(*b_bind, b, regs, syms) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
            }
        }
        Op::ScanRel { rel_id, delta_only, cols, eq_checks } => {
            let st = &stores[*rel_id];
            let (lo, hi) = if *delta_only { delta_ranges[*rel_id] } else { (0, st.len()) };
            if lo >= hi {
                return;
            }
            if st.kind == StoreKind::NodeBits {
                for &n in &st.node_list[lo..hi] {
                    if apply_col_bind(cols[0], i64::from(n), regs) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
            } else if st.width == 0 {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            } else {
                let w = st.width;
                'rows: for r in lo..hi {
                    let row = &st.rows[r * w..(r + 1) * w];
                    for &(a, b) in eq_checks {
                        if row[a as usize] != row[b as usize] {
                            continue 'rows;
                        }
                    }
                    for (c, &cb) in cols.iter().enumerate() {
                        if !apply_col_bind(cb, row[c], regs) {
                            continue 'rows;
                        }
                    }
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
            }
        }
        Op::ProbeRel { rel_id, delta_only, key_cols, key_srcs, cols, eq_checks } => {
            let st = &stores[*rel_id];
            if *delta_only {
                let (lo, hi) = delta_ranges[*rel_id];
                if lo >= hi {
                    return;
                }
                if st.kind == StoreKind::NodeBits {
                    let target = read_rc(key_srcs[0], regs) as u32;
                    if st.node_list[lo..hi].contains(&target) {
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                } else {
                    let w = st.width;
                    'drows: for r in lo..hi {
                        let row = &st.rows[r * w..(r + 1) * w];
                        for &(a, b) in eq_checks {
                            if row[a as usize] != row[b as usize] {
                                continue 'drows;
                            }
                        }
                        for (c, &cb) in cols.iter().enumerate() {
                            if !apply_col_bind(cb, row[c], regs) {
                                continue 'drows;
                            }
                        }
                        eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                    }
                }
                return;
            }
            if st.kind == StoreKind::NodeBits {
                let target = read_rc(key_srcs[0], regs) as u32;
                if st.contains_node(target) {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
                return;
            }
            if key_cols.len() == st.width && eq_checks.is_empty() {
                let mut buf = [0i64; 16];
                let hit = if st.width <= 16 {
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        buf[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&buf[..st.width])
                } else {
                    let mut v = vec![0i64; st.width];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        v[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&v)
                };
                if hit {
                    eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                }
                return;
            }
            if st.kind == StoreKind::NodeIndexed && key_cols.first() == Some(&0) {
                let node = read_rc(key_srcs[0], regs) as u32;
                let ni = node as usize;
                if ni >= st.head_by_node.len() || st.head_by_node[ni] == u32::MAX {
                    return;
                }
                if key_cols.len() == 1 || !st.is_node_overflow() {
                    let mut cur = st.head_by_node[ni];
                    let w = st.width;
                    while cur != u32::MAX {
                        let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                        let mut ok = true;
                        for &(a, b) in eq_checks {
                            if row[a as usize] != row[b as usize] {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            for (c, &cb) in cols.iter().enumerate() {
                                if c == 0 {
                                    continue;
                                }
                                if !apply_col_bind(cb, row[c], regs) {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                        }
                        cur = st.next_row[cur as usize];
                    }
                    return;
                }
            }
            let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) else {
                return;
            };
            let key = make_small_key(key_srcs, regs);
            let w = st.width;
            'mrows: for &r in ix.probe(&key) {
                let row = &st.rows[r as usize * w..(r as usize + 1) * w];
                for &(a, b) in eq_checks {
                    if row[a as usize] != row[b as usize] {
                        continue 'mrows;
                    }
                }
                for (c, &cb) in cols.iter().enumerate() {
                    if matches!(cb, ColBind::Key(_) | ColBind::Wild) {
                        continue;
                    }
                    if !apply_col_bind(cb, row[c], regs) {
                        continue 'mrows;
                    }
                }
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AntiRel { rel_id, key_cols, key_srcs, const_checks, reg_checks, eq_checks } => {
            let st = &stores[*rel_id];
            if st.is_empty() {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
                return;
            }
            let exists = if key_cols.is_empty() {
                true
            } else if st.kind == StoreKind::NodeBits {
                st.contains_node(read_rc(key_srcs[0], regs) as u32)
            } else if key_cols.len() == st.width {
                let mut buf = [0i64; 16];
                if st.width <= 16 {
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        buf[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&buf[..st.width])
                } else {
                    let mut v = vec![0i64; st.width];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        v[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&v)
                }
            } else if st.kind == StoreKind::NodeIndexed
                && key_cols.first() == Some(&0)
                && (key_cols.len() == 1 || !st.is_node_overflow())
            {
                let node = read_rc(key_srcs[0], regs) as u32;
                let ni = node as usize;
                let mut found = false;
                if ni < st.head_by_node.len() {
                    let mut cur = st.head_by_node[ni];
                    let w = st.width;
                    while cur != u32::MAX {
                        let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                        let ok = const_checks.iter().all(|&(c, v)| row[c as usize] == v)
                            && reg_checks.iter().all(|&(c, r)| row[c as usize] == regs[r as usize])
                            && eq_checks.iter().all(|&(a, b)| row[a as usize] == row[b as usize]);
                        if ok {
                            found = true;
                            break;
                        }
                        cur = st.next_row[cur as usize];
                    }
                }
                found
            } else if let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) {
                let key = make_small_key(key_srcs, regs);
                !ix.probe(&key).is_empty()
            } else {
                false
            };
            if !exists {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AggRel { rel_id, index_key, group_srcs, bounded, out_reg, bind_out } => {
            let st = &stores[*rel_id];
            let Some(agg) = st.agg_indexes.get(index_key) else { return };
            let key = make_small_key(group_srcs, regs);
            let result: Option<i64> = match agg {
                AggIndexData::Scalar(map) => match map.get(&key).copied() {
                    Some(v) => Some(v),
                    None if index_key.kind == 0 || index_key.kind == 3 => Some(0),
                    None => None,
                },
                AggIndexData::Sorted(map) => {
                    let Some(vals) = map.get(&key) else { return };
                    let (is_max, bound_rc, strict) = bounded.unwrap();
                    let bound = read_rc(bound_rc, regs);
                    if is_max {
                        let idx = if strict {
                            vals.partition_point(|&v| v < bound)
                        } else {
                            vals.partition_point(|&v| v <= bound)
                        };
                        (idx > 0).then(|| vals[idx - 1])
                    } else {
                        let idx = if strict {
                            vals.partition_point(|&v| v <= bound)
                        } else {
                            vals.partition_point(|&v| v < bound)
                        };
                        vals.get(idx).copied()
                    }
                }
            };
            let Some(val) = result else { return };
            if *bind_out {
                regs[*out_reg as usize] = val;
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            } else if regs[*out_reg as usize] == val {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AggStrJoin {
            rel_id,
            key_cols,
            group_srcs,
            const_filters,
            eq_filters,
            x_col,
            by_cols,
            sep_sym,
            out_reg,
            bind_out,
        } => {
            #[derive(PartialEq, Eq, PartialOrd, Ord)]
            enum Sortable {
                Number(i64),
                Text(String),
            }
            let st = &stores[*rel_id];
            let mut got: Vec<(Vec<Sortable>, String)> = Vec::new();
            if !st.is_empty() {
                let w = st.width;
                let mut push_row = |row: &[i64]| {
                    for &(c, v) in const_filters {
                        if row[c as usize] != v {
                            return;
                        }
                    }
                    for &(a, b) in eq_filters {
                        if row[a as usize] != row[b as usize] {
                            return;
                        }
                    }
                    let val_s = if x_col.1 {
                        syms.get(row[x_col.0 as usize] as u32).to_owned()
                    } else {
                        row[x_col.0 as usize].to_string()
                    };
                    let mut sk = Vec::with_capacity(by_cols.len() + 1);
                    for &(bc, is_sym) in by_cols.iter().chain(std::iter::once(x_col)) {
                        let v = row[bc as usize];
                        sk.push(if is_sym {
                            Sortable::Text(syms.get(v as u32).to_owned())
                        } else {
                            Sortable::Number(v)
                        });
                    }
                    got.push((sk, val_s));
                };
                if key_cols.is_empty() {
                    for r in 0..st.len() {
                        push_row(&st.rows[r * w..(r + 1) * w]);
                    }
                } else if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    let ni = read_rc(group_srcs[0], regs) as u32 as usize;
                    if ni < st.head_by_node.len() {
                        let mut cur = st.head_by_node[ni];
                        while cur != u32::MAX {
                            let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                            if key_cols.iter().zip(group_srcs.iter()).skip(1).all(|(&kc, &gs)| row[kc as usize] == read_rc(gs, regs)) {
                                push_row(row);
                            }
                            cur = st.next_row[cur as usize];
                        }
                    }
                } else if let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) {
                    let key = make_small_key(group_srcs, regs);
                    for &ri in ix.probe(&key) {
                        push_row(&st.rows[ri as usize * w..(ri as usize + 1) * w]);
                    }
                }
            }
            got.sort();
            got.dedup();
            let joined = if got.is_empty() {
                String::new()
            } else {
                let sep = syms.get(*sep_sym);
                let mut buf = String::new();
                for (i, (_, v)) in got.into_iter().enumerate() {
                    if i > 0 {
                        buf.push_str(sep);
                    }
                    buf.push_str(&v);
                }
                buf
            };
            let out_id = i64::from(syms.intern(&joined));
            if *bind_out {
                regs[*out_reg as usize] = out_id;
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            } else if regs[*out_reg as usize] == out_id {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
        Op::AggChildCount { parent_reg, idx_check, out_reg, bind_out } => {
            let p = regs[*parent_reg as usize] as u32;
            let cnt = if (p as usize) < tape.n {
                tape.children(p)
                    .iter()
                    .filter(|&&c| {
                        let ci = c as usize;
                        tape.counts_in_place[ci]
                            && idx_check.is_none_or(|ic| i64::from(tape.idx[ci]) == read_rc(ic, regs))
                    })
                    .count() as i64
            } else {
                0
            };
            if *bind_out {
                regs[*out_reg as usize] = cnt;
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            } else if regs[*out_reg as usize] == cnt {
                eval_step(cone, ops, pc + 1, head_args, tape, stores, delta_ranges, regs, syms, pending);
            }
        }
    }
}

impl Executor for CompiledCone {
    fn name(&self) -> &'static str {
        self.name
    }
    fn version(&self) -> u32 {
        1
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        &[]
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        self.exits_static
    }
    fn reads(&self) -> &'static [&'static str] {
        self.reads_static
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        CONE_VM_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let batch = call.batch();
        let externals = load_batch_externals(self, call)?;
        let active: Vec<usize> = (0..batch.docs.len())
            .filter(|&di| !batch.docs.withheld(di) && batch.docs[di].len() > 0)
            .collect();

        let prof = std::env::var_os("RERAIL_CONE_VM_PROF").is_some();
        let mut tot_tape_ns = 0u64;
        let mut tot_stratum_ns = if prof { vec![0u64; self.strata.len()] } else { Vec::new() };
        let mut tot_stratum_rows = if prof { vec![0u64; self.strata.len()] } else { Vec::new() };

        let shards: Vec<ShardOut> = if active.len() >= 4 {
            use rayon::prelude::*;
            let raw: Vec<(ShardOut, u64, Option<Vec<u64>>, Option<Vec<u64>>)> = crate::code_rule_dsl::logic::profile::on_cores(|| {
                active
                    .par_iter()
                    .carried()
                    .fold(
                        || (WorkerState::new(self, &externals, prof), Vec::<DocOut>::new()),
                        |(mut ws, mut docs), &di| {
                            docs.push(run_doc(self, batch, di, &externals, &mut ws));
                            (ws, docs)
                        },
                    )
                    .map(|(ws, docs)| (ShardOut { syms: ws.scratch.syms.syms, docs }, ws.tape_ns, ws.stratum_ns, ws.stratum_rows))
                    .collect()
            });
            let mut shards = Vec::with_capacity(raw.len());
            for (sh, tns, sns, srows) in raw {
                shards.push(sh);
                tot_tape_ns += tns;
                if let (Some(sv), Some(rv)) = (sns, srows) {
                    for i in 0..sv.len() {
                        tot_stratum_ns[i] += sv[i];
                        tot_stratum_rows[i] += rv[i];
                    }
                }
            }
            shards
        } else {
            let mut ws = WorkerState::new(self, &externals, prof);
            let mut docs = Vec::with_capacity(active.len());
            for &di in &active {
                docs.push(run_doc(self, batch, di, &externals, &mut ws));
            }
            tot_tape_ns = ws.tape_ns;
            if let (Some(sv), Some(rv)) = (ws.stratum_ns, ws.stratum_rows) {
                tot_stratum_ns = sv;
                tot_stratum_rows = rv;
            }
            vec![ShardOut { syms: ws.scratch.syms.syms, docs }]
        };
        if prof {
            let tot_s: u64 = tot_stratum_ns.iter().sum();
            let kw_cnt = self.strata.iter().filter(|s| matches!(s, StratumPlan::KeyedWalk(_))).count();
            eprintln!(
                "[cone_vm prof] {} docs={} rels={} exits={} strata={} (KeyedWalk={}, sparse={}) tape={:.2}ms strata={:.2}ms",
                self.name, active.len(), self.rels.len(), self.exit_rel_ids.len(), self.strata.len(), kw_cnt,
                self.tape_schema.sparse_root_kinds.len(),
                tot_tape_ns as f64 / 1e6, tot_s as f64 / 1e6
            );
            let mut order: Vec<usize> = (0..self.strata.len()).collect();
            order.sort_by(|&a, &b| tot_stratum_ns[b].cmp(&tot_stratum_ns[a]));
            for &si in order.iter().take(15) {
                let kind = match &self.strata[si] {
                    StratumPlan::NonRecursive { .. } => "NR",
                    StratumPlan::Recursive { .. } => "REC",
                    StratumPlan::KeyedWalk(_) => "KW",
                };
                let names: Vec<&str> = match &self.strata[si] {
                    StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => {
                        heads.iter().map(|&h| self.rels[h].name.as_str()).collect()
                    }
                    StratumPlan::KeyedWalk(kw) => vec![self.rels[kw.walk_rel].name.as_str()],
                };
                eprintln!(
                    "  {:6.2}ms  rows={:7}  {:3}  {}",
                    tot_stratum_ns[si] as f64 / 1e6,
                    tot_stratum_rows[si],
                    kind,
                    names.join(",")
                );
            }
        }
        Ok(Arc::new(ConeValue { shards }))
    }

    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let val = value.downcast_ref::<ConeValue>().ok_or("cone_vm: wrong value type")?;
        let rid = self.exit_rel_ids[exit];
        let cols = &self.rels[rid].cols;
        let w = cols.len();
        let has_sym = cols.contains(&ColType::Sym);
        let mut buf = vec![0i64; w];

        for shard in &val.shards {
            if !shard.docs.iter().any(|d| !d.exits[exit].is_empty()) {
                continue;
            }
            let mut sym_map: Vec<i64> = if has_sym { vec![i64::MIN; shard.syms.len()] } else { Vec::new() };
            for doc in &shard.docs {
                let rows = &doc.exits[exit];
                if rows.is_empty() {
                    continue;
                }
                let p = &batch.docs[doc.doc_idx];
                if w == 0 {
                    out.push(&[]);
                    continue;
                }
                for chunk in rows.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        let v = chunk[c];
                        buf[c] = match ct {
                            ColType::Node => p.global(v as u32),
                            ColType::Sym => {
                                let idx = v as usize;
                                let mut mapped = sym_map[idx];
                                if mapped == i64::MIN {
                                    mapped = out.text(shard.syms[idx].clone());
                                    sym_map[idx] = mapped;
                                }
                                mapped
                            }
                            ColType::Int => v,
                        };
                    }
                    out.push(&buf);
                }
            }
        }
        Ok(())
    }
}
