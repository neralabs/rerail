//! The inlining `choose` decided, as an overlay of the run's version (t36 item 6, decision 0173 §7): each read of an
//! inlined relation unfolded into its reader's copies (the module's "Unfolding"), the inlined relations' rules removed
//! where no reader reads them still. A pass is an overlay of the one before (a rule read by another pass's copies is
//! one of that pass's), so the result is the base, less the readers and the inlined rules, plus the copies: what it
//! costs is the change.

use rerail_blocks::vector::Vector;
use super::COPIES;
use crate::code_rule_dsl::logic::program_image::{AtomId, AtomRef, Builder, CmpOp, Lit, LitRef, RelId, Rewrite, RuleRef, Site, T, TermRef, Version};
use crate::code_rule_dsl::logic::program_image::{RuleId, Slot};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The inlined version, and each of its rules' origin: the base rule it was unfolded from, and the relations unfolded
/// into it, for every rule of the result (`unfold_reads`'s `origin`), in the tree pass's order.
pub struct Inlined {
    pub v: Arc<Version>,
    /// The result's rules in the tree pass's order: each rule's id in `v`, its base rule and the relations unfolded
    /// into it.
    pub rules: Vec<(RuleId, RuleId, BTreeSet<String>)>,
    /// The inlined relations some reader still reads (a chain deeper than the passes): their rules are kept.
    pub unfinished: BTreeSet<String>,
}

/// `base` with the reads of the `inline` relations unfolded into their readers, as `unfold_reads` unfolds them (at
/// most eight passes, a rule's first such read a pass), and the inlined relations' rules removed but where a reader
/// still reads one.
pub fn inline(base: &Arc<Version>, order: &[RuleId], inline: &BTreeSet<String>) -> Result<Inlined, String> {
    let inline_ids: BTreeSet<RelId> = inline.iter().filter_map(|r| base.rel(r)).collect();
    let below = below(base);
    // The program's rules in the tree pass's order (`order`, the program's; copies where their reader was), with
    // their origins.
    let mut seq: Vec<(RuleId, RuleId, BTreeSet<String>)> = order.iter().map(|&id| (id, id, BTreeSet::new())).collect();
    let mut cur = Arc::clone(base);
    let first_read = |v: &Version, id: RuleId| first_read(v, id, &inline_ids).map(|(i, _)| i);
    for pass in 0..8 {
        if !seq.iter().any(|(id, _, _)| first_read(&cur, *id).is_some()) {
            break;
        }
        // Each inlined relation's rules, in the pass's order, as the tree pass gathers them at its start.
        let defs: BTreeMap<RelId, Vec<RuleId>> = inline_ids.iter().map(|&rel| (rel, seq.iter().map(|e| e.0).filter(|&id| cur.rule(id).is_some_and(|r| r.head().rel() == rel)).collect())).collect();
        let mut b = Builder::on(&cur);
        let mut next = Vec::with_capacity(seq.len());
        let mut changed = false;
        // Each rule of the program's copies so far (`RULE_COPIES` bounds them over every pass).
        let mut of_rule: BTreeMap<RuleId, usize> = BTreeMap::new();
        seq.iter().for_each(|(_, o, _)| *of_rule.entry(*o).or_default() += 1);
        for (id, origin, into) in std::mem::take(&mut seq) {
            let Some((at, read)) = self::first_read(&cur, id, &inline_ids) else {
                next.push((id, origin, into));
                continue;
            };
            let reader = cur.rule(id).expect("a rule of the pass");
            let ds: Vec<RuleRef<'_>> = defs[&read.rel()].iter().map(|&d| cur.rule(d).expect("a def")).collect();
            let room = (super::RULE_COPIES + 1).saturating_sub(of_rule[&origin]);
            match unfold(&mut b, &cur, reader, at, read, &ds, pass, room, &below)? {
                Some(copies) => {
                    let n = of_rule.get_mut(&origin).expect("its origin's count");
                    *n = (*n + copies.len()).saturating_sub(1);
                    b.remove(id);
                    let mut into = into;
                    into.insert(cur.rel_name(read.rel()).to_owned());
                    next.extend(copies.into_iter().map(|c| (c, origin, into.clone())));
                    changed = true;
                }
                None => next.push((id, origin, into)),
            }
        }
        let (v, _, order) = b.finish_placing()?;
        renumber(order, &mut next);
        cur = v;
        seq = next;
        if !changed {
            break;
        }
    }
    // An inlined relation some reader still reads (a chain deeper than the passes) keeps its rules.
    let unfinished: BTreeSet<String> = seq
        .iter()
        .filter_map(|(id, _, _)| cur.rule(*id))
        .filter(|r| !inline_ids.contains(&r.head().rel()))
        .flat_map(|r| r.body().filter_map(|l| l.atom()).collect::<Vec<_>>())
        .filter(|a| inline_ids.contains(&a.rel()))
        .map(|a| cur.rel_name(a.rel()).to_owned())
        .collect();
    let gone = |r: RuleRef<'_>| {
        let head = cur.rel_name(r.head().rel());
        inline.contains(head) && !unfinished.contains(head)
    };
    let drop_ids: Vec<RuleId> = seq.iter().filter(|(id, _, _)| cur.rule(*id).is_some_and(gone)).map(|e| e.0).collect();
    if !drop_ids.is_empty() {
        let mut b = Builder::on(&cur);
        for &id in &drop_ids {
            b.remove(id);
        }
        let (v, _, order) = b.finish_placing()?;
        seq.retain(|e| !drop_ids.contains(&e.0));
        renumber(order, &mut seq);
        cur = v;
    }
    Ok(Inlined { v: cur, rules: seq, unfinished })
}

