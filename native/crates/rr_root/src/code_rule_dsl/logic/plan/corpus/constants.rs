//! The run's constants, folded first (decision 0094 §6, phase 0's stored answers).
//!
//! Some relations are made from no document at all: from the program's facts, the run's settings (`env`), and what
//! the file system says (`dir_entry`, `file_line`):
//!
//! ```text
//! py_version_text(v) :- env("python.version", v).
//! py_version_text(v) :- !env("python.version", _), env("python.venv", e), file_line(cat(e, "/pyvenv.cfg"), _, l), …
//! py_version(a, b)   :- py_version_text(v), …
//! py_t(c)            :- py_vtest(c, ">=", a, b), py_version(x, y), …      // per document, but for py_version
//! ```
//!
//! Such a relation has one value for the whole run. Left in the program, a rule that reads it reads a relation the
//! file-local part cannot make (a file read is a request, answered in the cross-file part), so the rule, and every
//! rule after it, runs in the cross-file part over every document's base rows: `struct.rerail`'s definitions were all
//! cross-file for `py_version` alone, and a warm run measured 2.3 M base rows to plan them.
//!
//! So these relations are derived first, by a run of the same engine over no documents with the requests answered
//! (phases, not a new evaluator), and given to the program as facts. Their rules go. A rule that read them now reads
//! facts, so the split places it by what else it reads. The per-file memo keys a file-local part by its facts, so a
//! changed constant (another Python version) misses the memo, as it must. What the constants' run read is part of
//! the run's consulted record (`Report::consulted`).
//!
//! The constants' rows are kept as a frame (`frame`, t33 K4), under the programs, the relations, the run's options (but
//! which documents it runs over: the constants read none), the root and the engine, with what their run consulted
//! and the plans it used; the outer run's manifest names it. A later run whose leaves are as they were
//! (`leaves::still`) takes them as they are: an edit to a workspace file derives no constant again. In a revision,
//! the constants are kept by what their run read there (`revision_record`), among the observer's planned records.

use rerail_blocks::vector::Vector;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::Result;
use super::{Report, Typing};
use crate::code_rule_dsl::logic::front::Value;
use crate::code_rule_dsl::logic::program_image::Version;
use crate::code_rule_dsl::typing::file_local::{option_input, run_stated};

/// The option that marks a run as the constants' own (it folds nothing).
pub const OWN: &str = "constants_run";

/// The relations made from no document that a rule outside them reads, or that the program outputs: from facts,
/// settings and file-system reads, through other such relations and negations of them. Those the split already
/// treats as constants (`constant_relations`: no request among them) are left to it.
pub(super) fn foldable_of(v: &std::sync::Arc<Version>) -> Result<BTreeSet<String>> {
    let shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<super::shape::Shape>(v).unwrap_or_else(|_| std::sync::Arc::new(super::shape::Shape::of(v)));
    foldable_by(v, &|fold, read| shape.reads_of.iter().filter(|(h, _)| !fold.contains(h.as_str())).flat_map(|(_, reads)| reads).for_each(|r| read(r)))
}

/// `foldable_of`, the relations the rules outside the fold read asked of `v`'s read graph (`cones::Graph`, its reads
/// by head: an atom's or an aggregate's, as `Shape::reads_of`): a stage cut's layer holds the graph, and a `Shape`
/// decoded every rule of each layer's program again.
pub(super) fn foldable_in(v: &std::sync::Arc<Version>, graph: &crate::code_rule_dsl::logic::program_image::cones::Graph) -> Result<BTreeSet<String>> {
    foldable_by(v, &|fold, read| graph.with_rules().filter(|&h| !fold.contains(v.rel_name(h))).flat_map(|h| graph.rule_reads_of(h)).for_each(|&x| read(v.rel_name(x))))
}

