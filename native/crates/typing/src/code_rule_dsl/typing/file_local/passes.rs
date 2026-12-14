//! The split's preparation passes on the pass manager (decision 0281's path, step 5), each reading the split from the
//! version (`FileLocal`).

use super::FileLocal;
use crate::code_rule_dsl::logic::plan::fields::{Fields, FieldsData};
use crate::code_rule_dsl::logic::program_image::Builder;
use crate::code_rule_dsl::logic::program_image::build::T;
use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
use crate::code_rule_dsl::logic::plan::body;
use crate::code_rule_dsl::logic::program_image::{Cell, Lit as L, LitRef, RuleId, RuleRef, Slot, TermRef, Version};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

mod factorize;
mod push;
mod requests;
pub use factorize::{FactorCaches, FactorizeExports, factorize_intermediates};
pub use requests::RequestsFileLocal;
pub use push::PushLocalJoins;
#[cfg(any(test, feature = "test-hooks"))]
pub use push::Readers;

/// A term of `v`'s rule as a builder's term: a variable by the atom naming it (a derivation's ids are its input's).
pub(super) fn t_of<'a>(v: &'a Version, rule: RuleRef<'a>, t: TermRef<'a>) -> T<'a> {
    match t {
        TermRef::Var(s) => T::VarAtom(rule.var(s)),
        TermRef::Wild => T::Wild,
        TermRef::Top => T::Top,
        TermRef::Int(n) => T::Int(n),
        TermRef::Str(a) => T::StrAtom(a),
        TermRef::Call(f, args) => T::Call(v.text(f), args.map(|a| t_of(v, rule, a)).collect()),
        TermRef::Branded(b) => T::Branded(b),
    }
}

/// `locate_all`: every relation the chunks hand on (an export, or a file-local output) given a location column, so each
/// of its rows names its document (decision 0052). A relation without one, `r(p, l)`, is derived by the chunks as
/// `r_at(d, p, l)` (`r_at_` where the program has an `r_at` of its own), `d` a document its rules bind (a document
/// column, one left unnamed, or a node through `docof`), and the cross-file part reads `r(p, l) :- r_at(_, p, l)`.
/// Decision 0729's key (rule 2) leaves few such: a relation whose rule binds no document is left, named in `blocked`,
/// and the run keeps no per-file memo. Nothing is moved to the cross-file part: placement is declared.
#[derive(Default)]
pub struct Locate {
    pub located: Vec<String>,
    pub blocked: Vec<String>,
}

impl Locate {
    /// The round's result: the relations located, or those left.
    pub fn result(&self) -> Result<Vec<String>, Vec<String>> {
        if self.blocked.is_empty() { Ok(self.located.clone()) } else { Err(self.blocked.clone()) }
    }
}

/// Every relation the chunks hand on made to name its document per row, so a file's rows can be memoised (decision
/// 0052): `Locate`, once. The relations located, or those left.
pub fn locate_all(p: &mut crate::code_rule_dsl::logic::program_image::manager::Pipeline<'_>) -> Result<Vec<String>, Vec<String>> {
    let mut locate = Locate::default();
    p.program(&mut locate);
    locate.result()
}

/// How a located rule names its document.
#[derive(Clone, Copy)]
enum Doc {
    /// A document column it binds.
    Var(Slot),
    /// One it leaves unnamed: body literal `.0`'s column `.1`, which then names it.
    Unnamed(usize, usize),
    /// Through a node it binds, by `docof`.
    Through(Slot),
}

