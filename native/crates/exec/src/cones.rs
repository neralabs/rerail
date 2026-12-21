//! Multi-stratum convex cone discovery and spec fusion (`ConeGraph`, `fuse_specs`) for non-specialized cone execution.
//!
//! Follows the convex-cone definition of decision 0765 / `program_image::cones`:
//! - Given a program's strata DAG and its leaving (output / externally read) relations, computes post-dominators to
//!   find maximal non-overlapping convex cones of 2+ fusable strata.
//! - Fuses a cone's per-stratum `ComponentSpec`s into a single unified `ComponentSpec` (rewriting inter-stratum
//!   `Source::Native(internal_rel)` reads into `Source::Full(head_idx)`) and automatically assigns each head its
//!   `HeadRole` (`Exit`, `Streamed`, or `Local`) for `plan_component_with_roles` -> `ConePlan::from_comp_plan`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use rerail_blocks::vector::Vector;

use crate::HeadRole;
use crate::spec::{ArchivedLine, ArchivedStart, Arg, ComponentSpec, Est, HeadTok, Join, JoinItem, JoinSpec, Line, Source, Spec, Start, Tok};

/// One stratum (SCC) in a program's dependency graph, as `ConeGraph::discover` sees it.
#[derive(Clone, Debug)]
pub struct StratumNode {
    /// Stratum index in topological order (`0..n`).
    pub id: usize,
    /// Relations produced by this stratum.
    pub heads: Vec<String>,
    /// All relations read by this stratum's rules (excluding base inputs not produced by any stratum).
    pub reads: Vec<String>,
    /// Whether this stratum may be fused into a non-specialized cone (false for views, native ops, kept strata,
    /// request-bearing strata, or SQL-only strata).
    pub fusable: bool,
}

/// One discovered convex cone of 2+ fusable strata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FusedCone {
    /// Stratum indices belonging to this cone, in topological order (dependencies first).
    pub strata: Vec<usize>,
    /// Relation names produced inside this cone that are read outside it or leave the program.
    pub exits: Vec<String>,
    /// Relation names produced and consumed strictly inside this cone.
    pub internals: Vec<String>,
}

/// Convex cone discovery over a stratum DAG using post-dominators (Cooper–Harvey–Kennedy).
pub struct ConeGraph;

impl ConeGraph {
    /// Discovers maximal non-overlapping convex cones of >= 2 fusable strata.
    ///
    /// A set of strata `C` is a convex cone with exit stratum `e` if:
    /// - Every stratum in `C` is fusable and reaches `e`;
    /// - Every path from any `s in C \ {e}` to a stratum outside `C` or to a leaving relation passes through `e`
    ///   (equivalently, `e` post-dominates every `s in C` in the graph rooted at a virtual exit sink connected from
    ///   all leaving strata and all non-fusable boundary strata).
    pub fn discover(strata: &[StratumNode], leaving: &BTreeSet<String>) -> Vec<FusedCone> {
        let n = strata.len();
        if n < 2 {
            return Vec::new();
        }
        let mut prod: HashMap<&str, usize> = HashMap::new();
        for (i, s) in strata.iter().enumerate() {
            for h in &s.heads {
                prod.insert(h.as_str(), i);
            }
        }
        // Build forward edges: producer -> consumer (excluding self-loops).
        let mut readers: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut deps: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, s) in strata.iter().enumerate() {
            let mut seen = BTreeSet::new();
            for r in &s.reads {
                if let Some(&p) = prod.get(r.as_str())
                    && p != i
                    && seen.insert(p)
                {
                    readers[p].push(i);
                    deps[i].push(p);
                }
            }
        }

        // Virtual exit sink `n`: connected from any stratum that produces a leaving relation, is non-fusable, or has
        // any non-fusable reader (so unfusable strata form hard cone boundaries).
        let sink = n;
        let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for i in 0..n {
            let mut leaves = strata[i].heads.iter().any(|h| leaving.contains(h)) || !strata[i].fusable;
            for &r in &readers[i] {
                if strata[r].fusable {
                    succs[i].push(r);
                } else {
                    leaves = true;
                }
            }
            if leaves || succs[i].is_empty() {
                succs[i].push(sink);
            }
        }