/// `foldable_of`, `outside` naming to `read` each relation the rules of the relations outside `fold` read.
fn foldable_by(v: &std::sync::Arc<Version>, outside: &dyn Fn(&BTreeSet<String>, &mut dyn FnMut(&str))) -> Result<BTreeSet<String>> {
    use crate::code_rule_dsl::logic::program_image::{Lit, RuleRef};
    let input_names = v.input_names();
    let inputs: std::collections::HashSet<&str> = input_names.iter().map(String::as_str).collect();
    let (natives, lattice) = (v.native_map().map_err(super::super::Error::Plan)?, v.lattice_decls().map_err(super::super::Error::Plan)?);
    let outputs = v.output_names();
    let world = |rel: &str| crate::code_rule_dsl::logic::rr::FILE_SYSTEM.iter().any(|(r, _)| *r == rel);
    // A language's answer is a constant where its request is (as `foldable`'s, 0327 mode (b)); not in the split's
    // constants (`constant_relations` reads no requests). Not the engine's other answers (Git's, the references'):
    // their requests can be derived from documents and other answers.
    // Found once a name: each was a search of the world's relations and an answerer's lookup, per atom read.
    let requests: std::collections::HashMap<&str, &str> = crate::code_rule_dsl::logic::rr::WORLD.iter().rev().filter(|(r, q)| !world(r) && crate::code_rule_dsl::language::answerer(q).is_some()).map(|&(r, q)| (r, q)).collect();
    let request_of = |rel: &str| requests.get(rel).copied();
    let mut heads: std::collections::HashMap<&str, Vec<RuleRef<'_>>> = std::collections::HashMap::new();
    for r in v.rules() {
        heads.entry(v.rel_name(r.head().rel())).or_default().push(r);
    }
    let candidates: std::collections::HashSet<&str> = heads.keys().copied().filter(|r| !natives.contains_key(*r) && !lattice.contains_key(*r) && !inputs.contains(r)).collect();
    // The greatest fixpoint of the candidates whose every rule reads only those left, relations `given` holds, and
    // comparisons: by a worklist, each candidate checked once and again only when a relation it reads (or the
    // request of one) leaves (each round of every candidate's rules was 5 ms of a warm run).
    // Each candidate's rules as the relations their bodies read, decoded once for both fixpoints: `None` a literal
    // that is neither an atom, an aggregate nor a comparison.
    let bodies: rustc_hash::FxHashMap<&str, Vec<Vec<Option<&str>>>> = candidates
        .iter()
        .map(|&head| {
            let rules = heads[head]
                .iter()
                .map(|r| {
                    r.body()
                        .filter_map(|l| match l.view() {
                            Lit::Atom(a) => Some(Some(v.rel_name(a.rel()))),
                            Lit::Agg { atom, .. } => Some(Some(v.rel_name(atom.rel()))),
                            Lit::Cmp { .. } => None,
                            _ => Some(None),
                        })
                        .collect()
                })
                .collect();
            (head, rules)
        })
        .collect();
    let fixpoint = |given: &dyn Fn(&str) -> bool, requests: bool| -> BTreeSet<String> {
        let mut fold = candidates.clone();
        // The candidates reading each relation, and those reading a relation whose request it is.
        let mut readers: rustc_hash::FxHashMap<&str, Vec<&str>> = rustc_hash::FxHashMap::default();
        for (&head, rules) in &bodies {
            for read in rules.iter().flatten().flatten().copied() {
                readers.entry(read).or_default().push(head);
                if requests && let Some(q) = request_of(read) {
                    readers.entry(q).or_default().push(head);
                }
            }
        }
        // `given` asked once a relation read (or request), not at each check of each rule.
        let given: rustc_hash::FxHashSet<&str> = readers.keys().copied().filter(|r| given(r)).collect();
        let reads = |fold: &std::collections::HashSet<&str>, rel: &str| fold.contains(rel) || given.contains(rel) || (requests && request_of(rel).is_some_and(|q| fold.contains(q) || given.contains(q)));
        let holds = |fold: &std::collections::HashSet<&str>, rel: &str| bodies[rel].iter().all(|body| body.iter().all(|read| read.is_some_and(|r| reads(fold, r))));
        let mut queue: Vec<&str> = candidates.iter().copied().collect();
        while let Some(rel) = queue.pop() {
            if fold.contains(rel) && !holds(&fold, rel) {
                fold.remove(rel);
                queue.extend(readers.get(rel).into_iter().flatten().copied().filter(|r| fold.contains(r)));
            }
        }
        fold.into_iter().map(str::to_owned).collect()
    };
    // A relation the run states whole (`run_stated`: its settings, its options once stated) is given, none or some:
    // `py_version_text` of a run with no `env` row is the default's (decision 0665).
    let fact = |rel: &str| !heads.contains_key(rel) && (v.find(rel).is_some_and(|a| v.facts(a).is_some()) || run_stated(rel)) && !inputs.contains(rel);
    // Every relation made from no document is the run's (the run placement): derived once, here, and given to both
    // parts as facts. Left to the split, one was derived again in every chunk and in the cross part, and under decision
    // 0729 rule 2 an output of them was a per-file relation, which a run of no chunks made empty
    // (`relations_named_like_sql_keywords_run`). One reading an earlier phase's export is not here: its rows are known
    // once that phase has run.
    // The run's settings (`env`) are given whole, rows or none (decision 0665 §5): a run with no settings adds no
    // `env` row (`added::Added`), and `py_version` read through it is still one value for the run, its default.
    let fold = fixpoint(&|rel| !heads.contains_key(rel) && (option_input(rel) || rel == "env" || world(rel) || fact(rel)), true);
    // Those read by a rule outside the fold, or output.
    let mut kept: BTreeSet<String> = BTreeSet::new();
    let mut keep = |r: &str| {
        if fold.contains(r) && !kept.contains(r) {
            kept.insert(r.to_owned());
        }
    };
    outputs.iter().for_each(|o| keep(o));
    outside(&fold, &mut keep);
    Ok(kept)
}