/// A rule of the located program, in order: kept, made from a target's rule, a target read from its located form, or
/// a target that already was a pure doc-dropping projection of an existing located file-local relation (`ReadExisting`).
enum Item<'v> {
    Keep(RuleRef<'v>),
    Made { rule: RuleRef<'v>, at: usize, doc: Doc },
    ReadAt { rel: String, at: usize, width: usize },
    ReadExisting { rel: String, src: String, doc_col: usize, width: usize },
}

impl ProgramPass for Locate {
    const NAME: &'static str = "locate the chunks' rows";
    fn run(&mut self, cx: &Cx<'_>, w: &mut ProgramW<'_>) -> Result<(), String> {
        let v = cx.v();
        let d = cx.get::<FieldsData>()?;
        let f = Fields::over(v, &d);
        let split = cx.get::<FileLocal>()?;
        let (file_local, constants) = split.found();
        let locations = &split.locations;
        let views = split.views();
        let super::on_version::Crossing { exports, projected, .. } = super::on_version::crossing(v, f, &file_local, &views);
        let rules: Vec<RuleRef<'_>> = v.rules().collect();
        let head = |r: &RuleRef<'_>| v.rel_name(r.head().rel());
        let local: BTreeSet<&str> = rules.iter().map(head).filter(|h| file_local.contains(*h) || constants.contains(*h)).collect();
        let targets: BTreeSet<String> = exports
            .iter()
            .map(String::as_str)
            .chain(f.outputs().filter(|o| file_local.contains(*o) && !f.qualified(o, crate::code_rule_dsl::logic::plan::fields::PART_OUT)))
            // An output of the run's values alone (`views`) is the cross part's, written once: no file's rows to locate.
            .filter(|r| local.contains(r) && !views.contains(*r) && locations.get(*r).is_none_or(|v| v.is_empty()))
            .map(str::to_owned)
            .collect();
        // A node places its row by `docof`, a base relation of every program that answers every id (a node, a line, a
        // comment no node is, a match), made an input where the program does not read it (`needs_docof`). `node`
        // holds nodes alone: a comment's row placed through it was dropped.
        let docof_read = f.is_input("docof");
        let node_typed = |rel: &str, c: usize| f.column_type(rel, c) == Some("node");
        let doc_type = f.column_type("node", 0).unwrap_or("int");
        // How many rules of a file-local head read each relation (not their own): a target read so is blocked.
        let reads = |r: &RuleRef<'_>| -> BTreeSet<&str> { r.body().filter_map(|l| l.atom()).map(|a| v.rel_name(a.rel())).filter(|a| *a != head(r)).collect() };
        let mut readers: HashMap<&str, usize> = HashMap::new();
        for r in rules.iter().filter(|r| local.contains(head(r))) {
            for a in reads(r) {
                *readers.entry(a).or_default() += 1;
            }
        }
        let mut items: Vec<Item<'_>> = rules.iter().map(|&r| Item::Keep(r)).collect();
        let mut ats: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut names: HashSet<String> = f.decls().iter().map(|d| v.text(d.name()).to_owned()).collect();
        // The relayed targets, by name, with their `at`'s name: the cross-file part's reads of each are made reads of it.
        let mut relayed: HashMap<String, String> = HashMap::new();
        // A request (`WORLD`'s, a language's or the engine's) is asked by the cross-file part's fixpoint, a load's in its cone of requests
        // (decision 0065 §2a), which reads no base relation: located, its rule would read `doc` there. It is left, and
        // moved there with its readers, as a relation whose rows name no document is. C's `c_pp_tu_req(tu, spec)` over
        // a configuration of stated tables alone (each a run constant), which was refused so before decision 0677's
        // `extensible` tables stated empty made the configuration of a program stating few of them the same.
        let requests: BTreeSet<&str> = crate::code_rule_dsl::logic::rr::WORLD.iter().map(|&(_, q)| q).chain(f.answers().iter().map(|&(q, _)| v.rel_name(q))).collect();
        let outputs: BTreeSet<&str> = f.outputs().collect();
        // Each relation's rules, by its name.
        let mut by_head: HashMap<&str, Vec<RuleRef<'_>>> = HashMap::new();
        for &r in &rules {
            by_head.entry(head(&r)).or_default().push(r);
        }
        // The derived relations' columns that hold their row's document, not a node (decisions 0680, 0708): each rule
        // fills the column from a document column of a positive read, an input's (`document_column`) or another such;
        // a relation with stated facts has rows of no document. The greatest such set, so a recursive relation's
        // (`pyl_rest(d, l, j, r)`) is one. An existence read (`exists_N(d)` of `doc(d, f, _), npm_ignored(f)`) and
        // node's `pkg_bin_file(d)` name a row's document as `doc(d, …)` does.
        let mut doc_cols: BTreeSet<(&str, usize)> = rules
            .iter()
            .flat_map(|r| {
                let rel = head(r);
                (0..r.head().args().count()).filter(move |&c| f.derives(rel) && !f.has_facts(rel) && f.column_type(rel, c).is_none_or(|t| t != "node")).map(move |c| (rel, c))
            })
            .collect();
        loop {
            let fills = |r: &RuleRef<'_>, c: usize, cols: &BTreeSet<(&str, usize)>| {
                let Some(TermRef::Var(x)) = r.head().args().nth(c) else { return false };
                r.body().any(|l| match l.view() {
                    L::Atom(a) if !a.neg() => {
                        let at = v.rel_name(a.rel());
                        a.args().enumerate().any(|(k, t)| t.var() == Some(x) && (super::document_column(at) == Some(k) || cols.contains(&(at, k))))
                    }
                    _ => false,
                })
            };
            let bad: Vec<(&str, usize)> = doc_cols.iter().copied().filter(|&(rel, c)| !by_head.get(rel).into_iter().flatten().all(|r| fills(r, c, &doc_cols))).collect();
            if bad.is_empty() {
                break;
            }
            for x in bad {
                doc_cols.remove(&x);
            }
        }
        // How a rule of a located relation names its document.
        let find_doc = |rule: RuleRef<'_>| -> Option<Doc> {
            let positive = || {
                rule.body().enumerate().filter_map(|(i, l)| match l.view() {
                    L::Atom(a) if !a.neg() => Some((i, a)),
                    _ => None,
                })
            };
            // A relation's document column: an input's by its name, or a derived relation's that holds documents
            // (`doc_cols`), a location column first (`pyl_rest(d, l, j, r)`, decision 0680; `exists_N(d)`, 0708).
            let document = |rel: &str| {
                super::document_column(rel)
                    .or_else(|| locations.get(rel).and_then(|cs| cs.iter().copied().find(|&c| doc_cols.contains(&(rel, c)))))
                    .or_else(|| doc_cols.range((rel, 0)..=(rel, usize::MAX)).next().map(|&(_, c)| c))
            };
            let named = positive().find_map(|(_, a)| match document(v.rel_name(a.rel())).and_then(|c| a.args().nth(c)) {
                Some(TermRef::Var(s)) => Some(s),
                _ => None,
            });
            if let Some(s) = named {
                return Some(Doc::Var(s));
            }
            if let Some((i, c)) = positive().find_map(|(i, a)| document(v.rel_name(a.rel())).filter(|&c| matches!(a.args().nth(c), Some(TermRef::Wild))).map(|c| (i, c))) {
                return Some(Doc::Unnamed(i, c));
            }
            // A node that places its read's row: a node column of an input, or of a derived relation located by the
            // split.
            let places = |rel: &str, c: usize| node_typed(rel, c) && (!f.derives(rel) || locations.get(rel).is_some_and(|cs| !cs.is_empty()));
            positive().find_map(|(_, a)| a.args().enumerate().find_map(|(c, t)| t.var().filter(|_| places(v.rel_name(a.rel()), c)))).map(Doc::Through)
        };
        let alloc = |rel: &str, names: &mut HashSet<String>, ats: &mut Vec<(String, Vec<(String, String)>)>, cols: &[(&str, &str)]| -> usize {
            let mut at = format!("{rel}_at");
            while names.contains(&at) {
                at.push('_');
            }
            let mut at_cols = vec![("d".to_owned(), doc_type.to_owned())];
            at_cols.extend(cols.iter().map(|(n, t)| ((*n).to_owned(), (*t).to_owned())));
            names.insert(at.clone());
            ats.push((at, at_cols));
            ats.len() - 1
        };
        let mut at_of: HashMap<String, usize> = HashMap::new();
        // An output read by file-local rules is looked at again once the other targets are (`again`): a reader the
        // round places through its twin (`resolved(k, q) :- answer(k, q)`, made `resolved_at`'s) no longer reads it,
        // so it is located itself, its node-holding body left in the chunks. Blocked only if a reader still reads it.
        let mut queue: std::collections::VecDeque<(String, bool)> = targets.iter().map(|r| (r.clone(), false)).collect();
        while let Some((rel, again)) = queue.pop_front() {
            let rel = &rel;
            if requests.contains(rel.as_str()) {
                self.blocked.push(rel.clone());
                continue;
            }
            let read_locally = readers.get(rel.as_str()).is_some_and(|&n| n > 0) || f.qualified(rel, crate::code_rule_dsl::logic::plan::fields::PART_LOCAL_READ);
            if read_locally && !again && outputs.contains(rel.as_str()) {
                queue.push_back((rel.clone(), true));
                continue;
            }
            let Some(cols) = f.columns(rel).filter(|_| !f.lattice(rel) && !(read_locally && outputs.contains(rel.as_str()))) else {
                self.blocked.push(rel.clone());
                continue;
            };
            let of_rel: Vec<RuleRef<'_>> = items.iter().filter_map(|i| if let Item::Keep(r) = i { Some(*r) } else { None }).filter(|r| head(r) == rel).collect();
            let Some(made) = of_rel.iter().map(|&rule| find_doc(rule).map(|doc| (rule, doc))).collect::<Option<Vec<(RuleRef<'_>, Doc)>>>() else {
                self.blocked.push(rel.clone());
                continue;
            };
            if !read_locally && made.len() == 1
                && let (rule, Doc::Unnamed(0, doc_col)) = made[0]
                && rule.body().count() == 1
                && let Some(L::Atom(a)) = rule.body().next().map(|l| l.view())
                && !a.neg() && !a.gated()
                && a.args().count() == cols.len() + 1
                && {
                    let src = v.rel_name(a.rel());
                    src != rel.as_str()
                        && local.contains(src)
                        && locations.get(src).is_some_and(|cs| !cs.is_empty())
                }
                && {
                    let head_args: Vec<TermRef<'_>> = rule.head().args().collect();
                    let body_args: Vec<TermRef<'_>> = a.args().collect();
                    let mut seen: HashSet<Slot> = HashSet::with_capacity(cols.len());
                    head_args.len() == cols.len()
                        && matches!(body_args.get(doc_col), Some(TermRef::Wild))
                        && (0..cols.len()).all(|j| {
                            let bi = if j < doc_col { j } else { j + 1 };
                            matches!((head_args[j], body_args[bi]), (TermRef::Var(h), TermRef::Var(b)) if h == b && seen.insert(h))
                        })
                }
            {
                let src = v.rel_name(a.rel()).to_owned();
                for r in &of_rel {
                    for read in reads(r) {
                        if let Some(n) = readers.get_mut(read) {
                            *n -= 1;
                        }
                    }
                }
                items.retain(|i| !matches!(i, Item::Keep(r) if head(r) == rel));
                items.push(Item::ReadExisting { rel: rel.clone(), src, doc_col, width: cols.len() });
                self.located.push(rel.clone());
                continue;
            }
            let k = alloc(rel, &mut names, &mut ats, &cols);
            at_of.insert(rel.clone(), k);
            if read_locally {
                // Read by file-local rules too, its rows of values (decision 0680): kept, its located twin made beside
                // it, and the cross-file part's readers read the twin, as a relay's.
                items.extend(made.into_iter().map(|(rule, doc)| Item::Made { rule, at: k, doc }));
                relayed.insert(rel.clone(), ats[k].0.clone());
                self.located.push(rel.clone());
                continue;
            }
            for r in &of_rel {
                for a in reads(r) {
                    if let Some(n) = readers.get_mut(a) {
                        *n -= 1;
                    }
                }
            }
            items.retain(|i| !matches!(i, Item::Keep(r) if head(r) == rel));
            items.extend(made.into_iter().map(|(rule, doc)| Item::Made { rule, at: k, doc }));
            items.push(Item::ReadAt { rel: rel.clone(), at: k, width: cols.len() });
            self.located.push(rel.clone());
        }
        if self.located.is_empty() {
            return Ok(());
        }
        let input = w.input().clone();
        let needs_docof = !docof_read && items.iter().any(|i| matches!(i, Item::Made { doc: Doc::Through(..), .. }));
        let b = w.derive()?;
        if needs_docof {
            if !f.declared("docof") {
                b.fields().declare("docof", &[("n", "node"), ("d", "int")]);
            }
            b.fields().add_input("docof");
        }
        for (at, cols) in &ats {
            let cols: Vec<(&str, &str)> = cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
            b.fields().declare(at, &cols);
        }
        // Each located form says what it is (decision 0680).
        let forms: Vec<(&str, &str)> = ats.iter().map(|(at, _)| (at.as_str(), super::LOCATED_FORM)).collect();
        b.fields().add_qualifiers(&forms);
        // What the cross part reads back from a located form stays there (decision 0665).
        let read_back: Vec<(&str, &str)> = items
            .iter()
            .filter_map(|i| match i {
                Item::ReadAt { rel, .. } | Item::ReadExisting { rel, .. } => Some((rel.as_str(), super::READ_LOCATED)),
                _ => None,
            })
            .collect();
        b.fields().add_qualifiers(&read_back);
        const D: &str = "__located_d";
        // A relayed target's rows, as one relation of the cross part's own (`<target>_of_at`), projected from its
        // located form: what a read that counts rows needs (an aggregate's, a native rank's), where a located form's
        // rows, one a document, would count a row of two files twice.
        let mut of_at: HashMap<String, String> = HashMap::new();
        let mut project = |b: &mut Builder<'_>, names: &mut HashSet<String>, read: &str| -> Result<String, String> {
            if let Some(p) = of_at.get(read) {
                return Ok(p.clone());
            }
            let at = relayed.get(read).ok_or_else(|| format!("{read}: not a relayed target"))?;
            let mut p = format!("{read}_of_at");
            while names.contains(&p) {
                p.push('_');
            }
            names.insert(p.clone());
            let cols = f.columns(read).ok_or_else(|| format!("{read}: a relayed target's columns"))?;
            b.fields().declare(&p, &cols);
            let vars: Vec<String> = (0..cols.len()).map(|i| format!("__c{i}")).collect();
            let vars: Vec<T<'_>> = vars.iter().map(|c| T::Var(c.as_str())).collect();
            let mut args = vec![T::Wild];
            args.extend(vars.iter().cloned());
            b.rule().head(p.as_str(), &vars).atom(at.as_str(), &args).finish()?;
            // It stays in the cross part, as a target read back from its located form does (decision 0665).
            b.fields().add_qualifiers(&[(p.as_str(), super::READ_LOCATED)]);
            of_at.insert(read.to_owned(), p.clone());
            Ok(p)
        };
        /// An aggregate's atom renamed to its relation's projection.
        struct Counted<'a>(&'a HashMap<String, String>, &'a Version);
        impl crate::code_rule_dsl::logic::program_image::build::Rewrite for Counted<'_> {
            fn atom_as(&mut self, a: crate::code_rule_dsl::logic::program_image::AtomRef<'_>) -> Option<(String, bool, bool)> {
                self.0.get(self.1.rel_name(a.rel())).map(|p| (p.clone(), a.neg(), a.gated()))
            }
        }
        for item in items {
            match item {
                Item::Keep(r) if (!local.contains(head(&r)) || projected.contains(head(&r))) && r.body().filter_map(|l| l.atom()).any(|a| relayed.contains_key(v.rel_name(a.rel()))) => {
                    // A cross-file rule reading a relayed target reads its located form: a chunk's located form holds the
                    // target's rows, each with its document.
                    // An aggregate over one counts its rows: it reads the target's projection (`project`), not the
                    // located form (decision 0727's `rf_global_class`, `count { rf_named_class(x, _, _) }`). Left
                    // naming the target, it kept the target an export with no location column, and the memo off.
                    let mut counted: HashMap<String, String> = HashMap::new();
                    for l in r.body() {
                        if let L::Agg { atom: a, .. } = l.view()
                            && relayed.contains_key(v.rel_name(a.rel()))
                        {
                            let read = v.rel_name(a.rel());
                            counted.insert(read.to_owned(), project(b, &mut names, read)?);
                        }
                    }
                    let args: Vec<T<'_>> = r.head().args().map(|t| t_of(&input, r, t)).collect();
                    let mut rb = b.rule().source(r.id()).head(head(&r), &args);
                    for l in r.body() {
                        rb = match l.view() {
                            L::Atom(a) if relayed.contains_key(v.rel_name(a.rel())) => {
                                let mut args = vec![T::Wild];
                                args.extend(a.args().map(|t| t_of(&input, r, t)));
                                rb.atom_with(relayed[v.rel_name(a.rel())].as_str(), &args, a.neg(), a.gated())
                            }
                            L::Agg { atom: a, .. } if counted.contains_key(v.rel_name(a.rel())) => rb.lit_with(&input, r, l, &mut Counted(&counted, v)),
                            _ => rb.lit(&input, r, l),
                        };
                    }
                    rb.finish()?;
                }
                Item::Keep(r) => {
                    b.keep(&input, r);
                }
                Item::Made { rule, at, doc } => {
                    let mut args: Vec<T<'_>> = vec![match doc {
                        Doc::Var(s) => T::VarAtom(rule.var(s)),
                        Doc::Unnamed(..) | Doc::Through(..) => T::Var(D),
                    }];
                    args.extend(rule.head().args().map(|t| t_of(&input, rule, t)));
                    let mut rb = b.rule().source(rule.id()).head(ats[at].0.as_str(), &args);
                    for (i, l) in rule.body().enumerate() {
                        rb = match (doc, l.view()) {
                            (Doc::Unnamed(j, c), L::Atom(a)) if j == i => {
                                let args: Vec<T<'_>> = a.args().enumerate().map(|(k, t)| if k == c { T::Var(D) } else { t_of(&input, rule, t) }).collect();
                                rb.atom_with(a.rel(), &args, a.neg(), a.gated())
                            }
                            _ => rb.lit(&input, rule, l),
                        };
                    }
                    if let Doc::Through(n) = doc {
                        rb = rb.atom("docof", &[T::VarAtom(rule.var(n)), T::Var(D)]);
                    }
                    rb.finish()?;
                }
                Item::ReadAt { rel, at, width } => {
                    let cols: Vec<String> = (0..width).map(|i| format!("__c{i}")).collect();
                    let vars: Vec<T<'_>> = cols.iter().map(|c| T::Var(c.as_str())).collect();
                    let mut args = vec![T::Wild];
                    args.extend(vars.iter().cloned());
                    b.rule().head(rel.as_str(), &vars).atom(ats[at].0.as_str(), &args).finish()?;
                }
                Item::ReadExisting { rel, src, doc_col, width } => {
                    let cols: Vec<String> = (0..width).map(|i| format!("__c{i}")).collect();
                    let vars: Vec<T<'_>> = cols.iter().map(|c| T::Var(c.as_str())).collect();
                    let mut args = Vec::with_capacity(width + 1);
                    for i in 0..=width {
                        if i == doc_col {
                            args.push(T::Wild);
                        } else {
                            let vi = if i < doc_col { i } else { i - 1 };
                            args.push(vars[vi].clone());
                        }
                    }
                    b.rule().head(rel.as_str(), &vars).atom(src.as_str(), &args).finish()?;
                }
            }
        }
        // A cross-file rank's native reads (`native_rank`: its asked rows and its counted rows) are the cross part's
        // reads too (decision 0680): one of a relayed target reads its located form, through a projection of the
        // cross part's own (`<target>_of_at`), as a cross-file rule's atom reads it. Left naming the target, the rank
        // kept it an export without a location column, and the run's memo was off: p297's `rr_rankq29` on the
        // 300-file bench, a relation of the format strings' values (`brace_arg(v, k, "")`, `v` a symbol).
        let ranks = b.about_rows("native_rank");
        let mut out = crate::code_rule_dsl::logic::program_image::Rows::new();
        let mut changed = false;
        for row in ranks.as_ref().iter() {
            let mut row = row.to_vec();
            let rank_local = match row.get(1) {
                Some(Cell::Str(a)) => local.contains(b.text(*a)),
                _ => true,
            };
            for c in [2, 3].into_iter().filter(|_| !rank_local) {
                let Some(Cell::Str(a)) = row.get(c) else { continue };
                let read = b.text(*a).to_owned();
                if !relayed.contains_key(&read) {
                    continue;
                }
                let through = project(b, &mut names, &read)?;
                row[c] = Cell::Str(b.atom(&through));
                changed = true;
            }
            out.push(&row);
        }
        if changed {
            b.fields().set_about_rows("native_rank", out);
        }
        Ok(())
    }
}