/// Each relation's columns whose values all lie below a value: (column, value), from its `rr_below_<column>_<value>`
/// qualifiers. Hiding states one for each column only shown documents fill (decision 0058's bound, `hide`'s
/// `host_columns`).
pub type Below = BTreeMap<RelId, Vec<(usize, i64)>>;

/// `v`'s `Below`.
pub fn below(v: &Arc<Version>) -> Below {
    let mut out = Below::new();
    let Ok(d) = crate::code_rule_dsl::logic::program_image::manager::analysis::<super::super::fields::FieldsData>(v) else { return out };
    for &(r, w) in d.about.qualifiers.iter() {
        let Some((c, x)) = v.text(w).strip_prefix("rr_below_").and_then(|s| s.split_once('_')) else { continue };
        let (Ok(c), Ok(x), Some(rel)) = (c.parse::<usize>(), x.parse::<i64>(), v.rel(v.text(r))) else { continue };
        out.entry(rel).or_default().push((c, x));
    }
    out
}

/// Whether a def's literal `l` is a bound `x < c` that a positive atom of the def, or (where `x` is a head variable,
/// `as_reader`: by the reader's slot) of the reader but the read at `at`, binds from a column whose values lie below
/// `c` (`below`): every row of the copy passes it. `rf_fn_read` held `rf_start`'s `i < B` (`rf_start(i, r) :- node(_,
/// i, _, r, _)`, folded in) beside `rf_bind(i, …)`, whose column holds shown nodes only, and its copy in `rf_crossing`
/// tested every row again.
fn bound_by_reader(reader: RuleRef<'_>, at: usize, def: RuleRef<'_>, l: LitRef<'_>, as_reader: &BTreeMap<Slot, Slot>, below: &Below) -> bool {
    let Lit::Cmp { l: TermRef::Var(s), op: CmpOp::Lt, r: TermRef::Int(c) } = l.view() else { return false };
    // A positive atom binding `var` from a column whose values lie below `c`.
    let shows = |rl: LitRef<'_>, var: Slot| {
        let Lit::Atom(a) = rl.view() else { return false };
        !a.neg() && below.get(&a.rel()).is_some_and(|cols| cols.iter().any(|&(col, max)| max <= c && a.args().nth(col).and_then(|t| t.var()) == Some(var)))
    };
    // The def's own (its `rf_bind(i, …)` beside a bound an earlier unfold copied in), or the reader's but the read.
    def.body().any(|dl| shows(dl, s)) || as_reader.get(&s).is_some_and(|&x| reader.body().enumerate().any(|(i, rl)| i != at && shows(rl, x)))
}