/// The option names the program's reads of `rel` (`option` or `option_item`) can match (decision 0665), or `None`
/// where a read can match any. A name position is `rel`'s first column, and a head column a name at a position is
/// carried into: `method_dec_named(e, o) :- …, option_item(o, _, q), …` makes `method_dec_named`'s second column one,
/// and its readers name the options (`method_dec_named(e, "pep8-naming.classmethod-decorators")`). At a position, a
/// string is a name, and so is each value of the facts that bind a variable there (`gi_option(o), option_item(o, …)`).
/// Any other term (a wildcard, a computed name, a variable an output's column or a derived relation binds) matches any
/// name; and so does a rule that derives `rel`: the rule, shown, is the error.
fn option_names(v: &Version, rel: &str) -> std::result::Result<BTreeSet<String>, String> {
    use crate::code_rule_dsl::logic::program_image::{AtomRef, Cell, Lit, TermRef};
    let derived: BTreeSet<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).collect();
    if let Some(r) = v.rules().find(|r| v.rel_name(r.head().rel()) == rel) {
        return Err(format!("derived: {}", v.show_rule(r)));
    }
    let outputs = v.output_names();
    // The strings in column `c` of `r`'s facts, or `None` if one is not a string.
    let fact_column = |r: &str, c: usize| -> Option<Vec<String>> {
        let facts = v.facts(v.find(r)?)?;
        facts.rows().map(|mut row| match row.nth(c) { Some(Cell::Str(s)) => Some(v.text(s).to_owned()), _ => None }).collect()
    };
    let mut positions: BTreeSet<(String, usize)> = BTreeSet::from([(rel.to_owned(), 0)]);
    let mut names = BTreeSet::new();
    loop {
        let before = positions.len();
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            let head_args: Vec<TermRef<'_>> = r.head().args().collect();
            let atoms: Vec<AtomRef<'_>> = r
                .body()
                .filter_map(|l| match l.view() {
                    Lit::Atom(a) => Some(a),
                    Lit::Agg { atom, .. } => Some(atom),
                    _ => None,
                })
                .collect();
            for a in &atoms {
                let at = v.rel_name(a.rel());
                for (c, t) in a.args().enumerate() {
                    if !positions.contains(&(at.to_owned(), c)) {
                        continue;
                    }
                    match t {
                        TermRef::Str(s) => {
                            names.insert(v.text(s).to_owned());
                        }
                        TermRef::Var(x) => {
                            let from_facts = atoms.iter().filter(|b| !b.neg() && !derived.contains(v.rel_name(b.rel()))).find_map(|b| {
                                let br = v.rel_name(b.rel());
                                b.args().enumerate().find(|(k, u)| u.var() == Some(x) && !positions.contains(&(br.to_owned(), *k))).and_then(|(k, _)| fact_column(br, k))
                            });
                            if let Some(found) = from_facts {
                                names.extend(found);
                                continue;
                            }
                            let any = || format!("{at} column {c}: {}", v.show_rule(r));
                            let h = head_args.iter().position(|u| u.var() == Some(x)).ok_or_else(any)?;
                            if outputs.iter().any(|o| o == head) {
                                return Err(any());
                            }
                            if v.find(head).and_then(|a| v.facts(a)).is_some() {
                                names.extend(fact_column(head, h).ok_or_else(any)?);
                            }
                            positions.insert((head.to_owned(), h));
                        }
                        _ => return Err(format!("{at} column {c}: {}", v.show_rule(r))),
                    }
                }
            }
        }
        if positions.len() == before {
            return Ok(names);
        }
    }
}

