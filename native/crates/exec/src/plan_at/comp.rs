//! Component and cone planning before asking executors (the Class Executor plan, S4d6b): compiles, analyses,
//! chains, and plans orders for a component's spec over `PlanAt`, with no setfix code. Each head relation carries a
//! `HeadRole` (`Exit`, `Local`, or `Streamed`) so the same planner serves both single strata and multi-stratum cones.

use rerail_blocks::vector::Vector;

use crate::orders::{JoinPlan, Lying};
use crate::rule::{self, Src, Step, compile};
use crate::spec::{ArchivedJoinItem, ArchivedLine as Line, ArchivedStart as Start, Join, JoinSpec, Source, Spec};
use crate::{CompPlan, Gate, HeadInfo, HeadRole, Lattice, OrderPlan, Request, RulePlan};

use super::{ColumnSketch, Compiling, HeadAt, HeadOrder, Limits, PlanAt, ReadForm, WriterAt, analysed, chained, order_plan, order_plan_exec, plan_writes, read_at};

/// A component's (or cone's) complete pre-ask plan, owning the plain data that `CompPlan<'_>` borrows.
pub struct PlannedComp {
    pub name: String,
    pub heads: Vec<HeadInfo>,
    pub head_ats: Vec<HeadAt>,
    pub rules: Vec<Join>,
    pub planned: Vec<RulePlan>,
    pub orders: OrderPlan,
    pub priced: Vec<Option<f64>>,
    pub recursive: Vec<bool>,
    pub lattice: Vec<Option<Lattice>>,
    pub gates: Vec<Gate>,
    pub requests: Vec<Request>,
    pub unsupported: Option<&'static str>,
}

impl PlannedComp {
    /// Borrows this plan as the interface's `CompPlan` passed to every executor's `prepare`.
    pub fn as_comp_plan(&self) -> CompPlan<'_> {
        CompPlan {
            rules: &self.rules,
            heads: &self.heads,
            planned: &self.planned,
            recursive: &self.recursive,
            orders: &self.orders,
            lattice: &self.lattice,
            gates: &self.gates,
            requests: &self.requests,
            unsupported: self.unsupported,
        }
    }
}

/// Plans component `section` over `at` before any executor is asked: `Line::Inner` relations are marked `Local`, all
/// other heads `Exit`.
pub fn plan_component<P: PlanAt + ?Sized>(section: &Spec, at: &mut P, limits: Limits) -> Result<PlannedComp, String> {
    plan_component_with_roles(section, at, limits, None)
}

/// Plans component `section` over `at` with optional per-head `HeadRole` overrides (used by cone planners to mark
/// internal relations `Local` or `Streamed` while keeping only cone exits as `Exit`).
pub fn plan_component_with_roles<P: PlanAt + ?Sized>(
    section: &Spec,
    at: &mut P,
    limits: Limits,
    roles: Option<&[HeadRole]>,
) -> Result<PlannedComp, String> {
    plan_component_inner(section, at, limits, roles, true)
}

/// Lean component/cone planner for executing `ClassExecutor` (`allow_generic = true`): skips `chained()` analysis,
/// skips decoding `JoinSpec`s for heads with no intra-component reader, and skips unused `OrderPlan::reads`/`laid`.
pub fn plan_component_exec<P: PlanAt + ?Sized>(
    section: &Spec,
    at: &mut P,
    limits: Limits,
    roles: Option<&[HeadRole]>,
) -> Result<PlannedComp, String> {
    plan_component_inner(section, at, limits, roles, false)
}