/// How many copies `unfold` makes of `reader`'s read at `at` of a relation whose rules are `defs`, or `None` where
/// it makes none (`keeps::copies`): a positive read one per rule, a negated one the product of its rules'
/// alternatives.
pub fn count(v: &Version, reader: RuleRef<'_>, at: usize, defs: &[RuleRef<'_>]) -> Option<usize> {
    let Lit::Atom(read) = reader.body().nth(at)?.view() else { return None };
    if !read.neg() {
        return Some(defs.len());
    }
    let mut n = 1usize;
    for alts in negated(v, reader, read, defs)? {
        n *= alts.len();
        if n > COPIES * 4 {
            return None;
        }
    }
    Some(n)
}

/// The copies `unfold` makes of each read in `reads` (a reader and the read's place) of a relation whose rules are
/// `defs`, named as a first pass names them: an overlay of `base` that adds them (a candidate the pricing plans, kept
/// by no one), and each read's copies by their ids in it.
pub fn copies(base: &Arc<Version>, reads: &[(RuleId, usize)], defs: &[RuleId], below: &Below) -> Result<(Arc<Version>, Vec<Vec<RuleId>>), String> {
    let ds: Vec<RuleRef<'_>> = defs.iter().map(|&d| base.rule(d).expect("a def")).collect();
    let mut b = Builder::on(base);
    let mut out = Vec::new();
    for &(id, at) in reads {
        let reader = base.rule(id).expect("a reader");
        let read = reader.body().nth(at).and_then(|l| l.atom()).expect("a read");
        // Each read's copies within the bound a rule copied once has left in `inline` (`RULE_COPIES`).
        out.push(unfold(&mut b, base, reader, at, read, &ds, 0, super::RULE_COPIES, below)?.unwrap_or_default());
    }
    let (v, _, order) = b.finish_placing()?;
    if let Some(order) = order {
        out.iter_mut().flatten().for_each(|id| *id = order[id]);
    }
    Ok((v, out))
}

/// Unfolds all candidate `(reads, defs)` batches into one shared overlay of `base` for pricing in `keeps::price_all`,
/// avoiding per-candidate `Builder::on` + `Version::over_image` churn.
pub fn copies_batch(base: &Arc<Version>, batches: &[(Vec<(RuleId, usize)>, Vec<RuleId>)], below: &Below) -> Result<(Arc<Version>, Vec<Result<Vec<Vec<RuleId>>, String>>), String> {
    let mut b = Builder::on(base);
    let mut results = Vec::with_capacity(batches.len());
    for (reads, defs) in batches {
        let ds: Vec<RuleRef<'_>> = defs.iter().map(|&d| base.rule(d).expect("a def")).collect();
        let mut out = Vec::with_capacity(reads.len());
        let mut err = None;
        for &(id, at) in reads {
            let reader = base.rule(id).expect("a reader");
            let read = reader.body().nth(at).and_then(|l| l.atom()).expect("a read");
            match unfold(&mut b, base, reader, at, read, &ds, 0, super::RULE_COPIES, below) {
                Ok(ids) => out.push(ids.unwrap_or_default()),
                Err(e) => {
                    err = Some(e);
                    break;
                }
            }
        }
        results.push(match err {
            Some(e) => Err(e),
            None => Ok(out),
        });
    }
    let v = b.finish_overlay()?;
    Ok((v, results))
}

/// The ids of `seq`'s rules after their edit folded (`Builder::finish_placing`'s `order`; `None` where it did not).
fn renumber(order: Option<BTreeMap<RuleId, RuleId>>, seq: &mut [(RuleId, RuleId, BTreeSet<String>)]) {
    if let Some(order) = order {
        for e in seq.iter_mut() {
            e.0 = order[&e.0];
        }
    }
}

/// Rule `id`'s first read of an inlined relation: its place in the body, and the atom.
fn first_read<'v>(v: &'v Version, id: RuleId, inline: &BTreeSet<RelId>) -> Option<(usize, AtomRef<'v>)> {
    let r = v.rule(id)?;
    r.body().enumerate().find_map(|(i, l)| l.atom().filter(|a| inline.contains(&a.rel())).map(|a| (i, a)))
}