        // Compute immediate post-dominator `ipdom[i]` over reverse graph rooted at `sink`.
        // Strata are already topological (0..n), so reverse order `n-1..0` is a valid reverse postorder from `sink`.
        let mut ipdom: Vec<usize> = vec![usize::MAX; n + 1];
        ipdom[sink] = sink;
        let intersect = |mut a: usize, mut b: usize, ipdom: &[usize]| -> usize {
            while a != b {
                while a < b {
                    a = ipdom[a];
                }
                while b < a {
                    b = ipdom[b];
                }
            }
            a
        };
        let mut changed = true;
        while changed {
            changed = false;
            for i in (0..n).rev() {
                let mut new_d = usize::MAX;
                for &s in &succs[i] {
                    if ipdom[s] == usize::MAX {
                        continue;
                    }
                    new_d = if new_d == usize::MAX { s } else { intersect(new_d, s, &ipdom) };
                }
                if new_d != usize::MAX && new_d != ipdom[i] {
                    ipdom[i] = new_d;
                    changed = true;
                }
            }
        }

        // Collect post-dominator tree children.
        let mut pdom_children: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for i in 0..n {
            if ipdom[i] <= n {
                pdom_children[ipdom[i]].push(i);
            }
        }

        // Maximal non-overlapping cones: walk top-down from `sink`'s children. Each fusable child `e` of `sink`
        // (or any fusable root whose entire post-dom subtree is fusable) defines a maximal convex cone!
        let mut cones = Vec::new();
        let mut stack: Vec<usize> = pdom_children[sink].clone();
        while let Some(root) = stack.pop() {
            if !strata[root].fusable {
                for &ch in &pdom_children[root] {
                    stack.push(ch);
                }
                continue;
            }
            // Collect all fusable nodes in `root`'s post-dominator subtree; stop descending past any non-fusable node.
            let mut members = Vec::new();
            let mut dfs = vec![root];
            while let Some(u) = dfs.pop() {
                if !strata[u].fusable {
                    for &ch in &pdom_children[u] {
                        stack.push(ch);
                    }
                    continue;
                }
                members.push(u);
                for &ch in &pdom_children[u] {
                    dfs.push(ch);
                }
            }
            if members.len() < 2 {
                continue;
            }
            members.sort_unstable();
            let member_set: HashSet<usize> = members.iter().copied().collect();

            // Verify convexity: no member has a path to another member that exits `member_set`, and only `root`
            // (or members with leaving/external reads) are exits. (Post-dominance guarantees every `u != root` only
            // reaches outside via `root`, hence convexity holds automatically when all members are fusable!)
            let mut exits = Vec::new();
            let mut internals = Vec::new();
            for &m in &members {
                for h in &strata[m].heads {
                    let read_outside = readers[m]
                        .iter()
                        .any(|&r| !member_set.contains(&r) && strata[r].reads.iter().any(|x| x == h));
                    if leaving.contains(h) || read_outside {
                        exits.push(h.clone());
                    } else {
                        internals.push(h.clone());
                    }
                }
            }
            if !exits.is_empty() && !internals.is_empty() {
                cones.push(FusedCone { strata: members, exits, internals });
            }
        }

        cones.sort_by_key(|c| c.strata[0]);
        cones
    }
}

/// Result of fusing multiple per-stratum `ComponentSpec`s into a single cone `ComponentSpec` with classified head roles.
#[derive(Clone, Debug)]
pub struct FusedSpec {
    pub spec: ComponentSpec,
    pub roles: Vec<HeadRole>,
}