// ---- rules a pass makes from its input's, written into a derivation (`FactorizeExports`, `PushLocalJoins`) ----

/// A body item: a literal of the source rule, or an atom made (`rel`, args); a negated atom made; a count of a
/// relation's rows into a variable (`var = count : { rel(_, …) }`, its width); a comparison made.
#[derive(Clone)]
pub(super) enum BodyItem<'v> {
    Orig(LitRef<'v>),
    New(String, Vec<NOwned<'v>>),
    Not(String, Vec<NOwned<'v>>),
    Count { var: String, rel: String, width: usize },
    Cmp(NOwned<'v>, crate::code_rule_dsl::logic::program_image::CmpOp, NOwned<'v>),
}

/// A term of a rule being made: one of its source rule's, a variable by name, a number, or a call made.
#[derive(Clone)]
pub(super) enum NOwned<'v> {
    T(TermRef<'v>),
    V(String),
    Int(i64),
    Call(String, Vec<NOwned<'v>>),
}

/// A rule of the round's program: its source rule, its head (the source's, or one made), its body.
#[derive(Clone)]
pub(super) struct Made<'v> {
    pub(super) src: RuleRef<'v>,
    /// `None`: the source's own head.
    pub(super) head: Option<(String, Vec<NOwned<'v>>)>,
    pub(super) body: Vec<BodyItem<'v>>,
    /// Unchanged from its source (kept as it is).
    pub(super) kept: bool,
}

fn t_from<'b>(input: &'b Version, src: RuleRef<'b>, n: &'b NOwned<'b>) -> T<'b> {
    match n {
        NOwned::T(t) => t_of(input, src, *t),
        NOwned::V(s) => T::Var(s.as_str()),
        NOwned::Int(i) => T::Int(*i),
        NOwned::Call(f, args) => T::Call(f.as_str(), args.iter().map(|a| t_from(input, src, a)).collect()),
    }
}

/// The round's program written: the declarations it states and drops, its rules, its keys' qualifiers.
pub(super) struct Round<'v> {
    pub(super) decls: Vec<(String, Vec<(String, String)>)>,
    pub(super) undeclared: Vec<String>,
    pub(super) rules: Vec<Made<'v>>,
    pub(super) no_inline: Vec<String>,
    /// Relations that choose an evaluation, not rows (`file_local::STRATEGY`).
    pub(super) strategy: Vec<String>,
    /// Relations it makes nullary (decision 0488's pair caches' guards).
    pub(super) nullary: Vec<String>,
}

impl Round<'_> {
    /// It declares no relation away and qualifies none: its program is its rules and declarations alone.
    fn plain(&self) -> bool {
        self.undeclared.is_empty() && self.no_inline.is_empty() && self.strategy.is_empty() && self.nullary.is_empty()
    }
}

pub(super) fn write(b: &mut Builder<'_>, input: &Version, round: &Round<'_>) -> Result<(), String> {
    write_onto(b, input, round, false, true).map(drop)
}

/// `write`, into a derivation of `input` that is itself a derivation (`first` false): its rules' sources are its
/// own rules' sources, as `product_demand::Program::derive` records them.
pub(super) fn write_onto_origin(b: &mut Builder<'_>, input: &Version, round: &Round<'_>, onto: bool, origin_end: Option<u32>) -> Result<(), String> {
    write_onto_with(b, input, round, onto, origin_end).map(drop)
}

/// `write`, onto an edit overlay of `input` (only rewritten/dropped rules are removed and new rules added), so
/// downstream passes carry `FileLocal` incrementally instead of rebuilding the whole split.
pub(super) fn write_overlay(b: &mut Builder<'_>, input: &Version, round: &Round<'_>) -> Result<(), String> {
    write_onto(b, input, round, true, true).map(drop)
}

/// A round's program as an overlay of `input` holding only what the round changes (the rules it rewrites or drops
/// removed, the ones it makes added), and its split, carried from `input`'s across that edit: a round costs its
/// change, where a derivation of the whole program split it whole.
pub(super) fn candidate(input: &std::sync::Arc<Version>, round: &Round<'_>) -> Result<Candidate, String> {
    let mut b = Builder::on(input);
    let ids = write_onto(&mut b, input, round, true, true)?;
    let v = b.finish_overlay()?;
    let split = crate::code_rule_dsl::logic::program_image::manager::carried::<FileLocal>(input, &v)?;
    let mut rules: HashMap<String, Vec<RuleId>> = HashMap::new();
    for (m, id) in round.rules.iter().zip(ids) {
        rules.entry(made_key(input, m)).or_default().push(id);
    }
    Ok(Candidate { v, split, rules, decls: round.decls.iter().cloned().collect(), plain: round.plain() })
}

/// A round's candidate program (`candidate`), with what the next round's is written against (`candidate_after`).
pub(super) struct Candidate {
    pub(super) v: std::sync::Arc<Version>,
    pub(super) split: std::sync::Arc<FileLocal>,
    /// Its round's rules by content (`made_key`), each with its id in `v`.
    rules: HashMap<String, Vec<RuleId>>,
    decls: BTreeMap<String, Vec<(String, String)>>,
    /// Its round declares no relation away and qualifies none (`Round::plain`).
    plain: bool,
}

/// A round's program as an edit of the last round's candidate (`prev`, of the same `input`): its rules of the same
/// content kept there, the others removed, and its new ones added, and its split carried from `prev`'s. Two rounds of
/// a push differ by the rules held back a level, where each differs from `input` by the whole push: carried from
/// `input`, every round of `points_to`'s push changed 132 of its 669 relations, and its split was made whole.
pub(super) fn candidate_after(input: &std::sync::Arc<Version>, prev: &Candidate, round: &Round<'_>) -> Result<Candidate, String> {
    if !prev.plain || !round.plain() {
        return candidate(input, round);
    }
    let mut left = prev.rules.clone();
    let mut rules: HashMap<String, Vec<RuleId>> = HashMap::new();
    let mut new: Vec<(String, &Made<'_>)> = Vec::new();
    for m in &round.rules {
        let key = made_key(input, m);
        match left.get_mut(&key).and_then(|ids| ids.pop()) {
            Some(id) => rules.entry(key).or_default().push(id),
            None => new.push((key, m)),
        }
    }
    let mut b = Builder::on(&prev.v);
    for id in left.into_values().flatten() {
        b.remove(id);
    }
    let decls: BTreeMap<String, Vec<(String, String)>> = round.decls.iter().cloned().collect();
    for rel in prev.decls.keys().filter(|rel| !decls.contains_key(*rel)) {
        b.fields().undeclare(rel);
    }
    for (rel, cols) in decls.iter().filter(|(rel, cols)| prev.decls.get(*rel) != Some(*cols)) {
        let cols: Vec<(&str, &str)> = cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        b.fields().declare(rel, &cols);
    }
    for (key, m) in new {
        let id = if m.kept { b.keep_into(input, m.src) } else { write_made(&mut b, input, m, true)? };
        rules.entry(key).or_default().push(id);
    }
    let v = b.finish_overlay()?;
    assert!(!cfg!(debug_assertions) || v.rules().count() == round.rules.len(), "a round's program written as an edit of the last's holds {} rules, the round {}", v.rules().count(), round.rules.len());
    let split = crate::code_rule_dsl::logic::program_image::manager::carried::<FileLocal>(&prev.v, &v)?;
    if crate::code_rule_dsl::logic::profile::var_os("RERAIL_SPLIT_CHECK").is_some() {
        let fresh = candidate(input, round)?;
        let shown = |v: &Version| {
            let mut r: Vec<String> = v.rules().map(|r| v.show_rule(r)).collect();
            r.sort();
            r
        };
        assert_eq!(shown(&v), shown(&fresh.v), "a round's program written as an edit of the last's differs from it written from its input");
        assert_eq!(split.local, fresh.split.local, "a round's split carried from the last's differs from one carried from its input");
    }
    Ok(Candidate { v, split, rules, decls, plain: true })
}

/// A rule of a round by its content: two rounds' rules of one key are the same rule of `input`'s terms.
fn made_key(input: &Version, m: &Made<'_>) -> String {
    use std::fmt::Write;
    let mut s = format!("{}{}", if m.kept { 'k' } else { 'm' }, m.src.id().0);
    if m.kept {
        return s;
    }
    let terms = |s: &mut String, args: &[NOwned<'_>]| {
        for a in args {
            let _ = write!(s, "{:?},", t_from(input, m.src, a));
        }
    };
    match &m.head {
        None => s.push_str("|="),
        Some((rel, args)) => {
            let _ = write!(s, "|{rel}(");
            terms(&mut s, args);
        }
    }
    for it in &m.body {
        match it {
            BodyItem::Orig(l) => {
                let _ = write!(s, ";o{}", l.node());
            }
            BodyItem::New(rel, args) => {
                let _ = write!(s, ";n{rel}(");
                terms(&mut s, args);
            }
            BodyItem::Not(rel, args) => {
                let _ = write!(s, ";!{rel}(");
                terms(&mut s, args);
            }
            BodyItem::Count { var, rel, width } => {
                let _ = write!(s, ";#{var},{rel},{width}");
            }
            BodyItem::Cmp(l, op, r) => {
                let _ = write!(s, ";c{:?}{op:?}{:?}", t_from(input, m.src, l), t_from(input, m.src, r));
            }
        }
    }
    s
}

/// `write`, into a derivation of `input` (`onto` false: every rule written, in order), or onto an edit of it (`onto`:
/// the rules kept are there already, and the others are removed).
fn write_onto(b: &mut Builder<'_>, input: &Version, round: &Round<'_>, onto: bool, first: bool) -> Result<Vec<RuleId>, String> {
    write_onto_with(b, input, round, onto, first.then_some(u32::MAX))
}

fn write_onto_with(b: &mut Builder<'_>, input: &Version, round: &Round<'_>, onto: bool, origin_end: Option<u32>) -> Result<Vec<RuleId>, String> {
    if onto {
        let kept: HashSet<u32> = round.rules.iter().filter(|m| m.kept).map(|m| m.src.id().0).collect();
        let gone: Vec<_> = input.rules().map(|r| r.id()).filter(|id| !kept.contains(&id.0)).collect();
        for id in gone {
            b.remove(id);
        }
    }
    for (rel, cols) in &round.decls {
        let cols: Vec<(&str, &str)> = cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        b.fields().declare(rel, &cols);
    }
    for rel in &round.undeclared {
        b.fields().undeclare(rel);
    }
    let mut ids = Vec::with_capacity(round.rules.len());
    for m in &round.rules {
        let from_origin = origin_end.is_some_and(|e| m.src.id().0 < e);
        if m.kept {
            ids.push(if !onto && from_origin {
                b.keep(input, m.src)
            } else if !onto {
                b.copy_as_is(input, m.src)
            } else {
                m.src.id()
            });
            continue;
        }
        ids.push(write_made(b, input, m, from_origin)?);
    }
    if !round.nullary.is_empty() {
        b.fields().add_nullary(&round.nullary);
    }
    if !round.no_inline.is_empty() {
        let words: Vec<(&str, &str)> = round.no_inline.iter().map(|k| (k.as_str(), "no_inline")).collect();
        b.fields().add_qualifiers(&words);
    }
    if !round.strategy.is_empty() {
        let words: Vec<(&str, &str)> = round.strategy.iter().map(|k| (k.as_str(), super::STRATEGY)).collect();
        b.fields().add_qualifiers(&words);
    }
    Ok(ids)
}

/// A rule a round makes (`Made`, not kept), written into `b`: its id there.
fn write_made(b: &mut Builder<'_>, input: &Version, m: &Made<'_>, first: bool) -> Result<RuleId, String> {
    let source = if first { Some(m.src.id()) } else { m.src.source() };
    let mut rb = b.rule();
    if let Some(id) = source {
        rb = rb.source(id);
    }
    rb = match &m.head {
        None => rb.head_from(input, m.src, m.src.head()),
        Some((rel, args)) => {
            let args: Vec<T<'_>> = args.iter().map(|n| t_from(input, m.src, n)).collect();
            rb.head(rel.as_str(), &args)
        }
    };
    for it in &m.body {
        rb = match it {
            BodyItem::Orig(l) => rb.lit(input, m.src, *l),
            BodyItem::New(rel, args) => {
                let args: Vec<T<'_>> = args.iter().map(|n| t_from(input, m.src, n)).collect();
                rb.atom(rel.as_str(), &args)
            }
            BodyItem::Not(rel, args) => {
                let args: Vec<T<'_>> = args.iter().map(|n| t_from(input, m.src, n)).collect();
                rb.not(rel.as_str(), &args)
            }
            BodyItem::Count { var, rel, width } => {
                let wild = vec![T::Wild; *width];
                rb.agg(T::Var(var.as_str()), &crate::code_rule_dsl::logic::front::ast::AggOp::Count, None, rel.as_str(), &wild)
            }
            BodyItem::Cmp(l, op, r) => rb.cmp(t_from(input, m.src, l), *op, t_from(input, m.src, r)),
        };
    }
    rb.finish()
}

/// A variable of `rule` by its name (the passes read variables by name, so their sets and searches run in a fixed
/// order).
pub(super) fn name(v: &Version, rule: RuleRef<'_>, s: crate::code_rule_dsl::logic::program_image::Slot) -> String {
    v.text(rule.var(s)).to_owned()
}

pub(super) fn lit_vars(v: &Version, rule: RuleRef<'_>, l: LitRef<'_>) -> BTreeSet<String> {
    body::lit_vars(l).iter().map(|s| name(v, rule, s)).collect()
}

pub(super) fn term_vars(v: &Version, rule: RuleRef<'_>, t: TermRef<'_>) -> BTreeSet<String> {
    let mut out = body::VarSet::new();
    body::term_vars(t, &mut out);
    out.iter().map(|s| name(v, rule, s)).collect()
}