/// The run's options stated as facts (decision 0665): for each of `option` and `option_item` that the program reads
/// as an input and whose reads name the options they can match (`option_names`:
/// `option_item("pydocstyle.ignore-decorators", _, q)`), the rows of those options (`option`, `items`: the run's options with the program's declared defaults,
/// `facts::repository::options`), and it is an input no more. A test of it is then decided before the run
/// (`DecidedFactTests`): a rule that reads an option the run does not set goes, and with it what it alone made
/// cross-file. Only the options the program names are stated, so the program is the same for another batch of files
/// (`inputFiles`) or other options it does not read. A relation the program names an option of by a computed name
/// (`option(cat(c, "-require-match-for"), p)`), or derives, stays an input; the other is stated still. The relations
/// stated.
pub fn state_options(v: &mut std::sync::Arc<Version>, option: &[(String, String)], items: &[(String, i64, String)]) -> Result<Vec<&'static str>> {
    const OPTIONS: [&str; 2] = ["option", "option_item"];
    let inputs = v.input_names();
    // Per relation the program reads as an input: the names its reads can match, or `None`.
    let found: BTreeMap<&str, std::result::Result<BTreeSet<String>, String>> =
        OPTIONS.iter().filter(|r| inputs.iter().any(|i| i == *r)).map(|r| (*r, option_names(v, r))).collect();
    if !found.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("the run's options (decision 0665)", || {
            found.iter().map(|(rel, f)| match f {
                Ok(names) => format!("{rel}: stated, {} options named", names.len()),
                Err(why) => format!("{rel}: an input, a read matches any option ({why})"),
            }).collect::<Vec<_>>().join("; ")
        });
    }
    let named: BTreeMap<&str, Option<BTreeSet<String>>> = found.into_iter().map(|(r, f)| (r, f.ok())).collect();
    let stated: Vec<&'static str> = OPTIONS.into_iter().filter(|r| named.get(r).is_some_and(Option::is_some)).collect();
    if stated.is_empty() {
        return Ok(stated);
    }
    let names = |rel: &str| named[rel].clone().unwrap_or_default();
    let str = |s: &str| Value::Str(s.to_owned().into());
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    // Stated even with no row (`set_facts`, as an empty constant is): a relation of facts is no base relation to bind
    // (`simplify::BaseInputs`), and a test of it is decided (`DecidedFactTests`).
    let state = |b: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, rel: &str, rows: Vec<crate::code_rule_dsl::logic::front::List<Value>>| {
        use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as _;
        let mut all = b.fields().fact_rows(rel);
        all.extend(rows);
        b.fields().set_facts(rel, &all);
    };
    if stated.contains(&"option") {
        let names = names("option");
        let rows: Vec<crate::code_rule_dsl::logic::front::List<Value>> =
            option.iter().filter(|(n, _)| names.contains(n)).map(|(n, x)| vec![str(n), str(x)].into()).collect();
        state(&mut b, "option", rows);
    }
    if stated.contains(&"option_item") {
        let names = names("option_item");
        let rows: Vec<crate::code_rule_dsl::logic::front::List<Value>> =
            items.iter().filter(|(n, _, _)| names.contains(n)).map(|(n, i, x)| vec![str(n), Value::Int(*i), str(x)].into()).collect();
        state(&mut b, "option_item", rows);
    }
    b.fields().retain_inputs(|name| !stated.contains(&name));
    *v = b.finish().map(|(v, _)| v).map_err(super::super::Error::Plan)?;
    Ok(stated)
}

/// The program's `.references` setting stated on the run's whole program (decision 0483 R5), as its options are
/// (`state_options`): its facts (`lower::findings::reference_setting_rows`) replace the stated, empty relations of
/// `python/references-defs.rerail`. That file is a module of the run's library (decision 0639 §1), lowered once for
/// every program and with no setting of the program's, so the lowering's own statement of them reached no rule: the
/// rules' graph had no sibling-link or constructor-field edge, which W's Rust's had (2,400 on the data layer's
/// `all`, 69 dead-code findings of the rules' alone). Nothing without the setting, or where the program does not
/// declare them.
pub fn state_references(v: &mut std::sync::Arc<Version>) -> Result<()> {
    use crate::code_rule_dsl::logic::rr::lower::findings::{reference_setting_rows, REFERENCE_SETTING};
    let settings: Vec<String> = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::settings(&**v).into_iter().filter(|(k, _)| k == "references").map(|(_, t)| t).collect();
    if settings.is_empty() || !v.declares(REFERENCE_SETTING[0]) {
        return Ok(());
    }
    let rows = reference_setting_rows(&settings).map_err(|e| super::super::Error::Plan(e.to_string()))?;
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    for rel in REFERENCE_SETTING.into_iter().filter(|r| v.declares(r)) {
        let of: Vec<crate::code_rule_dsl::logic::front::List<Value>> = rows.iter().filter(|(r, _)| *r == rel).map(|(_, row)| row.clone().into()).collect();
        b.fields().set_facts(rel, &of);
    }
    *v = b.finish().map(|(v, _)| v).map_err(super::super::Error::Plan)?;
    Ok(())
}

