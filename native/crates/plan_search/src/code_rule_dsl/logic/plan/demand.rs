//! Demand for negated relations (decision 0048): a relation computed for every node that rules only negate is
//! computed for the keys those rules reach, not for every node.
//!
//! An imperfect conversion leaves relations like
//!
//! ```text
//! blocked($low, $high) :- nearest_k11($low, $s), inside_k2($s, $high).
//! reader(…) :- <body binding $low, $high>, !blocked($low, $high).
//! ```
//!
//! where `blocked` holds a row for every node (1.8M rows on 1000 files) and the reader asks about a few. Each reader
//! is split into its body less the negations it demands, and the negations:
//!
//! ```text
//! pre_<i>(vars) :- <the reader's body without its negations of demanded relations>.
//! demand_blocked($low, $high) :- pre_<i>(vars).
//! blocked($low, $high) :- demand_blocked($low, $high), nearest_k11($low, $s), inside_k2($s, $high).
//! reader(…) :- pre_<i>(vars), !blocked($low, $high).
//! ```
//!
//! Still a keyed anti-join, run set at a time (the spike: a per-row probe re-runs the body per outer row, S203/S064;
//! a keyed anti-join beats a subplan rescan, S254/S272). The guard is structural, not statistics (history index
//! §4): `pre_<i>` is the reader's own work less some anti-joins, planned freely in every chunk, so the demand never
//! exceeds what the reader binds. No plan is frozen into the split (a plan taken from one chunk ordered the body
//! badly in others: 320M rows), and a relation negated twice in one rule needs no copy, since every demand comes from
//! the one `pre_<i>`.
//!
//! A relation is demanded when it is derived and not kept, not recursive, read, and read only by atoms (negated or
//! positive) with variable or constant arguments, and when it is large:
//!
//! - every rule of it starts from every node (a `nearest_<set>`, `inside_<set>` or kind-free `node` atom on its key),
//!   or
//! - its scans (rules where a base atom binds its key) reach at least 1/32 of the chunk's nodes together, by the
//!   measured counts of the base relations and of the program's constants, never by estimates of derived relations.
//!   Its other rules take the demand too. The rows not built must outweigh the strata the split adds, opened in
//!   every chunk.
//!
//! The program overrides the size test (decision 0099): `.decl r(…) magic` demands r whenever it can be, and
//! `.decl r(…) no_magic` never.
//!
//! A positive read is cut like a negation, with a guard of its own. A negation only filters, so the reader's body less
//! it is no larger than the reader's work. A positive read can be what keeps the body small, so it is cut only where
//!
//! - the kept anchors bind all its variables, directly or through lookups of bounded fan-out (`reached`), and
//! - every kept positive atom is so reached, or the reader is itself demanded (its `pre_<i>` then starts from that
//!   demand).
//!
//! An anchor is a derived relation, or a base atom whose measured rows are fewer than 1/32 of the nodes. A text test is
//! not one (`*[a-z]*` matched 7.2M of 7.2M names), nor a common kind (`node(_, $n, 1025, _, _)`: 6M identifiers), nor
//! an axis (`inside_ks5` from the rare kind 1132 reached 18.4M nodes). Where only another demanded read anchors a read,
//! that one is kept in the body instead. For example
//!
//! ```text
//! m131($n) :- child($n, $c, _), node(_, $c, 1025, _, _), text($c, _).   // 6.0M rows on the full corpus
//! m132($n) :- m126($n), m131($n).                                          // m126: 242k rows
//! ```
//!
//! becomes `pre_i($n) :- m126($n)`, `demand_m131($n) :- pre_i($n)`, `m131` over `demand_m131`, and
//! `m132($n) :- pre_i($n), m131($n)`. Corpus runs only, so the golden plans are unchanged.

use rerail_blocks::vector::Vector;
use super::super::program_image::about::About;
use super::super::program_image::{Builder, CmpOp, RelId, RuleId, RuleRef, T, TermRef, Version};
use super::keeps::inline::named;
use std::collections::{BTreeMap, BTreeSet};
use super::body::{Freeze as _, Placed};
use super::fields::Fields;

pub mod over;

/// Bound while a session evaluates its cross-file part (decision 0077): the rows it keeps are each relation's whole
/// rows, which delete-and-rederive maintains, so no relation is computed only for the keys its readers reach. A
/// relation kept for some keys would miss a key demanded later whose derivation no delta touches (spike O125).
#[derive(Clone, Copy, Default)]
struct Whole(bool);

/// While the guard lives, `split_negations` splits nothing (`Whole`).
pub fn whole_relations() -> crate::code_rule_dsl::logic::profile::Bound {
    crate::code_rule_dsl::logic::profile::bind(Whole(true))
}