/// Fuses archived per-stratum `Spec` sections (`Section<ComponentSpec>`) belonging to one cone into a single
/// `FusedSpec` (`ComponentSpec` + `Vec<HeadRole>`).
pub fn fuse_archived_specs(name: &str, sections: &[&Spec], exits: &BTreeSet<String>) -> Result<FusedSpec, String> {
    let mut decoded = Vec::with_capacity(sections.len());
    for section in sections {
        let root = section.get();
        let bound = |h: &rerail_section::Handle<rerail_section::Section<JoinSpec>>| -> Join {
            rerail_section::Bound(section.bound(h).clone())
        };
        let mut lines = Vec::with_capacity(root.lines.len());
        for line in root.lines.iter() {
            match line {
                ArchivedLine::Rel { name: rname, types, start } => {
                    let st = match start {
                        ArchivedStart::Empty => Start::Empty,
                        ArchivedStart::Rows => Start::Rows,
                        ArchivedStart::From(q) => Start::From(q.as_str().to_owned()),
                        ArchivedStart::Base { old, gone, seeded } => Start::Base {
                            old: old.as_str().to_owned(),
                            gone: gone.as_str().to_owned(),
                            seeded: *seeded,
                        },
                    };
                    lines.push(Line::Rel {
                        name: rname.as_str().to_owned(),
                        types: types.as_str().to_owned(),
                        start: st,
                    });
                }
                ArchivedLine::NoWrite => lines.push(Line::NoWrite),
                ArchivedLine::Device => lines.push(Line::Device),
                ArchivedLine::Leveled(v) => lines.push(Line::Leveled(v.iter().map(|&x| x as usize).collect())),
                ArchivedLine::KeptRows(v) => lines.push(Line::KeptRows(v.iter().map(|&x| x as usize).collect())),
                ArchivedLine::Inner(v) => lines.push(Line::Inner(v.iter().map(|&x| x as usize).collect())),
                ArchivedLine::Sorted(v) => lines.push(Line::Sorted(v.iter().map(|&x| x as usize).collect())),
                ArchivedLine::Lattice { rel, keys, name: lname, widen } => lines.push(Line::Lattice {
                    rel: *rel as usize,
                    keys: *keys as usize,
                    name: lname.as_str().to_owned(),
                    widen: widen.get(),
                }),
                ArchivedLine::Key { rel, cols } => lines.push(Line::Key {
                    rel: *rel as usize,
                    cols: cols.iter().map(|&c| c as usize).collect(),
                }),
                ArchivedLine::Atoms { rel, cols } => lines.push(Line::Atoms {
                    rel: *rel as usize,
                    cols: cols.iter().map(|&c| c as usize).collect(),
                }),
                ArchivedLine::Stats(rel) => lines.push(Line::Stats(*rel as usize)),
                ArchivedLine::Seed { head, join, est } => lines.push(Line::Seed {
                    head: *head as usize,
                    join: bound(join),
                    est: Est(est.0.iter().copied().collect()),
                }),
                ArchivedLine::Join { head, delta, join, whole, est } => lines.push(Line::Join {
                    head: *head as usize,
                    delta: *delta as usize,
                    join: bound(join),
                    whole: whole.as_ref().map(bound),
                    est: Est(est.0.iter().copied().collect()),
                }),
                ArchivedLine::Gate { done, src, quiet, after } => lines.push(Line::Gate {
                    done: *done as usize,
                    src: src.get().map(|x| x as usize),
                    quiet: quiet.iter().map(|&x| x as usize).collect(),
                    after: after.iter().map(|&x| x as usize).collect(),
                }),
                _ => return Err("fuse_archived_specs: unsupported archived line in cone fusion".into()),
            }
        }
        decoded.push(ComponentSpec { name: root.name.as_str().to_owned(), lines });
    }
    let refs: Vec<&ComponentSpec> = decoded.iter().collect();
    fuse_specs(name, &refs, exits)
}