/// The relations `wanted` read, transitively through rules, natives, world answer/request pairs and phase answers.
fn needed_by<'a>(v: &Version, wanted: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    use crate::code_rule_dsl::logic::program_image::{About, RelId, analyses};
    let about = About::of(v);
    let reached = |roots: &BTreeSet<String>| -> BTreeSet<String> {
        let need = analyses::needed(v, &about, roots.iter().filter_map(|r| v.rel(r)));
        (0..v.rel_end()).filter(|&i| need[i as usize]).map(|i| v.rel_name(RelId(i)).to_owned()).collect()
    };
    let mut roots: BTreeSet<String> = wanted.into_iter().cloned().collect();
    loop {
        let cur = reached(&roots);
        let prev = roots.len();
        roots.extend(
            crate::code_rule_dsl::logic::rr::WORLD
                .iter()
                .filter(|(answer, _)| cur.contains(*answer))
                .map(|(_, request)| request.to_string()),
        );
        for &(q, a) in &about.answers {
            if cur.contains(v.rel_name(a)) {
                roots.insert(v.rel_name(q).to_owned());
            }
        }
        if roots.len() == prev {
            return cur;
        }
    }
}

/// The constants' run's program: its outputs are a copy of each wanted relation, made by a rule of its own. The copy
/// reads the relation as any rule outside the requests' cone does, so the cone hands it on wherever it is made.
pub fn as_outputs_of(v: &std::sync::Arc<Version>, wanted: &[String]) -> Result<std::sync::Arc<Version>> {
    use crate::code_rule_dsl::logic::program_image::{Builder, build::T};
    let mut b = Builder::on(v);
    let mut outputs = Vec::new();
    for rel in wanted {
        let Some(cols) = v.columns_of(rel) else { continue };
        let names: Vec<String> = (0..cols.len()).map(|i| format!("c{i}")).collect();
        let args: Vec<T<'_>> = names.iter().map(|n| T::Var(n.as_str())).collect();
        let pairs: Vec<(&str, &str)> = cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        b.fields().declare(&copy(rel), &pairs);
        b.fields().add_qualifiers(&[(copy(rel).as_str(), crate::code_rule_dsl::typing::file_local::CROSS_FILE)]);
        b.rule().head(copy(rel).as_str(), &args).atom(rel.as_str(), &args).finish().map_err(super::super::Error::Plan)?;
        outputs.push(copy(rel));
    }
    b.fields().set_outputs(&outputs);
    // An included core library declares Git inputs for the whole policy. Only inputs used by this derivation
    // (including its world requests) can make its result depend on the revision.
    let needed = needed_by(v, wanted);
    for rule in v.rules() {
        if !needed.contains(v.rel_name(rule.head().rel())) {
            b.remove(rule.id());
        }
    }
    b.fields().retain_inputs(|name| !super::git::INPUTS.contains(&name) || needed.contains(name));
    b.finish().map(|(v, _)| v).map_err(super::super::Error::Plan)
}

/// The relation the constants' run writes `rel` as.
fn copy(rel: &str) -> String {
    format!("rr_const_{rel}")
}

