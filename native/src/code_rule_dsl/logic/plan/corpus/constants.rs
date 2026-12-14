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
//! The constants' rows are kept among phase 0's run records (`constants:<key>`), under the programs, the relations, the run's
//! options (but which documents it runs over: the constants read none), the root and the engine, with what their run
//! consulted. A later run whose consulted things are as they were (`World::still`) takes them as they are: an edit to
//! a workspace file derives no constant again.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::Result;
use super::{Report, Typing};
use crate::code_rule_dsl::logic::front::{Literal, Program, Value};
use crate::code_rule_dsl::typing::file_local::{constant_relations, option_input};

/// The option that marks a run as the constants' own (it folds nothing).
pub(super) const OWN: &str = "constants_run";

/// The relations made from no document that a rule outside them reads, or that the program outputs: from facts,
/// settings and file-system reads, through other such relations and negations of them. Those the split already
/// treats as constants (`constant_relations`: no request among them) are left to it.
pub(super) fn foldable(prog: &Program) -> BTreeSet<String> {
    // Each relation's rules, and the inputs, looked up (a scan of every rule per relation and round was 0.23 s of an
    // edit's start-up on the Python pack's main program).
    let mut heads: std::collections::HashMap<&str, Vec<&crate::code_rule_dsl::logic::front::Rule>> = std::collections::HashMap::new();
    for r in &prog.rules {
        heads.entry(r.head.rel.as_str()).or_default().push(r);
    }
    let inputs: std::collections::HashSet<&str> = prog.inputs.iter().map(String::as_str).collect();
    let world = |rel: &str| crate::code_rule_dsl::logic::rr::WORLD.iter().any(|(r, _)| *r == rel);
    // The run's settings (`env`) are given whole, rows or none (decision 0665 §5): a run with no settings adds no
    // `env` row (`added::Added`), and `py_version` read through it is still one value for the run, its default.
    let given = |rel: &str| !heads.contains_key(rel) && (option_input(rel) || rel == "env" || world(rel) || (prog.facts.contains_key(rel) && !inputs.contains(rel)));
    let mut fold: std::collections::HashSet<&str> =
        heads.keys().copied().filter(|r| !prog.natives.contains_key(*r) && !prog.lattice.contains_key(*r) && !inputs.contains(r)).collect();
    loop {
        let out: Vec<&str> = fold
            .iter()
            .copied()
            .filter(|rel| {
                !heads[rel].iter().all(|r| {
                    r.body.iter().all(|l| match l {
                        Literal::Atom(a) | Literal::Agg { atom: a, .. } => fold.contains(a.rel.as_str()) || given(&a.rel),
                        Literal::Cmp { .. } => true,
                        _ => false,
                    })
                })
            })
            .collect();
        if out.is_empty() {
            break;
        }
        for rel in out {
            fold.remove(rel);
        }
    }
    let mut fold: BTreeSet<String> = fold.into_iter().map(str::to_owned).collect();
    // Only those that read the world (else the split derives them in both parts already).
    let constant = constant_relations(prog);
    fold.retain(|r| !constant.contains(r));
    // Of them, those something else reads, or the program outputs.
    let read_outside: BTreeSet<&str> = prog
        .rules
        .iter()
        .filter(|r| !fold.contains(r.head.rel.as_str()))
        .flat_map(|r| r.body.iter().filter_map(Literal::atom).map(|a| a.rel.as_str()))
        .chain(prog.outputs.iter().map(String::as_str))
        .collect();
    fold.into_iter().filter(|r| read_outside.contains(r.as_str())).collect()
}

/// The relation the constants' run writes `rel` as.
fn copy(rel: &str) -> String {
    format!("rr_const_{rel}")
}