fn plan_component_inner<P: PlanAt + ?Sized>(
    section: &Spec,
    at: &mut P,
    limits: Limits,
    roles: Option<&[HeadRole]>,
    need_chains: bool,
) -> Result<PlannedComp, String> {
    let spec = section.get();
    let name = spec.name.to_string();
    let bound = |h: &rerail_section::Handle<rerail_section::Section<JoinSpec>>| -> Join {
        rerail_section::Bound(section.bound(h).clone())
    };

    let ordered_set: Vec<usize> = spec.lines.iter().find_map(|l| match l {
        Line::Sorted(r) => Some(r.iter().map(|&x| x as usize).collect()),
        _ => None,
    }).unwrap_or_default();
    let kept_rows: Vec<usize> = spec.lines.iter().find_map(|l| match l {
        Line::KeptRows(r) => Some(r.iter().map(|&x| x as usize).collect()),
        _ => None,
    }).unwrap_or_default();
    let inner: Vec<usize> = spec.lines.iter().find_map(|l| match l {
        Line::Inner(r) => Some(r.iter().map(|&x| x as usize).collect()),
        _ => None,
    }).unwrap_or_default();

    // First pass: head schemas, lattices, gates, requests, and recursion flags.
    let mut heads: Vec<HeadInfo> = Vec::new();
    let mut head_ats: Vec<HeadAt> = Vec::new();
    let mut head_sketches: Vec<Vec<ColumnSketch>> = Vec::new();
    let mut lattice: Vec<Option<Lattice>> = Vec::new();
    let mut gates: Vec<Gate> = Vec::new();
    let mut requests: Vec<Request> = Vec::new();
    let mut cyclic_decl: Vec<usize> = Vec::new();
    let mut edges_from: Vec<(usize, usize)> = Vec::new();
    let mut kept_old = false;
    let mut unsupported: Option<&'static str> = None;

    for line in spec.lines.iter() {
        match line {
            Line::Rel { name: table, types, start } => {
                let idx = heads.len();
                let k = types.len();
                let ordered = ordered_set.contains(&idx);
                let kept = kept_rows.contains(&idx);
                let role = roles.and_then(|rs| rs.get(idx).copied()).unwrap_or_else(|| {
                    if inner.contains(&idx) { HeadRole::Local } else { HeadRole::Exit }
                });
                let (n, orders, lying, sketches, starts_empty) = match start {
                    Start::Empty => (0u32, vec![HeadOrder { cols: (0..k).collect(), hashed: 0, runs: 0, delta_runs: 0 }], Lying::default(), Vec::new(), true),
                    Start::Base { old, .. } => {
                        unsupported.get_or_insert("non_empty_start");
                        let s = Source::Native(old.as_str().to_owned());
                        let _ = at.bind(&s);
                        let lying = at.lying(&s).unwrap_or_default();
                        let n = lying.len;
                        let sk: Vec<ColumnSketch> = (0..k).filter_map(|c| at.sketch(&s, c)).collect();
                        let kept_ords = at.kept(&s);
                        let orders = if kept_ords.is_empty() {
                            vec![HeadOrder { cols: (0..k).collect(), hashed: 0, runs: usize::from(n > 0), delta_runs: usize::from(n > 0) }]
                        } else {
                            kept_ords.into_iter().map(|o| HeadOrder { cols: o.cols, hashed: o.hashed, runs: o.runs, delta_runs: o.runs }).collect()
                        };
                        (n, orders, lying, sk, n == 0)
                    }
                    Start::From(_) | Start::Rows => {
                        unsupported.get_or_insert("non_empty_start");
                        (0u32, vec![HeadOrder { cols: (0..k).collect(), hashed: 0, runs: 0, delta_runs: 0 }], Lying::default(), Vec::new(), false)
                    }
                };
                heads.push(HeadInfo {
                    name: table.as_str().to_owned(),
                    k,
                    types: types.as_bytes().to_vec(),
                    role,
                    ordered,
                    kept,
                    lattice: None,
                });
                head_ats.push(HeadAt {
                    k,
                    planned: starts_empty && !ordered && k > 0,
                    orders,
                    n,
                    delta: (0, n),
                    past: false,
                    lying,
                });
                head_sketches.push(sketches);
                lattice.push(None);
            }
            Line::Lattice { rel, keys, name: lname, widen } => {
                let r = *rel as usize;
                let lat = Lattice { keys: *keys as usize, name: lname.as_str().to_owned(), widen: widen.get() };
                if let Some(h) = heads.get_mut(r) {
                    h.lattice = Some(lat.clone());
                }
                if let Some(ha) = head_ats.get_mut(r) {
                    ha.planned = false;
                }
                if let Some(l) = lattice.get_mut(r) {
                    *l = Some(lat);
                }
            }
            Line::Gate { done, src, quiet, after } => {
                let mut q = Vector::new();
                for &x in quiet.iter() { q.push(x as usize); }
                let mut a = Vector::new();
                for &x in after.iter() { a.push(x as usize); }
                gates.push(Gate { done: *done as usize, src: src.get().map(|x| x as usize), quiet: q, after: a });
            }
            Line::Request(r) => requests.push(Request { rel: *r as usize }),
            Line::Leveled(rels) => {
                cyclic_decl.extend(rels.iter().map(|&r| r as usize));
                if !rels.is_empty() {
                    unsupported.get_or_insert("leveled");
                }
            }
            Line::KeptOld => {
                kept_old = true;
                unsupported.get_or_insert("kept_old");
            }
            Line::Measured { .. } => {
                unsupported.get_or_insert("measured");
            }
            Line::Produced(_) => {
                unsupported.get_or_insert("produced");
            }
            Line::Unplanned { .. } => {
                unsupported.get_or_insert("unplanned_probe");
            }
            Line::Probe { .. } => {
                unsupported.get_or_insert("sql_probe");
            }
            Line::Remove { .. } | Line::AddChecked { .. } | Line::Recheck { .. } => {
                unsupported.get_or_insert("maintain_mode");
            }
            Line::Edge(e) => edges_from.push((e.src as usize, e.head as usize)),
            _ => {}
        }
    }
    if kept_old {
        for ha in &mut head_ats {
            ha.delta = (ha.n, ha.n);
            for o in &mut ha.orders {
                o.delta_runs = 0;
            }
        }
    }

    // Second pass: compile, analyse, and chain every join writer in spec order (matching setfix's `writers_of`).
    struct RawWriter {
        head: usize,
        delta: Option<usize>,
        is_whole: bool,
        rule: usize,
        rows: f64,
        compiled: compile::Compiled,
        srcs: Vec<Option<Source>>,
        analysed: super::Analysed,
        chain: Result<rule::Chain<Box<super::Fused>>, rule::Refused>,
        decoded: Option<(JoinSpec, Vec<usize>)>,
    }

    let mut rules: Vec<Join> = Vec::new();
    let mut raw: Vec<RawWriter> = Vec::new();
    let mut serves: Vec<Vec<Vec<Vec<usize>>>> = vec![vec![Vec::new()]; heads.len()];
    for (i, ha) in head_ats.iter().enumerate() {
        serves[i].resize_with(ha.orders.len().max(1), Vec::new);
    }

    let compile_one = |join: &Join, head: usize, delta: Option<usize>, is_whole: bool, rule: usize, est: &[f64], at: &mut P| -> Result<RawWriter, String> {
        let archived = &**join;
        let mut facts = Compiling::new(at);
        let compiled = compile::compile(archived, &mut facts, &[], None).map_err(|e| match e {
            compile::Refused::Spec(m) | compile::Refused::Input(m) => m,
        })?;
        let srcs = facts.srcs;
        let a = analysed(&compiled.steps, &compiled.out, &compiled.multi, &srcs, at);
        let chain = if need_chains {
            chained(&a, &compiled.out, compiled.nslots, &srcs, at, limits)
        } else {
            Err(rule::Refused { at: None, why: "skipped for generic exec" })
        };
        let decoded = if need_chains {
            let items: Vec<usize> = (0..archived.items.len())
                .filter(|k| !compiled.dropped.contains(k) && !matches!(archived.items[*k], ArchivedJoinItem::Head(_)))
                .collect();
            (items.len() == a.steps.len()).then(|| {
                let spec = <JoinSpec as rerail_section::Decode>::decode(archived, &rerail_section::Names::NONE);
                (spec, items)
            })
        } else {
            None
        };
        let rows = est.last().copied().filter(|r| r.is_finite()).unwrap_or(1.0).max(1.0);
        Ok(RawWriter { head, delta, is_whole, rule, rows, compiled, srcs, analysed: a, chain, decoded })
    };

    for line in spec.lines.iter() {
        match line {
            Line::Seed { head, join, est } => {
                let j = bound(join);
                let rule = rules.len();
                let w = compile_one(&j, *head as usize, None, false, rule, &est.0, at)?;
                rules.push(j);
                raw.push(w);
            }
            Line::Join { head, delta, join, whole, est } => {
                let j = bound(join);
                let rule = rules.len();
                let w = compile_one(&j, *head as usize, Some(*delta as usize), false, rule, &est.0, at)?;
                rules.push(j);
                raw.push(w);
                if let Some(wh) = whole.as_ref() {
                    let wh = bound(wh);
                    let wrule = rules.len();
                    // Whole join inherits default row estimate (1.0), matching setfix where `whole.est` is empty.
                    let ww = compile_one(&wh, *head as usize, Some(*delta as usize), true, wrule, &[], at)?;
                    rules.push(wh);
                    raw.push(ww);
                }
            }
            _ => {}
        }
    }

    // Apply readers' requested orders on component relations (`want_planning`).
    for w in &raw {
        for (rel, cols) in &w.analysed.multi {
            if let Some(ha) = head_ats.get_mut(*rel) {
                ha.want_planning(cols, &mut serves[*rel]);
            }
        }
    }

    // Plan producer-written orders for later readers (`orders::writes`, moved from setfix's `serving::written`).
    let name_refs: Vec<&str> = heads.iter().map(|h| h.name.as_str()).collect();
    let sk_refs: Vec<&[ColumnSketch]> = head_sketches.iter().map(|s| s.as_slice()).collect();
    let writes = plan_writes(&mut head_ats, &mut serves, &name_refs, &sk_refs);

    // Ensure by-value node indexes are built ahead for eligible one-column ordered probes before `order_plan` reads them.
    if at.switches().by_value {
        for w in &raw {
            for (k, st) in w.analysed.steps.iter().enumerate() {
                let (Step::Atom { src: Src::In(n), keys, .. } | Step::Scalar { src: Src::In(n), keys, .. }) = st else { continue };
                if keys.len() != 1 {
                    continue;
                }
                let Some(src) = w.srcs.get(*n).and_then(Option::as_ref) else { continue };
                if at.view(src).is_some() {
                    continue;
                }
                let col = keys[0].0;
                let then = w.analysed.ordered.iter().find(|&&(s, _)| s == k).map(|&(_, c)| c);
                if then.is_some() {
                    continue;
                }
                if let Some(r) = read_at(at, src, &[col], None)
                    && matches!(r.form, ReadForm::Order)
                {
                    at.ensure_by_value(src, col);
                }
            }
        }
    }

    // Detect which heads are actually read inside this component/cone.
    let mut head_is_read = vec![false; heads.len()];
    let mut any_head_read = false;
    for w in &raw {
        for st in &w.analysed.steps {
            let r_opt = match st {
                Step::Atom { src: Src::Full(r) | Src::Delta(r) | Src::FullMulti(r, _), .. }
                | Step::Scalar { src: Src::Full(r) | Src::Delta(r) | Src::FullMulti(r, _), .. }
                | Step::StrJoin { src: Src::Full(r) | Src::Delta(r) | Src::FullMulti(r, _), .. } => Some(*r),
                _ => None,
            };
            if let Some(r) = r_opt
                && r < head_is_read.len()
            {
                head_is_read[r] = true;
                any_head_read = true;
            }
        }
    }
    // In lean exec mode (`!need_chains`), decode `JoinSpec` only for writers of heads that are read intra-component
    // (needed by `orders::plan` to choose optimal `first_orders` for cone/recursive heads, skipped for exit-only heads).
    if !need_chains && any_head_read {
        for w in &mut raw {
            if head_is_read.get(w.head).copied().unwrap_or(false) {
                let archived = &*rules[w.rule];
                let items: Vec<usize> = (0..archived.items.len())
                    .filter(|k| !w.compiled.dropped.contains(k) && !matches!(archived.items[*k], ArchivedJoinItem::Head(_)))
                    .collect();
                w.decoded = (items.len() == w.analysed.steps.len()).then(|| {
                    let spec = <JoinSpec as rerail_section::Decode>::decode(archived, &rerail_section::Names::NONE);
                    (spec, items)
                });
            }
        }
    }

    // Build `WriterAt`s and compute the component's `OrderPlan`.
    let writers: Vec<WriterAt<'_>> = raw.iter().map(|w| WriterAt {
        plan: w.decoded.as_ref().map(|(spec, items)| JoinPlan { spec, pre: &[], skip: None, items }),
        head: w.head,
        rows: w.rows,
        analysed: &w.analysed,
        srcs: &w.srcs,
    }).collect();
    let (orders, priced) = if need_chains {
        order_plan(at, &head_ats, &writers, writes)
    } else {
        order_plan_exec(at, &head_ats, &writers, writes, any_head_read)
    };

    // Per-head reachability to itself (`recursive`).
    let nheads = heads.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nheads];
    for w in &raw {
        if let Some(d) = w.delta
            && d < nheads
            && w.head < nheads
            && !adj[d].contains(&w.head)
        {
            adj[d].push(w.head);
        }
    }
    for (src, head) in edges_from {
        if src < nheads && head < nheads && !adj[src].contains(&head) {
            adj[src].push(head);
        }
    }
    let mut recursive = vec![false; nheads];
    for r in 0..nheads {
        if cyclic_decl.contains(&r) {
            recursive[r] = true;
            continue;
        }
        let mut seen = vec![false; nheads];
        let mut stack = adj[r].clone();
        while let Some(x) = stack.pop() {
            if x == r {
                recursive[r] = true;
                break;
            }
            if !std::mem::replace(&mut seen[x], true) {
                stack.extend_from_slice(&adj[x]);
            }
        }
    }

    let planned: Vec<RulePlan> = raw.into_iter().enumerate().map(|(writer, w)| RulePlan {
        head: w.head,
        delta: w.delta,
        is_whole: w.is_whole,
        rule: w.rule,
        writer,
        compiled: w.compiled,
        srcs: w.srcs,
        analysed: w.analysed,
        chain: w.chain,
    }).collect();

    Ok(PlannedComp { name, heads, head_ats, rules, planned, orders, priced, recursive, lattice, gates, requests, unsupported })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan_at::{InputAt, KeptOrder, Part, ReadFacts, Switches, ViewAt, lying_of};
    use crate::spec::{Arg, ComponentSpec, Est, HeadTok, JoinItem, Line as SLine, Source as SSource, Start as SStart, Tok};
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{Relation, RelationW, Spec as RelSpec};
    use rerail_blocks::rows::RowsW;
    use std::collections::HashMap;

    struct MemPlan<'b> {
        block: &'b Block,
        rels: HashMap<String, &'b Relation>,
        atoms: Vec<String>,
    }

    impl<'b> MemPlan<'b> {
        fn new(block: &'b Block) -> Self {
            MemPlan { block, rels: HashMap::new(), atoms: Vec::new() }
        }
        fn add_rel(&mut self, name: &str, rows: &[[i64; 2]]) {
            let spec = RelSpec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
            let r = Relation::try_create(self.block, &spec, None).expect("a relation");
            let n = rows.len() as u32;
            if n > 0 {
                assert!(r.rows.try_reserve(self.block, u64::from(n)));
                // SAFETY: reserved above, written once here before any reader.
                unsafe {
                    r.rows.claim_reserved(n);
                    for (i, row) in rows.iter().enumerate() {
                        r.rows.put(i as u32, 0, row[0]);
                        r.rows.put(i as u32, 1, row[1]);
                    }
                    assert!(r.try_set_known(self.block, &[(0, n, &[0, 1])]));
                }
            }
            self.rels.insert(name.to_owned(), r);
        }
    }

    impl PlanAt for MemPlan<'_> {
        fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
            let Source::Native(n) = s else { return None };
            let rel = self.rels.get(n)?;
            Some(vec![Part::whole(rel)])
        }
        fn view(&self, _: &Source) -> Option<ViewAt> { None }
        fn lying(&self, s: &Source) -> Option<Lying> {
            let parts = self.relation(s)?;
            Some(lying_of(&parts))
        }
        fn dead(&self, _: &Source) -> bool { false }
        fn sketch(&self, _: &Source, _: usize) -> Option<ColumnSketch> { None }
        fn atom(&mut self, x: &str) -> i64 {
            if let Some(i) = self.atoms.iter().position(|a| a == x) {
                return i as i64;
            }
            self.atoms.push(x.to_owned());
            (self.atoms.len() - 1) as i64
        }
        fn text(&self, c: i64) -> String {
            self.atoms.get(c as usize).cloned().unwrap_or_default()
        }
        fn is_text(&self, c: i64, x: &str) -> bool {
            self.atoms.get(c as usize).is_some_and(|a| a == x)
        }
        fn one_row(&self, _: &Source, _: &[usize]) -> bool { false }
        fn input(&self, s: &Source) -> Option<InputAt> {
            let Source::Native(n) = s else { return None };
            let _rel = self.rels.get(n)?;
            Some(InputAt { name: Some(n.clone()), k: 2, base: false })
        }
        fn read_facts(&self, s: &Source, _: &[usize]) -> Option<ReadFacts> {
            let Source::Native(n) = s else { return None };
            let rel = self.rels.get(n)?;
            Some(ReadFacts { distinct: rel.rows.len().max(1) as f64, produced: true })
        }
        fn kept(&self, _: &Source) -> Vec<KeptOrder> { Vec::new() }
        fn recorded(&self, _: &str, _: usize, _: &[usize]) -> Option<crate::orders::Seen> { None }
        fn device_fn(&self, _: &str) -> Option<crate::rule::DeviceFn> { None }
        fn device_text(&self, _: &str) -> bool { false }
        fn switches(&self) -> Switches {
            Switches { row_programs: true, view_tests: true, keyed: true, latest: true, by_value: false }
        }
    }

    const LIMITS: Limits = Limits { slots: 24, steps: 32, witness_probes: 3, stage_keys: 8, stage_tests: 8 };

    #[test]
    fn plan_component_compiles_chains_and_plans_orders_before_ask() {
        let block = Block::anon(kind::FACTS, 16 << 20).with_free_list();
        let mut at = MemPlan::new(&block);
        at.add_rel("a", &[[1, 10], [2, 20]]);
        at.add_rel("b", &[[10, 100], [20, 200]]);
        let join = JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: SSource::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Atom { neg: false, src: SSource::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
            ],
            from: Vector::new(),
            plan_steps: 0,
        };
        let cs = ComponentSpec {
            name: "c_test".into(),
            lines: vec![
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![2.0]) },
            ],
        };
        let spec = cs.encode();
        let planned = plan_component(&spec, &mut at, LIMITS).expect("plan_component succeeds");
        let cp = planned.as_comp_plan();
        assert_eq!(cp.heads.len(), 1);
        assert_eq!(cp.heads[0].role, HeadRole::Exit);
        assert_eq!(cp.rules.len(), 1);
        assert_eq!(cp.planned.len(), 1);
        assert!(cp.planned[0].chain.is_ok(), "simple 2-atom join chains");
        assert_eq!(cp.orders.writers.len(), 1);
        assert_eq!(cp.orders.heads.len(), 1);
        assert_eq!(cp.recursive, &[false]);
    }

    #[test]
    fn plan_component_supports_cone_head_roles_and_recursion() {
        let block = Block::anon(kind::FACTS, 16 << 20).with_free_list();
        let mut at = MemPlan::new(&block);
        at.add_rel("edge", &[[1, 2], [2, 3]]);
        let seed = JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: SSource::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
            ],
            from: Vector::new(),
            plan_steps: 0,
        };
        let step = JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: SSource::Delta(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Atom { neg: false, src: SSource::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
            ],
            from: Vector::new(),
            plan_steps: 0,
        };
        let cs = ComponentSpec {
            name: "c_rec".into(),
            lines: vec![
                SLine::Rel { name: "reach".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Inner(rerail_blocks::vector![1]),
                SLine::Seed { head: 0, join: seed.encode(), est: Est(rerail_blocks::vector![2.0]) },
                SLine::Join { head: 0, delta: 0, join: step.encode(), whole: None, est: Est(rerail_blocks::vector![4.0]) },
            ],
        };
        let spec = cs.encode();
        let planned = plan_component_with_roles(&spec, &mut at, LIMITS, Some(&[HeadRole::Exit, HeadRole::Streamed])).expect("plan_component_with_roles succeeds");
        assert_eq!(planned.heads[0].role, HeadRole::Exit);
        assert_eq!(planned.heads[1].role, HeadRole::Streamed);
        assert_eq!(planned.recursive, vec![true, false]);
        assert_eq!(planned.planned.len(), 2);
        assert_eq!(planned.planned[1].delta, Some(0));
    }
}