/// `reader` with its read at `at` (`read`) of a relation whose rules are `defs` unfolded into `b`: the copies' ids,
/// or `None` where a negated read is not a negation of plain literals (`keeps::unfold`), or where it would make more
/// than `room` copies (`RULE_COPIES`: the rule then keeps its read). `fresh` names the copies' variables apart.
#[allow(clippy::too_many_arguments)]
fn unfold(b: &mut Builder<'_>, v: &Version, reader: RuleRef<'_>, at: usize, read: AtomRef<'_>, defs: &[RuleRef<'_>], fresh: usize, room: usize, below: &Below) -> Result<Option<Vec<RuleId>>, String> {
    let read_args: Vec<TermRef<'_>> = read.args().collect();
    let mut out = Vec::new();
    if !read.neg() {
        if defs.len() > room {
            return Ok(None);
        }
        for (n, def) in defs.iter().enumerate() {
            let n = n + 1;
            // Each of the def's variables named apart, but a head variable read as a variable: the reader's, once.
            let mut to: BTreeMap<Slot, String> = (0..def.var_count() as u32).map(|s| (Slot(s), format!("{}_i{fresh}_{n}", v.text(def.var(Slot(s)))))).collect();
            let mut eqs: Vec<(TermRef<'_>, TermRef<'_>)> = Vec::new();
            let mut matched: BTreeSet<Slot> = BTreeSet::new();
            // The def's head variables read as the reader's, by the reader's slots.
            let mut as_reader: BTreeMap<Slot, Slot> = BTreeMap::new();
            // A head variable the head names once, read as a constant: the constant itself in the copy, not a fresh
            // variable equal to it. `kind(f, "function_definition")` through `kind(n, k) :- node(_, n, k, _, _)` is
            // `node(_, f, "function_definition", _, _)`: the planner prices a constant column of the atom from its
            // first step, where `k_i0_1 = "function_definition"` binds nothing before a join. As an equality, a
            // definition's `node` was priced as every node (37 k rows) first, so each of 54 documents crossed with the
            // 650 nodes of the kind (35,100 rows) before `docof` kept 650.
            let mut consts: BTreeMap<Slot, T<'static>> = BTreeMap::new();
            let once = |s: Slot| def.head().args().filter(|t| t.var() == Some(s)).count() == 1;
            for (h, r) in def.head().args().zip(&read_args) {
                match (h, *r) {
                    (_, TermRef::Wild) => {}
                    (TermRef::Var(s), TermRef::Var(x)) if matched.insert(s) => {
                        as_reader.insert(s, x);
                        to.insert(s, v.text(reader.var(x)).to_owned());
                    }
                    (TermRef::Var(s), c @ (TermRef::Int(_) | TermRef::Str(_) | TermRef::Branded(_))) if once(s) && matched.insert(s) => {
                        consts.insert(s, match c {
                            TermRef::Int(i) => T::Int(i),
                            TermRef::Branded(k) => T::Branded(k),
                            TermRef::Str(a) => T::StrAtom(b.atom(v.text(a))),
                            _ => unreachable!("a constant"),
                        });
                    }
                    _ => eqs.push((h, *r)),
                }
            }
            let names: BTreeMap<Slot, AtomId> = to.iter().map(|(s, name)| (*s, b.atom(name))).collect();
            let reader_vars: Vec<AtomId> = (0..reader.var_count() as u32).map(|s| b.atom(v.text(reader.var(Slot(s))))).collect();
            // The reader's variable first where the head's term is an expression (`path_module(d, @replace_all(p, …))`
            // read at `m`): `m = @replace_all(…)` binds `m`; written the other way round, nothing bound it and the
            // body was unplaced (the fork's `pn_path_module`). The variable on the left is the form an equality binds by
            // (`Body::cmp_binds`).
            let eq_terms: Vec<(T<'_>, T<'_>)> = eqs
                .iter()
                .map(|&(h, r)| {
                    let (ht, rt) = (term(v, h, &|s| names[&s]), term(v, r, &|s| reader_vars[s.0 as usize]));
                    if matches!(r, TermRef::Var(_)) && !matches!(h, TermRef::Var(_)) { (rt, ht) } else { (ht, rt) }
                })
                .collect();
            let mut rn = Renamed { to: &names, consts: &consts };
            let mut keep = Until { at, k: 0 };
            // A literal the def shares with the reader (its head's variables are the reader's), or with an earlier copy's,
            // written once: a second `!kind(s, …)` or id bound is a step every row of the plan passes again.
            let mut rb = b.rewrite(v, reader, &mut keep).each_once();
            for l in def.body() {
                if bound_by_reader(reader, at, *def, l, &as_reader, below) {
                    continue;
                }
                rb = rb.lit_with(v, *def, l, &mut rn);
            }
            for (h, r) in eq_terms {
                rb = rb.cmp(h, CmpOp::Eq, r);
            }
            for l in reader.body().skip(at + 1) {
                rb = rb.lit(v, reader, l);
            }
            out.push(rb.finish()?);
        }
        return Ok(Some(out));
    }
    let Some(alternatives) = negated(v, reader, read, defs) else { return Ok(None) };
    let mut copies: Vec<Vector<usize>> = vec![rerail_blocks::vector::Vector::new()];
    for alts in &alternatives {
        copies = copies.into_iter().flat_map(|c| (0..alts.len()).map(move |k| {
            let mut c = c.clone();
            c.push(k);
            c
        })).collect();
        if copies.len() > (COPIES * 4).min(room) {
            return Ok(None);
        }
    }
    for pick in copies {
        let mut keep = Until { at, k: 0 };
        // A literal the def shares with the reader (its head's variables are the reader's), or with an earlier copy's,
        // written once: a second `!kind(s, …)` or id bound is a step every row of the plan passes again.
        let mut rb = b.rewrite(v, reader, &mut keep).each_once();
        for (alts, &k) in alternatives.iter().zip(&pick) {
            rb = match &alts[k] {
                Alt::Atom { rel, neg: true, args } => rb.not(*rel, args),
                Alt::Atom { rel, neg: false, args } => rb.atom(*rel, args),
                Alt::Cmp { l, op, r } => rb.cmp(l.clone(), *op, r.clone()),
            };
        }
        for l in reader.body().skip(at + 1) {
            rb = rb.lit(v, reader, l);
        }
        out.push(rb.finish()?);
    }
    Ok(Some(out))
}