/// The constants' run's program: its outputs are a copy of each wanted relation, made by a rule of its own. The copy
/// reads the relation as any rule outside the requests' cone does, so the cone hands it on wherever it is made.
pub(super) fn as_outputs(prog: &mut Program, wanted: &[String]) {
    use crate::code_rule_dsl::logic::front::{Atom, Rule, Term};
    prog.outputs.clear();
    for rel in wanted {
        let Some(cols) = prog.decls.get(rel.as_str()).cloned() else { continue };
        let args: Vec<Term> = (0..cols.len()).map(|i| Term::Var(format!("c{i}").into())).collect();
        let atom = |r: String| Atom { rel: r.into(), args: args.clone().into(), neg: false, gated: false };
        prog.decls.insert(copy(rel).into(), cols);
        prog.rules.push(Rule { head: atom(copy(rel)), body: [Literal::Atom(atom(rel.clone()))].into() });
        prog.outputs.push(copy(rel));
    }
}

/// Derives `prog`'s foldable relations (`foldable`) by a run over no documents, and puts their rows in as facts,
/// their rules (and those of the relations only they read) dropped. Reuses `cached_foldable` when provided so
/// repeat runs of the same combined program skip the fixed-point scan and avoid cloning `prog` when empty.
#[allow(clippy::too_many_arguments)]
pub(super) fn fold_shared(
    prog: &mut std::sync::Arc<Program>,
    cached_foldable: Option<&std::sync::OnceLock<BTreeSet<String>>>,
    programs: &[&str],
    read: Option<&Program>,
    added: &super::added::Added,
    root: &Path,
    scratch: &Path,
    modes: &str,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
) -> Result<(Vec<(String, String, String)>, Vec<[u8; 32]>)> {
    if options.get(OWN).is_some() {
        return Ok(Default::default());
    }
    let computed: BTreeSet<String>;
    let wanted: &BTreeSet<String> = match cached_foldable {
        Some(slot) => slot.get_or_init(|| {
            #[cfg(any(test, feature = "test-hooks"))]
            super::session::note_hot_path(|w| { w.foldable_builds.fetch_add(1, std::sync::atomic::Ordering::Relaxed); });
            foldable(prog)
        }),
        None => {
            #[cfg(any(test, feature = "test-hooks"))]
            super::session::note_hot_path(|w| { w.foldable_builds.fetch_add(1, std::sync::atomic::Ordering::Relaxed); });
            computed = foldable(prog);
            &computed
        }
    };
    if wanted.is_empty() {
        return Ok(Default::default());
    }
    fold_wanted(std::sync::Arc::make_mut(prog), wanted, programs, read, added, root, scratch, modes, binding, chunk_nodes, typing, options)
}

#[allow(clippy::too_many_arguments)]
fn fold_wanted(
    prog: &mut Program,
    wanted: &BTreeSet<String>,
    programs: &[&str],
    read: Option<&Program>,
    added: &super::added::Added,
    root: &Path,
    scratch: &Path,
    modes: &str,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
) -> Result<(Vec<(String, String, String)>, Vec<[u8; 32]>)> {
    let _span = crate::code_rule_dsl::logic::profile::span(|| "fold the run's constants".into());
    let key = key(programs, added, root, options, wanted);
    let was_kept = kept(&key, root, prog)?;
    let reused = was_kept.is_some();
    // The plans the constants' run used, for the outer run's record (`Report::plans`): kept with the constants, so a
    // run that reuses them names the plans the run that derived them did, and records the same manifest (0252).
    let ((image, consulted), plans) = match was_kept {
        Some(kept) => kept,
        None => {
            let (derived, plans) = derive(programs, read, root, scratch, modes, binding, chunk_nodes, typing, options, wanted)?;
            keep(&key, &derived.0, &derived.1, &plans)?;
            (derived, plans)
        }
    };
    // Each relation's rows from the image, typed as its columns are declared: nothing parsed.
    let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::of(&image).map_err(|e| super::super::Error::Plan(format!("the run's constants: {e}")))?;
    for rel in wanted {
        let types: Vec<String> = prog.decls.get(rel.as_str()).map(|d| d.iter().map(|(_, t)| t.clone()).map(String::from).collect()).unwrap_or_default();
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
        prog.facts.insert(rel.clone(), rows);
    }
    prog.rules.retain(|r| !wanted.contains(r.head.rel.as_str()));
    crate::code_rule_dsl::logic::profile::decision("the run's constants (decision 0094 §6)", || {
        format!("{} relations made from no document, {} and given as facts: {}", wanted.len(), if reused { "kept from an earlier run (what they read is as it was)" } else { "derived first" }, wanted.iter().cloned().collect::<Vec<_>>().join(", "))
    });
    Ok((consulted, plans))
}

