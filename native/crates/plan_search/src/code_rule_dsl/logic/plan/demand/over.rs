//! The negation split's readings over the program's version (t36 item 6): which relations it demands
//! (`candidates`), and each reader's split (`analyse`), as `split_negations` and `split_with` read the tree. The
//! rules are read by their handles, each variable by its name; the program's other fields by `Fields`.

use rerail_blocks::vector::Vector;
use super::super::super::program_image::{AtomRef, CmpOp, Lit, LitRef, RelId, RuleRef, Slot, TermRef, Version};
use super::super::body::{Placed, lit_vars, term_vars, VarSet};
use super::super::fields::Fields;
use super::Split;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A rule of the version, its variables by name.
pub struct R<'v> {
    v: &'v Version,
    r: RuleRef<'v>,
    pub lits: Vec<LitRef<'v>>,
}

impl<'v> R<'v> {
    pub fn of(p: &'v Placed, k: usize) -> R<'v> {
        let r = p.rule(k);
        R { v: &p.v, r, lits: r.body().collect() }
    }
    fn name(&self, s: Slot) -> &'v str {
        self.v.text(self.r.var(s))
    }
    fn names(&self, vs: &VarSet) -> BTreeSet<String> {
        vs.iter().map(|s| self.name(s).to_owned()).collect()
    }
    fn lit_vars(&self, i: usize) -> BTreeSet<String> {
        self.names(&lit_vars(self.lits[i]))
    }
    fn lit_slots(&self, i: usize) -> VarSet {
        lit_vars(self.lits[i])
    }
    /// The head's variables as a compact `VarSet` (zero heap allocation).
    fn head_slots(&self) -> VarSet {
        let mut vs = VarSet::new();
        self.r.head().args().for_each(|t| term_vars(t, &mut vs));
        vs
    }
    /// The head's variables, those inside a call too.
    fn head_vars(&self) -> BTreeSet<String> {
        self.names(&self.head_slots())
    }
    pub fn rel(&self, a: AtomRef<'_>) -> &'v str {
        self.v.rel_name(a.rel())
    }
    pub fn head(&self) -> &'v str {
        self.rel(self.r.head())
    }
    /// Literal `i` as an atom (an aggregate's too).
    fn atom(&self, i: usize) -> Option<AtomRef<'v>> {
        self.lits[i].atom()
    }
    /// Literal `i` as a plain atom.
    pub fn plain(&self, i: usize) -> Option<AtomRef<'v>> {
        match self.lits[i].view() {
            Lit::Atom(a) => Some(a),
            _ => None,
        }
    }
}

/// A base relation of the corpus: an input, a view of an input's columns, a `nearest_<set>` or an `inside_<set>`.
pub fn base(f: &Fields<'_>, rel: &str, a: AtomRef<'_>) -> bool {
    f.is_input(rel) || super::super::super::front::is_transduced(rel) || view_of(f, a).is_some()
}

/// Atom `a` of a view of an input's columns (Q37, `kind(n, k) :- node(_, n, k, _, _)`) as the input's reads it: the
/// input, and its column of each of the view's. A view is the input's rows, so it is a base relation here: taken as
/// derived, `kind(o, "type_alias_statement")` bound nothing, a definition's `field(o, "left", l)` (8,152 rows in a
/// chunk of PostHog) made `tp_name` large and so demanded, and `tp_ref`'s split made every identifier with each of
/// its ancestors (55 M rows a cold run; work queue Q88's measurement).
pub fn view_of<'v>(f: &Fields<'v>, a: AtomRef<'_>) -> Option<(String, Vector<usize>)> {
    if f.is_input(f.v.rel_name(a.rel())) {
        return None;
    }
    let mut rules = f.v.heads(a.rel());
    let (Some(r), None) = (rules.next(), rules.next()) else { return None };
    super::super::input_view_shape(f.v, r, |x| f.is_input(x))
}

/// Cached `view_of` lookup per `RelId` so hot loops (`base`, `base_rows`, `base_fan`) do not recompute
/// `input_view_shape` and allocate `(String, Vector<usize>)` thousands of times per chunk.
#[derive(Default)]
struct ViewCache {
    entries: HashMap<RelId, Option<(String, Vector<usize>)>>,
}

impl ViewCache {
    fn get<'a>(&'a mut self, f: &Fields<'_>, a: AtomRef<'_>) -> Option<&'a (String, Vector<usize>)> {
        let rel_id = a.rel();
        self.entries.entry(rel_id).or_insert_with(|| view_of(f, a)).as_ref()
    }
    fn is_base(&mut self, f: &Fields<'_>, rel: &str, a: AtomRef<'_>) -> bool {
        f.is_input(rel) || super::super::super::front::is_transduced(rel) || self.get(f, a).is_some()
    }
}