/// Derives the version's foldable relations (`foldable_of`) by a run over no documents, and puts their rows in as facts,
/// their rules (and those of the relations only they read) dropped. The run's consulted reads, for the record.
#[allow(clippy::too_many_arguments)]
pub fn fold(
    v: &mut std::sync::Arc<Version>,
    programs: &[&str],
    read: Option<&std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>>,
    added: &super::added::Added,
    root: &Path,
    modes: &str,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
) -> Result<(Vec<(String, String, String)>, Vector<[u8; 32]>, Option<[u8; 32]>, usize)> {
    if options.get(OWN).is_some() {
        return Ok(Default::default());
    }
    let wanted = foldable_of(v)?;
    if wanted.is_empty() {
        return Ok(Default::default());
    }
    let _span = crate::code_rule_dsl::logic::profile::span(|| "fold the run's constants".into());
    let needed = needed_by(v, &wanted);
    let key = key(programs, added, root, options, &wanted, &needed);
    let revision = crate::git_workspace::snapshot::contains(root);
    // The frame the constants are kept as, outside a revision: the outer run's manifest names it.
    let frame = (!revision).then(|| frame_key(&key));
    let was_kept = match &frame {
        Some(frame) => kept(frame, root, v),
        None => kept_revision(&key, root, v),
    };
    let reused = was_kept.is_some();
    // The plans the constants' run used, for the outer run's record (`Report::plans`): kept with the constants, so a
    // run that reuses them names the plans the run that derived them did, and records the same manifest (0252).
    // The components the fold's own run solved natively (none where its rows were kept): the run's, as its program's.
    let mut native = 0;
    let ((image, consulted), plans) = match was_kept {
        Some(kept) => kept,
        None => {
            let (mut derived, mut plans, solved) = derive(programs, read, root, modes, binding, chunk_nodes, typing, options, &wanted)?;
            native = solved;
            match &frame {
                Some(frame) => keep(frame, &derived, &plans),
                None => {
                    let owner = keep_revision(&key, root, &mut derived, &plans);
                    plans.extend(owner);
                }
            }
            (derived, plans)
        }
    };
    // Each relation's rows from the image, typed as its columns are declared: nothing parsed.
    let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::of(&image).map_err(|e| super::super::Error::Plan(format!("the run's constants: {e}")))?;
    let mut folded: Vec<(String, Vec<crate::code_rule_dsl::logic::front::List<Value>>)> = Vec::new();
    for rel in &wanted {
        let types: Vec<String> = v.columns_of(rel).map(|d| d.into_iter().map(|(_, t)| t).collect()).unwrap_or_default();
        let mut rows = Vec::new();
        for row in outputs.rows(&copy(rel)) {
            if row.len() != types.len() {
                return Err(super::super::Error::Plan(format!("the run's constant {rel}: a row of {} values, not {}: {row:?}", row.len(), types.len())));
            }
            let values = row
                .values()
                .zip(&types)
                .map(|(v, t)| match (v.text(), v.int()) {
                    (Some(text), _) => Ok(Value::Str(text.to_owned().into())),
                    (None, Some(n)) if t == "number" || t == "int" => Ok(Value::Int(n)),
                    _ => Err(super::super::Error::Plan(format!("the run's constant {rel}: {v:?} in a column of type {t}"))),
                })
                .collect::<Result<Vec<_>>>()?;
            rows.push(values.into());
        }
        folded.push((rel.clone(), rows));
    }
    // The version: the rows as facts, the relations' rules dropped.
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    for (rel, rows) in &folded {
        b.fields().set_facts(rel, rows);
    }
    b.retain(|r| !wanted.contains(v.rel_name(r.head().rel())));
    *v = b.finish().map(|(v, _)| v).map_err(super::super::Error::Plan)?;
    crate::code_rule_dsl::logic::profile::decision("the run's constants (decision 0094 §6)", || {
        format!("{} relations made from no document, {} and given as facts: {}", wanted.len(), if reused { "kept from an earlier run (what they read is as it was)" } else { "derived first" }, wanted.iter().cloned().collect::<Vec<_>>().join(", "))
    });
    // Release any open relation blocks opened during constant folding (e.g. `rr_interface_req`'s kept block)
    // so they unmap before the outer run's phases and chunks allocate.
    crate::code_rule_dsl::facts::rows::release_open_blocks();
    Ok((consulted, plans, frame, native))
}

/// The constants' outputs (one base image of the wanted relations' copies) and what their run
/// consulted.
type Derived = (Vec<u8>, Vec<(String, String, String)>);