/// The constants' outputs (one base image of the wanted relations' copies, `output::base_of`) and what their run
/// consulted.
type Derived = (Vec<u8>, Vec<(String, String, String)>);

/// The constants' run: the same texts (or the same program read, `read`), its outputs the wanted relations, over no
/// documents. Each relation's rows as the run wrote them, and what it consulted.
#[allow(clippy::too_many_arguments)]
fn derive(
    programs: &[&str],
    read: Option<&Program>,
    root: &Path,
    scratch: &Path,
    modes: &str,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
    wanted: &BTreeSet<String>,
) -> Result<(Derived, Vec<[u8; 32]>)> {
    let mut own = if options.is_object() { options.clone() } else { serde_json::json!({}) };
    own[OWN] = serde_json::Value::Array(wanted.iter().map(|r| serde_json::Value::String(r.clone())).collect());
    own["inputFiles"] = serde_json::json!([]);
    let out = scratch.join("constants");
    let report: Report = super::run_handed(programs, read, None, root, None, &out, modes, binding, chunk_nodes, typing, &own)?;
    let copies: Vec<String> = wanted.iter().map(|rel| copy(rel)).collect();
    let image = crate::code_rule_dsl::logic::plan::output::base_of(&out, copies.iter().map(String::as_str)).map_err(|e| super::super::Error::Plan(format!("the run's constants: {e}")))?;
    let _ = std::fs::remove_dir_all(&out);
    Ok(((image, report.consulted), report.plans))
}

/// What the constants are keyed by, beside what their run consulted.
fn key(programs: &[&str], added: &super::added::Added, root: &Path, options: &serde_json::Value, wanted: &BTreeSet<String>) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    // v5: the rows the run adds (its settings, decision 0249) are keyed as rows, the texts as the files'; the record
    // names its run's plans (decision 0252).
    h.update(b"rerail.constants/v5\0");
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
    h.update(dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().as_bytes());
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The record the constants of `key` are kept under, among phase 0's run records (`content_store::observe`): read
/// with the observer's other records before the run, written behind it by the observer's writer (decision 0104).
fn record_key(key: &str) -> String {
    format!("constants:{key}")
}

/// The constants kept under `key`, when what their run consulted is as it was, with the plans their run used: the
/// record's `plan` lines, for collection (`observe::collect` drops the record once none is live) and for the outer
/// run's manifest.
fn kept(key: &str, root: &Path, prog: &Program) -> Result<Option<(Derived, Vec<[u8; 32]>)>> {
    let Some((consulted, rows)) = super::observe(|o| o.run_record(&record_key(key))) else { return Ok(None) };
    let Some(consulted) = super::reuse::decode_consulted(&consulted) else { return Ok(None) };
    let (plans, consulted): (Vec<_>, Vec<_>) = consulted.into_iter().partition(|c| c.0 == "plan");
    let plans: Vec<[u8; 32]> = plans.iter().filter_map(|c| crate::content_store::observe::unhex(&c.2)).collect();
    if !super::world::World::new(root, prog).still(&consulted) {
        return Ok(None);
    }
    Ok(Some(((rows, consulted), plans)))
}

fn keep(key: &str, image: &[u8], consulted: &[(String, String, String)], plans: &[[u8; 32]]) -> Result<()> {
    let mut record = consulted.to_vec();
    record.extend(plans.iter().map(|p| ("plan".to_owned(), String::new(), crate::content_store::observe::hex(p))));
    let consulted = super::reuse::encode_consulted(&record);
    super::observe(|o| o.put_run_record(&record_key(key), &consulted, image));
    Ok(())
}