/// A negated read's alternative literal (`keeps::negated`), its terms the builder's.
enum Alt<'v> {
    Atom { rel: RelId, neg: bool, args: Vec<T<'v>> },
    Cmp { l: T<'v>, op: CmpOp, r: T<'v> },
}

/// `keeps::negated` over the version: each def negated, a set of alternatives whose product is the copies.
fn negated<'v>(v: &'v Version, reader: RuleRef<'_>, read: AtomRef<'_>, defs: &[RuleRef<'_>]) -> Option<Vec<Vec<Alt<'v>>>> {
    let read_args: Vec<TermRef<'_>> = read.args().collect();
    let read_vars: BTreeSet<Slot> = read_args.iter().filter_map(|t| t.var()).collect();
    let reader_vars: Vec<&'v str> = (0..reader.var_count() as u32).map(|s| v.text(reader.var(Slot(s)))).collect();
    let mut alternatives = Vec::new();
    for def in defs {
        let heads: Vec<Slot> = def.head().args().map(|t| t.var()).collect::<Option<_>>()?;
        if heads.iter().collect::<BTreeSet<_>>().len() != heads.len() {
            return None;
        }
        // A def variable's substitute: the read's term (the reader's), or `_`.
        let mut to: BTreeMap<Slot, Sub<'_>> = heads.iter().zip(&read_args).map(|(h, t)| (*h, Sub::Read(*t))).collect();
        let mut count: BTreeMap<Slot, usize> = BTreeMap::new();
        for l in def.body() {
            if let Lit::Atom(a) = l.view() {
                for t in a.args() {
                    if let TermRef::Var(s) = t {
                        *count.entry(s).or_default() += 1;
                    }
                }
            }
        }
        // A def's positive atom the reader holds as it is (each variable the read's term there, each constant the
        // same): false negated wherever the reader runs, so no alternative. `rf_in(n, h) :- rf_site(n), …,
        // !rf_in_body(n, g), …` over `rf_in_body(n, g) :- rf_site(n), nearest_in_field(n, g, fdef, "body")` is a
        // negation of the one literal left, and `rf_in_body` was stored for it, a copy of its 1,072 rows read by
        // `rf_in`'s other rule.
        let held = |l: &LitRef<'_>| {
            let Lit::Atom(a) = l.view() else { return false };
            let same = |d: TermRef<'_>, r: TermRef<'_>| match (d, r) {
                (TermRef::Var(s), r) => match (to.get(&s), r) {
                    (Some(Sub::Read(TermRef::Var(x))), TermRef::Var(y)) => *x == y,
                    (Some(Sub::Read(TermRef::Int(x))), TermRef::Int(y)) => *x == y,
                    (Some(Sub::Read(TermRef::Str(x))), TermRef::Str(y)) => *x == y,
                    _ => false,
                },
                (TermRef::Int(x), TermRef::Int(y)) => x == y,
                (TermRef::Str(x), TermRef::Str(y)) => x == y,
                _ => false,
            };
            !a.neg() && reader.body().any(|r| matches!(r.view(), Lit::Atom(b) if !b.neg() && b.rel() == a.rel() && b.args().count() == a.args().count() && a.args().zip(b.args()).all(|(d, r)| same(d, r))))
        };
        let body: Vec<LitRef<'_>> = def.body().filter(|l| !held(l)).collect();
        if body.is_empty() {
            return None;
        }
        let sub = |t: TermRef<'_>, to: &BTreeMap<Slot, Sub<'_>>| subst(v, t, to, &reader_vars);
        match body.as_slice() {
            [l] if matches!(l.view(), Lit::Atom(a) if !a.neg()) => {
                let Lit::Atom(a) = l.view() else { unreachable!() };
                for t in a.args() {
                    if let TermRef::Var(s) = t {
                        let free = !matches!(to.get(&s), Some(Sub::Read(TermRef::Var(_) | TermRef::Int(_) | TermRef::Branded(_) | TermRef::Str(_))));
                        if free && count[&s] != 1 {
                            return None;
                        }
                        if free {
                            to.insert(s, Sub::Wild);
                        }
                    }
                }
                let args = a.args().map(|t| sub(t, &to)).collect::<Option<_>>()?;
                alternatives.push(vec![Alt::Atom { rel: a.rel(), neg: true, args }]);
            }
            body => {
                let bound = |s: Slot| matches!(to.get(&s), Some(Sub::Read(TermRef::Var(x))) if read_vars.contains(x)) || matches!(to.get(&s), Some(Sub::Read(TermRef::Int(_) | TermRef::Branded(_) | TermRef::Str(_))));
                let mut alts = Vec::new();
                for l in body {
                    let mut vars = Vec::new();
                    lit_vars(l.view(), &mut vars);
                    if !vars.into_iter().all(bound) {
                        return None;
                    }
                    alts.push(match l.view() {
                        Lit::Atom(a) => Alt::Atom { rel: a.rel(), neg: !a.neg(), args: a.args().map(|t| sub(t, &to)).collect::<Option<_>>()? },
                        Lit::Cmp { l, op, r } => Alt::Cmp { l: sub(l, &to)?, op: negate(op), r: sub(r, &to)? },
                        _ => return None,
                    });
                }
                alternatives.push(alts);
            }
        }
    }
    Some(alternatives)
}