/// Bound while a stage's run holds relations for the program's (decision 0734, `phases::Staged::shared`): each is
/// read past this run, so none is computed only for the keys this run's readers reach. `troot` cut so by a stage's
/// `xbase` held 8 of its rows, and the program's `xprim`, reading it whole from the stage's entries, found no `&str`
/// parameter (`rust_calls_program_agrees_with_rust_analyzer`).
#[derive(Clone, Default)]
struct KeptWhole(std::sync::Arc<BTreeSet<String>>);

/// While the guard lives, `split_negations` demands none of `rels` (`KeptWhole`).
pub fn kept_whole(rels: BTreeSet<String>) -> crate::code_rule_dsl::logic::profile::Bound {
    crate::code_rule_dsl::logic::profile::bind(KeptWhole(std::sync::Arc::new(rels)))
}

/// What was demanded, and the program's version `placed` with each demandable relation computed for the keys its
/// readers reach (the module's split, an overlay of `placed`); `None` where nothing is, or where the split would not
/// stratify or type. `placed` must be the whole program (t36 item 6: `over`).
pub fn split_negations(placed: &Placed, model: &super::Model) -> Option<(Vec<String>, Placed)> {
    if crate::code_rule_dsl::logic::profile::bound::<Whole>().0 {
        return None;
    }
    let Some(f) = Fields::of(placed) else {
        super::super::profile::decision("demand (decision 0048)", || "a version of rules alone: nothing demanded".to_owned());
        return None;
    };
    let mut candidates = over::candidates(&f, placed, model);
    let kept = crate::code_rule_dsl::logic::profile::bound::<KeptWhole>();
    candidates.retain(|c| !kept.0.contains(*c));
    // A relation that depends on an answer whose rows are a part of the chunk's inputs (decision 0431 §8: a tape
    // value's `parse_of` or `parsed`, its nodes and text admitted with it) is not demanded: its readers' bodies less it
    // (`pre_<i>`) would read those inputs before the answer, and find nothing of the value (Q325).
    let grown: std::collections::HashSet<&str> = f.answers().iter().map(|&(_, p)| f.rel_name(p)).filter(|p| f.is_input(p)).collect();
    if !grown.is_empty() {
        let v = &placed.v;
        let mut above: std::collections::HashSet<super::super::program_image::RelId> = grown.iter().filter_map(|n| v.rel(n)).collect();
        let mut work: Vec<super::super::program_image::RelId> = above.iter().copied().collect();
        while let Some(rel) = work.pop() {
            for (r, _) in v.readers(rel) {
                let h = r.head().rel();
                if above.insert(h) {
                    work.push(h);
                }
            }
        }
        candidates.retain(|c| v.rel(c).is_none_or(|id| !above.contains(&id)));
    }
    // A relation a Rust form reads (its rule only orders it after them, `preparation::forms`) is read whole by it.
    {
        use super::super::program_image::fields::ProgramFields;
        let v = &placed.v;
        let forms: std::collections::HashSet<String> = ProgramFields::setting_values(&**v, "form").iter().filter_map(|t| t.split_whitespace().next().map(|w| w.trim_matches('"').to_owned())).collect();
        let mut read: std::collections::HashSet<super::super::program_image::RelId> = std::collections::HashSet::new();
        for name in &forms {
            if let Some(id) = v.rel(name) {
                for r in v.heads(id) {
                    for a in r.reads() {
                        read.insert(a.rel());
                    }
                }
            }
        }
        candidates.retain(|c| v.rel(c).is_none_or(|id| !read.contains(&id)));
    }
    if candidates.is_empty() {
        return None;
    }
    // A candidate whose split fails (a variable of no known type, a cycle through a negation, or one through a native
    // operator) is left as it was, and the rest are split again: one rule must not keep every other from its demand (in
    // a combined program, one component closing a cycle left all 100 rules without one).
    let mut rounds = 0;
    loop {
        rounds += 1;
        match split_with(&f, placed, model, &candidates) {
            Ok(split) => {
                super::super::profile::decision("demand (decision 0048)", || format!("split in {rounds} rounds"));
                return Some(split);
            }
            Err(failed) => {
                let before = candidates.len();
                candidates.retain(|c| !failed.contains(*c));
                if candidates.is_empty() || candidates.len() == before {
                    return None;
                }
            }
        }
    }
}