/// The rows a base atom reaches: its relation's, or, with constants, the fewest postings of one of them (a view's
/// those of its input's columns).
fn base_rows_with(f: &Fields<'_>, model: &super::super::Model, rel: &str, a: AtomRef<'_>, view: Option<&(String, Vector<usize>)>) -> f64 {
    let (rel, at): (&str, Option<&[usize]>) = match view {
        Some((input, at)) => (input.as_str(), Some(at.as_slice())),
        None => (rel, None),
    };
    let all = if super::super::super::front::is_transduced(rel) { model.stats.nodes } else { model.card(rel) };
    let decl = f.v.decl_of(rel);
    a.args()
        .enumerate()
        .filter_map(|(c, t)| {
            let v = match t {
                TermRef::Int(i) => super::super::Constant::Int(i),
                TermRef::Branded(a) => super::super::Constant::Int(a.value()),
                _ => return None,
            };
            let c = match at {
                Some(at) => *at.get(c)?,
                None => c,
            };
            let name = decl.as_ref().and_then(|d| d.cols().nth(c)).map(|(n, _)| f.v.text(n))?;
            // A value missing from estimated postings (`Stats::estimated`) is rare here: the demand's bar (`large`)
            // asks whether a scan is big, and a value the counted sample lacks is not, so it counts none, as before
            // estimates were marked. The join pricer takes such a value as unknown instead. Taken as the whole
            // relation, or as one value's share (this model has no distinct counts for the inputs yet: the whole
            // again), a rare field (`#f65567`, a definition's type parameters) made `tp_name` demanded, and
            // `tp_ref`'s split made every identifier with each of its ancestors (54 M rows of a cold PostHog run).
            model.stats.const_freq(rel, name, &v).map(|n| n as f64).or_else(|| model.stats.estimated.contains(rel).then_some(0.0))
        })
        .fold(all, f64::min)
}

/// The rows a probe of base atom `a` by its column `c` meets: its relation's posting-weighted fan (a view's, its
/// input's column's), else its rows over the column's distinct values.
fn base_fan_with(model: &super::super::Model, rel: &str, view: Option<&(String, Vector<usize>)>, c: usize) -> f64 {
    let (rel, c) = match view {
        Some((input, at)) => match at.get(c) {
            Some(&c) => (input.as_str(), c),
            None => return f64::INFINITY,
        },
        None => (rel, c),
    };
    let all = if super::super::super::front::is_transduced(rel) { model.stats.nodes } else { model.card(rel) };
    model.stats.fan.at(rel, c).copied().unwrap_or_else(|| all / model.ndv_or_default(rel, c)).max(1.0)
}

/// An atom that restricts the rows a body reaches: a derived relation (not a text test, whose selectivity is unknown),
/// or a base atom whose measured rows are fewer than a scan's (`node(_, $n, 1223, _, _)`, not the 6M identifiers of
/// `node(_, $n, 1025, _, _)`).
/// A derived relation of a row per node (`per_node_relations`) restricts nothing: two of its atoms joined off their
/// key (`mf_def($c, $f), mf_def($a, $f)`) are every pair of nodes in a def, 22M rows of `pre_292` on 91 files.
fn anchor(f: &Fields<'_>, model: &super::super::Model, per_node: &HashSet<&str>, views: &mut ViewCache, rel: &str, a: AtomRef<'_>) -> bool {
    if rel.starts_with("strtest_") || rel.starts_with("demand_") {
        return false;
    }
    if views.is_base(f, rel, a) {
        let view = views.get(f, a);
        base_rows_with(f, model, rel, a, view) < model.stats.nodes / 32.0
    } else {
        !per_node.contains(rel)
    }
}