/// Fuses ordered per-stratum `ComponentSpec`s belonging to one cone into a single `ComponentSpec` + `Vec<HeadRole>`.
///
/// Rewrites every `Source::Native(r)` referencing an upstream head inside the cone into `Source::Full(head_idx)`,
/// renumbers all intra-component head indices (`Source::Full`, `Source::Delta`, `Seed`, `Join`, `Lattice`, `Gate`,
/// `Key`, `Atoms`, `KeptRows`, `Sorted`, `Leveled`), and classifies each head as `Exit`, `Streamed`, or `Local`.
pub fn fuse_specs(name: &str, specs: &[&ComponentSpec], exits: &BTreeSet<String>) -> Result<FusedSpec, String> {
    if specs.is_empty() {
        return Err("fuse_specs: empty spec list".into());
    }

    // Pass 1: collect all Rel declarations and assign unified head indices 0..total_heads.
    let mut head_names: Vec<String> = Vec::new();
    let mut name_to_head: HashMap<String, usize> = HashMap::new();
    let mut offsets: Vec<usize> = Vec::with_capacity(specs.len());
    let mut rel_lines: Vec<Line> = Vec::new();

    for cs in specs {
        let base = head_names.len();
        offsets.push(base);
        for line in &cs.lines {
            if let Line::Rel { name: rname, types, start } = line {
                if !matches!(start, Start::Empty) {
                    return Err(format!("fuse_specs: non-empty start on `{rname}` cannot be fused"));
                }
                let id = head_names.len();
                if name_to_head.insert(rname.clone(), id).is_some() {
                    return Err(format!("fuse_specs: duplicate head relation `{rname}`"));
                }
                head_names.push(rname.clone());
                rel_lines.push(Line::Rel { name: rname.clone(), types: types.clone(), start: Start::Empty });
            }
        }
    }
    let total_heads = head_names.len();

    // Pass 2: rewrite and merge all non-Rel lines, tracking usage metadata to classify HeadRole accurately.
    let mut out_lines: Vec<Line> = rel_lines;
    let mut has_lattice = vec![false; total_heads];
    let mut has_gate = vec![false; total_heads];
    let mut is_recursive = vec![false; total_heads];
    let mut read_count = vec![0usize; total_heads];
    let mut seed_count = vec![0usize; total_heads];
    let mut projects_away = vec![false; total_heads];
    let mut consumer_has_join = vec![false; total_heads];
    let mut stream_eligible = vec![true; total_heads];
    for (h, hname) in head_names.iter().enumerate() {
        // Demand relations exist to deduplicate requested keys before driving the demanded rule; streaming them
        // without deduplication replays the demanded join once per duplicate demand site.
        if hname.starts_with("rr_demand_") || hname.starts_with("demand_") {
            stream_eligible[h] = false;
        }
    }

    let rewrite_src = |src: &Source, base: usize| -> Source {
        match src {
            Source::Full(h) => Source::Full(h + base),
            Source::Delta(h) => Source::Delta(h + base),
            Source::Native(r) => match name_to_head.get(r) {
                Some(&up_h) => Source::Full(up_h),
                None => Source::Native(r.clone()),
            },
            other => other.clone(),
        }
    };

    let join_projects_away = |js: &JoinSpec| -> bool {
        let mut head_slots: Vec<usize> = Vec::new();
        for item in &js.items {
            if let JoinItem::Head(toks) = item {
                for ht in toks {
                    match ht {
                        HeadTok::Tok(Tok::Slot(s)) => head_slots.push(*s),
                        HeadTok::Cat(a, b) => {
                            head_slots.push(*a);
                            head_slots.push(*b);
                        }
                        _ => {}
                    }
                }
            }
        }
        for item in &js.items {
            if let JoinItem::Atom { neg: false, args, .. } = item {
                for a in args {
                    match a {
                        Arg::Tok(Tok::Wild) => return true,
                        Arg::Tok(Tok::Slot(s)) if !head_slots.contains(s) => return true,
                        _ => {}
                    }
                }
            }
        }
        false
    };

    let rewrite_join = |j: &Join,
                        base: usize,
                        read_count: &mut [usize],
                        stream_eligible: &mut [bool],
                        consumer_has_join: &mut [bool]|
     -> (Join, bool) {
        let mut js: JoinSpec = j.decode();
        let proj = join_projects_away(&js);
        // A consumer expands rows (multiplying any duplicates streamed from its lead) when a later positive atom
        // introduces a new variable/wildcard not bound by the lead atom, or when it runs an aggregate. A later
        // positive atom whose args are all already bound by the lead (e.g. `out(x, z) :- b(x, z), c(x)`) is a
        // pure semi-join filter and keeps streaming safe.
        let mut lead_slots: Vec<usize> = Vec::new();
        if let Some(JoinItem::Atom { neg: false, args, .. }) = js.items.first() {
            for a in args {
                if let Arg::Tok(Tok::Slot(s)) = a {
                    lead_slots.push(*s);
                }
            }
        }
        let does_expanding_join = js.items.iter().enumerate().any(|(idx, it)| match it {
            JoinItem::Atom { neg: false, args, .. } if idx > 0 => args.iter().any(|a| match a {
                Arg::Tok(Tok::Wild) => true,
                Arg::Tok(Tok::Slot(s)) => !lead_slots.contains(s),
                _ => false,
            }),
            JoinItem::Count { .. } | JoinItem::Extreme { .. } | JoinItem::StrJoin { .. } => true,
            _ => false,
        });
        for (item_i, item) in js.items.iter_mut().enumerate() {
            match item {
                JoinItem::Atom { neg, src, .. } => {
                    let new_src = rewrite_src(src, base);
                    match &new_src {
                        Source::Full(h) => {
                            read_count[*h] += 1;
                            if *neg || item_i != 0 {
                                stream_eligible[*h] = false;
                            } else if does_expanding_join {
                                consumer_has_join[*h] = true;
                            }
                        }
                        Source::Delta(h) => {
                            read_count[*h] += 1;
                            stream_eligible[*h] = false;
                        }
                        _ => {}
                    }
                    *src = new_src;
                }
                JoinItem::Count { src, .. }
                | JoinItem::Extreme { src, .. }
                | JoinItem::StrJoin { src, .. } => {
                    let new_src = rewrite_src(src, base);
                    if let Source::Full(h) | Source::Delta(h) = &new_src {
                        read_count[*h] += 1;
                        stream_eligible[*h] = false;
                    }
                    *src = new_src;
                }
                _ => {}
            }
        }
        (js.encode(), proj)
    };

    let shift_vec = |v: &Vector<usize>, base: usize| -> Vector<usize> {
        v.iter().map(|&h| h + base).collect()
    };

    for (cs, &base) in specs.iter().zip(&offsets) {
        for line in &cs.lines {
            match line {
                Line::Rel { .. } => {}
                Line::NoWrite => {}
                Line::Device => {}
                Line::Leveled(v) => out_lines.push(Line::Leveled(shift_vec(v, base))),
                Line::KeptRows(v) => out_lines.push(Line::KeptRows(shift_vec(v, base))),
                Line::Inner(v) => out_lines.push(Line::Inner(shift_vec(v, base))),
                Line::Sorted(v) => out_lines.push(Line::Sorted(shift_vec(v, base))),
                Line::Lattice { rel, keys, name: lname, widen } => {
                    let h = rel + base;
                    has_lattice[h] = true;
                    stream_eligible[h] = false;
                    out_lines.push(Line::Lattice { rel: h, keys: *keys, name: lname.clone(), widen: *widen });
                }
                Line::Key { rel, cols } => {
                    out_lines.push(Line::Key { rel: rel + base, cols: cols.clone() });
                }
                Line::Atoms { rel, cols } => {
                    out_lines.push(Line::Atoms { rel: rel + base, cols: cols.clone() });
                }
                Line::Stats(rel) => out_lines.push(Line::Stats(rel + base)),
                Line::Seed { head, join, est } => {
                    let h = head + base;
                    seed_count[h] += 1;
                    let (nj, proj) = rewrite_join(join, base, &mut read_count, &mut stream_eligible, &mut consumer_has_join);
                    if proj {
                        projects_away[h] = true;
                    }
                    out_lines.push(Line::Seed { head: h, join: nj, est: est.clone() });
                }
                Line::Join { head, delta, join, whole, est } => {
                    let h = head + base;
                    let d = delta + base;
                    is_recursive[h] = true;
                    is_recursive[d] = true;
                    stream_eligible[h] = false;
                    stream_eligible[d] = false;
                    let (nj, _) = rewrite_join(join, base, &mut read_count, &mut stream_eligible, &mut consumer_has_join);
                    let nw = whole.as_ref().map(|w| rewrite_join(w, base, &mut read_count, &mut stream_eligible, &mut consumer_has_join).0);
                    out_lines.push(Line::Join { head: h, delta: d, join: nj, whole: nw, est: est.clone() });
                }
                Line::Gate { done, src, quiet, after } => {
                    let d = done + base;
                    let s = src.map(|x| x + base);
                    let q = shift_vec(quiet, base);
                    let a = shift_vec(after, base);
                    has_gate[d] = true;
                    stream_eligible[d] = false;
                    if let Some(sh) = s {
                        has_gate[sh] = true;
                        stream_eligible[sh] = false;
                    }
                    for &qh in &q {
                        has_gate[qh] = true;
                        stream_eligible[qh] = false;
                    }
                    for &ah in &a {
                        has_gate[ah] = true;
                        stream_eligible[ah] = false;
                    }
                    out_lines.push(Line::Gate { done: d, src: s, quiet: q, after: a });
                }
                Line::Request(_)
                | Line::Produced(_)
                | Line::Probe { .. }
                | Line::Unplanned { .. }
                | Line::Edge(_)
                | Line::Measured { .. }
                | Line::KeptOld
                | Line::Remove { .. }
                | Line::AddChecked { .. }
                | Line::Recheck { .. } => {
                    return Err(format!("fuse_specs: unsupported line in cone fusion: {line:?}"));
                }
            }
        }
    }

    // A head may only be `HeadRole::Streamed` (zero-materialization, no deduplication) when it cannot multiply a
    // downstream join with duplicate tuples:
    // - single producer (`seed_count == 1`), not a demand set (`stream_eligible`), single consumer at lead (`read_count == 1`),
    // - not both projecting away body variables AND feeding a multi-atom/aggregate consumer (`!(projects_away && consumer_has_join)`),
    // - not recursive, gated, or lattice.
    let mut roles = Vec::with_capacity(total_heads);
    for h in 0..total_heads {
        let role = if exits.contains(&head_names[h]) {
            HeadRole::Exit
        } else if stream_eligible[h]
            && read_count[h] == 1
            && seed_count[h] == 1
            && !(projects_away[h] && consumer_has_join[h])
            && !is_recursive[h]
            && !has_lattice[h]
            && !has_gate[h]
        {
            HeadRole::Streamed
        } else {
            HeadRole::Local
        };
        roles.push(role);
    }

    // Sanity: keep `BTreeMap` import used if needed or ensure deterministic naming.
    let _ = BTreeMap::<usize, usize>::new;
    Ok(FusedSpec {
        spec: ComponentSpec { name: name.to_owned(), lines: out_lines },
        roles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{Arg, Est, HeadTok, Tok};

    fn jspec(items: Vec<JoinItem>) -> Join {
        JoinSpec { items, from: Vector::new(), plan_steps: 0 }.encode()
    }

    #[test]
    fn cone_graph_discovers_chain_and_diamond_respecting_unfusable_barriers() {
        // 0 (a) -> 1 (b) -> 3 (out)
        // 0 (a) -> 2 (c) -> 3 (out)
        // 4 (ext) -> 5 (final) with 4 unfusable (barrier)
        let strata = vec![
            StratumNode { id: 0, heads: vec!["a".into()], reads: vec!["base".into()], fusable: true },
            StratumNode { id: 1, heads: vec!["b".into()], reads: vec!["a".into()], fusable: true },
            StratumNode { id: 2, heads: vec!["c".into()], reads: vec!["a".into()], fusable: true },
            StratumNode { id: 3, heads: vec!["out".into()], reads: vec!["b".into(), "c".into()], fusable: true },
            StratumNode { id: 4, heads: vec!["ext".into()], reads: vec!["out".into()], fusable: false },
            StratumNode { id: 5, heads: vec!["final".into()], reads: vec!["ext".into()], fusable: true },
        ];
        let leaving: BTreeSet<String> = ["final".to_owned()].into_iter().collect();
        let cones = ConeGraph::discover(&strata, &leaving);
        assert_eq!(cones.len(), 1);
        assert_eq!(cones[0].strata, vec![0, 1, 2, 3]);
        assert_eq!(cones[0].exits, vec!["out"]);
        assert_eq!(cones[0].internals, vec!["a", "b", "c"]);
    }

    #[test]
    fn fuse_specs_rewrites_native_reads_and_classifies_streamed_local_exit() {
        // Diamond + tail:
        // s0: a(x) :- base(x).                   -> read by s1 and s2 -> Local!
        // s1: b(x) :- a(x).                      -> read once by s3 as lead -> Streamed!
        // s2: c(x) :- a(x).                      -> read by s3 as 2nd atom (probe) -> Local!
        // s3: out(x) :- b(x), c(x).              -> Exit!
        let s0 = ComponentSpec {
            name: "s0".into(),
            lines: vec![
                Line::Rel { name: "a".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("base".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let s1 = ComponentSpec {
            name: "s1".into(),
            lines: vec![
                Line::Rel { name: "b".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let s2 = ComponentSpec {
            name: "s2".into(),
            lines: vec![
                Line::Rel { name: "c".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let s3 = ComponentSpec {
            name: "s3".into(),
            lines: vec![
                Line::Rel { name: "out".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Atom { neg: false, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let exits: BTreeSet<String> = ["out".to_owned()].into_iter().collect();
        let fused = fuse_specs("diamond_cone", &[&s0, &s1, &s2, &s3], &exits).expect("fuse");
        assert_eq!(fused.roles, vec![HeadRole::Local, HeadRole::Streamed, HeadRole::Local, HeadRole::Exit]);

        // Verify s3's Seed now references Source::Full(1) and Source::Full(2), not Source::Native.
        let s3_seed = fused
            .spec
            .lines
            .iter()
            .find_map(|l| match l {
                Line::Seed { head: 3, join, .. } => Some(join.decode()),
                _ => None,
            })
            .expect("s3 seed");
        assert!(matches!(s3_seed.items[0], JoinItem::Atom { src: Source::Full(1), .. }));
        assert!(matches!(s3_seed.items[1], JoinItem::Atom { src: Source::Full(2), .. }));
    }

    #[test]
    fn fuse_specs_demotes_demand_multi_seed_and_projecting_expanding_join_to_local() {
        // 1) Demand head (`rr_demand_agg_x`) is non-projecting and feeds a pure semi-join filter so only the demand
        //    prefix check demotes it to `Local`.
        let d0 = ComponentSpec {
            name: "d0".into(),
            lines: vec![
                Line::Rel { name: "rr_demand_agg_x".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("base".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let d1 = ComponentSpec {
            name: "d1".into(),
            lines: vec![
                Line::Rel { name: "out".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("rr_demand_agg_x".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Atom { neg: false, src: Source::Native("ok".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let exits: BTreeSet<String> = ["out".to_owned()].into_iter().collect();
        let fused = fuse_specs("demand_cone", &[&d0, &d1], &exits).expect("fuse");
        assert_eq!(fused.roles, vec![HeadRole::Local, HeadRole::Exit]);

        // 1b) A non-demand projecting head feeding a pure semi-join filter (`ok(x)` binds no new slot) stays `Streamed`.
        let s0 = ComponentSpec {
            name: "s0".into(),
            lines: vec![
                Line::Rel { name: "proj_ok".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("base".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let s1 = ComponentSpec {
            name: "s1".into(),
            lines: vec![
                Line::Rel { name: "out".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("proj_ok".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Atom { neg: false, src: Source::Native("ok".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let fused_semi = fuse_specs("semi_cone", &[&s0, &s1], &exits).expect("fuse");
        assert_eq!(fused_semi.roles, vec![HeadRole::Streamed, HeadRole::Exit]);

        // 2) Non-demand projecting head feeding an expanding join (`edge(x, y)` introduces new slot 1) must stay `Local`.
        let p0 = ComponentSpec {
            name: "p0".into(),
            lines: vec![
                Line::Rel { name: "proj".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("base".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let p1 = ComponentSpec {
            name: "p1".into(),
            lines: vec![
                Line::Rel { name: "out".into(), types: "ii".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("proj".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Atom { neg: false, src: Source::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let fused_proj = fuse_specs("proj_cone", &[&p0, &p1], &exits).expect("fuse");
        assert_eq!(fused_proj.roles, vec![HeadRole::Local, HeadRole::Exit]);

        // 3) Multi-seed union head must stay `Local` so union duplicates are deduplicated before downstream work.
        let m0 = ComponentSpec {
            name: "m0".into(),
            lines: vec![
                Line::Rel { name: "u".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let m1 = ComponentSpec {
            name: "m1".into(),
            lines: vec![
                Line::Rel { name: "out".into(), types: "i".into(), start: Start::Empty },
                Line::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("u".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                    ]),
                    est: Est(Vector::new()),
                },
            ],
        };
        let fused_multi = fuse_specs("multi_cone", &[&m0, &m1], &exits).expect("fuse");
        assert_eq!(fused_multi.roles, vec![HeadRole::Local, HeadRole::Exit]);
    }
}