/// The program's version `base` split for `candidates`, or the candidates whose split failed: the readings `over::analyse`'s, the split an
/// overlay of the version (`overlaid`), its strata checked over that overlay.
fn split_with(f: &Fields<'_>, base: &Placed, model: &super::Model, candidates: &BTreeSet<&str>) -> Result<(Vec<String>, Placed), BTreeSet<String>> {
    let (splits, decls, nullary) = over::analyse(f, base, model, candidates)?;
    let demanded: Vec<String> = candidates.iter().map(|r| (*r).to_owned()).collect();
    // The split as an overlay of the program's version (t36 item 6, step 3). A demanded relation's rules read its
    // demand first (`overlaid`).
    let placed = overlaid(base, candidates, &splits, &decls, &nullary).map_err(|e| BTreeSet::from([e]))?;
    // A split that closes a cycle through a negation (a reader's body reading what the negated relation depends on),
    // or through a native operator, leaves the program as it was.
    // Every failing component at once, not the first: a round per component was a split and strata per round.
    let about = super::super::program_image::manager::analysis::<About>(&placed.v).map_err(|e| BTreeSet::from([e]))?;
    let errors = super::super::program_image::analyses::unstratified(&placed.v, &about);
    if !errors.is_empty() {
        return Err(failed_by_negation(&errors, candidates));
    }
    let failed = natives_in_cycles(&placed.v, &about, candidates);
    if failed.is_empty() { Ok((demanded, placed)) } else { Err(failed) }
}

/// The candidates in the components a negation or a non-monotone aggregate closes a cycle in (`errors`).
fn failed_by_negation(errors: &[super::super::front::Error], candidates: &BTreeSet<&str>) -> BTreeSet<String> {
    let mut failed: BTreeSet<String> = BTreeSet::new();
    for e in errors {
        let mine: BTreeSet<String> = match e {
            super::super::front::Error::NotStratifiable { component, .. } | super::super::front::Error::AggregationInRecursion { component, .. } => {
                in_component(component.iter().map(String::as_str), candidates)
            }
            _ => BTreeSet::new(),
        };
        super::super::profile::decision("demand (decision 0048)", || format!("not demanded: {} (their split closes a cycle through a negation or an aggregate)", mine.iter().cloned().collect::<Vec<_>>().join(", ")));
        failed.extend(mine);
    }
    failed
}

/// The candidates whose split puts a native operator (`front::Native`) in a component of more than one relation. The
/// planner makes a native's rows from its reads' whole rows only in a stratum of its own; in a larger one the
/// evaluator runs the native's rule instead, and a reach index's rule (decision 0119) only orders it after its seeds
/// and edges: its rows were the seeds' one step over the edge, not their closure. T201 over a type string beside a
/// larger file: `in_ann_tree`'s demand came from `Host`'s `pre_<i>`, which reads `guest_file`, which reads the reach
/// `ann_host_up`, whose seeds read `in_ann_tree`; of the calls in type strings only those two hosts deep were found. A
/// positive cycle of rules alone stays demanded, and a cycle through a native that no candidate is in is not the
/// split's.
fn natives_in_cycles(v: &Version, about: &About, candidates: &BTreeSet<&str>) -> BTreeSet<String> {
    let Ok(strata) = super::super::program_image::analyses::strata(v, about) else { return BTreeSet::new() };
    let native: BTreeSet<RelId> = about.natives.iter().map(|n| n.rel).collect();
    let mut failed: BTreeSet<String> = BTreeSet::new();
    for scc in strata.sccs.iter().filter(|s| s.len() > 1 && s.iter().any(|r| native.contains(r))) {
        let mine = in_component(scc.iter().map(|&r| v.rel_name(r)), candidates);
        if mine.is_empty() {
            continue;
        }
        super::super::profile::decision("demand (decision 0048)", || format!("not demanded: {} (their split closes a cycle through a native operator)", mine.iter().cloned().collect::<Vec<_>>().join(", ")));
        failed.extend(mine);
    }
    failed
}

/// The candidates in a component: a candidate itself, or its demand (`demand_<c>` names `c`).
fn in_component<'a>(component: impl Iterator<Item = &'a str>, candidates: &BTreeSet<&str>) -> BTreeSet<String> {
    component.map(|r| r.strip_prefix("demand_").unwrap_or(r)).filter(|r| candidates.contains(r)).map(str::to_owned).collect()
}

/// A reader's split (`split_with`): its `pre_<i>`, the variables it hands on, and the places of the reads it cuts.
pub struct Split {
    pub pre: String,
    pub vars: Vec<String>,
    pub cut: BTreeSet<usize>,
}