/// The derived relations of a row per node: one of their rules reads its head's key only at the key of a per-node
/// read (a `nearest`, an axis or a kind-free `node` atom, or another such relation; `mf_def(n, f) :- mf_up(n, f), ..`
/// over `mf_up(n, o) :- nearest(n, o, mf_mark), ..`). A rule whose positive atom tests the key otherwise
/// (`kind(c, "call")`) restricts it. Structural: no estimate is read.
pub fn per_node_relations(rules: &[R<'_>]) -> BTreeSet<String> {
    per_node_relations_borrowed(rules).into_iter().map(str::to_owned).collect()
}

fn per_node_relations_borrowed<'v>(rules: &[R<'v>]) -> HashSet<&'v str> {
    let mut out: HashSet<&'v str> = HashSet::new();
    loop {
        let before = out.len();
        for r in rules {
            if out.contains(r.head()) {
                continue;
            }
            let Some(TermRef::Var(key)) = r.r.head().args().next() else { continue };
            let (mut sourced, mut restricted) = (false, false);
            for i in 0..r.lits.len() {
                match r.lits[i].view() {
                    Lit::Nearest { n, a, .. } => {
                        if n == key {
                            sourced = true;
                        } else if a == key {
                            restricted = true;
                        }
                    }
                    Lit::Atom(a) if !a.neg() => {
                        let mut count = 0usize;
                        let mut first_col = 0usize;
                        for (c, t) in a.args().enumerate() {
                            if t.var() == Some(key) {
                                if count == 0 {
                                    first_col = c;
                                }
                                count += 1;
                            }
                        }
                        if count == 0 {
                            continue;
                        }
                        let rel = r.rel(a);
                        let source = if super::super::super::front::is_transduced(rel) || out.contains(rel) {
                            count == 1 && first_col == 0
                        } else {
                            rel == "node" && count == 1 && first_col == 1 && matches!(a.args().nth(2), Some(TermRef::Wild))
                        };
                        if source { sourced = true } else { restricted = true }
                    }
                    // A comparison or a negation on the key (a scope's `$d = @doc($n), !rr_scope_not($d)`) keeps
                    // a share of unknown size: it does not make the relation small.
                    _ => {}
                }
            }
            if sourced && !restricted {
                out.insert(r.head());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// The relations `split_negations` demands, before its rounds (the module's conditions): derived, not kept, not
/// recursive, read only by atoms of variable or constant arguments, and large (or `magic`).
pub fn candidates<'v>(f: &Fields<'v>, p: &'v Placed, model: &super::super::Model) -> BTreeSet<&'v str> {
    let n = p.len();
    let rules: Vec<R<'v>> = (0..n).map(|k| R::of(p, k)).collect();
    let kept = |rel: &str| {
        f.is_output(rel)
            || f.is_input(rel)
            || f.lattice(rel)
            || f.native(rel).is_some()
            || f.has_facts(rel)
            || f.demanded(rel)
            || f.gate(rel)
            || f.qualified(rel, "no_magic")
    };
    let mut by_rel: BTreeMap<&str, Vec<&R<'v>>> = BTreeMap::new();
    for r in &rules {
        by_rel.entry(r.head()).or_default().push(r);
    }
    // Starts from every node: a `nearest_<set>`, `inside_<set>` or kind-free `node` atom on its key.
    let per_node = |r: &R<'_>| -> bool {
        let Some(TermRef::Var(key)) = r.r.head().args().next() else { return false };
        let on_key = |a: AtomRef<'_>, c: usize| a.args().nth(c).and_then(|t| t.var()) == Some(key);
        (0..r.lits.len()).any(|i| match r.lits[i].view() {
            Lit::Atom(a) if !a.neg() => {
                let rel = r.rel(a);
                (super::super::super::front::is_transduced(rel) && on_key(a, 0))
                    || (rel == "node" && on_key(a, 1) && matches!(a.args().nth(2), Some(TermRef::Wild)))
            }
            Lit::Nearest { n, .. } => n == key,
            _ => false,
        })
    };
    // A scan of the corpus: per head variable, the fewest rows of a base atom that binds it (measured counts of the
    // base relations and of the program's constants, not estimates of derived relations), and the most of those over
    // the head's variables; `None` when no base atom binds one. Not the key's alone: in
    // `restores(s, x, a) :- binding(s, x, site, _), site != a, earlier(site, a)` a derived atom binds the key `s`,
    // and `earlier`'s `docof(a, d)` makes a row for every node after each site (1.6 M rows on the Python pack's
    // fixtures, for a reader that asks about 483).
    // A variable's rows are also those of another variable of a base atom they share, times the rows a probe of that
    // atom by the other's column meets: `pat_tail(n) :- kind(d, "dotted_name"), child(d, n, i), …` binds `n` from
    // the few dotted names' children, not from every `child` row. Taken as `child`'s rows, `pat_tail` was demanded:
    // `nameref`'s split made a `pre_` relation of every identifier, a demand of 236 k rows and a second pass, 0.45 s
    // of a cold hogql run's strata CPU against 0.22 s for `nameref` whole.
    let mut views = ViewCache::default();
    let scan = |r: &R<'_>, views: &mut ViewCache| -> Option<f64> {
        let rows = var_rows(f, model, views, r, None, None);
        r.r.head().args().filter_map(|t| t.var()).filter_map(|v| slot_row(&rows, v)).reduce(f64::max)
    };
    // A scan is worth demanding when it reaches at least this many rows: the rows not built must outweigh the strata
    // the split adds (`pre_<i>` and `demand_<r>`, opened in every chunk). Its other rules (a join of derived relations,
    // `m132(n) :- pre(n), m131(n)`) take the demand too, which only narrows them.
    let large = model.stats.nodes / 32.0;
    let recursive = |rel: &str, rs: &[&R<'_>]| rs.iter().any(|r| (0..r.lits.len()).any(|i| r.atom(i).is_some_and(|a| r.rel(a) == rel)));
    let reads_demand = |r: &R<'_>| (0..r.lits.len()).any(|i| r.plain(i).is_some_and(|a| r.rel(a).starts_with("demand_")));
    let mut candidates: BTreeSet<&'v str> = BTreeSet::new();
    for (&rel, rs) in &by_rel {
        if kept(rel) || recursive(rel, rs) || rs.iter().any(|r| reads_demand(r)) {
            continue;
        }
        if f.qualified(rel, "magic")
            || rs.iter().all(|r| per_node(r))
            || rs.iter().filter_map(|r| scan(r, &mut views)).sum::<f64>() >= large
        {
            candidates.insert(rel);
        }
    }
    // Read only by atoms (negated or positive) whose arguments are variables or constants; and read somewhere: a
    // relation nothing reads stays as it is.
    let mut read: HashSet<&str> = HashSet::new();
    for r in &rules {
        for i in 0..r.lits.len() {
            match r.lits[i].view() {
                Lit::Atom(a) if a.args().all(|t| matches!(t, TermRef::Var(_) | TermRef::Int(_) | TermRef::Branded(_) | TermRef::Str(_))) => {}
                Lit::Atom(a) | Lit::Agg { atom: a, .. } => {
                    candidates.remove(r.rel(a));
                }
                _ => {}
            }
            if let Some(a) = r.atom(i) {
                read.insert(r.rel(a));
            }
        }
    }
    candidates.retain(|r| read.contains(r));
    // A demand pays where its readers ask about fewer keys than the relation holds. `bind_only`, ten rules read only
    // negated, was demanded by every name read (`rf_read`, `def_outside`, `ref_site`): its keys nearly all of the
    // relation's, the demand saved no row, and each of its rules joined the demand first (t57 §8, E4: 19,527 units
    // for 932 rows). Both sizes are the scan's, a derived atom bounded by its relation's own size (`Sizes`); a
    // relation of a row per node, or one either size is unknown for, is demanded as before.
    let mut sizes = Sizes { f, model, by_rel: &by_rel, views: &mut views, memo: HashMap::new(), visiting: HashSet::new() };
    // Each candidate's atom reads (rule, literal), in the rules' order: one walk of the program, not one a candidate.
    let mut atom_reads: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
    for (k, r) in rules.iter().enumerate() {
        for i in 0..r.lits.len() {
            if let Lit::Atom(a) = r.lits[i].view() {
                let rel = r.rel(a);
                if candidates.contains(rel) {
                    atom_reads.entry(rel).or_default().push((k, i));
                }
            }
        }
    }
    candidates.retain(|rel| {
        if f.qualified(rel, "magic") || by_rel.get(rel).is_some_and(|rs| rs.iter().all(|r| per_node(r))) {
            return true;
        }
        let Some(own) = sizes.rows(rel) else { return true };
        let mut asked = 0.0;
        for &(k, i) in atom_reads.get(rel).map_or(&[][..], Vec::as_slice) {
            let r = &rules[k];
            let Lit::Atom(a) = r.lits[i].view() else { continue };
            let Some(key) = a.args().next().and_then(|t| t.var()) else { return true };
            let got = {
                let rows = var_rows_with_sizes(f, model, r, Some(i), &mut sizes);
                slot_row(&rows, key)
            };
            match got {
                Some(n) => asked += n,
                None => return true,
            }
        }
        // Demanded, each of its rules joins the keys asked first: its work is at least those keys a rule, against at
        // least its own rows whole. `bind_only`'s seven rules over 57,000 keys a chunk were demanded against an
        // estimate of 70,000 rows (17,600 made): 12.2 M rows of work demanded, 5.6 M whole.
        let rules_of = by_rel.get(rel).map_or(1, |rs| rs.len().max(1)) as f64;
        let keep = asked * rules_of < own;
        if !keep {
            super::super::super::profile::decision("demand (decision 0048)", || format!("{rel}: whole, its readers ask about {asked:.0} keys, each for {rules_of:.0} rules, of its {own:.0} rows"));
        }
        keep
    });
    candidates
}

#[inline]
fn slot_row(rows: &[f64], s: Slot) -> Option<f64> {
    let x = *rows.get(s.0 as usize)?;
    x.is_finite().then_some(x)
}

#[inline]
fn set_min_row(rows: &mut [f64], s: Slot, n: f64) -> bool {
    let idx = s.0 as usize;
    if idx < rows.len() && n < rows[idx] {
        rows[idx] = n;
        true
    } else {
        false
    }
}

/// Per variable of rule `r`, the fewest rows a positive atom that binds it reaches: a base atom's measured rows (and
/// its constants' postings), and another variable's rows times the fan of a base atom they share
/// (`pat_tail(n) :- kind(d, "dotted_name"), child(d, n, i), …` binds `n` from the few dotted names' children, not
/// from every `child` row). With `sizes`, a derived atom's relation's own size bounds its variables too. `skip`: a
/// literal left out (a reader's read of the relation it asks about).
fn var_rows(f: &Fields<'_>, model: &super::super::Model, views: &mut ViewCache, r: &R<'_>, skip: Option<usize>, _unused: Option<()>) -> Vec<f64> {
    var_rows_inner(f, model, views, r, skip, None)
}

fn var_rows_with_sizes<'v>(f: &Fields<'_>, model: &super::super::Model, r: &R<'v>, skip: Option<usize>, sizes: &mut Sizes<'_, 'v>) -> Vec<f64> {
    // Split borrow: evaluate derived atom sizes first via `sizes` (which owns `&mut views`), then run the fixpoint.
    let mut rows = vec![f64::INFINITY; r.r.var_count()];
    let mut base_atoms: Vec<(AtomRef<'_>, &str, Vec<Option<Slot>>)> = Vec::new();
    for i in (0..r.lits.len()).filter(|&i| Some(i) != skip) {
        if let Lit::Ast { node, matcher, .. } = r.lits[i].view()
            && let Some(n) = ast_rows(f, model, matcher)
        {
            set_min_row(&mut rows, node, n);
            continue;
        }
        let Lit::Atom(a) = r.lits[i].view() else { continue };
        if a.neg() {
            continue;
        }
        let rel = r.rel(a);
        if sizes.views.is_base(f, rel, a) {
            let view = sizes.views.get(f, a);
            let n = base_rows_with(f, model, rel, a, view);
            let vars: Vec<Option<Slot>> = a.args().map(|t| t.var()).collect();
            for v in vars.iter().flatten() {
                set_min_row(&mut rows, *v, n);
            }
            base_atoms.push((a, rel, vars));
        } else if let Some(n) = sizes.rows(rel) {
            for v in a.args().filter_map(|t| t.var()) {
                set_min_row(&mut rows, v, n);
            }
        }
    }
    finish_var_rows(f, model, sizes.views, r, skip, &mut rows, &base_atoms);
    rows
}

fn var_rows_inner(f: &Fields<'_>, model: &super::super::Model, views: &mut ViewCache, r: &R<'_>, skip: Option<usize>, _unused: Option<()>) -> Vec<f64> {
    let mut rows = vec![f64::INFINITY; r.r.var_count()];
    let mut base_atoms: Vec<(AtomRef<'_>, &str, Vec<Option<Slot>>)> = Vec::new();
    for i in (0..r.lits.len()).filter(|&i| Some(i) != skip) {
        // An `ast` literal (decision 0106): its node is one of its matcher's root kind's nodes.
        if let Lit::Ast { node, matcher, .. } = r.lits[i].view()
            && let Some(n) = ast_rows(f, model, matcher)
        {
            set_min_row(&mut rows, node, n);
            continue;
        }
        let Lit::Atom(a) = r.lits[i].view() else { continue };
        if a.neg() {
            continue;
        }
        let rel = r.rel(a);
        if views.is_base(f, rel, a) {
            let view = views.get(f, a);
            let n = base_rows_with(f, model, rel, a, view);
            let vars: Vec<Option<Slot>> = a.args().map(|t| t.var()).collect();
            for v in vars.iter().flatten() {
                set_min_row(&mut rows, *v, n);
            }
            base_atoms.push((a, rel, vars));
        }
    }
    finish_var_rows(f, model, views, r, skip, &mut rows, &base_atoms);
    rows
}

fn finish_var_rows(f: &Fields<'_>, model: &super::super::Model, views: &mut ViewCache, r: &R<'_>, skip: Option<usize>, rows: &mut [f64], base_atoms: &[(AtomRef<'_>, &str, Vec<Option<Slot>>)]) {
    // A variable a comparison computes from others (`$x = @rr_node_text_any($n)`, `$s = $a`): a value for each of
    // their rows at most.
    let computed: Vec<(Slot, VarSet)> = (0..r.lits.len())
        .filter(|&i| Some(i) != skip)
        .filter_map(|i| match r.lits[i].view() {
            Lit::Cmp { l, op: CmpOp::Eq, r: t } => Some((l, t)),
            _ => None,
        })
        .flat_map(|(l, t)| [(l, t), (t, l)])
        .filter_map(|(v, t)| {
            let v = v.var()?;
            let mut from = VarSet::new();
            term_vars(t, &mut from);
            (!from.contains(v)).then_some((v, from))
        })
        .collect();
    if base_atoms.is_empty() && computed.is_empty() {
        return;
    }
    for _ in 0..base_atoms.len() + computed.len() {
        let mut changed = false;
        for (v, from) in &computed {
            let Some(n) = from.iter().try_fold(1.0f64, |n, u| slot_row(rows, u).map(|m| n * m)) else { continue };
            if set_min_row(rows, *v, n) {
                changed = true;
            }
        }
        for (a, rel, vars) in base_atoms {
            let view = views.get(f, *a);
            for (c, u) in vars.iter().enumerate() {
                let Some(u) = u else { continue };
                let Some(ru) = slot_row(rows, *u) else { continue };
                let reach = ru * base_fan_with(model, rel, view, c);
                for v in vars.iter().flatten().filter(|v| *v != u) {
                    if set_min_row(rows, *v, reach) {
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// The rows an `ast` literal of `matcher` reaches: its root kind's nodes (`TreeStats`, by the kind's name as its
/// grammar names it); `None` for a matcher of no single root kind, or a kind the statistics do not count.
fn ast_rows(f: &Fields<'_>, model: &super::super::Model, matcher: super::super::super::program_image::AtomId) -> Option<f64> {
    let kind = super::super::text_demand::root_kind(f.text(matcher))?;
    let bare = kind.rsplit(':').next().unwrap_or(&kind);
    model.stats.tree.freq(bare).map(|n| n as f64)
}

/// A derived relation's size by its rules' scans (`var_rows`): per rule the most rows of its head's variables, summed
/// over its rules; `None` where a rule's head is bound by no atom of a known size, or the relation is recursive.
/// Measured counts and the program's constants only, as the scan's, through the derived relations below.
struct Sizes<'a, 'v> {
    f: &'a Fields<'v>,
    model: &'a super::super::Model,
    by_rel: &'a BTreeMap<&'v str, Vec<&'a R<'v>>>,
    views: &'a mut ViewCache,
    memo: HashMap<&'v str, Option<f64>>,
    visiting: HashSet<&'v str>,
}

impl<'v> Sizes<'_, 'v> {
    fn rows(&mut self, rel: &'v str) -> Option<f64> {
        if let Some(n) = self.memo.get(rel) {
            return *n;
        }
        // A relation another part derives (`Fields::given`): its measured rows, where the statistics have them.
        let Some(rules) = self.by_rel.get(rel) else {
            return self.model.stats.card.get(rel).copied();
        };
        if !self.visiting.insert(rel) {
            return None;
        }
        let (f, model) = (self.f, self.model);
        let mut total = Some(0.0);
        for &r in rules {
            let rows = var_rows_with_sizes(f, model, r, None, self);
            let head = r.r.head().args().filter_map(|t| t.var()).map(|v| slot_row(&rows, v)).try_fold(0.0f64, |m, x| x.map(|x| m.max(x)));
            total = total.zip(head).map(|(t, h)| t + h);
            if total.is_none() {
                break;
            }
        }
        self.visiting.remove(rel);
        self.memo.insert(rel, total);
        total
    }
}

/// Whether the positive atoms `cut` leaves fall apart: two of them share no variable through the others (or
/// through an equality).
pub fn disconnected(r: &R<'_>, cut: &dyn Fn(usize) -> bool) -> bool {
    let documents = documents(r);
    let joins = |j: usize| match r.lits[j].view() {
        Lit::Atom(a) => !a.neg() && !cut(j),
        Lit::Cmp { op: CmpOp::Eq, .. } => true,
        _ => false,
    };
    let tied = tied(r, &documents, &joins);
    let mut groups: Vec<VarSet> = Vec::new();
    for j in (0..r.lits.len()).filter(|&j| joins(j)) {
        let vars = joining_vars(r, j, &documents, &tied);
        if !vars.is_empty() {
            join_group(&mut groups, vars);
        }
    }
    groups.len() > 1
}

/// The document variables of `r`'s positive atoms: `docof`'s document and every column of an `rr_cx_` relation. A
/// document variable does not connect: a document has a row for each of its nodes, so atoms joined only by their
/// documents (`docof($s, $e9), rr_cx_reach($d9, $e9)` and a row of `$d9`'s) are a product per pair of documents.
/// 4,719 `anc` rows times the annotations of every document they reach made 24M rows (O136).
fn documents(r: &R<'_>) -> VarSet {
    let mut out = VarSet::new();
    for i in 0..r.lits.len() {
        let Some(a) = r.atom(i).filter(|a| !a.neg()) else { continue };
        match r.rel(a) {
            "docof" => {
                if let Some(s) = a.args().nth(1).and_then(|t| t.var()) {
                    out.insert(s);
                }
            }
            x if x.starts_with("rr_cx_") => {
                for s in a.args().filter_map(|t| t.var()) {
                    out.insert(s);
                }
            }
            _ => {}
        }
    }
    out
}

/// The documents the kept atoms (`joins`) tie to nodes: read beside a node (`docof($n, $d)`, `node($d, $n, …)`), or
/// beside a tied document in an atom of documents only (`rr_cx_reach($d, $e)`, `$d` tied, ties `$e`). A part that
/// meets the rest only at a document nothing kept ties is a row for every document: with `docof($n, $d)` cut,
/// simplify's `exists_0($d)` (`modnode($d, $m), !star($m)`) made python/calls' `builtin_ref` split every builtin
/// reference times every document (129.7M rows on edx-platform's 4,459 files).
fn tied(r: &R<'_>, documents: &VarSet, joins: &dyn Fn(usize) -> bool) -> VarSet {
    let mut tied = VarSet::new();
    let mut only: Vec<VarSet> = Vec::new();
    for j in 0..r.lits.len() {
        if matches!(r.lits[j].view(), Lit::Atom(_)) && joins(j) {
            let vs = r.lit_slots(j);
            if vs.iter().any(|v| !documents.contains(v)) {
                for v in vs.iter() {
                    if documents.contains(v) {
                        tied.insert(v);
                    }
                }
            } else if !vs.is_empty() {
                only.push(vs);
            }
        }
    }
    if only.is_empty() {
        return tied;
    }
    loop {
        let mut changed = false;
        for vs in &only {
            if !vs.is_disjoint(&tied) {
                for v in vs.iter() {
                    if !tied.contains(v) {
                        tied.insert(v);
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return tied;
        }
    }
}

/// The variables literal `j` joins the rest by: its own less the documents; for an atom of documents only, those no
/// kept atom ties (`tied`), so such a part is a group of its own.
fn joining_vars(r: &R<'_>, j: usize, documents: &VarSet, tied: &VarSet) -> VarSet {
    let own = r.lit_slots(j);
    let mut vars = VarSet::new();
    for v in own.iter() {
        if !documents.contains(v) {
            vars.insert(v);
        }
    }
    if !vars.is_empty() || !matches!(r.lits[j].view(), Lit::Atom(_)) {
        return vars;
    }
    let mut untied = VarSet::new();
    for v in own.iter() {
        if !tied.contains(v) {
            untied.insert(v);
        }
    }
    untied
}

/// `vars` into `groups`: one group of them and every group they meet.
fn join_group(groups: &mut Vec<VarSet>, mut vars: VarSet) {
    let mut i = 0;
    while i < groups.len() {
        if !groups[i].is_disjoint(&vars) {
            let g = groups.swap_remove(i);
            vars.extend(&g);
        } else {
            i += 1;
        }
    }
    groups.push(vars);
}

/// Whether the body of `rule` less its demanded reads (`cut(j)`) is small: every kept positive literal is reached
/// from the kept anchors (and, where the reader is itself demanded, from its head) through lookups of bounded fan-out.
/// A base relation is read by a node it is keyed on: `node` by its id; `field` and `child` by the parent or the
/// child (a node's fields and children, its one parent); `doc` by its id or path; an axis or any other base
/// relation by its first column (a node's ancestors, its one nearest, its text). Structural, not statistics: no
/// estimate of a derived relation is read, and an axis read from its ancestor end (every descendant) is not a
/// lookup. Decision 0048's extension, since axes are made per looked-up node (decision 0057).
/// Also the variables so bound.
fn reached(f: &Fields<'_>, model: &super::super::Model, per_node: &HashSet<&str>, views: &mut ViewCache, r: &R<'_>, own: bool, cut: &dyn Fn(usize) -> bool) -> (VarSet, bool) {
    let mut bound: VarSet = if own { r.head_slots() } else { VarSet::new() };
    let lookup = |a: AtomRef<'_>, bound: &VarSet| {
        let on = |c: usize| match a.args().nth(c) {
            Some(TermRef::Var(s)) => bound.contains(s),
            Some(TermRef::Wild) | None => false,
            Some(_) => true,
        };
        match r.rel(a) {
            "node" => on(1),
            "field" => on(0) || on(2),
            "child" => on(0) || on(1),
            "doc" => on(0) || on(1),
            _ => on(0),
        }
    };
    let mut todo: Vector<usize> = (0..r.lits.len())
        .filter(|&j| match r.lits[j].view() {
            Lit::Atom(b) => !b.neg() && !cut(j),
            Lit::Nearest { .. } => true,
            _ => false,
        })
        .collect();
    loop {
        let before = todo.len();
        todo.retain(|&j| {
            let hit = match r.lits[j].view() {
                Lit::Atom(b) => anchor(f, model, per_node, views, r.rel(b), b) || lookup(b, &bound),
                Lit::Nearest { n, .. } => bound.contains(n),
                _ => true,
            };
            if hit {
                bound.extend(&r.lit_slots(j));
            }
            !hit
        });
        if todo.is_empty() || todo.len() == before {
            return (bound, todo.is_empty());
        }
    }
}

/// What a round of the split decides (`split_with`'s readings): each reader's split, the declarations of its
/// `pre_<i>` (its columns and types), and the nullary ones; or the candidates refused this round.
pub(super) type Analysis = (BTreeMap<usize, Split>, Vec<(String, Vec<(String, String)>)>, Vec<String>);

/// `split_with`'s readings, over the version: the refusals, then each reader's split.
pub(super) fn analyse(f: &Fields<'_>, p: &Placed, model: &super::super::Model, candidates: &BTreeSet<&str>) -> Result<Analysis, BTreeSet<String>> {
    let n = p.len();
    let rules: Vec<R<'_>> = (0..n).map(|k| R::of(p, k)).collect();
    let per_node = per_node_relations_borrowed(&rules);
    if std::env::var_os("RERAIL_DEMAND_TRACE").is_some() {
        eprintln!("demand: relations of a row per node: {per_node:?}");
    }
    let mut views = ViewCache::default();
    let negated = |r: &R<'_>, i: usize| r.plain(i).is_some_and(|a| candidates.contains(r.rel(a)));
    let readers: Vector<usize> = (0..n).filter(|&k| (0..rules[k].lits.len()).any(|i| negated(&rules[k], i))).collect();
    // A positive read is cut only where one kept anchor binds all its variables (the module's guard). Every reader is
    // checked before any is split, so one round drops every candidate a guard refuses.
    let mut refused = BTreeSet::new();
    // Each relation's reads, its rules' atoms (`depends`).
    let mut reads_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    for r in &rules {
        let e = reads_of.entry(r.head()).or_default();
        for i in 0..r.lits.len() {
            if let Some(a) = r.atom(i) {
                e.insert(r.rel(a));
            }
        }
    }
    // Whether `from` reads `to`, through any chain of rules.
    let depends = |from: &str, to: &str| -> bool {
        let (mut seen, mut todo) = (HashSet::from([from]), vec![from]);
        while let Some(x) = todo.pop() {
            for &y in reads_of.get(x).into_iter().flatten() {
                if y == to {
                    return true;
                }
                if seen.insert(y) {
                    todo.push(y);
                }
            }
        }
        false
    };
    for &k in &readers {
        let r = &rules[k];
        let cut = |j: usize| negated(r, j);
        // A reader whose kept literals read a relation an answer produces (decision 0065: `parsed`, answered from
        // `rr_embed_req`), where the request reads the demanded relation: the demand's keys would wait on the answer,
        // and the answer on the demand. `ann_parse(s, r) :- ann_ctx(s), ann_str(s), parsed(s, "annotation", r)` split
        // for `ann_ctx` made its keys from `parsed`, while a string is parsed only once it is in `ann_ctx`: no key,
        // no parse, and the call through `n: "Node"` lost its target. Its reads are built whole.
        let waits = |rel: &str| {
            (0..r.lits.len()).filter(|&j| !cut(j)).filter_map(|j| r.plain(j)).any(|b| {
                let q = r.rel(b);
                f.produced(q) && f.request_of(q).is_some_and(|req| req == rel || depends(req, rel))
            })
        };
        let waiting: Vec<&str> = (0..r.lits.len()).filter(|&i| cut(i)).filter_map(|i| r.atom(i)).map(|a| r.rel(a)).filter(|rel| waits(rel)).collect();
        if !waiting.is_empty() {
            super::super::super::profile::decision("demand (decision 0048)", || format!("not demanded: {} (a reader's keys wait on an answer that waits on it)", waiting.join(", ")));
            refused.extend(waiting.into_iter().map(str::to_owned));
            continue;
        }
        // A reader with nothing but its demanded reads (`p :- !allow_status("plan_helpers", "valid")`), and no demand
        // of its own: no `pre_<i>` binds it, so it would stay as written and demand nothing, while its reads' relations
        // are computed only for their other readers' keys. Its keys would hold no rows, and each negation would hold
        // (a constant finding reported where its status was valid). Its reads' relations are built whole.
        if !candidates.contains(r.head()) && (0..r.lits.len()).all(|i| negated(r, i)) {
            refused.extend((0..r.lits.len()).filter_map(|i| r.atom(i)).map(|a| r.rel(a).to_owned()));
            continue;
        }
        let mut cached_reach: Option<(VarSet, bool)> = None;
        let mut cached_disconn: Option<bool> = None;
        let own = candidates.contains(r.head());
        for i in 0..r.lits.len() {
            let Some(a) = r.plain(i) else { continue };
            if a.neg() || !negated(r, i) {
                continue;
            }
            let vars = r.lit_slots(i);
            let has_anchor = |demanded: bool, views: &mut ViewCache| {
                (0..r.lits.len()).find_map(|j| match r.plain(j) {
                    Some(b) if j != i && !b.neg() && negated(r, j) == demanded && vars.is_subset(&r.lit_slots(j)) && anchor(f, model, &per_node, views, r.rel(b), b) => Some(r.rel(b)),
                    _ => None,
                })
            };
            // Bound by the kept anchors through bounded lookups; or anchored only by another demanded read, which then
            // stays in the body instead (its relation is built whole).
            let (ref reach, small) = *cached_reach.get_or_insert_with(|| reached(f, model, &per_node, &mut views, r, own, &cut));
            if has_anchor(false, &mut views).is_none() && !vars.is_subset(reach) {
                match has_anchor(true, &mut views) {
                    Some(b) => refused.insert(b.to_owned()),
                    None => refused.insert(r.rel(a).to_owned()),
                };
                continue;
            }
            // The body less the read must be small too: every kept positive atom reached from the anchors by a bounded
            // lookup (`reached`; an `inside_<set>` read from its ancestor, a rare kind, still reaches 18M nodes),
            // unless the reader is itself demanded, when its `pre_<i>` starts from that demand.
            if !own && !small {
                refused.insert(r.rel(a).to_owned());
            }
            // The body less the demanded reads must be one join: kept atoms that only a demanded read connects
            // (`p13_er_body(f, n)` and `p13_unparen(e, m)`, joined by the read alone) would make `pre_<i>` their
            // cross product.
            if !own && *cached_disconn.get_or_insert_with(|| disconnected(r, &cut)) {
                refused.insert(r.rel(a).to_owned());
            }
        }
    }
    if !refused.is_empty() {
        super::super::super::profile::decision("demand (decision 0048)", || format!("not demanded: {} (read positively where no anchor binds the read, or the rest of the body is not small)", refused.iter().cloned().collect::<Vec<_>>().join(", ")));
        return Err(refused);
    }
    // Every rule whose split has a variable of no known type, found in one pass (one round each made 126 rounds of
    // the whole program's split and strata on the Python pack).
    let mut untyped: BTreeSet<String> = BTreeSet::new();
    let (mut splits, mut decls, mut nullary) = (BTreeMap::new(), Vec::new(), Vec::new());
    for &k in &readers {
        let r = &rules[k];
        let cut: Vector<usize> = (0..r.lits.len()).filter(|&i| negated(r, i)).collect();
        let kept: Vector<usize> = (0..r.lits.len()).filter(|i| !cut.contains(i)).collect();
        let own = candidates.contains(r.head());
        // The reader's own demand's variables (its head's, a computed column a fresh `rr_demanded<i>`, which a
        // comparison binds with the column's variables), and the type a variable takes from the first positive
        // atom of its kept literals that names it, its own demand first (`var_type`).
        let mut bound: BTreeSet<String> = BTreeSet::new();
        let mut own_atom: Vec<(Option<String>, Option<(String, usize)>)> = Vec::new();
        if own {
            let demand = format!("demand_{}", r.head());
            for (c, t) in r.r.head().args().enumerate() {
                match t {
                    TermRef::Call(..) => {
                        bound.insert(format!("rr_demanded{c}"));
                        let mut vs = VarSet::new();
                        term_vars(t, &mut vs);
                        bound.extend(r.names(&vs));
                    }
                    TermRef::Var(s) => {
                        bound.insert(r.name(s).to_owned());
                        own_atom.push((Some(r.name(s).to_owned()), Some((demand.clone(), c))));
                    }
                    _ => {}
                }
            }
        }
        // Nothing left to bind the demand (every literal is a negated read): a `pre_<i>` of an empty body is no
        // relation any engine makes, so the rule stays as it is.
        if !own && kept.is_empty() {
            continue;
        }
        for &i in &kept {
            bound.extend(r.lit_vars(i));
        }
        let mut later = r.head_vars();
        for &i in &cut {
            later.extend(r.lit_vars(i));
        }
        let vars: Vec<String> = bound.intersection(&later).cloned().collect();
        let var_type = |var: &str| -> Option<String> {
            // The own demand's atom first: its relation is declared only once demanded (`split_with`), so a type is
            // taken from it only where the program declares it already.
            if let Some((_, Some((rel, c)))) = own_atom.iter().find(|(v, _)| v.as_deref() == Some(var))
                && let Some(t) = f.v.decl_of(rel).and_then(|d| d.cols().nth(*c)).map(|(_, t)| f.v.text(t).to_owned()) {
                    return Some(t);
                }
            kept.iter().find_map(|&i| match r.lits[i].view() {
                Lit::Atom(a) if !a.neg() => {
                    let c = a.args().position(|t| t.var().is_some_and(|s| r.name(s) == var))?;
                    f.v.decl_of(r.rel(a))?.cols().nth(c).map(|(_, t)| f.v.text(t).to_owned())
                }
                Lit::Nearest { n, a, .. } if r.name(n) == var || r.name(a) == var => Some("node".into()),
                _ => None,
            })
        };
        let Some(types) = vars.iter().map(|v| var_type(v)).collect::<Option<Vec<String>>>() else {
            super::super::super::profile::decision("demand (decision 0048)", || format!("not demanded: a variable of a rule for {} has no known type", r.head()));
            untyped.extend(cut.iter().filter_map(|&i| r.atom(i)).map(|a| r.rel(a).to_owned()));
            continue;
        };
        let pre = format!("pre_{k}");
        let mut cols: Vec<(String, String)> = vars.iter().cloned().zip(types).collect();
        // A split sharing no variable with its reads is a flag, encoded as every nullary relation is: one unit column
        // (`rr::lower::lower_boolean_relations`).
        if vars.is_empty() {
            nullary.push(pre.clone());
            cols.push(("rr_unit".to_owned(), "int".to_owned()));
        }
        decls.push((pre.clone(), cols));
        splits.insert(k, Split { pre, vars, cut: cut.into_iter().collect() });
    }
    if !untyped.is_empty() {
        return Err(untyped);
    }
    Ok((splits, decls, nullary))
}

// cratify: `tests` is rerail-logic's (it mounts it: it reads the language, `rr::parse_version`, or the corpus)