/// What a negated def's variable becomes.
#[derive(Clone, Copy)]
enum Sub<'r> {
    Read(TermRef<'r>),
    Wild,
}

fn lit_vars(l: Lit<'_>, out: &mut Vec<Slot>) {
    fn term(t: TermRef<'_>, out: &mut Vec<Slot>) {
        match t {
            TermRef::Var(s) => out.push(s),
            TermRef::Call(_, args) => args.for_each(|a| term(a, out)),
            _ => {}
        }
    }
    match l {
        Lit::Atom(a) => a.args().for_each(|t| term(t, out)),
        Lit::Cmp { l, r, .. } => {
            term(l, out);
            term(r, out);
        }
        _ => {}
    }
}

/// The comparison that holds where `op` does not (`keeps::negate`).
fn negate(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Ge => CmpOp::Lt,
        CmpOp::Gt => CmpOp::Le,
        CmpOp::Le => CmpOp::Gt,
    }
}

/// Term `t` of a def, each variable `to` names replaced (`keeps::subst`). `None` for a variable it does not name,
/// which `negated`'s checks leave none of (every variable is the read's, or `_`).
fn subst<'v>(v: &'v Version, t: TermRef<'_>, to: &BTreeMap<Slot, Sub<'_>>, reader_vars: &[&'v str]) -> Option<T<'v>> {
    Some(match t {
        TermRef::Var(s) => match to.get(&s)? {
            Sub::Wild => T::Wild,
            Sub::Read(r) => named(v, *r, &|x| reader_vars[x.0 as usize]),
        },
        TermRef::Call(f, args) => T::Call(v.text(f), args.map(|a| subst(v, a, to, reader_vars)).collect::<Option<_>>()?),
        other => term(v, other, &|_| unreachable!("no variable")),
    })
}

/// Term `t` as the builder writes it, each variable by its name `var` gives.
pub fn named<'v>(v: &'v Version, t: TermRef<'_>, var: &dyn Fn(Slot) -> &'v str) -> T<'v> {
    match t {
        TermRef::Var(s) => T::Var(var(s)),
        TermRef::Call(f, args) => T::Call(v.text(f), args.map(|a| named(v, a, var)).collect()),
        other => term(v, other, &|_| unreachable!("no variable")),
    }
}