/// The split as an overlay of `base`, the program's version (its rule `k` the program's rule `k`), its rules in the
/// tree's order: each reader replaced by its `pre_<i>` and itself over that, each demanded relation's rules reading
/// its demand first, then the demands.
pub fn overlaid(base: &Placed, candidates: &BTreeSet<&str>, splits: &BTreeMap<usize, Split>, decls: &[(String, Vec<(String, String)>)], nullary: &[String]) -> Result<Placed, String> {
    let v: &Version = &base.v;
    let mut b = Builder::on(&base.v);
    // The splits' and the demands' declarations, and the flags, so the version stays the whole program.
    for (rel, cols) in decls {
        b.fields().declare(rel, &cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect::<Vec<_>>());
    }
    for rel in candidates {
        if let Some(d) = v.decl_of(rel) {
            let cols: Vec<(&str, &str)> = d.cols().map(|(n, t)| (v.text(n), v.text(t))).collect();
            b.fields().declare(&format!("demand_{rel}"), &cols);
        }
    }
    b.fields().add_nullary(nullary);
    let (mut seq, mut demands) = (Vec::new(), Vec::new());
    for ri in 0..base.len() {
        let id = base.id(ri);
        let r = v.rule(id).expect("a program rule");
        let head = v.rel_name(r.head().rel());
        let own = candidates.contains(head);
        let demand = format!("demand_{head}");
        let fresh: Vec<String> = (0..r.head().arity()).map(|i| format!("rr_demanded{i}")).collect();
        let (own_args, computed) = demand_terms(v, r, &fresh);
        let Some(s) = splits.get(&ri) else {
            if !own {
                seq.push(id);
                continue;
            }
            b.remove(id);
            let mut rb = b.rule().head_from(v, r, r.head()).atom(demand.as_str(), &own_args);
            for l in r.body() {
                rb = rb.lit(v, r, l);
            }
            for (x, t) in &computed {
                rb = rb.cmp(T::Var(x), CmpOp::Eq, t.clone());
            }
            let n = rb.finish()?;
            seq.push(n);
            continue;
        };
        b.remove(id);
        // A split sharing no variable with its reads is a flag: one unit column.
        let pre_args: Vec<T<'_>> = if s.vars.is_empty() { vec![T::Int(1)] } else { s.vars.iter().map(|x| T::Var(x)).collect() };
        let mut rb = b.rule().head(s.pre.as_str(), &pre_args);
        if own {
            rb = rb.atom(demand.as_str(), &own_args);
        }
        let body = super::body::Body::of(v, r);
        let kept: Vector<usize> = (0..body.len()).filter(|i| !s.cut.contains(i)).collect();
        for &i in &kept {
            if !body.implied_read(i, &kept) {
                rb = rb.lit(v, r, body.lit(i));
            }
        }
        if own {
            for (x, t) in &computed {
                rb = rb.cmp(T::Var(x), CmpOp::Eq, t.clone());
            }
        }
        let pre = rb.finish()?;
        let mut rb = b.rule().head_from(v, r, r.head());
        if own {
            rb = rb.atom(demand.as_str(), &own_args);
        }
        rb = rb.atom(s.pre.as_str(), &pre_args);
        for (i, l) in r.body().enumerate() {
            if s.cut.contains(&i) {
                rb = rb.lit(v, r, l);
            }
        }
        if own {
            for (x, t) in &computed {
                rb = rb.cmp(T::Var(x), CmpOp::Eq, t.clone());
            }
        }
        let reader = rb.finish()?;
        seq.extend([pre, reader]);
        for &i in &s.cut {
            let read = r.body().nth(i).and_then(|l| l.atom()).expect("a cut read");
            let name = format!("demand_{}", v.rel_name(read.rel()));
            let args: Vec<T<'_>> = read.args().map(|t| named(v, t, &|x| v.text(r.var(x)))).collect();
            let d = b.rule().head(name.as_str(), &args).atom(s.pre.as_str(), &pre_args).finish()?;
            demands.push(d);
        }
    }
    seq.extend(demands);
    b.freeze_placed(seq, base.whole)
}

/// `demand_atom`'s arguments over the version: the head's, each computed one a fresh variable, and the checks that
/// each equals its term.
fn demand_terms<'a>(v: &'a Version, r: RuleRef<'a>, fresh: &'a [String]) -> (Vec<T<'a>>, Vec<(&'a str, T<'a>)>) {
    let mut computed = Vec::new();
    let args = r
        .head()
        .args()
        .enumerate()
        .map(|(i, t)| match t {
            TermRef::Call(..) => {
                computed.push((fresh[i].as_str(), named(v, t, &|s| v.text(r.var(s)))));
                T::Var(&fresh[i])
            }
            t => named(v, t, &|s| v.text(r.var(s))),
        })
        .collect::<Vec<_>>();
    (args, computed)
}

// cratify: `tests` is rerail-logic's (it mounts it: it reads the language, `rr::parse_version`, or the corpus)