/// The constants' run: the same texts (or the same program read, `read`), its outputs the wanted relations, over no
/// documents. Each relation's rows as the run wrote them, and what it consulted.
#[allow(clippy::too_many_arguments)]
fn derive(
    programs: &[&str],
    read: Option<&std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>>,
    root: &Path,
    modes: &str,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
    wanted: &BTreeSet<String>,
) -> Result<(Derived, Vector<[u8; 32]>, usize)> {
    let mut own = if options.is_object() { options.clone() } else { serde_json::json!({}) };
    own[OWN] = serde_json::Value::Array(wanted.iter().map(|r| serde_json::Value::String(r.clone())).collect());
    own["inputFiles"] = serde_json::json!([]);
    let mut captured = Vec::new();
    // Not the phase's own run, where one is under way or prepared ahead (`phases::Ahead::apart`): run whole, its
    // program neither the phase's prepared ahead nor put in its place.
    let _apart = super::phases::Ahead::apart();
    let report: Report = super::run_handed(programs, read, None, root, None, Path::new(""), modes, binding,
        chunk_nodes, typing, &own, Some(&mut captured), Default::default())?;
    let copies: Vec<String> = wanted.iter().map(|rel| copy(rel)).collect();
    let stack = super::output::Image::stack(&captured).map_err(super::Error::Plan)?;
    let image = super::output::selected_base(&stack, copies.iter().map(String::as_str));
    Ok(((image, report.consulted), report.plans, report.native))
}

/// What the constants are keyed by, beside what their run consulted.
fn key(programs: &[&str], added: &super::added::Added, root: &Path, options: &serde_json::Value, wanted: &BTreeSet<String>, needed: &BTreeSet<String>) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    // v6: includes handed-down facts read by `wanted` and engine switches (like `reuse::key`), so a later stage's
    // constants that read an earlier stage's exports recompute when those handed-down facts change while constants
    // that do not read them keep their frame across unrelated upstream changes.
    h.update(b"rerail.constants/v6\0");
    for p in programs {
        h.update(p.as_bytes());
        h.update([0]);
    }
    added.hash(&mut h);
    for w in wanted {
        h.update(w.as_bytes());
        h.update([0]);
    }
    // Which documents the run is over is no part of them (they read none).
    let mut options = options.clone();
    if let Some(o) = options.as_object_mut() {
        o.remove("inputFiles");
        o.remove("phase_no_loads");
    }
    h.update(options.to_string().as_bytes());
    h.update([0]);
    if let Some(stable) = crate::git_workspace::snapshot::fact_root(root) {
        h.update(b"git-constants-v1\0");
        h.update(stable.as_os_str().as_encoded_bytes());
    } else {
        h.update(crate::git_workspace::snapshot::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().as_bytes());
    }
    h.update([0]);
    if let Some(d) = super::phases::handed_down_digest_of(needed) {
        h.update(d);
    }
    h.update([0]);
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    h.update([0]);
    h.update(super::reuse::switches());
    rerail_prof::code_rule_dsl::prof::lower_hex(&h.finalize()[..])
}

/// The frame the constants of `key` are kept as.
fn frame_key(key: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(format!("rerail.constants-frame\0{key}").as_bytes()).into()
}

/// The constants kept as the frame `frame`, when every leaf their run read is as it was, with the plans their run
/// used, for the outer run's manifest.
fn kept(frame: &[u8; 32], root: &Path, prog: &Version) -> Option<(Derived, Vector<[u8; 32]>)> {
    let kept = super::phases::reading_store().and_then(|store| super::frame::get(&store, frame))?;
    let mut leaves = super::leaves::Leaves::new(root, prog);
    if !kept.reads.iter().all(|c| leaves.still(c)) {
        return None;
    }
    if !super::reuse::own_frame_manifests(root, &kept.plans).ok()? {
        return None;
    }
    Some(((kept.image.into_owned(), kept.reads), kept.plans))
}

/// Keeps the constants' rows and their run's leaves and plans as the frame `frame`.
fn keep(frame: &[u8; 32], (image, reads): &Derived, plans: &[[u8; 32]]) {
    if let Some(store) = super::phases::reading_store() {
        super::frame::put(&store, frame, &super::frame::Frame { reads: reads.clone(), plans: plans.iter().copied().collect(), image: image.as_slice().into(), ..Default::default() });
    }
}

/// The family the constants of `key` in a revision are kept under, among the observer's planned records
/// (`content_store::observe`): read before the run, written behind it by the observer's writer (decision 0104).
fn record_key(key: &str) -> String {
    format!("constants:{key}")
}

type Observation = (String, String, String);