/// Term `t` as the builder writes it, each variable by the atom `var` names.
fn term<'v>(v: &'v Version, t: TermRef<'_>, var: &dyn Fn(Slot) -> AtomId) -> T<'v> {
    match t {
        TermRef::Var(s) => T::VarAtom(var(s)),
        TermRef::Wild => T::Wild,
        TermRef::Top => T::Top,
        TermRef::Int(i) => T::Int(i),
        TermRef::Branded(b) => T::Branded(b),
        TermRef::Str(a) => T::Str(v.text(a)),
        TermRef::Call(f, args) => T::Call(v.text(f), args.map(|a| term(v, a, var)).collect()),
    }
}

/// A reader's literals before `at` (the copy's literals follow).
struct Until {
    at: usize,
    k: usize,
}

impl Rewrite for Until {
    fn keep(&mut self, _l: LitRef<'_>) -> bool {
        self.k += 1;
        self.k <= self.at
    }
}

/// A def's literal written into a reader's copy: each of its variables renamed (`keeps::rename_all`).
struct Renamed<'a> {
    to: &'a BTreeMap<Slot, AtomId>,
    /// Head variables read as constants: the constant in their place (`unfold`).
    consts: &'a BTreeMap<Slot, T<'static>>,
}

impl Rewrite for Renamed<'_> {
    fn term(&mut self, _site: Site<'_>, t: TermRef<'_>) -> Option<T<'static>> {
        t.var().map(|s| self.consts.get(&s).cloned().unwrap_or(T::VarAtom(self.to[&s])))
    }
    fn var(&mut self, s: Slot) -> Option<AtomId> {
        self.to.get(&s).copied()
    }
}

/// The copies `unfold` makes of `reader`'s read `at` through `defs` (rules of `v`), the read's variables named apart
/// with `fresh`: the version they are in, and their ids there. `None` where it refuses.
#[cfg(any(test, feature = "test-hooks"))]
pub fn unfolded(v: &Arc<Version>, reader: RuleRef<'_>, at: usize, defs: &[RuleRef<'_>], fresh: usize) -> Option<(Arc<Version>, Vec<RuleId>)> {
    let Lit::Atom(read) = reader.body().nth(at)?.view() else { return None };
    let mut b = Builder::on(v);
    let made = unfold(&mut b, v, reader, at, read, defs, fresh, super::RULE_COPIES, &below(v)).ok()??;
    let (out, _, order) = b.finish_placing().ok()?;
    Some((Arc::clone(&out), made.iter().map(|id| order.as_ref().map_or(*id, |o| o[id])).collect()))
}

/// `unfolded`'s copies, shown.
#[cfg(any(test, feature = "test-hooks"))]
pub fn unfolded_shown(v: &Arc<Version>, reader: RuleRef<'_>, at: usize, defs: &[RuleRef<'_>], fresh: usize) -> Option<Vec<String>> {
    let (out, ids) = unfolded(v, reader, at, defs, fresh)?;
    Some(ids.iter().map(|&id| out.show_rule(out.rule(id).expect("a copy"))).collect())
}