// The same program can read different paths, and each set of paths can have different values.
// Keep both in the record name. Returning to an earlier revision can then find its result again.
fn revision_record(base: &str, reads: &[Observation]) -> (String, [u8; 32]) {
    use sha2::{Digest, Sha256};
    let field = |hash: &mut Sha256, value: &str| {
        hash.update((value.len() as u64).to_le_bytes());
        hash.update(value.as_bytes());
    };
    let (mut shape, mut values) = (Sha256::new(), Sha256::new());
    for (kind, path, value) in reads {
        field(&mut shape, kind);
        field(&mut shape, path);
        // Repacking changes the observation of storage, while the blob remains the same.
        field(&mut values, if kind == "git_file_storage" { value.split(':').next().unwrap_or(value) } else { value });
    }
    let hash = |h: Sha256| crate::content_store::observe::hex(&h.finalize().into());
    let name = format!("{}:{}:{}", record_key(base), hash(shape), hash(values));
    let owner = Sha256::digest(name.as_bytes()).into();
    (name, owner)
}

fn kept_revision(base: &str, root: &Path, program: &Version) -> Option<(Derived, Vector<[u8; 32]>)> {
    let mut world = super::world::World::new(root, program);
    let samples = super::observe(|o| o.run_record_samples(&record_key(base)));
    'sample: for sample in samples {
        let Some(record) = super::reuse::decode_consulted(&sample) else { continue };
        let reads: Option<Vec<_>> = record.into_iter().filter(|(k, _, _)| k != "plan" && k != "constants-owner")
            .map(|(k, p, _)| world.observation(&k, &p).map(|now| (k, p, now))).collect();
        let Some(reads) = reads else { continue };
        let (name, owner) = revision_record(base, &reads);
        let Some((record, image)) = super::observe(|o| o.stored_run_record(&name)) else { continue };
        let Some(mut recorded) = super::reuse::decode_consulted(&record) else { continue };
        let digests: BTreeMap<_, _> = reads.iter().filter(|(k, _, _)| k == "file" || k == "digest")
            .map(|(_, path, digest)| (path, digest)).collect();
        let mut updated = false;
        let mut previous = recorded.iter_mut().filter(|(k, _, _)| k != "plan" && k != "constants-owner");
        for (kind, path, value) in &reads {
            let Some(old) = previous.next() else { continue 'sample };
            if &old.0 != kind || &old.1 != path { continue 'sample; }
            if &old.2 == value { continue; }
            if kind != "git_file_storage" || !digests.get(path).is_some_and(|digest| verified_file(root, path, value, digest)) { continue 'sample; }
            old.2.clone_from(value);
            updated = true;
        }
        if previous.next().is_some() { continue; }
        if updated {
            let encoded = super::reuse::encode_consulted(&recorded);
            super::observe(|o| o.store_run_record(&name, &encoded, &image));
        }
        let mut plans = recorded.iter().filter(|(k, _, _)| k == "plan")
            .map(|(_, _, s)| crate::content_store::observe::unhex(s)).collect::<Option<Vector<_>>>()?;
        plans.push(owner);
        return Some(((image, reads), plans));
    }
    None
}

fn verified_file(root: &Path, path: &str, stamp: &str, digest: &str) -> bool {
    use crate::git_workspace::snapshot;
    use sha2::{Digest, Sha256};
    let file = root.join(path);
    let Ok(bytes) = snapshot::read(&file) else { return false };
    let sha = crate::content_store::observe::hex(&Sha256::digest(bytes).into());
    sha == digest && snapshot::file_stamp(&file).as_deref() == Some(stamp)
}

fn keep_revision(base: &str, root: &Path, (image, reads): &mut Derived, plans: &[[u8; 32]]) -> Option<[u8; 32]> {
    use crate::git_workspace::snapshot;
    let verified: BTreeSet<_> = reads.iter().filter(|(k, _, s)| k == "git_file_storage" && !s.is_empty())
        .map(|(_, path, _)| path).collect();
    for (kind, path, digest) in reads.iter() {
        if kind == "git_file_storage" && digest.is_empty() { return None; }
        if kind == "refused" && digest == "file" { return None; }
        if (kind == "file" || kind == "digest") && !verified.contains(path) && snapshot::contains(&root.join(path)) { return None; }
    }
    reads.sort();
    reads.dedup();
    let (name, owner) = revision_record(base, reads);
    let mut record = reads.clone();
    record.extend(plans.iter().map(|p| ("plan".into(), String::new(), crate::content_store::observe::hex(p))));
    record.push(("constants-owner".into(), String::new(), crate::content_store::observe::hex(&owner)));
    let encoded = super::reuse::encode_consulted(&record);
    super::observe(|o| o.store_run_record(&name, &encoded, image));
    Some(owner)
}
