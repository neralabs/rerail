//! The file-local split, read from the program's version (decision 0281's path, step 5), as an analysis of it
//! (`FileLocal`), maintained across an edit (`Analysis::maintain`).
//!
//! A split of a program a few rules apart computes only what the difference reaches. The numbers are the image's
//! own: a relation is its `RelId`, a variable its `Slot`, and the last split is the analysis of the edit's input,
//! carried to its output by the manager, which hands `maintain` the edit.

use rerail_blocks::vector::Vector;
use super::{CHUNK_VALUES, document_column, option_input, path_key_column};
use crate::code_rule_dsl::logic::plan::fields::{Fields, FieldsData};
use crate::code_rule_dsl::logic::program_image::manager::{Analysis, Cx, Delta, Reads};
use crate::code_rule_dsl::logic::program_image::{ArchivedNativeSpec, CmpOp, Lit as L, NativeSpec, RelId, RuleRef, Slot, TermRef, Version};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};


/// The relations a program derives within one document (list step 29's split, R0): a relation is file-local when
/// each of its rules joins only one document's rows. A rule is when every relation it reads (positive, negated or
/// aggregated) is a base relation, a constant one, or file-local, each with a location (a node, or a document) of the
/// rule's one component: locations are joined within an atom of a base or file-local relation (`node(d, n, …)`,
/// `child(p, c, _)`, `nearest_<set>(n, a)`), and nothing else joins them. A symbol shared by two atoms (`text($a,
/// $x), text($b, $x)`) does not: those may be two files. The relations are the greatest set closed under this, so a
/// recursion within a document is file-local. Evaluated per chunk of documents, a file-local relation's rows are the
/// union of the chunks'.
///
/// Each part is a greatest fixpoint over the derived relations, read from the version: the file-local relations
/// (`local`); the constant relations (`constants`: derived from the program's constants alone, as `la_side_queue(x)
/// :- la_set("…", x)`, every rule reading only facts, the run's options, other such relations and comparisons; a rule
/// reading one joins no document by it, and both parts derive them); each derived relation's location columns
/// (`locations`: those every rule fills from a location, a node or a document of `node`, `doc`, …); the string
/// filters (decision 0037); the same-document columns of each base input and file-local relation (`same_doc`: its
/// location columns, whose values in one row are all of one document; a row's document is read off any of them,
/// decision 0052); and whether the program reads no document (`reads_no_document`).
///
/// `causes` says why each derived relation is cross-file, by the first rule the split found not to join one
/// document: a root cause ("joins 2 documents: {n} {m}", "reads field with no location", "made natively") or "reads
/// cross-file r". Read through the second kind to the first to see what makes a check run over the whole corpus.
/// With the digests it was made under, which `maintain` compares.
#[derive(Clone, Debug, Default)]
pub struct FileLocal {
    pub local: BTreeSet<String>,
    pub constants: BTreeSet<String>,
    pub locations: BTreeMap<String, Vector<usize>>,
    pub filters: BTreeSet<String>,
    pub causes: BTreeMap<String, String>,
    pub same_doc: BTreeMap<String, Vector<usize>>,
    /// Each derived relation's nullable location columns (decision 0649): not its `locations`, but filled in every
    /// rule by a location or by `unset` (-1, no node). A rule joins through one only where the same rule places its
    /// variable by a location column too, which -1 never is; a row's document is never read off one.
    pub nullable: BTreeMap<String, Vector<usize>>,
    /// Each derived relation one document's in every row, file-local or not, with its location columns (two or more):
    /// its rules place them in one document through reads of such relations alone (`one_document`, a cross-file read
    /// taken where its own rows are each one document's). A demand that drops a read of one keeps its tie (0652).
    pub row_documents: BTreeMap<String, Vector<usize>>,
    /// The file-local relations whose rows read no document's (made of a staged relation's rows, the run's settings,
    /// constants), but the outputs other than a constant's: each chunk derives the same rows, and the cross part derives
    /// its own of each it reads (`views`). An output of constants alone the cross part derives and writes, once: written
    /// by the chunks, a run that loads no file wrote none of its rows.
    pub run_values: BTreeSet<String>,
    pub no_document: bool,
    /// The breaks of decision 0729's rules the split found (RR323: a per-file relation reading the run's relation of no
    /// document), by relation: the program is refused, nothing is moved. Never stored: a split with one is no analysis.
    pub breaks: BTreeMap<String, String>,
    /// Placing columns (locations plus path keys) for derived relations where they differ from `locations`,
    /// so `ById::of` preserves path-key columns when carrying a split across an edit (`FileLocal::maintain`).
    placing_extra: BTreeMap<String, Vector<usize>>,
    keys: Keys,
}

/// Two splits are the same where they place every relation alike; a cause's words are the first failure the split
/// found, which depends on the order it met them (a split maintained from an earlier one meets a relation read
/// already cross-file where a whole split meets the same rule failing on its location first), so only which
/// relations have one is compared.
impl PartialEq for FileLocal {
    fn eq(&self, o: &FileLocal) -> bool {
        self.local == o.local
            && self.constants == o.constants
            && self.locations == o.locations
            && self.filters == o.filters
            && self.causes.keys().eq(o.causes.keys())
            && self.same_doc == o.same_doc
            && self.nullable == o.nullable
            && self.row_documents == o.row_documents
            && self.run_values == o.run_values
            && self.no_document == o.no_document
            && self.placing_extra == o.placing_extra
            && self.keys == o.keys
    }
}

impl FileLocal {
    /// What the split says of `rel`, every field of it (a cause by whether it has one, as `eq` compares them): two
    /// splits that say the same of a relation place it alike (`maintain`'s cutoff).
    #[allow(clippy::type_complexity)]
    fn place_of<'a>(&'a self, rel: &str) -> ([bool; 5], [Option<&'a Vector<usize>>; 4], Option<&'a String>) {
        (
            [self.local.contains(rel), self.constants.contains(rel), self.filters.contains(rel), self.run_values.contains(rel), self.causes.contains_key(rel)],
            [self.locations.get(rel), self.same_doc.get(rel), self.nullable.get(rel), self.row_documents.get(rel)],
            self.breaks.get(rel),
        )
    }

    /// A derived relation's columns that place its row's document (decision 0665): its locations.
    pub fn placing(&self, rel: &str) -> Vector<usize> {
        self.locations.get(rel).cloned().unwrap_or_default()
    }

    /// The relations each part derives its own of (`run_values`): none for a program that reads no document, whose
    /// relations are all cross-file.
    pub fn views(&self) -> BTreeSet<String> {
        match self.no_document {
            true => Default::default(),
            false => self.run_values.clone(),
        }
    }

    /// What the parts are made of (`programs_of`): the file-local relations and those of constants; none of either for
    /// a program that reads no document, whose relations are all cross-file.
    pub fn found(&self) -> (BTreeSet<String>, BTreeSet<String>) {
        match self.no_document {
            true => Default::default(),
            false => (self.local.clone(), self.constants.clone()),
        }
    }
}

/// What staging makes of a program (decision 0709): the relations staged, the split of the program they leave (their
/// readers read them as placeless inputs), and the relations refused for a cycle, with the cause.
pub struct Staging {
    pub staged: BTreeSet<String>,
    pub refused: BTreeMap<String, String>,
    pub split: FileLocal,
    /// `split` by relation id, before the refusals' causes: the next layer's split is carried from it.
    pub carry: Carried,
}

impl FileLocal {
    /// `v`'s staging (decision 0709 §1, 0729 rule 4): the relations declared `staged`, made before the program, each
    /// file reading their rows as a placeless input. Nothing else is staged: which relations a stage takes is declared,
    /// never found. A declared one no stage can make (a request is derived from it, it holds a position, it reads one
    /// of its own readers: `stageable`, and a cycle below) is the union of every file's rows in the program, and its
    /// readers are the cross part's (`split`).
    ///
    /// `requests`: the program's requests and the relations their answers make (`corpus::world::answers`): asked and
    /// answered inside the program's fixpoint (a guest's `parsed`, a document a load brings), so none is read by a
    /// stage, nor what they read. `constants`: the relations the run folds before the program (`constants::fold`, decision
    /// 0094 §6), a stage's own run among them: an answer read only through one of those (the Python version, by
    /// `pyvenv.cfg`; the stubs' directories) is a fact by then, and what reads it may be staged (decision 0727).
    /// The version's location columns, by derived relation (`placing`): its split's (the analysis's), made by the
    /// split's fixpoints alone, for a pass that reads nothing else of it (`phases::existence_reads`, before each
    /// stage of the 50-file data layer: a whole split of 2,700 relations, which no other pass then read).
    pub fn locations_of(v: &std::sync::Arc<Version>) -> Result<BTreeMap<String, Vector<usize>>, String> {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<FieldsData>(v)?;
        let p = Program::of(v, Fields::over(v, &d));
        if p.given_split().is_some() {
            return Ok(crate::code_rule_dsl::logic::program_image::manager::analysis::<FileLocal>(v)?.locations.clone());
        }
        // The whole split's fixpoints, held by the version: its whole split, made next where nothing is read through an
        // existence relation (`stage`'s later layers), finds them made.
        let c = crate::code_rule_dsl::logic::program_image::manager::analysis::<SplitColumns>(v)?;
        Ok((0..p.rels.n as u32).filter(|&r| p.rels.is_derived(r)).map(|r| (p.name(r).to_owned(), c.real[r as usize].clone())).collect())
    }

    pub fn staging(v: &std::sync::Arc<Version>, requests: &BTreeSet<String>, constants: &BTreeSet<String>) -> Result<Staging, String> {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<FieldsData>(v)?;
        let f = Fields::over(v, &d);
        let p = Program::of(v, f);
        // The version's split, the analysis's: made here apart from it, every other reader of the version's split (the
        // run of the program the stages leave) made it again, 0.15 s a split of the 50-file data layer's programs
        // (2,600 to 3,200 relations), the main thread's alone. A part's program is split by its given split there, so
        // it is split whole here.
        let whole: std::sync::Arc<FileLocal> = match p.given_split() {
            None => crate::code_rule_dsl::logic::program_image::manager::analysis::<FileLocal>(v)?,
            Some(_) => std::sync::Arc::new(refuse(p.split(None, None))?),
        };
        let whole_ids = ById::of(&p, &whole);
        Self::staging_in(&p, &whole, &whole_ids, &BTreeSet::new(), requests, constants)
    }

    /// A later layer's staging (decision 0729 rule 4), over `v`, the first layer's program, and not over the program
    /// the earlier layers left: the earlier layers' staged and handed-on relations `earlier` derived by no rule, read as
    /// placeless inputs, as that program reads them as the stages' exports (`Program::without`); the relations a stage
    /// read alone, `alone`, with no rule either, read by none (`Program::without_dropping`). One program, its rules'
    /// forms and its domains for every layer (`Layered`): each layer's were made again of the program the last left,
    /// with its existence reads' fixpoints (the one-pass cut).
    pub fn staging_after(v: &std::sync::Arc<Version>, shared: &Layered, earlier: &BTreeSet<String>, alone: &BTreeSet<String>, before: &Carried, gone: &BTreeSet<String>, requests: &BTreeSet<String>, constants: &BTreeSet<String>) -> Result<Staging, String> {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<FieldsData>(v)?;
        let f = Fields::over(v, &d);
        let mut p = Program::without_dropping(v, f, earlier, alone);
        p.alone = Some(alone);
        p.shared = Some(shared);
        // The last layer's split carried to this layer's program (`in_waves`, the edit's carry, decision 0385): what
        // changed is what the last layer took, its exports now inputs and its relations alone gone. The first wave splits
        // again the readers' cone of those, every relation whose place they can move by what it reads, so the next
        // only finds what moved by a cause outside it: a relation declared `staged` and made by no stage is every
        // file's rows, so taking one changes the causes of relations that read what reads it (`RERAIL_SPLIT_CHECK`
        // found it, against one pass over the cone alone). Whole where the carry is refused (past half the relations).
        let mut cone: BTreeSet<u32> = BTreeSet::new();
        let mut todo: Vec<u32> = gone.iter().filter_map(|x| v.rel(x)).map(|r| r.0).filter(|&r| (r as usize) < p.rels.n).collect();
        while let Some(x) = todo.pop() {
            for &k in p.rels.reading(x) {
                let h = p.rels.head[k];
                if p.rels.is_derived(h) && cone.insert(h) {
                    todo.push(h);
                }
            }
        }
        let changed: Vec<&str> = gone.iter().map(String::as_str).chain(cone.iter().map(|&r| p.name(r))).collect();
        let (whole_ids, whole) = match (before.0.local.len() == p.rels.n).then(|| Self::in_waves_ids(&p, &before.0, &changed, "a stage layer")).flatten() {
            Some(carried) => {
                let whole = refuse(p.named(&carried))?;
                p.check_whole(&whole);
                (carried, whole)
            }
            None => {
                let _span = crate::code_rule_dsl::logic::profile::span(|| format!("split: all {} relations of a later layer", p.rels.derived_count));
                let ids = p.split_ids(None, None, None);
                let whole = refuse(p.named(&ids))?;
                (ids, whole)
            }
        };
        Self::staging_in(&p, &whole, &whole_ids, earlier, requests, constants)
    }

    /// `staging` over program `p`, of whole split `whole`, the relations `earlier` already staged (`staging_after`).
    fn staging_in(p: &Program<'_>, whole: &FileLocal, whole_ids: &ById, earlier: &BTreeSet<String>, requests: &BTreeSet<String>, constants: &BTreeSet<String>) -> Result<Staging, String> {
        let (v, f) = (p.v, p.f);
        let (mut taken, mut refused) = p.stageable(whole, requests, constants);
        let comp = p.components();
        // A relation whose component holds one not taken reads one of its readers: a cycle, refused, and so each
        // relation of the component that reads it, to the fixed point.
        //
        // A stage is one program, run before the program: a staged relation whose cone holds a per-file relation the
        // stage does not take, reading another the stage makes (`runs` reads `loads`, which reads `workspace_module`),
        // would have that file's rule read rows the stage holds only once every file's are made. It is refused, and is
        // the union of each file's rows (`split`).
        //
        // A relation the lowering made of a staged relation's rule (an aggregate's or a match's context, `rr_h_…`) is
        // that rule's: each relation's source, once (`lowering_source_in`, over the readers indexed once).
        let readers = |rel: &str| p.readers_of(rel);
        let source: Vec<Option<u32>> = (0..p.rels.n as u32).map(|x| super::lowering_source_in(p.v, p.name(x), &readers).and_then(|s| p.v.rel(&s)).map(|s| s.0)).collect();
        let local_cone = |r: u32, taken: &BTreeSet<u32>| -> Option<(u32, u32)> {
            let mut seen: BTreeSet<u32> = BTreeSet::new();
            let mut todo = vec![r];
            while let Some(x) = todo.pop() {
                if !seen.insert(x) {
                    continue;
                }
                // A relation the stage does not take, per file by rule 2 (not declared `cross_file`): a staged one reading
                // another is that one's reader in the stage's cross part, as a staged relation is cross-file there.
                let local = x != r && !p.f.qualified(p.name(x), super::CROSS_FILE);
                for &k in &p.rels.rules[x as usize] {
                    // Its own rule reading another staged relation and a document's rows (`runner(d, "node") :-
                    // needs(d), doc(d, f, _), !mapped(f)`): the cross part reads no document's rows (decision 0727), so
                    // the rule is the next stage's, run in each file over the first's rows, as a file's rule is.
                    // A document's rows are a base relation's with locations (`doc`): the cross part reads none (decision
                    // 0727 rule 2). A derived relation it reads is a view the stage's per-file part derives, as before
                    // layers; one of those reading a staged relation is refused by the walk below (`todo`). Counted as a
                    // document's rows, a derived read moved its rule to a later layer: `pt_mro_shadowed` (`pt_mro_cand`
                    // beside `pt_anc`, declared `staged`, a request here) and `resolve_export` (`export_query` beside
                    // `exported`), and their readers after them. `points_to` ran in five stages where one did, the
                    // program's first in two, each a phase of its own (the 50-file data layer, 541 G to 1007 G).
                    if x == r {
                        let rows = |z: u32| z != r && !taken.contains(&z) && !constants.contains(p.name(z)) && !p.rels.is_derived(z) && !p.rels.base_locs[z as usize].is_empty();
                        let staged_read = p.rules[k].reads().map(|a| a.rel().0).find(|&y| y != r && taken.contains(&y) && !constants.contains(p.name(y)));
                        if let Some(y) = staged_read.filter(|_| p.rules[k].reads().any(|a| rows(a.rel().0))) {
                            return Some((x, y));
                        }
                    }
                    for a in p.rules[k].reads() {
                        let y = a.rel().0;
                        // A constant the run folds before the program (`py_version`, decision 0094 §6) is a fact before
                        // any stage runs: a file's rule reading it reads no row the stage makes late.
                        if y != r && taken.contains(&y) && !constants.contains(p.name(y)) {
                            // A helper of a staged relation's rule is as staged as it, made in its stage's cross part.
                            if local && !source[x as usize].is_some_and(|s| taken.contains(&s)) {
                                return Some((x, y));
                            }
                        } else if p.rels.is_derived(y) && !taken.contains(&y) {
                            todo.push(y);
                        }
                    }
                }
            }
            None
        };
        loop {
            let other = |r: u32| (0..p.rels.n as u32).find(|&x| x != r && comp[x as usize] == comp[r as usize] && p.rels.is_derived(x) && !taken.contains(&x));
            let cyclic: Vec<(u32, u32)> = taken.iter().filter_map(|&r| other(r).map(|x| (r, x))).collect();
            let layered: Vec<(u32, u32, u32)> = taken.iter().filter_map(|&r| local_cone(r, &taken).map(|(x, y)| (r, x, y))).collect();
            if cyclic.is_empty() && layered.is_empty() {
                break;
            }
            for (r, x) in cyclic {
                taken.remove(&r);
                refused.insert(p.name(r).to_owned(), format!("not staged: a cycle through its reader {}", p.name(x)));
            }
            for (r, x, y) in layered {
                if taken.remove(&r) {
                    refused.insert(p.name(r).to_owned(), format!("not staged: a file's rule of `{}` reads `{}`, which its stage makes once every file's rows are made: every file's rows", p.name(x), p.name(y)));
                }
            }
        }
        let names: BTreeSet<String> = taken.iter().map(|&r| p.name(r).to_owned()).collect();
        let (mut split, carry) = match names.is_empty() {
            true => (FileLocal::clone(whole), whole_ids.clone()),
            false => {
                // A stage holds its cone's rules alone, not the program's loads: run before the program, it sees no
                // document the program's requests load. In a program that loads (phase 1), a staged relation reading a
                // document's rows (`tape_at`) would hold none of the loaded ones: refused, and never given back.
                if p.f.derives("load") {
                    let reads_docs = |r: u32| {
                        let mut seen: BTreeSet<u32> = BTreeSet::new();
                        let mut todo = vec![r];
                        while let Some(x) = todo.pop() {
                            if !seen.insert(x) {
                                continue;
                            }
                            for &k in &p.rels.rules[x as usize] {
                                for l in p.rules[k].body() {
                                    match l.view() {
                                        L::Atom(a) | L::Agg { atom: a, .. } => {
                                            let y = a.rel().0;
                                            if p.rels.is_derived(y) {
                                                todo.push(y);
                                            } else if !p.rels.base_locs[y as usize].is_empty() {
                                                return true;
                                            }
                                        }
                                        L::Ast { .. } | L::Nearest { .. } => return true,
                                        _ => {}
                                    }
                                }
                            }
                        }
                        false
                    };
                    let unseen: Vec<String> = taken
                        .iter()
                        .copied()
                        .filter(|&r| reads_docs(r))
                        .map(|r| {
                            let rel = p.name(r);
                            format!("RR325: `{rel}` is declared `staged` and reads a document's rows, in a program that loads documents: its stage, made before the program, sees none the program's requests load. Drop `staged`, and give `{rel}` a `doc` column its cross-file readers read it by (decision 0729 rules 3 and 4)")
                        })
                        .collect();
                    if !unseen.is_empty() {
                        return Err(format!("{} break(s) of decision 0729's rules (placement is declared):\n{}", unseen.len(), unseen.join("\n")));
                    }
                }
                let mut without = earlier.clone();
                without.extend(names.iter().cloned());
                let none = BTreeSet::new();
                let mut left = Program::without_dropping(v, f, &without, p.alone.unwrap_or(&none));
                left.shared = p.shared;
                let ids = left.split_without(whole_ids, &taken);
                (refuse(left.named(&ids))?, ids)
            }
        };
        for (r, c) in &refused {
            // After the split's own cause, where it has one.
            let e = split.causes.entry(r.clone()).or_default();
            *e = if e.is_empty() { c.clone() } else { format!("{e}; {c}") };
        }
        Ok(Staging { staged: names, refused, split, carry: Carried(carry) })
    }
}

/// The whole split's fixpoints (`Program::columns` over every derived relation, by relation id): the placing columns,
/// the location columns and the nullable ones. Held by the version for a reader of them alone (`FileLocal::locations_of`,
/// before each layer's staging), so the version's whole split made after it finds them (`FileLocal::compute`).
#[derive(Debug, PartialEq)]
pub struct SplitColumns {
    locs: Vec<Vector<usize>>,
    real: Vec<Vector<usize>>,
    nulls: Vec<Vector<usize>>,
}

impl Analysis for SplitColumns {
    const NAME: &'static str = "file-local split's columns";
    const READS: Reads = FileLocal::READS;
    fn compute(cx: &Cx<'_>) -> Result<SplitColumns, String> {
        let d = cx.get::<FieldsData>()?;
        let p = Program::of(cx.v(), Fields::over(cx.v(), &d));
        let in_scope: Vec<bool> = (0..p.rels.n as u32).map(|r| p.rels.is_derived(r)).collect();
        let (locs, real, nulls) = p.columns(&Forms::new(&p), &in_scope, None);
        Ok(SplitColumns { locs, real, nulls })
    }
}

impl Analysis for FileLocal {
    const NAME: &'static str = "file-local split";
    /// 2: the keys hold each lowering helper's readers (rows 14).
    const VERSION: u32 = 2;
    /// The outputs too: an output is never covered, staged, a keyed family's member or a guard's to hold, and its key
    /// is held by no reader (`key_held`, decision 0680; decision 0693: a part's fields, which set its outputs alone,
    /// carried a split made for others).
    const READS: Reads = Reads::RULES.or(Reads::DECLS).or(Reads::FACTS).or(Reads::INPUTS).or(Reads::OUTPUTS).or(Reads::ABOUT);
    fn compute(cx: &Cx<'_>) -> Result<FileLocal, String> {
        let d = cx.get::<FieldsData>()?;
        let p = Program::of(cx.v(), Fields::over(cx.v(), &d));
        let _span = crate::code_rule_dsl::logic::profile::span(|| format!("split: all {} relations", p.rels.derived_count));
        // A part's split (decision 0345 stage 2): its own relations, the ones another part derives read as given.
        let split = match p.given_split() {
            Some((scope, given)) => p.split(Some(&scope), Some(&given)),
            // Its fixpoints where a reader of them alone made them (`locations_of`); else made here, with the rule forms
            // the rest of the split reads.
            None => p.named(&p.split_ids(None, None, cx.held::<SplitColumns>().as_deref())),
        };
        refuse(split)
    }
    /// Its fields as rows, each tagged by its field (decision 0333 §4): `(0, rel)` file-local, `(1, rel)` constant,
    /// `(2, rel, columns)` locations, `(3, rel)` filters, `(4, rel, cause)`, `(5, rel, columns)` same-document,
    /// `(6, no document)`, its keys, `(7, global)` and `(8, head, key)`, `(9, rel, columns)` nullable locations,
    /// `(11, rel)` the run's values, `(13, rel, columns)` one document's rows and `(14, helper, reader)` each lowering helper's readers.
    fn rows(&self, _v: &Version) -> Option<Vec<crate::code_rule_dsl::logic::program_image::manager::Row>> {
        use crate::code_rule_dsl::logic::front::Value;
        let str = |s: &str| Value::Str(s.to_owned().into());
        let cols = |c: &[usize]| str(&c.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
        let tag = |k: i64| Value::Int(k);
        let mut out = Vec::new();
        out.extend(self.local.iter().map(|r| vec![tag(0), str(r)]));
        out.extend(self.constants.iter().map(|r| vec![tag(1), str(r)]));
        out.extend(self.locations.iter().map(|(r, c)| vec![tag(2), str(r), cols(c)]));
        out.extend(self.filters.iter().map(|r| vec![tag(3), str(r)]));
        out.extend(self.causes.iter().map(|(r, c)| vec![tag(4), str(r), str(c)]));
        out.extend(self.same_doc.iter().map(|(r, c)| vec![tag(5), str(r), cols(c)]));
        out.push(vec![tag(6), Value::Int(i64::from(self.no_document))]);
        out.push(vec![tag(7), Value::Int(self.keys.global as i64)]);
        out.extend(self.keys.heads.iter().map(|(h, k)| vec![tag(8), str(h), Value::Int(*k as i64)]));
        out.extend(self.keys.sources.iter().flat_map(|(h, rs)| rs.iter().map(move |r| vec![tag(14), str(h), str(r)])));
        out.extend(self.nullable.iter().map(|(r, c)| vec![tag(9), str(r), cols(c)]));
        out.extend(self.row_documents.iter().map(|(r, c)| vec![tag(13), str(r), cols(c)]));
        out.extend(self.run_values.iter().map(|r| vec![tag(11), str(r)]));
        out.extend(self.placing_extra.iter().map(|(r, c)| vec![tag(15), str(r), cols(c)]));
        Some(out)
    }
    fn of_rows(_v: &Version, rows: &[crate::code_rule_dsl::logic::program_image::manager::Row]) -> Option<FileLocal> {
        use crate::code_rule_dsl::logic::front::Value;
        let cols = |s: &str| -> Option<Vector<usize>> { if s.is_empty() { Some(Vector::new()) } else { s.split(',').map(|x| x.parse::<usize>().ok()).collect() } };
        let mut f = FileLocal::default();
        for r in rows {
            match r.as_slice() {
                [Value::Int(0), Value::Str(n)] => drop(f.local.insert(n.to_string())),
                [Value::Int(1), Value::Str(n)] => drop(f.constants.insert(n.to_string())),
                [Value::Int(2), Value::Str(n), Value::Str(c)] => drop(f.locations.insert(n.to_string(), cols(c)?.into_iter().collect())),
                [Value::Int(3), Value::Str(n)] => drop(f.filters.insert(n.to_string())),
                [Value::Int(4), Value::Str(n), Value::Str(c)] => drop(f.causes.insert(n.to_string(), c.to_string())),
                [Value::Int(5), Value::Str(n), Value::Str(c)] => drop(f.same_doc.insert(n.to_string(), cols(c)?.into_iter().collect())),
                [Value::Int(6), Value::Int(b)] => f.no_document = *b != 0,
                [Value::Int(7), Value::Int(k)] => f.keys.global = *k as u64,
                [Value::Int(8), Value::Str(h), Value::Int(k)] => drop(f.keys.heads.insert(h.to_string(), *k as u64)),
                [Value::Int(14), Value::Str(h), Value::Str(r)] => f.keys.sources.entry(h.to_string()).or_default().push(r.to_string()),
                [Value::Int(9), Value::Str(n), Value::Str(c)] => drop(f.nullable.insert(n.to_string(), cols(c)?)),
                [Value::Int(13), Value::Str(n), Value::Str(c)] => drop(f.row_documents.insert(n.to_string(), cols(c)?)),
                [Value::Int(11), Value::Str(n)] => drop(f.run_values.insert(n.to_string())),
                [Value::Int(15), Value::Str(n), Value::Str(c)] => drop(f.placing_extra.insert(n.to_string(), cols(c)?)),
                _ => return None,
            }
        }
        Some(f)
    }
    /// The split of the edit's output from the input's: the relations whose rules or declaration changed and every
    /// relation reading one, transitively (the cone), computed again, every other relation keeping its place. Exact
    /// (outside the cone no relation reads one inside); `None`, a whole split, where what every relation's place
    /// reads besides rules changed (the inputs, facts and `.about` rows), or past half the relations.
    fn maintain(&self, cx: &Cx<'_>, delta: &Delta) -> Option<FileLocal> {
        if delta.is_empty() {
            return Some(self.clone());
        }
        // An edit of half the rules or more (a part, a new base) reaches past half the relations: split whole, with no
        // digest of every rule first.
        if delta.rebuilt || 2 * (delta.removed.len() + delta.added.len()) >= cx.v().size() {
            crate::code_rule_dsl::logic::profile::decision("the file-local split made whole, not carried across an edit", || format!("{} rules removed and {} added of {} (rebuilt: {})", delta.removed.len(), delta.added.len(), cx.v().size(), delta.rebuilt));
            return None;
        }
        let d = cx.get::<FieldsData>().ok()?;
        let p = Program::of(cx.v(), Fields::over(cx.v(), &d));
        // An edit of rules alone whose heads are derived before and after: only their keys are made again (decision
        // 0385); the global key reads no rule but which relations are derived.
        let keys = match &delta.heads {
            Some(heads) if delta.touched == Reads::RULES => p.keys_over(&self.keys, heads),
            _ => None,
        }
        .unwrap_or_else(|| p.keys());
        if keys.global != self.keys.global {
            crate::code_rule_dsl::logic::profile::decision("the file-local split made whole, not carried across an edit", || "what every relation's place reads besides rules changed (the inputs, facts, outputs or `.about` rows)".to_owned());
            return None;
        }
        let mut changed: Vec<&str> = keys.heads.iter().filter(|(rel, k)| self.keys.heads.get(*rel) != Some(*k)).map(|(rel, _)| rel.as_str()).collect();
        changed.extend(self.keys.heads.keys().filter(|rel| !keys.heads.contains_key(*rel)).map(String::as_str));
        // A helper a changed relation reads or read (`Keys::sources`), and so on down through helpers: its source is
        // found through its readers, and may be that one, or its `cross_file` (decision 0385, 2026-12-03).
        let mut read: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
        for (h, rs) in [&keys.sources, &self.keys.sources].into_iter().flatten() {
            for r in rs {
                read.entry(r.as_str()).or_default().push(h.as_str());
            }
        }
        let mut seen: std::collections::HashSet<&str> = changed.iter().copied().collect();
        let mut todo: Vec<&str> = changed.clone();
        while let Some(rel) = todo.pop() {
            for &h in read.get(rel).into_iter().flatten() {
                if seen.insert(h) {
                    changed.push(h);
                    todo.push(h);
                }
            }
        }
        changed.sort_unstable();
        changed.dedup();
        if changed.is_empty() {
            crate::code_rule_dsl::logic::profile::decision("the file-local split carried across an edit", || "no relation's rules or declaration changed: each keeps its place".to_owned());
            let carried = p.finish(self.clone(), keys);
            p.check_whole(&carried);
            return Some(carried);
        }
        self.in_waves(&p, &changed, "an edit")
    }
}

impl FileLocal {
    /// This split carried to program `p`, the relations `changed` changed in it (their rules, their declaration, or
    /// whether a rule makes them), in waves; `None` past half the relations, or where the split breaks: a whole split's
    /// place. `across`: what changed the program, for the decisions (an edit, decision 0385; a stage layer, 0729 rule 4).
    fn in_waves(&self, p: &Program<'_>, changed: &[&str], across: &str) -> Option<FileLocal> {
        let carried = Self::in_waves_ids(p, &ById::of(p, self), changed, across)?;
        let split = p.named(&carried);
        p.check_whole(&split);
        Some(split)
    }

    /// `in_waves` by relation id: the split `before` of `p`'s relations, carried, each wave compared with it by id.
    fn in_waves_ids(p: &Program<'_>, before: &ById, changed: &[&str], across: &str) -> Option<ById> {
        // The relations split again, in waves (an early cutoff): first those whose rules or declaration changed (a
        // base relation's, its readers), then, after each wave, every relation whose place the wave changed, and its
        // readers. A relation left out has its rules, its declaration and its reads' places as they were, so its place
        // in each fixpoint is too (decision 0729: a place follows the declaration and what the relation reads). Each
        // relation goes in with its whole component (a fixpoint starts from the top for all of one). The transitive
        // cone of the changed relations' readers was past half the relations on every round of the push
        // (`points_to`'s: 456 of 669, 132 changed), and the split was made whole, where few places changed.
        let comp = p.components();
        let mut members: std::collections::HashMap<u32, Vector<u32>> = std::collections::HashMap::new();
        for r in 0..p.rels.n as u32 {
            if p.rels.is_derived(r) {
                members.entry(comp[r as usize]).or_default().push(r);
            }
        }
        let readers_of = |r: u32| -> Vector<u32> { p.rels.reading(r).iter().map(|&k| p.rels.head[k]).collect() };
        let mut scope: BTreeSet<u32> = BTreeSet::new();
        let mut seed: Vector<u32> = Vector::new();
        // Every relation `before` holds no place of: it is split again.
        seed.extend((0..p.rels.n as u32).filter(|&r| p.rels.is_derived(r) && !before.derived[r as usize]));
        for r in changed.iter().filter_map(|r| p.v.rel(r)).map(|r| r.0) {
            if p.rels.is_derived(r) {
                seed.push(r);
            } else {
                seed.extend(readers_of(r));
            }
        }
        let mut waves = 0usize;
        loop {
            // Into the scope: each with its component.
            while let Some(r) = seed.pop() {
                if !p.rels.is_derived(r) {
                    continue;
                }
                for &m in members.get(&comp[r as usize]).map_or(&[][..], |m| m.as_slice()) {
                    scope.insert(m);
                }
            }
            if scope.len() * 2 > p.rels.derived_count {
                crate::code_rule_dsl::logic::profile::decision(&format!("the file-local split made whole, not carried across {across}"), || format!("the relations whose places {across} changes, with their readers, {} of {} relations after {waves} waves ({} changed)", scope.len(), p.rels.derived_count, changed.len()));
                return None;
            }
            waves += 1;
            let split = {
                let _span = crate::code_rule_dsl::logic::profile::span(|| format!("split: {} of {} relations again", scope.len(), p.rels.derived_count));
                p.split_ids(Some(&scope), Some(before), None)
            };
            // The relations whose place this wave changed: those out of the scope go in, with the readers of each. A
            // changed cause too: a reader's cause names what it reads, and one carried named the cause before the edit
            // (`py_qrest`, "reads cross-file py_want", where a whole split found it a stage's no stage made).
            for r in (0..p.rels.n as u32).filter(|&r| p.rels.is_derived(r)) {
                if split.differs(before, r as usize) {
                    if !scope.contains(&r) {
                        seed.push(r);
                    }
                    seed.extend(readers_of(r).into_iter().filter(|h| !scope.contains(h)));
                }
            }
            if seed.is_empty() {
                crate::code_rule_dsl::logic::profile::decision(&format!("the file-local split carried across {across}"), || format!("{} of {} relations split again, in {waves} waves ({} changed)", scope.len(), p.rels.derived_count, changed.len()));
                return split.breaks.iter().all(Option::is_none).then_some(split);
            }
        }
    }
}

/// A split by relation id (`Program::split_ids`): what its fixpoints found of each relation of the program, and what
/// a split carried from it reads of each relation outside its scope. A carried split's waves (`FileLocal::in_waves`)
/// each read the last's and are compared with it by id, and the split by name (`Program::named`) is made once, of the
/// last: by name, each wave was a whole program's string work (every relation's columns, causes and sets, and their
/// compares) where its scope was a few relations.
#[derive(Clone)]
pub(crate) struct ById {
    /// The relations its program derives. One another program of the version derives and this one does not (a
    /// relation declared `staged` whose stage was refused, derived again by the next layer's program) has no place
    /// here to carry: a split carried from this one splits it again.
    derived: Vec<bool>,
    constant: Vec<bool>,
    filtering: Vec<bool>,
    local: Vec<bool>,
    /// Its placing columns where known: a split read from its by-name form holds its locations (`FileLocal::placing`).
    locs: Vec<Option<Vector<usize>>>,
    real: Vec<Vector<usize>>,
    nulls: Vec<Vector<usize>>,
    causes: Vec<Option<String>>,
    breaks: Vec<Option<String>>,
    run_value: Vec<bool>,
    row_doc: Vec<bool>,
    /// The fixpoints a split by name does not hold (which relations read the run's values alone, which are the run's
    /// outputs' and which hold one document a row): a split carried from one by name finds them whole.
    exact: Option<Exact>,
}

#[derive(Clone)]
struct Exact {
    run_only: Vec<bool>,
    of_run: Vec<bool>,
    one_row: Vec<bool>,
}

impl ById {
    /// A split by name read by relation id, of program `p`'s relations. One `p` does not name reads as it would by
    /// name: no location, no cause, in no set.
    fn of(p: &Program<'_>, f: &FileLocal) -> ById {
        let n = p.rels.n;
        let id = |name: &str| p.v.rel(name).map(|r| r.0 as usize).filter(|&r| r < n);
        let set = |names: &BTreeSet<String>| {
            let mut out = vec![false; n];
            for r in names.iter().filter_map(|x| id(x)) {
                out[r] = true;
            }
            out
        };
        let mut b = ById {
            derived: set(&f.locations.keys().cloned().collect()),
            constant: set(&f.constants),
            filtering: set(&f.filters),
            local: set(&f.local),
            locs: vec![None; n],
            real: vec![Vector::new(); n],
            nulls: vec![Vector::new(); n],
            causes: vec![None; n],
            breaks: vec![None; n],
            run_value: set(&f.run_values),
            row_doc: vec![false; n],
            exact: None,
        };
        for (x, c) in &f.locations {
            if let Some(r) = id(x) {
                b.locs[r] = Some(f.placing_extra.get(x).cloned().unwrap_or_else(|| c.clone()));
                b.real[r] = c.clone();
            }
        }
        for (x, c) in &f.nullable {
            if let Some(r) = id(x) {
                b.nulls[r] = c.clone();
            }
        }
        for (x, c) in &f.causes {
            if let Some(r) = id(x) {
                b.causes[r] = Some(c.clone());
            }
        }
        for (x, c) in &f.breaks {
            if let Some(r) = id(x) {
                b.breaks[r] = Some(c.clone());
            }
        }
        for x in f.row_documents.keys() {
            if let Some(r) = id(x) {
                b.row_doc[r] = true;
            }
        }
        b
    }

    /// Whether relation `r`'s place differs between two splits of one program: what the split by name gives it
    /// (`FileLocal::place_of`), and the fixpoints both hold of it.
    fn differs(&self, o: &ById, r: usize) -> bool {
        let seen = self.local[r] != o.local[r]
            || self.constant[r] != o.constant[r]
            || self.filtering[r] != o.filtering[r]
            || self.run_value[r] != o.run_value[r]
            || self.row_doc[r] != o.row_doc[r]
            || self.real[r] != o.real[r]
            || self.locs[r] != o.locs[r]
            || self.nulls[r] != o.nulls[r]
            || self.causes[r] != o.causes[r]
            || self.breaks[r] != o.breaks[r];
        seen || match (&self.exact, &o.exact) {
            (Some(a), Some(b)) => a.run_only[r] != b.run_only[r] || a.of_run[r] != b.of_run[r] || a.one_row[r] != b.one_row[r],
            _ => false,
        }
    }
}

/// A stage layer's split, carried to the next layer's (`FileLocal::staging_after`): the split of the program its
/// stage left, by relation id of the version every layer's program is of.
pub struct Carried(ById);

/// The causes the split's walk gives a relation it reaches through a read (`Program::split`): of a cross-file one, and
/// of a staged one no stage made.
const CROSS_READ: &str = "reads cross-file ";
const STAGED_READ: &str = ", declared `staged` and made by no stage: every file's rows";

/// Whether cause `c` is one the walk gives, by the read it reached the relation through.
fn walked(c: &str) -> bool {
    c.starts_with(CROSS_READ) || (c.starts_with("reads ") && c.ends_with(STAGED_READ))
}

/// One of the split's fixpoints (greatest: each relation's columns only shrink), from the relations `start`, a relation
/// at a time, the least `rank` first: `step(r)` makes relation `r`'s columns again from what its reads hold now, and
/// says whether they changed; the relations `readers(r)` of one changed are made again. As each is made after what it
/// reads, a relation is made about once a component, where rounds of the whole program, each made from the last
/// round's columns, made a relation again each round a read of it changed: 41,000 relations' rules on the 50-file
/// data layer's 2,700-relation program, 15 a relation, a third of its split.
fn settle(rank: &[u32], start: impl IntoIterator<Item = u32>, mut step: impl FnMut(u32) -> bool, for_readers: impl Fn(u32, &mut dyn FnMut(u32))) {
    use std::cmp::Reverse;
    let mut queued = vec![false; rank.len()];
    let mut todo: std::collections::BinaryHeap<Reverse<(u32, u32)>> = std::collections::BinaryHeap::new();
    for r in start {
        if !std::mem::replace(&mut queued[r as usize], true) {
            todo.push(Reverse((rank[r as usize], r)));
        }
    }
    while let Some(Reverse((_, r))) = todo.pop() {
        queued[r as usize] = false;
        if step(r) {
            for_readers(r, &mut |h| {
                if !std::mem::replace(&mut queued[h as usize], true) {
                    todo.push(Reverse((rank[h as usize], h)));
                }
            });
        }
    }
}

/// A split with a break of decision 0729's rules is no split: the program is refused, each break by its rule.
fn refuse(split: FileLocal) -> Result<FileLocal, String> {
    match split.breaks.is_empty() {
        true => Ok(split),
        false => Err(format!("{} break(s) of decision 0729's rules (placement is declared):\n{}", split.breaks.len(), split.breaks.values().cloned().collect::<Vec<_>>().join("\n"))),
    }
}

impl Program<'_> {
    /// Under `RERAIL_SPLIT_CHECK`, a carried split against a whole one, field by field: the fields that differ, named.
    fn check_whole(&self, carried: &FileLocal) {
        if crate::code_rule_dsl::logic::profile::var_os("RERAIL_SPLIT_CHECK").is_none() {
            return;
        }
        let whole = match self.given_split() {
            Some((scope, given)) => self.split(Some(&scope), Some(&given)),
            None => self.split(None, None),
        };
        let (a, b) = (carried.rows(self.v).unwrap_or_default(), whole.rows(self.v).unwrap_or_default());
        let only = |x: &[crate::code_rule_dsl::logic::program_image::manager::Row], y: &[crate::code_rule_dsl::logic::program_image::manager::Row]| {
            x.iter().filter(|r| !y.contains(r)).map(|r| format!("{r:?}")).collect::<Vec<_>>()
        };
        let (carried_only, whole_only) = (only(&a, &b), only(&b, &a));
        assert!(carried_only.is_empty() && whole_only.is_empty(), "a carried split differs from a whole split:\n carried only: {carried_only:#?}\n whole only: {whole_only:#?}");
    }

    /// `split` with what it reads of every input, made again whatever the edit (the same-document columns, and
    /// whether the program reads a document: the keys digest only the inputs the fixpoints ask about), and `keys`.
    fn finish(&self, mut split: FileLocal, keys: Keys) -> FileLocal {
        let mut same_doc: BTreeMap<String, Vector<usize>> = self.f.inputs().filter(|i| !self.f.derives(i)).map(|i| (i.to_owned(), self.base_locations(i))).collect();
        same_doc.extend(split.local.iter().map(|rel| (rel.clone(), split.locations[rel].clone())));
        split.same_doc = same_doc;
        split.no_document = self.reads_no_document();
        split.keys = keys;
        split
    }
}

/// The digests a split was made under: one of what every relation's place reads besides rules, and one per relation
/// of its rules and declaration (a base relation's of its declaration), by name.
#[derive(Clone, Debug, Default, PartialEq)]
struct Keys {
    global: u64,
    heads: BTreeMap<String, u64>,
    /// Each lowering helper's readers, by their heads. A helper is placed by its source (`lowering_source_in`: the
    /// relation whose rule the lowering made it of, found through its readers) and whether that one is declared
    /// `cross_file` (`lowered`): what its place reads besides its rules and what it reads, by a relation reading it,
    /// so no change of the helper's own nor of its reads reaches it. A change of a reader, kept or lost, does.
    sources: BTreeMap<String, Vec<String>>,
}

/// The keys' hasher: foldhash's quality hasher with a fixed seed.
fn hasher() -> impl Hasher {
    use std::hash::BuildHasher;
    foldhash::quality::FixedState::with_seed(0x5eed_5011_7000_0001).build_hasher()
}

/// A version as the split reads it: its rules in order, its relations numbered by id (`Rels`), and its fields.
struct Program<'v> {
    v: &'v Version,
    f: Fields<'v>,
    rules: Vec<RuleRef<'v>>,
    rels: Rels<'v>,
    /// `holds_root`'s answers, by relation, column and root.
    holds: std::cell::RefCell<std::collections::HashMap<(u32, usize, u32), bool>>,
    /// The columns declared `doc` (decision 0729) of the relations a Rust form makes (`.form`), by relation, read once.
    docs: std::cell::OnceCell<BTreeMap<String, BTreeSet<usize>>>,
    /// What every program of the version shares (`Layered`), where the split reads several: a later layer's.
    shared: Option<&'v Layered>,
    /// The relations whose rules an earlier layer's stage took alone (`without_dropping`).
    alone: Option<&'v BTreeSet<String>>,
    /// What every split of the program reads whole, made once: a carried split's waves split it again and again
    /// (`FileLocal::in_waves`), each a whole program's work where its scope was a few relations.
    made: Made<'v>,
}

/// A program's components, its keys and its version's readers, each made when first asked (`Program::made`).
#[derive(Default)]
struct Made<'v> {
    tarjan: std::cell::OnceCell<(Vec<u32>, Vec<u32>)>,
    keys: std::cell::OnceCell<Keys>,
    readers: std::cell::OnceCell<std::collections::HashMap<&'v str, BTreeSet<&'v str>>>,
    /// The version's settings a split reads: its passes' names (`pass_names`) and its callables' requests.
    passes: std::cell::OnceCell<Vec<String>>,
    staged: std::cell::OnceCell<Vec<bool>>,
    /// Whether a rule of the program tests a column set (`Form::set`): the columns' fixpoint then runs again.
    tests_set: std::cell::OnceCell<bool>,
    callables: std::cell::OnceCell<BTreeSet<String>>,
}

/// What each layer's program of one version shares (the one-pass cut, `FileLocal::staging_after`): each rule's `Form`,
/// a function of the version and the rule alone, by rule id, made when first asked; and the version's column domains.
/// Made again for each layer's program, they were a whole program's work a layer.
pub struct Layered {
    forms: Vec<std::sync::OnceLock<Form>>,
    domains: crate::code_rule_dsl::logic::plan::lower::Domains,
    /// The version's readers by relation (`node_crossings::readers_of`), made when first asked: each layer's program
    /// and the program its stage leaves made them again.
    readers: std::sync::OnceLock<std::collections::HashMap<String, Vec<String>>>,
}

impl Layered {
    pub fn of(v: &Version) -> Layered {
        Layered { forms: (0..v.rule_end()).map(|_| std::sync::OnceLock::new()).collect(), domains: crate::code_rule_dsl::logic::plan::lower::domains_of(v).unwrap_or_default(), readers: std::sync::OnceLock::new() }
    }
}

impl<'v> Program<'v> {
    fn of(v: &'v Version, f: Fields<'v>) -> Program<'v> {
        let rules: Vec<RuleRef<'v>> = v.rules().filter(|r| !dead(v, *r)).collect();
        let rels = Rels::of(v, f, &rules, &BTreeSet::new());
        Program { v, f, rules, rels, holds: Default::default(), docs: Default::default(), shared: None, alone: None, made: Default::default() }
    }

    /// `v` as the program its stage leaves (decision 0709): the relations of `staged` derived by no rule here, read as
    /// placeless inputs, as the stage's exports are read once the program is renamed to read them.
    fn without(v: &'v Version, f: Fields<'v>, staged: &BTreeSet<String>) -> Program<'v> {
        Self::without_dropping(v, f, staged, &BTreeSet::new())
    }

    /// `without`, the rules of `dropped` taken out too: relations a stage alone reads, which the program it leaves holds
    /// no rule of, and reads no more (`phases::stage`'s `stage_alone`).
    fn without_dropping(v: &'v Version, f: Fields<'v>, staged: &BTreeSet<String>, dropped: &BTreeSet<String>) -> Program<'v> {
        let rules: Vec<RuleRef<'v>> = v.rules().filter(|r| !staged.contains(v.rel_name(r.head().rel())) && !dropped.contains(v.rel_name(r.head().rel())) && !dead(v, *r)).collect();
        let rels = Rels::of(v, f, &rules, staged);
        Program { v, f, rules, rels, holds: Default::default(), docs: Default::default(), shared: None, alone: None, made: Default::default() }
    }

    /// `self`, a program without staged relations `staged` (`Program::without`), split from `whole`, the whole split of
    /// the program with them: a relation's place follows its declaration and what it reads (decision 0729), so only the
    /// cone of the staged relations' readers is split again, each with its component, as `FileLocal::maintain` splits
    /// an edit's. Whole past half the relations. Made whole each time, it was a layer's second whole split of a program
    /// of the 50-file data layer's 2,700 relations, the main thread's alone.
    fn split_without(&self, whole: &ById, staged: &BTreeSet<u32>) -> ById {
        let comp = self.components();
        let mut members: std::collections::HashMap<u32, Vector<u32>> = std::collections::HashMap::new();
        for r in (0..self.rels.n as u32).filter(|&r| self.rels.is_derived(r)) {
            members.entry(comp[r as usize]).or_default().push(r);
        }
        let mut scope: BTreeSet<u32> = BTreeSet::new();
        let mut todo: Vec<u32> = staged.iter().copied().collect();
        while let Some(x) = todo.pop() {
            for &k in self.rels.reading(x) {
                let h = self.rels.head[k];
                if self.rels.is_derived(h) && !scope.contains(&h) {
                    for &m in members.get(&comp[h as usize]).map_or(&[][..], |m| m.as_slice()) {
                        if scope.insert(m) {
                            todo.push(m);
                        }
                    }
                }
            }
        }
        if scope.len() * 2 > self.rels.derived_count {
            return self.split_ids(None, None, None);
        }
        let ids = {
            let _span = crate::code_rule_dsl::logic::profile::span(|| format!("split: {} of {} relations below a stage's", scope.len(), self.rels.derived_count));
            self.split_ids(Some(&scope), Some(whole), None)
        };
        if cfg!(debug_assertions) || crate::code_rule_dsl::logic::profile::var_os("RERAIL_SPLIT_CHECK").is_some() {
            let made = self.split(None, None);
            let split = self.named(&ids);
            if made != split {
                let (a, b) = (split.rows(self.v).unwrap_or_default(), made.rows(self.v).unwrap_or_default());
                let only = |x: &[crate::code_rule_dsl::logic::program_image::manager::Row], y: &[crate::code_rule_dsl::logic::program_image::manager::Row]| x.iter().filter(|r| !y.contains(r)).take(8).map(|r| format!("{r:?}")).collect::<Vec<_>>();
                panic!("the split below a stage's ({} of {} relations) is not the whole split: its own rows {:?}, the whole's {:?}", scope.len(), self.rels.derived_count, only(&a, &b), only(&b, &a));
            }
        }
        ids
    }

    /// Each relation's columns that may hold a position (`POSITIONS`' values, decision 0649), to their fixed point: a
    /// head column written from a variable read at such a column, bound equal to one, or made of one (an arithmetic or a
    /// call over it), or a min, max, sum or product of one. A count is no position, nor a constant, a document, or a row
    /// chosen by one (`x = max w : { …, visit_index(f2, w) }` picks the last def; its name moves only with its file).
    fn position_columns(&self) -> Vec<Vec<bool>> {
        fn vars_of(t: TermRef<'_>, out: &mut Vec<Slot>) {
            match t {
                TermRef::Var(s) => out.push(s),
                TermRef::Call(_, xs) => xs.for_each(|x| vars_of(x, out)),
                _ => {}
            }
        }
        let n = self.rels.n;
        let mut cols: Vec<Vec<bool>> = (0..n)
            .map(|r| {
                let rel = self.name(r as u32);
                let seed = super::POSITIONS.contains(&rel);
                self.f.columns(rel).map_or_else(Vec::new, |c| c.iter().map(|(_, t)| seed && *t != "node").collect())
            })
            .collect();
        let at = |cols: &[Vec<bool>], r: u32, c: usize| cols[r as usize].get(c).copied().unwrap_or(false);
        loop {
            let mut changed = false;
            for r in &self.rules {
                let mut held: BTreeSet<Slot> = BTreeSet::new();
                loop {
                    let before = held.len();
                    for l in r.body() {
                        match l.view() {
                            L::Atom(a) if !a.neg() => {
                                for (c, t) in a.args().enumerate() {
                                    if at(&cols, a.rel().0, c) {
                                        let mut vs = Vec::new();
                                        vars_of(t, &mut vs);
                                        held.extend(vs);
                                    }
                                }
                            }
                            L::Agg { var, op, over, atom } => {
                                for (c, t) in atom.args().enumerate() {
                                    if at(&cols, atom.rel().0, c) {
                                        let mut vs = Vec::new();
                                        vars_of(t, &mut vs);
                                        held.extend(vs);
                                    }
                                }
                                let of_value = !matches!(op, crate::code_rule_dsl::logic::program_image::AggRef::Count);
                                if of_value && over.is_some_and(|o| held.contains(&o)) {
                                    held.insert(var);
                                }
                            }
                            L::Cmp { l: x, op: CmpOp::Eq, r: y } => {
                                let mut vs = Vec::new();
                                vars_of(x, &mut vs);
                                vars_of(y, &mut vs);
                                if vs.iter().any(|s| held.contains(s)) {
                                    held.extend(vs);
                                }
                            }
                            _ => {}
                        }
                    }
                    if held.len() == before {
                        break;
                    }
                }
                if held.is_empty() {
                    continue;
                }
                let h = r.head().rel().0 as usize;
                for (c, t) in r.head().args().enumerate() {
                    let mut vs = Vec::new();
                    vars_of(t, &mut vs);
                    if vs.iter().any(|s| held.contains(s)) {
                        if cols[h].len() <= c {
                            cols[h].resize(c + 1, false);
                        }
                        if !cols[h][c] {
                            cols[h][c] = true;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                return cols;
            }
        }
    }

    /// The relations declared `staged` a stage may take (decision 0709 §1, 0729 rule 4): each of no nullable column,
    /// node column or covered view, neither an output, native, a lattice, a test, nor read back located, no column of
    /// which but a name may hold a position (`position_columns`), and that no request is derived from. Each one declared
    /// and not taken, with why.
    fn stageable(&self, whole: &FileLocal, requests: &BTreeSet<String>, constants: &BTreeSet<String>) -> (BTreeSet<u32>, BTreeMap<String, String>) {
        let rels = &self.rels;
        let n = rels.n;
        let positions = self.position_columns();
        let moved = |rel: &str| self.f.qualified(rel, super::CROSS_FILE) || self.f.qualified(rel, super::READ_LOCATED);
        // A request's cone and what a load answers (decision 0065 §2a) are the program's fixpoint's own: the documents a
        // load brings are read there, after any stage ran. A relation a request is derived from, or one derived from an
        // answer other than through a folded constant, is not staged.
        let below = |from: Vec<u32>| -> Vec<bool> {
            let mut seen = vec![false; n];
            let mut todo = from;
            while let Some(r) = todo.pop() {
                if std::mem::replace(&mut seen[r as usize], true) {
                    continue;
                }
                for &k in &rels.rules[r as usize] {
                    todo.extend(self.rules[k].reads().map(|a| a.rel().0));
                }
            }
            seen
        };
        let requested = below((0..n as u32).filter(|&r| requests.contains(self.name(r))).collect());
        let natives_read = self.f.natives_read();
        // A symbol column of another domain than a name (a kind, a field: decision 0270) is branded by the rules that
        // make it; an export reads back as names, so a relation holding one stays the program's.
        let own_domains;
        let domains = match self.shared {
            Some(s) => &s.domains,
            None => {
                own_domains = crate::code_rule_dsl::logic::plan::lower::domains_of(self.v).unwrap_or_default();
                &own_domains
            }
        };
        let branded = |rel: &str| {
            use crate::code_rule_dsl::logic::plan::lower::Domain;
            domains.get(rel).is_none_or(|ds| ds.iter().any(|d| matches!(d, Domain::Kind | Domain::Field)))
        };
        // A relation a rule names as a value (a kind set, `nearest(e, a, fk)`, `has(a, _, fk)`) is compiled into its
        // reader by name: it stays the program's.
        let mut named: BTreeSet<&str> = BTreeSet::new();
        fn strs<'a>(v: &'a Version, t: TermRef<'_>, out: &mut BTreeSet<&'a str>) {
            match t {
                TermRef::Str(a) => drop(out.insert(v.text(a))),
                TermRef::Call(_, xs) => xs.for_each(|x| strs(v, x, out)),
                _ => {}
            }
        }
        for r in &self.rules {
            for l in r.body() {
                match l.view() {
                    L::Nearest { kindset, .. } => drop(named.insert(self.v.text(kindset))),
                    L::Atom(a) | L::Agg { atom: a, .. } => a.args().for_each(|t| strs(self.v, t, &mut named)),
                    L::Cmp { l, r, .. } => {
                        strs(self.v, l, &mut named);
                        strs(self.v, r, &mut named);
                    }
                    _ => {}
                }
            }
        }
        // A folded constant is a fact before the program runs, whatever answers it read: what reads it is not answered.
        let mut answered: Vec<bool> = (0..n).map(|r| requests.contains(self.name(r as u32)) || self.f.produced(self.name(r as u32))).collect();
        loop {
            let mut changed = false;
            for r in 0..n {
                if !answered[r] && rels.is_derived(r as u32) && !constants.contains(self.name(r as u32)) && rels.rules[r].iter().any(|&k| self.rules[k].reads().any(|a| answered[a.rel().0 as usize])) {
                    answered[r] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut able = BTreeSet::new();
        let mut why = BTreeMap::new();
        for r in 0..n as u32 {
            let rel = self.name(r);
            let i = r as usize;
            // Declared `staged` (decision 0729 rule 4), and so taken but for the reasons below. It may hold document keys:
            // each file reads its rows as an input, joined with its own document.
            let names = rels.is_derived(r)
                && !rels.rules[i].is_empty()
                && self.f.qualified(rel, super::STAGED)
                && !whole.nullable.contains_key(rel)
                && !whole.constants.contains(rel)
                && !self.f.nullary(rel)
                && self.f.columns(rel).is_some_and(|c| !c.is_empty() && c.iter().all(|(_, t)| *t != "node"));
            if !names {
                continue;
            }
            // Declared `cross_file staged` (decision 0729 rule 4): cross-file in its stage, an input to each file.
            let declared = self.f.qualified(rel, super::STAGED) && self.f.qualified(rel, super::CROSS_FILE);
            let reason = if rels.output[i] || rels.test[i] || rels.functional[i] || !rels.candidate[i] || (moved(rel) && !declared) {
                Some("an output, a test, a function, native or lattice, or declared cross-file")
            } else if self.f.columns(rel).is_some_and(|c| c.iter().zip(&positions[i]).any(|((_, t), &p)| p && !matches!(*t, "sym" | "symbol" | "node_path"))) {
                // A name found through positions (`qn`: a name's binding by where it is, in its own file) changes only
                // with its file, as any per-file fact. A value that may be one (a number) would move with every edit
                // above it. A node path is a name too: its node's steps by field, kind and ordinal (decision 0722),
                // not a place in the text; the writer spells its line when it writes.
                Some("a column may hold a position")
            } else if crate::code_rule_dsl::logic::rr::lower::made_on_request(rel) {
                Some("the on-request rewrite's (decision 0174)")
            } else if requested[i] {
                Some("a request is derived from it (decision 0065 §2a)")
            } else if answered[i] {
                Some("it is derived from what a load answers (decision 0065 §2a)")
            } else if named.contains(rel) {
                Some("a rule names it as a value")
            } else if branded(rel) {
                Some("a column holds kinds or fields (decision 0270)")
            } else if natives_read.contains(rel) {
                // A native's input (a demand, `rr_ctx…`) is read by the native, which the program keeps.
                Some("a native reads it")
            } else {
                None
            };
            match reason {
                None => drop(able.insert(r)),
                Some(c) => drop(why.insert(rel.to_owned(), format!("not staged: {c}"))),
            }
        }
        (able, why)
    }

    /// Each derived relation's strongly connected component of the read graph, by a representative (Tarjan's).
    fn components(&self) -> Vec<u32> {
        self.tarjan().0.clone()
    }

    /// Each relation's readers in the version (`node_crossings::readers_of`), made once.
    /// The heads of the rules reading relation `rel`, of the version (`node_crossings::readers_of`): shared by every
    /// layer's program where there are layers (`Layered`).
    fn readers_of(&self, rel: &str) -> Vec<String> {
        match self.shared {
            Some(l) => l
                .readers
                .get_or_init(|| super::node_crossings::readers_of(self.v).into_iter().map(|(r, hs)| (r.to_owned(), hs.into_iter().map(str::to_owned).collect())).collect())
                .get(rel)
                .cloned()
                .unwrap_or_default(),
            None => self.made.readers.get_or_init(|| super::node_crossings::readers_of(self.v)).get(rel).map_or_else(Vec::new, |hs| hs.iter().map(|h| (*h).to_owned()).collect()),
        }
    }

    /// Which relations are declared `staged`, by id.
    fn staged_flags(&self) -> &[bool] {
        self.made.staged.get_or_init(|| (0..self.rels.n as u32).map(|r| self.f.qualified(self.name(r), super::STAGED)).collect())
    }

    /// Each derived relation's component (`components`), and its component's rank in the order Tarjan's walk ends them:
    /// a component after every one its rules read, so the split's fixpoints (`settle`) evaluate a relation after those
    /// it reads.
    fn tarjan(&self) -> &(Vec<u32>, Vec<u32>) {
        self.made.tarjan.get_or_init(|| self.tarjan_made())
    }

    /// `tarjan`, made.
    fn tarjan_made(&self) -> (Vec<u32>, Vec<u32>) {
        let rels = &self.rels;
        let n = rels.n;
        let succ = |r: usize| -> Vec<usize> { rels.rules[r].iter().flat_map(|&k| self.rules[k].reads().map(|a| a.rel().0 as usize)).filter(|&x| rels.is_derived(x as u32)).collect() };
        let (mut index, mut low, mut on, mut comp) = (vec![usize::MAX; n], vec![0usize; n], vec![false; n], (0..n as u32).collect::<Vec<u32>>());
        let (mut stack, mut next) = (Vec::new(), 0usize);
        let (mut rank, mut ended) = (vec![0u32; n], 0u32);
        for root in 0..n {
            if index[root] != usize::MAX || !rels.is_derived(root as u32) {
                continue;
            }
            // Iterative: (node, its successors, the next one to visit).
            let mut work: Vec<(usize, Vec<usize>, usize)> = vec![(root, succ(root), 0)];
            index[root] = next;
            low[root] = next;
            next += 1;
            stack.push(root);
            on[root] = true;
            while let Some((v, ws, at)) = work.last_mut() {
                if *at < ws.len() {
                    let w = ws[*at];
                    *at += 1;
                    if index[w] == usize::MAX {
                        index[w] = next;
                        low[w] = next;
                        next += 1;
                        stack.push(w);
                        on[w] = true;
                        let s = succ(w);
                        work.push((w, s, 0));
                    } else if on[w] {
                        let v = *v;
                        low[v] = low[v].min(index[w]);
                    }
                } else {
                    let v = *v;
                    work.pop();
                    if let Some((u, _, _)) = work.last() {
                        low[*u] = low[*u].min(low[v]);
                    }
                    if low[v] == index[v] {
                        while let Some(w) = stack.pop() {
                            on[w] = false;
                            comp[w] = v as u32;
                            rank[w] = ended;
                            if w == v {
                                break;
                            }
                        }
                        ended += 1;
                    }
                }
            }
        }
        (comp, rank)
    }

    fn name(&self, r: u32) -> &'v str {
        self.v.rel_name(RelId(r))
    }

    /// Whether `rel` has an entry of stated facts (`Program::facts`), not an `.about` row.
    fn fact(&self, rel: &str) -> bool {
        self.f.facts(rel).is_some_and(|f| !f.about())
    }

    /// Whether `rel` is evaluated where it is read, no relation of rows: a built-in function of strings, a tree axis or
    /// `nearest` (the transducer's, read off the document's tape), a native.
    fn evaluated(&self, rel: &str) -> bool {
        crate::code_rule_dsl::logic::rr::lower::built_in(rel) || crate::code_rule_dsl::logic::front::ast::is_transduced(rel) || self.f.native(rel).is_some()
    }

    /// An input with one value for the whole run (`file_local::run_constant`).
    fn run_constant(&self, rel: &str) -> bool {
        self.placeless_input(rel) || (crate::code_rule_dsl::logic::plan::phased::is_phased(rel) && self.f.is_input(rel))
    }

    /// An input a file-local rule may join and stay file-local: the run's options and its settings (decision 0665:
    /// the configuration files' rows, which a source file's edit does not change). An earlier phase's export is
    /// a run constant, but not placeless: it is every file's rows together, and an edit's delta of it (a function
    /// added) is the reader's input delta (decision 0083 §2.3). A file-local rule that joined it made every file's
    /// memo entry a function of all its rows, so each such edit missed every file (the 50-file data-layer pack: 5.3 s
    /// an edit that adds a definition, 1.6 s one that does not). A rule reading one reads an input with no location:
    /// cross-file, maintained there by the export's delta.
    ///
    /// Decision 0709 makes them placeless (`Rels::placeless_input`): a file's entry is keyed by the rows of one its
    /// probes read (`memo::StageDigests`), not by every row.
    fn placeless_input(&self, rel: &str) -> bool {
        super::placeless_input(rel) || super::setting_of_fields(&self.f, rel).is_some()
    }

    /// A part's own relations (those its rules derive), and the places its relations another part derives were
    /// given (`fields::GIVEN`, and the words of `given_words`): `None` for a program that is no part.
    fn given_split(&self) -> Option<(BTreeSet<u32>, FileLocal)> {
        let mut given = FileLocal::default();
        let mut any = false;
        for (r, _) in self.rels.derived.iter().enumerate().filter(|(_, d)| **d) {
            let rel = self.name(r as u32);
            if !self.f.given(rel) {
                continue;
            }
            any = true;
            for w in self.f.qualifiers_of(rel) {
                let cols = |c: &str| c.split(',').filter(|x| !x.is_empty()).filter_map(|x| x.parse::<usize>().ok()).collect::<Vector<usize>>();
                match w.split_once('=') {
                    Some(("part:loc", c)) => drop(given.locations.insert(rel.to_owned(), cols(c).into_iter().collect())),
                    Some(("part:same", c)) => drop(given.same_doc.insert(rel.to_owned(), cols(c).into_iter().collect())),
                    _ => match w {
                        "part:local" => {
                            given.local.insert(rel.to_owned());
                        }
                        "part:constant" => {
                            given.constants.insert(rel.to_owned());
                        }
                        "part:filter" => {
                            given.filters.insert(rel.to_owned());
                        }
                        _ => {}
                    },
                }
            }
            if !given.local.contains(rel) {
                given.causes.insert(rel.to_owned(), "cross-file where it is derived, another part".to_owned());
            }
        }
        any.then(|| ((0..self.rels.n as u32).filter(|&r| !self.rels.rules[r as usize].is_empty()).collect(), given))
    }

    /// `keys` over an edit of rules alone (decision 0385): `was` with the keys of `heads` (the edit's) made again,
    /// where each is derived before and after (so the derived relations, which the global key reads, are as they
    /// were). `None` otherwise.
    fn keys_over(&self, was: &Keys, heads: &BTreeSet<String>) -> Option<Keys> {
        let mut keys = was.clone();
        for rel in heads {
            let r = self.v.rel(rel)?.0;
            // Derived before: keyed, and not by its declaration (a base relation's key).
            let before = was.heads.get(rel).is_some_and(|&k| self.base_key(rel) != Some(k));
            if !self.rels.is_derived(r) || self.rels.rules[r as usize].is_empty() || !before {
                return None;
            }
            keys.heads.insert(rel.clone(), self.head_key(r));
        }
        keys.sources = self.source_keys();
        Some(keys)
    }

    /// The key `rel` would have as a base relation, where it is declared.
    fn base_key(&self, rel: &str) -> Option<u64> {
        self.v.decls().into_iter().find(|d| self.v.text(d.name()) == rel).map(|d| Self::decl_key(d.hash()))
    }

    /// A derived relation's key: its columns, whether it is an output, and its rules' hashes, in the program's order.
    /// An edit of the outputs alone makes again the place of the relations it made outputs or not, and their cone.
    fn head_key(&self, r: u32) -> u64 {
        let mut h = hasher();
        self.f.columns(self.name(r)).hash(&mut h);
        self.rels.output[r as usize].hash(&mut h);
        // Its qualifiers, which place it (`cross_file`, `staged`, `read_located`): an edit of a qualifier alone is a
        // change of the relation, its readers in the cone.
        let mut words = self.f.qualifiers_of(self.name(r));
        words.sort_unstable();
        words.hash(&mut h);
        for &k in &self.rels.rules[r as usize] {
            h.write_u64(self.rules[k].hash());
        }
        h.finish()
    }

    fn keys(&self) -> Keys {
        self.made.keys.get_or_init(|| self.keys_made()).clone()
    }

    /// `keys`, made.
    fn keys_made(&self) -> Keys {
        let mut g = hasher();
        // The inputs a split asks about: derived, facts, or a phase's exports.
        let mut inputs: Vec<&str> = self.f.inputs().filter(|i| self.f.derives(i) || self.fact(i) || crate::code_rule_dsl::logic::plan::phased::is_phased(i)).collect();
        inputs.sort_unstable();
        inputs.hash(&mut g);
        let mut facts: Vec<&str> = self.v.all_facts().into_iter().filter(|f| !f.about()).map(|f| self.v.text(f.name())).collect();
        facts.sort_unstable();
        facts.hash(&mut g);
        // The outputs: an output is never covered, staged or a guard's to hold (a part's fields set them alone).
        let mut outputs: Vec<&str> = (0..self.rels.n).filter(|&r| self.rels.output[r]).map(|r| self.name(r as u32)).collect();
        outputs.sort_unstable();
        outputs.hash(&mut g);
        // The `.about` rows: natives and lattices, and the rest, which the split does not read (a change there
        // splits whole, as a change of a native does).
        let mut about: Vector<u64> = self.v.about_facts().into_iter().map(|f| f.hash()).collect();
        about.sort_unstable();
        about.hash(&mut g);
        let mut heads: BTreeMap<String, u64> = BTreeMap::new();
        for r in 0..self.rels.n as u32 {
            if self.rels.is_derived(r) {
                heads.insert(self.name(r).to_owned(), self.head_key(r));
            }
        }
        // A base relation's declaration is its own key.
        for d in self.v.decls() {
            let rel = self.v.text(d.name());
            if !self.f.derives(rel) {
                heads.insert(rel.to_owned(), Self::decl_key(d.hash()));
            }
        }
        Keys { global: g.finish(), heads, sources: self.source_keys() }
    }

    /// Each lowering helper's readers (`Keys::sources`), by their heads.
    fn source_keys(&self) -> BTreeMap<String, Vec<String>> {
        (0..self.rels.n as u32)
            .filter(|&r| self.rels.is_derived(r) && super::made_by_lowering(self.name(r)))
            .map(|r| {
                let mut rs: Vec<String> = self.rels.reading(r).iter().map(|&k| self.name(self.rels.head[k]).to_owned()).collect();
                rs.sort_unstable();
                rs.dedup();
                (self.name(r).to_owned(), rs)
            })
            .collect()
    }

    /// A base relation's key: its declaration's.
    fn decl_key(decl: u64) -> u64 {
        let mut h = hasher();
        b"base".hash(&mut h);
        decl.hash(&mut h);
        h.finish()
    }

    /// A base relation's location columns: node columns, the document column (`document_column`: `node`, `doc`,
    /// `pkg`, `syntax_error`, `cpython_syntax_error`, the source text's, the path's, the guests') and `docof(n, d)`'s
    /// document.
    fn base_locations(&self, rel: &str) -> Vector<usize> {
        // An undeclared one (a tree axis before lowering declares it) has none of its own, as the tree's.
        // A line, a match and a token are locations as a node is (decision 0724 §3), and a typed read places as its
        // node counterpart does (`match_document(m, d)` as `docof(n, d)`).
        // A relation a Rust form makes (`.form`) is placed by its `doc` columns too: a cone's exit made by its executor
        // (decision 0766, `rf_doc_name(d, n)`) is each document's rows, as its rules' relation was.
        let mut columns: Vector<usize> = self.f.columns(rel).unwrap_or_default().iter().enumerate().filter(|(_, (_, t))| matches!(*t, "node" | "line" | "match" | "token" | "place")).map(|(i, _)| i).collect();
        if !rerail_rr::code_rule_dsl::logic::rr::document_rules::the_runs(rel) {
            let docs = self.docs.get_or_init(|| super::formed_docs(self.v));
            for &c in docs.get(rel).into_iter().flatten() {
                if !columns.contains(&c) {
                    columns.push(c);
                }
            }
        }
        let node_read = crate::code_rule_dsl::facts::core::counterpart(rel);
        if let Some(column) = document_column(node_read).filter(|c| !columns.contains(c)) {
            columns.push(column);
        }
        if node_read == "docof" && !columns.contains(&1) {
            columns.push(1);
        }
        // The tape's `tape(n, par, size, depth)` (the climbs' parent column, lower.rs `need_tape`) is declared over
        // numbers, but a node's parent is a node of its document: both are locations (decision 0267,
        // O-cold-seed-join).
        if rel == "tape" {
            for column in [0, 1] {
                if !columns.contains(&column) {
                    columns.push(column);
                }
            }
        }
        columns
    }

    /// A base relation's columns that place a rule's document (decision 0665): its locations (`base_locations`) and its
    /// path key (`path_key_column`).
    fn base_placing(&self, rel: &str) -> Vector<usize> {
        let mut columns = self.base_locations(rel);
        if let Some(c) = path_key_column(rel).filter(|c| !columns.contains(c)) {
            columns.push(c);
        }
        columns
    }

    /// Whether no rule reads a document: every relation a rule reads is derived, a fact, or an input with one value for
    /// the run (`run_constant`), and no rule matches an AST pattern or asks for the nearest of a node. Such a program
    /// reads an earlier phase's exports and the run's options at most, and reads at least one of them.
    fn reads_no_document(&self) -> bool {
        // Git's answers are the repository's rows (`phased::git::ANSWERS`), and the engine's grammar facts the run's
        // (`phased::source_languages::ENGINE`): a program reading them and its Git inputs alone (`git-root-tree.rerail`,
        // `git-inventory.rerail`) reads no document, nor does a native of such rows (its strings' match).
        use crate::code_rule_dsl::logic::plan::phased::{git, source_languages};
        let git_answer = |rel: &str| git::ANSWERS.contains(&rel) || source_languages::ENGINE.contains(&rel);
        let no_document = |rel: &str| self.f.derives(rel) || self.run_constant(rel) || (self.fact(rel) && !self.f.is_input(rel)) || git_answer(rel) || crate::code_rule_dsl::logic::rr::lower::TOOL_CALLS.contains(&rel);
        let mut phased = false;
        let none = self.f.natives().iter().all(|n| n.reads.iter().all(|&r| no_document(self.v.rel_name(r))))
            && self.rules.iter().flat_map(|r| r.body()).all(|l| match l.view() {
                L::Atom(a) | L::Agg { atom: a, .. } => {
                    let rel = self.v.rel_name(a.rel());
                    let constant = self.run_constant(rel);
                    // A coding agent's tool calls are the run's rows, no file's (`.scope tool_calls`), given as facts
                    // or as an input: a policy reading them reads no document.
                    let tool_call = crate::code_rule_dsl::logic::rr::lower::TOOL_CALLS.contains(&rel);
                    phased |= (constant && !option_input(rel)) || git_answer(rel) || tool_call;
                    no_document(rel)
                }
                L::Cmp { .. } => true,
                _ => false,
            });
        none && phased
    }

    /// The constant relations in `scope` (by flag): a greatest fixpoint, any other derived relation a constant where
    /// `prev` holds it (`split`).
    fn constants(&self, forms: &Forms<'_, 'v>, scope: &[bool], prev: Option<&[bool]>) -> Vec<bool> {
        let rels = &self.rels;
        let mut constant: Vec<bool> = (0..rels.n)
            .map(|r| {
                rels.is_derived(r as u32)
                    && match prev.filter(|_| !scope[r]) {
                        Some(p) => p[r],
                        None => rels.candidate[r],
                    }
            })
            .collect();
        let mut round: Vector<u32> = (0..rels.n as u32).filter(|&r| scope[r as usize] && constant[r as usize]).collect();
        while !round.is_empty() {
            let leaving: Vector<u32> = round.iter().copied().filter(|&r| !rels.rules[r as usize].iter().all(|&k| forms.get(k).reads_constants(rels, &constant))).collect();
            for &r in &leaving {
                constant[r as usize] = false;
            }
            round = rels.heads_reading(leaving.iter().copied(), |reader| constant[reader as usize]);
        }
        constant
    }

    /// The split's fixpoints (`split`, with its scope and the split before it): each relation's placing columns, its
    /// location columns among them, and its nullable location columns.
    fn columns(&self, forms: &Forms<'_, 'v>, in_scope: &[bool], prev: Option<&ById>) -> (Vec<Vector<usize>>, Vec<Vector<usize>>, Vec<Vector<usize>>) {
        let rels = &self.rels;
        let n = rels.n;
        let was = |r: usize| prev.filter(|_| !in_scope[r]);
        let rank = &self.tarjan().1;
        // The placing columns, the location columns and the nullable ones, found again with the nullable ones the last
        // round found: a rule testing a nullable column's variable set places it (`Form::set`, decision 0708). Each
        // round is sound, its nullable columns proven over placing columns at least the last round's, and the placing
        // and nullable columns together only grow, so the rounds end.
        let mut hint: Vec<Vector<usize>> = vec![Vector::new(); n];
        let tests_set = *self.made.tests_set.get_or_init(|| (0..self.rules.len()).any(|k| !forms.get(k).set.is_empty()));
        loop {
            // A derived relation's placing columns: those every rule fills from a location or a file's path (decision
            // 0665). The split places by these; what it publishes as locations is those filled from a location (`real`).
            let mut locs: Vec<Vector<usize>> = (0..n)
                .map(|r| {
                    if !rels.is_derived(r as u32) {
                        return Vector::new();
                    }
                    let kept = was(r).and_then(|p| p.locs[r].clone());
                    kept.unwrap_or_else(|| (0..self.f.width(self.name(r as u32))).collect())
                })
                .collect();
            settle(rank, (0..n as u32).filter(|&r| in_scope[r as usize]), |r| {
                let rules = &rels.rules[r as usize];
                let placed: Vec<Bits> = rules.iter().map(|&k| forms.get(k).placed_classes_set(rels, &locs, &hint)).collect();
                let kept: Vector<usize> = locs[r as usize].iter().copied().filter(|&c| rules.iter().zip(&placed).all(|(&k, p)| forms.get(k).head_placed_built(self.v, self.rules[k], c, p))).collect();
                let changed = kept != locs[r as usize];
                if changed {
                    locs[r as usize] = kept;
                }
                changed
            }, |r, emit| {
                for &k in &rels.reading[r as usize] {
                    emit(rels.head[k]);
                }
            });
            // The location columns among them: those every rule fills from a location alone (a node, a document), which a
            // row's document is read off. A column filled from a path somewhere is a path key (`FileLocal::path_keys`).
            let mut real: Vec<Vector<usize>> = (0..n)
                .map(|r| match was(r) {
                    Some(p) => p.real[r].clone(),
                    None => locs[r].clone(),
                })
                .collect();
            settle(rank, (0..n as u32).filter(|&r| in_scope[r as usize] && !real[r as usize].is_empty()).collect::<Vec<u32>>(), |r| {
                let rules = &rels.rules[r as usize];
                let placed: Vec<Bits> = rules
                    .iter()
                    .map(|&k| {
                        let mut p = forms.get(k).placed_classes_over(rels, &real, &rels.base_real);
                        forms.get(k).tested_set(rels, &hint, &mut p);
                        p
                    })
                    .collect();
                let kept: Vector<usize> = real[r as usize].iter().copied().filter(|&c| rules.iter().zip(&placed).all(|(&k, p)| forms.get(k).head_placed(self.rules[k], c, p))).collect();
                let changed = kept != real[r as usize];
                if changed {
                    real[r as usize] = kept;
                }
                changed
            }, |r, emit| {
                for &k in &rels.reading[r as usize] {
                    let h = rels.head[k];
                    if in_scope[h as usize] {
                        emit(h);
                    }
                }
            });
            // Nullable location columns (decision 0649): those every rule fills from a location (a location column, or a
            // nullable one read) or with `unset`, past the location columns.
            let mut nulls: Vec<Vector<usize>> = (0..n)
                .map(|r| {
                    if !rels.is_derived(r as u32) {
                        return Vector::new();
                    }
                    match was(r) {
                        Some(p) => p.nulls[r].clone(),
                        None => (0..self.f.width(self.name(r as u32))).filter(|c| !locs[r].contains(c)).collect(),
                    }
                })
                .collect();
            settle(rank, (0..n as u32).filter(|&r| in_scope[r as usize] && !nulls[r as usize].is_empty()).collect::<Vec<u32>>(), |r| {
                let rules = &rels.rules[r as usize];
                let placed: Vec<Bits> = rules.iter().map(|&k| forms.get(k).placed_or_null(rels, &locs, &nulls)).collect();
                let kept: Vector<usize> = nulls[r as usize].iter().copied().filter(|&c| rules.iter().zip(&placed).all(|(&k, p)| forms.get(k).head_placed_or_unset(self.rules[k], c, p))).collect();
                let changed = kept != nulls[r as usize];
                if changed {
                    nulls[r as usize] = kept;
                }
                changed
            }, |r, emit| {
                for &k in &rels.reading[r as usize] {
                    emit(rels.head[k]);
                }
            });
            if nulls == hint || !tests_set {
                return (locs, real, nulls);
            }
            hint = nulls;
        }
    }

    /// The split, computed for the derived relations in `scope` only (every one where `None`: the whole split), every
    /// other keeping its place in `prev`. That is exact when `scope` holds every relation whose rules changed since
    /// `prev` and every relation that reads one, transitively (`maintain`): a relation outside reads none inside, so its
    /// place in each fixpoint is what it was, and each fixpoint inside starts from the top with that boundary fixed.
    fn split(&self, scope: Option<&BTreeSet<u32>>, prev: Option<&FileLocal>) -> FileLocal {
        let before = prev.map(|f| ById::of(self, f));
        self.named(&self.split_ids(scope, before.as_ref(), None))
    }

    /// `split`, its fixpoints `made` where they are (a whole split's, `SplitColumns`: `scope` and `prev` none).
    fn split_ids(&self, scope: Option<&BTreeSet<u32>>, prev: Option<&ById>, made: Option<&SplitColumns>) -> ById {
        let rels = &self.rels;
        let n = rels.n;
        let in_scope: Vec<bool> = (0..n as u32).map(|r| rels.is_derived(r) && scope.is_none_or(|s| s.contains(&r))).collect();
        let was = |r: usize| prev.filter(|_| !in_scope[r]);
        let forms = Forms::new(self);
        let constant = self.constants(&forms, &in_scope, prev.map(|p| p.constant.as_slice()));
        let placeless: Vec<bool> = (0..n).map(|r| rels.fact[r] || constant[r] || rels.placeless_input[r] || rels.chunk_value[r] || rels.test[r]).collect();
        let own;
        let (locs, real, nulls) = match made.filter(|_| scope.is_none() && prev.is_none()) {
            Some(c) => (&c.locs, &c.real, &c.nulls),
            None => {
                own = self.columns(&forms, &in_scope, prev);
                (&own.0, &own.1, &own.2)
            }
        };
        let derived = || (0..n as u32).filter(|&r| rels.is_derived(r));
        // String filters (decision 0037).
        let mut filtering: Vec<bool> = (0..n)
            .map(|r| {
                rels.is_derived(r as u32) && was(r).is_none_or(|p| p.filtering[r])
            })
            .collect();
        let mut round: Vector<u32> = (0..n as u32).filter(|&r| in_scope[r as usize] && filtering[r as usize]).collect();
        while !round.is_empty() {
            let leaving: Vector<u32> = round.iter().copied().filter(|&r| !rels.rules[r as usize].iter().all(|&k| forms.get(k).filters(self.rules[k], rels, &filtering))).collect();
            for &r in &leaving {
                filtering[r as usize] = false;
            }
            round = rels.heads_reading(leaving.iter().copied(), |reader| filtering[reader as usize]);
        }
        let is_constant = |t: RelId| constant.get(t.0 as usize).copied().unwrap_or(false);
        let fact_not_input = |r: RelId| {
            let rel = self.v.rel_name(r);
            self.fact(rel) && !self.f.is_input(rel)
        };
        // A native relation is judged by its rules, which the lowering keeps beside it with its rows' shape (decision
        // 0652): a walk (`dfs_first`, `reach`, `components`) over edges of one document each stays in it, and one over
        // edges between documents is cross-file by its rules as any rule is. A function of strings (`match_all`, a
        // text test) is judged by its input (`functional`). Python's natives over a cross-file target are made in the
        // cross-file part.
        let cross_native = |rel: &str| {
            self.f.native(rel).is_some_and(|nat| match &nat.spec {
                ArchivedNativeSpec::PythonCandidates { targets, .. } => !is_constant(*targets) && !fact_not_input(*targets),
                ArchivedNativeSpec::Python { targets, .. } => targets.is_some_and(|t| !is_constant(t) && !fact_not_input(t)),
                _ => false,
            })
        };
        // Placement is declared (decision 0729): a relation declared `cross_file` is the cross part's, derived once over
        // every file, and so is what the lowering made of one (`rr_…` under it, `lowering_source_in`). One the cross part
        // reads back from its located form (`READ_LOCATED`, decision 0665) is a union of the chunks' rows. Nothing else
        // is placed by what its rules join: a per-file rule that joins two documents is a break of rule 3, which the
        // document rules' lints refuse at load (RR320–RR322).
        // A request (`load`, a lowering's `rr_file_req`, a language's) is asked in the cross part's fixpoint (decision
        // 0065 §2a), as core declares `load` `cross_file`: the lowering's requests are placed so too.
        let request = crate::code_rule_dsl::logic::rr::is_request;
        let declared = |rel: &str| self.f.qualified(rel, super::CROSS_FILE) || self.f.qualified(rel, super::READ_LOCATED) || request(rel);
        // A relation the lowering of a `cross_file` relation made is the cross part's, unless it is keyed by its document
        // (`_rr_dk`, decision 0729 rule 2): each row one document's, as the per-file relation it is made from. Taken as
        // the cross part's, `seen`'s keyed `rr_cx_from_name_rr_dk` held its import nodes there (decision 0677). Nor is a
        // context pass's relation (its guests' documents, its host's file), not made of the reader it is found through:
        // a staged relation reading a context's export leaves them per file. Nor is a relation that holds a node: a node is
        // its document's, never the cross part's (decision 0677), and a relation the lowering makes once for all of a
        // program's findings (`rr_placed_line`, a guest value's place, from each document's `guest_place`, `node` and
        // `doc`) is no one source's. Found through `violation`, declared `cross_file` when every finding is the run's,
        // it was the cross part's, and every diagnostic reading it with it: each refused for its node (`the data
        // layer is split with no node crossing`, by which reader was found first).
        let passes = self.made.passes.get_or_init(|| super::pass_names(self.v));
        let readers = |rel: &str| self.readers_of(rel);
        // Nor an existence read (`rr_any_…`, `phases::existence_reads`): each file's rows of the relation it reads at `_`,
        // their node dropped there, as decision 0677 asks. Found through a finding no file places (`PV2_051`'s
        // `!pv2_registered(_, v)`, a `cross_file` one), it was the cross part's, reading the nodes it drops.
        let existence = |rel: &str| rel.split_once(super::ANY).is_some_and(|(p, _)| p.is_empty() || p.ends_with('_'));
        let holds_node = |rel: &str| self.f.columns(rel).is_some_and(|c| c.iter().any(|(_, t)| *t == "node"));
        let lowered = |rel: &str| rel.contains("rr_") && super::document_column(rel).is_none() && !super::of_a_pass(passes, rel) && !holds_node(rel) && !existence(rel) && super::lowering_source_in(self.v, rel, &readers).is_some_and(|s| self.f.qualified(&s, super::CROSS_FILE));
        // A derived relation of values with stated facts besides its rules (`py_want("builtins")`): those rows are no
        // document's, so it is no union of one file's rows each (decision 0680).
        let stated = |r: usize| locs[r].is_empty() && self.fact(self.name(r as u32)) && !self.name(r as u32).starts_with(crate::code_rule_dsl::logic::plan::body::READER_DEMAND);
        // A base relation the run holds with no location (the tree's `file`, a load's `loaded`, a policy's own input) is
        // no document's, and lies in the cross part alone: a relation whose rule reads one is declared `cross_file`
        // (decision 0729 rule 3, RR323). One that is not is refused, never moved: the split places nothing by what its
        // rules read. An earlier phase's export is a route into a file (rule 4), and a string filter or a run constant
        // is folded before any part runs. A built-in (a function of strings, an axis of the document's tape) is evaluated
        // where it is read.
        let run_read = |k: usize| {
            forms.get(k).lits.iter().find_map(|l| match l {
                // A relation declared `cross_file` whose rules this run left none (an artifact missing) is still the cross
                // part's, empty, never the run's base relation.
                Lit::Read { rel: x, .. } if !rels.is_derived(*x) && !placeless[*x as usize] && rels.base_locs[*x as usize].is_empty() && !self.run_constant(self.name(*x)) && !crate::code_rule_dsl::logic::plan::phased::is_phased(self.name(*x)) && !self.evaluated(self.name(*x)) && !self.f.qualified(self.name(*x), super::CROSS_FILE) => Some(*x),
                _ => None,
            })
        };
        // Which derived relations read the run's values alone (`reads_doc` false): every rule of one reads only placeless
        // relations (the run's settings and options, an earlier phase's exports, constants, facts), base relations of no
        // location (a reader of one is declared `cross_file`, RR323) and others of these, and matches no AST pattern; one made natively reads what its
        // native reads, and one whose native reads nothing reads its document's tape (a pass's `kind`, `node`). The greatest such set: what it cannot show reads no
        // document is taken to read one.
        let mut native_reads: Vec<Option<Vec<u32>>> = vec![None; n];
        let mut native_readers: Vec<Vec<u32>> = vec![Vec::new(); n];
        for x in self.f.natives().iter() {
            let r = x.rel.0 as usize;
            if let Some(at) = native_reads.get_mut(r) {
                let dst = at.get_or_insert_with(Vec::new);
                for y in x.reads.iter() {
                    dst.push(y.0);
                    if let Some(nr) = native_readers.get_mut(y.0 as usize) {
                        nr.push(x.rel.0);
                    }
                }
            }
        }
        // A split carried from one by id finds these fixpoints over its scope alone, each relation outside it as the
        // last split found it; one carried from a split by name, which holds none of them, finds them whole.
        let exact = prev.and_then(|p| p.exact.as_ref());
        let kept = |r: usize| exact.filter(|_| !in_scope[r]);
        let moves = |r: usize| exact.is_none() || in_scope[r];
        let mut run_only: Vec<bool> = (0..n)
            .map(|r| match kept(r) {
                Some(e) => e.run_only[r],
                None => rels.is_derived(r as u32) && match &native_reads[r] { Some(x) => !x.is_empty(), None => !rels.rules[r].is_empty() },
            })
            .collect();
        let mut round: Vector<u32> = (0..n as u32).filter(|&r| run_only[r as usize] && moves(r as usize)).collect();
        while !round.is_empty() {
            let leaving: Vector<u32> = round
                .iter()
                .copied()
                .filter(|&r| {
                    let r = r as usize;
                    if !run_only[r] || !moves(r) {
                        return false;
                    }
                    let off = |x: u32| !placeless[x as usize] && if rels.is_derived(x) { !run_only[x as usize] } else { !rels.base_locs[x as usize].is_empty() };
                    native_reads[r].as_ref().is_some_and(|x| x.iter().any(|&y| off(y)))
                        || rels.rules[r].iter().any(|&k| {
                            forms.get(k).lits.iter().any(|l| match l {
                                Lit::Read { rel: x, .. } => off(*x),
                                Lit::Ast(_) | Lit::Nearest(..) => true,
                                _ => false,
                            })
                        })
                })
                .collect();
            if leaving.is_empty() {
                break;
            }
            for &r in &leaving {
                run_only[r as usize] = false;
            }
            let mut next = rels.heads_reading(leaving.iter().copied(), |h| run_only[h as usize] && moves(h as usize));
            for &r in &leaving {
                for &nr in &native_readers[r as usize] {
                    if run_only[nr as usize] && moves(nr as usize) {
                        next.push(nr);
                    }
                }
            }
            round = next;
        }
        // A rule of the run's values alone is a run constant, folded before any part runs; one that joins them with a
        // document's rows (a read of no run value, an AST pattern) breaks rule 3 (RR323).
        let joins_doc = |k: usize| {
            let off = |x: u32| !placeless[x as usize] && if rels.is_derived(x) { !run_only[x as usize] } else { !rels.base_locs[x as usize].is_empty() };
            forms.get(k).lits.iter().any(|l| match l {
                Lit::Read { rel: x, .. } => off(*x),
                Lit::Ast(_) | Lit::Nearest(..) => true,
                _ => false,
            })
        };
        // A program that reads no document (a `.scope tool_calls` policy) is the cross part's whole (`no_document`).
        let reads_documents = !self.reads_no_document();
        // A callable's request (`R__call(d, k..) :- the reader's body, H(k, d)`) is asked of the file its router names:
        // its router's read is its route (rule 4, decision 0725), no read of the run.
        let callables = self.made.callables.get_or_init(|| {
            crate::code_rule_dsl::logic::program_image::fields::ProgramFields::setting_values(self.v, "callable").iter().filter_map(|t| t.split_whitespace().next().map(|r| format!("{r}__call"))).collect()
        });
        // Precompute `cross_native` and `lowered` once per derived relation (avoiding 3x recomputation & reader vec allocs).
        let is_cross_native: Vec<bool> = (0..n as u32).map(|r| rels.is_derived(r) && cross_native(self.name(r))).collect();
        let is_lowered: Vec<bool> = (0..n as u32).map(|r| rels.is_derived(r) && lowered(self.name(r))).collect();
        // What rule 3 asks no declaration of: a relation whose placement is declared, lowered or native, a staged one,
        // a callable's request and a stage's probe (decision 0709 §3: the values a file's reader of a stage fixes, its
        // route).
        let checked = |r: u32| {
            let rel = self.name(r);
            reads_documents
                && in_scope[r as usize]
                && !filtering[r as usize]
                && !constant[r as usize]
                && !is_cross_native[r as usize]
                && !declared(rel)
                && !is_lowered[r as usize]
                && !self.f.qualified(rel, super::STAGED)
                && !callables.contains(rel)
                && !rel.starts_with(crate::code_rule_dsl::logic::plan::phased::PROBE)
        };
        let mut breaks: Vec<Option<String>> = vec![None; n];
        for r in derived().filter(|&r| checked(r)) {
            breaks[r as usize] = rels.rules[r as usize].iter().filter(|&&k| joins_doc(k)).find_map(|&k| run_read(k)).map(|x| {
                format!("RR323: `{}`, a per-file relation, reads `{}`, the run's relation of no document, whose rows lie in the cross part alone: declare `{}` `cross_file` (decision 0729 rule 3)", self.name(r), self.name(x), self.name(r))
            });
        }
        let reads_doc: Vec<bool> = run_only.iter().map(|x| !x).collect();
        // The run placement (7c9d1b7418): an output whose rules read no document is the run's, one set of rows, made once
        // in the cross part. Per file, each part would hold its own copy and a run of no files none (`select(x) :-
        // values(x), !order(x, _)`, its facts shared with another relation's as a class, was empty). Nothing is declared
        // for it. A text relation's rows are each file's whose text holds the string (`value_type(v, t)`, of no location
        // column): a reader of one reads its documents. The run's relations of no location (a load's answers, a
        // configuration's rows) are no document's. An output of constants alone is so too: the cross part derives and
        // writes it (`run_values`).
        let mut of_run: Vec<bool> = (0..n).map(|r| kept(r).map_or(run_only[r], |e| e.of_run[r])).collect();
        let mut round: Vector<u32> = (0..n as u32).filter(|&r| of_run[r as usize] && moves(r as usize)).collect();
        while !round.is_empty() {
            let leaving: Vector<u32> = round
                .iter()
                .copied()
                .filter(|&r| {
                    let r = r as usize;
                    if !of_run[r] || !moves(r) {
                        return false;
                    }
                    let off = |x: u32| if rels.is_derived(x) { !of_run[x as usize] } else { rels.text[x as usize].is_some() };
                    native_reads[r].as_ref().is_some_and(|x| x.iter().any(|&y| off(y)))
                        || rels.rules[r].iter().any(|&k| forms.get(k).lits.iter().any(|l| matches!(l, Lit::Read { rel: x, .. } if off(*x))))
                })
                .collect();
            if leaving.is_empty() {
                break;
            }
            for &r in &leaving {
                of_run[r as usize] = false;
            }
            let mut next = rels.heads_reading(leaving.iter().copied(), |h| of_run[h as usize] && moves(h as usize));
            for &r in &leaving {
                for &nr in &native_readers[r as usize] {
                    if of_run[nr as usize] && moves(nr as usize) {
                        next.push(nr);
                    }
                }
            }
            round = next;
        }
        let run_output = |r: usize| rels.is_derived(r as u32) && rels.output[r] && of_run[r] && !rels.rules[r].is_empty();
        let mut local_now: Vec<bool> = (0..n)
            .map(|r| {
                let rel = self.name(r as u32);
                rels.is_derived(r as u32)
                    && match was(r) {
                        Some(p) => p.local[r],
                        None => !is_cross_native[r] && !declared(rel) && !is_lowered[r] && !stated(r) && !run_output(r),
                    }
            })
            .collect();
        let mut causes: Vec<Option<String>> = (0..n as u32)
            .map(|r| {
                if !rels.is_derived(r) {
                    return None;
                }
                let rel = self.name(r);
                match was(r as usize) {
                    Some(p) => p.causes[r as usize].clone(),
                    None if is_cross_native[r as usize] => Some("made natively".to_owned()),
                    None if self.f.qualified(rel, super::READ_LOCATED) => Some("read back from its located form (`locate`)".to_owned()),
                    None if self.f.qualified(rel, super::CROSS_FILE) => Some("declared `cross_file`".to_owned()),
                    None if request(rel) => Some("a request, asked in the cross part's fixpoint (decision 0065 §2a)".to_owned()),
                    None if is_lowered[r as usize] => Some("made by the lowering of a relation declared `cross_file`".to_owned()),
                    None if stated(r as usize) => Some("its stated facts name no document".to_owned()),
                    None if run_output(r as usize) => Some("an output that reads no document: the run's, made once".to_owned()),
                    None => None,
                }
            })
            .collect();
        // A rule reading a cross-file relation's rows is the cross part's too: it follows what it reads, to the fixed point.
        // A relation a stage made (decision 0709) is no derived relation here but a placeless input (`Program::without`).
        // One declared `staged` that no stage made (a phase of rounds, a refused stage) is the union of every file's rows
        // (decision 0729 rule 4): its clauses reading no cross-file relation run in each file, and its readers read
        // every file's rows, so they are the cross part's (`tsx_names`' `target` reads `resolve_base`; a file rebuilt
        // alone held its own modules only).
        let staged_flags = self.staged_flags();
        let staged = |x: u32| staged_flags[x as usize];
        // One declared `staged` that no stage made and that reads no document's rows (`sl_suffix`, of the run's grammar
        // table) is the run's: no file holds a row of it (phase 1 runs before any file is a document), so it is made in
        // the cross part, as its stage's cross part would have made it.
        for r in derived() {
            let i = r as usize;
            if !(staged(r) && !reads_doc[i] && !constant[i]) {
                continue;
            }
            let cause = || "declared `staged`, made by no stage, and reads no document's rows: the run's, made in the cross part".to_owned();
            match was(i) {
                None if in_scope[i] && local_now[i] => {
                    local_now[i] = false;
                    causes[i] = Some(cause());
                }
                // One a wave left out, in the cross part before: its cause is this one, as a whole split gives it,
                // not what it read before the edit (`py_qrest`'s "reads cross-file py_want" over `retain`'s edit).
                Some(p) if !p.local[i] => causes[i] = Some(cause()),
                _ => {}
            }
        }
        // A relation's cause names the read the walk below reached it by first, and the next cause follows from that
        // one's, to a cause of its own (`node_crossings`), so the walk's order is the causes'. A carried split walks
        // from the same start as a whole one: a relation out of the scope that was cross-file by what it read starts
        // per file, its cause dropped, and the walk, over the scope and these, finds it again by the read a whole split
        // finds (one it does not find has changed its place, which the next wave of `maintain` takes in). Started from
        // it cross-file, the walk reached its readers in the scope through it, where a whole split reached them through
        // another read (`violation`'s "reads cross-file p3_rr_place_BEI", where a whole split gave
        // `p12_rr_place_EAGER_ALLOWLIST`, after `existence_reads`' rewrite of a few rules).
        let mut walk: Vec<bool> = in_scope.clone();
        if prev.is_some() {
            for r in derived().map(|r| r as usize) {
                if !in_scope[r] && !local_now[r] && causes[r].as_deref().is_some_and(walked) {
                    local_now[r] = true;
                    walk[r] = true;
                    causes[r] = None;
                }
            }
        }
        let mut round: Vector<u32> = derived().filter(|&r| !local_now[r as usize] || staged(r)).collect();
        while !round.is_empty() {
            let mut next: Vector<u32> = Vector::new();
            for &x in &round {
                for &k in rels.reading(x) {
                    let h = rels.head[k];
                    // A relation explicitly declared `cross_file` (not `staged`) runs in the cross part even if its
                    // rules read only settings/constants (e.g. a scoped `@place` finding reading `file`): its readers
                    // follow it there so a run with zero files in scope still evaluates its findings.
                    let explicit_cross = !local_now[x as usize] && !staged(x) && self.f.qualified(self.name(x), super::CROSS_FILE);
                    if walk[h as usize] && local_now[h as usize] && (!placeless[x as usize] || explicit_cross) {
                        local_now[h as usize] = false;
                        if causes[h as usize].is_none() {
                            causes[h as usize] = Some(match local_now[x as usize] {
                                true => format!("reads {}{STAGED_READ}", self.name(x)),
                                false => format!("{CROSS_READ}{}", self.name(x)),
                            });
                        }
                        next.push(h);
                    }
                }
            }
            round = next;
        }
        // An output among them is a constant's alone (an output of the run's values otherwise breaks rule 3, above).
        let run_value: Vec<bool> = (0..n).map(|r| rels.is_derived(r as u32) && local_now[r] && !reads_doc[r] && (!rels.output[r] || constant[r]) && real[r].is_empty()).collect();
        let none: Vec<bool> = vec![false; n];
        let keyed: Vec<Option<u32>> = vec![None; n];
        let placeless_or_input: Vec<bool> = (0..n).map(|r| placeless[r] || (!rels.is_derived(r as u32) && rels.base_locs[r].is_empty())).collect();
        // The relations one document's in every row (`row_documents`): assumed of each, and given up where a rule does not
        // place one document through reads of such relations, as `local_now` is but for where a relation is derived. One
        // with a single location column (a native's too, `sym_at(n, q)`) is so whatever makes it.
        let single = |r: u32| locs[r as usize].len() <= 1;
        let mut one_row: Vec<bool> = (0..n)
            .map(|r| match kept(r) {
                Some(e) => e.one_row[r],
                None => rels.is_derived(r as u32) && (single(r as u32) || !cross_native(self.name(r as u32))),
            })
            .collect();
        let mut round: Vector<u32> = derived().filter(|&r| moves(r as usize)).collect();
        while !round.is_empty() {
            let leaving: Vector<u32> = round
                .iter()
                .copied()
                .filter(|&r| one_row[r as usize] && !single(r) && !rels.rules[r as usize].iter().all(|&k| forms.get(k).one_document(r, rels, &placeless_or_input, &one_row, &filtering, &none, locs, nulls, &local_now, &keyed, &|_, _| false)))
                .collect();
            for &r in &leaving {
                one_row[r as usize] = false;
            }
            round = rels.heads_reading(leaving.into_iter(), |h| one_row[h as usize]);
        }
        // Their location columns alone (decision 0665): a demand ties two by `@doc`.
        let row_doc: Vec<bool> = (0..n).map(|r| rels.is_derived(r as u32) && one_row[r] && real[r].len() > 1).collect();
        ById {
            derived: (0..n).map(|r| rels.is_derived(r as u32)).collect(),
            constant,
            filtering,
            local: local_now,
            locs: locs.iter().cloned().map(Some).collect(),
            real: real.clone(),
            nulls: nulls.clone(),
            causes,
            breaks,
            run_value,
            row_doc,
            exact: Some(Exact { run_only, of_run, one_row }),
        }
    }

    /// A split by id (`split_ids`) by name, its same-document columns and keys made (`finish`): once a split, never a
    /// carried split's wave.
    fn named(&self, ids: &ById) -> FileLocal {
        let rels = &self.rels;
        let derived = || (0..rels.n as u32).filter(|&r| rels.is_derived(r)).map(|r| (r as usize, self.name(r)));
        let set = |of: &[bool]| -> BTreeSet<String> { derived().filter(|&(r, _)| of[r]).map(|(_, x)| x.to_owned()).collect() };
        let split = FileLocal {
            local: set(&ids.local),
            constants: set(&ids.constant),
            filters: set(&ids.filtering),
            run_values: set(&ids.run_value),
            // The split places by the placing columns; it publishes those filled from a location (decision 0665).
            locations: derived().map(|(r, x)| (x.to_owned(), ids.real[r].clone())).collect(),
            nullable: derived().filter(|&(r, _)| !ids.nulls[r].is_empty()).map(|(r, x)| (x.to_owned(), ids.nulls[r].clone())).collect(),
            row_documents: derived().filter(|&(r, _)| ids.row_doc[r]).map(|(r, x)| (x.to_owned(), ids.real[r].clone())).collect(),
            causes: derived().filter_map(|(r, x)| ids.causes[r].clone().map(|c| (x.to_owned(), c))).collect(),
            breaks: derived().filter_map(|(r, x)| ids.breaks[r].clone().map(|c| (x.to_owned(), c))).collect(),
            placing_extra: derived()
                .filter_map(|(r, x)| ids.locs[r].as_ref().filter(|l| **l != ids.real[r]).map(|l| (x.to_owned(), l.clone())))
                .collect(),
            ..Default::default()
        };
        self.finish(split, self.keys())
    }
}

/// A term of a reader as `maps_exact` binds a rule's variables to it: a class of its variables, or a constant.
#[derive(Clone, Copy, PartialEq)]
enum MapT {
    Var(u32),
    Int(i64),
    Str(u32),
}

impl MapT {
    fn of(qc: &[u32], t: TermRef<'_>) -> Option<MapT> {
        match t {
            TermRef::Var(s) => Some(MapT::Var(qc[s.0 as usize])),
            TermRef::Int(i) => Some(MapT::Int(i)),
            TermRef::Str(a) => Some(MapT::Str(a.0)),
            _ => None,
        }
    }
}

/// A value a rule's head column takes in its reader (`maps`): a class of the reader's variables, or a constant.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Bound {
    Var(u32),
    Int(i64),
    Str(u32),
    Branded(crate::code_rule_dsl::logic::front::Branded),
    /// A value of a row held in the reader's chunk (`Held`), none of the reader's terms: one per value made.
    Made(u32),
}

impl Bound {
    /// A reader's term as a bound value, its variables by class (`qc`); `None` for `_` and a call.
    fn of(t: TermRef<'_>, qc: &[u32]) -> Option<Bound> {
        match t {
            TermRef::Var(s) => Some(Bound::Var(qc[s.0 as usize])),
            TermRef::Int(i) => Some(Bound::Int(i)),
            TermRef::Str(a) => Some(Bound::Str(a.0)),
            TermRef::Branded(b) => Some(Bound::Branded(b)),
            _ => None,
        }
    }
}

/// A row a reader holds in its own document, by relation, its columns as bound values (`None` where unknown): one it
/// reads, or one a row it reads implies (`Program::targets_of`).
type Target = (u32, Vec<Option<Bound>>);

/// The rows a reader's chunk holds, as `maps` asks one reader (decision 0708): the reader's targets
/// (`Program::targets_of`), then, while a rule is asked, each row of a view of values it read through at values the
/// chunk holds (the view's rows there are the chunk's), its other values made (`Bound::Made`).
struct Held {
    rows: std::cell::RefCell<Vec<Target>>,
    tests: Vec<Test>,
    made: std::cell::Cell<u32>,
}

impl Held {
    fn of((rows, tests): (Vec<Target>, Vec<Test>)) -> Held {
        Held { rows: std::cell::RefCell::new(rows), tests, made: std::cell::Cell::new(0) }
    }
}

/// A test a reader holds (a comparison, a negated read), as its shape (`test_shape`) and its leaves as bound values:
/// a rule's test on a value only a mapped read binds is found among them (`maps_in`, decision 0708).
type Test = (String, Vec<Option<Bound>>);

/// What passes between a split's parts (`assemble`), read from the version, `local` the file-local relations: the
/// exports, the base relations the cross-file part reads (and those it decodes), and the file-local relations it
/// derives itself from a stored input (`projected`). Names alone: no part is made.
pub(super) struct Crossing {
    pub(super) exports: Vec<String>,
    pub(super) base_read: Vec<String>,
    pub(super) base: Vec<String>,
    pub(super) projected: BTreeSet<String>,
}

/// Whether rule `r` reads a node's text or value by a function (`syntax::NODE_READS`, `t = @rr_node_text_any(v)`), in
/// its body or its head (`len(n, @text_len(n)) :- …`): a read of the long-text nodes' binding
/// (`syntax::LONG_TEXT_NODES`), which holds the batch the node is read from. Read in the head alone, the binding was
/// never made and the read answered nothing. A read of a node path's base text alone (`vtab::PATH_ATOM_READS`,
/// `@path_file(p)`) reads no node: a function of the path's atom.
pub fn reads_a_node(v: &Version, r: RuleRef<'_>) -> bool {
    fn calls(v: &Version, t: TermRef<'_>) -> bool {
        match t {
            TermRef::Call(f, mut args) => {
                let f = v.text(f);
                (crate::code_rule_dsl::facts::vtab::syntax::NODE_READS.contains(&f) && !crate::code_rule_dsl::facts::vtab::syntax::PATH_ATOM_READS.contains(&f)) || args.any(|a| calls(v, a))
            }
            _ => false,
        }
    }
    r.head().args().any(|t| calls(v, t))
        || r.body().any(|l| match l.view() {
            L::Cmp { l, r, .. } => calls(v, l) || calls(v, r),
            _ => false,
        })
}

pub(super) fn crossing(v: &Version, f: Fields<'_>, local: &BTreeSet<String>, views: &BTreeSet<String>) -> Crossing {
    let is_local = |rel: &str| local.contains(rel);
    let head = |r: &RuleRef<'_>| v.rel_name(r.head().rel());
    // A rule's reads: its atoms', by relation id, each named once (a name made per atom read, twice over the rules,
    // was 5 ms of a warm run); and the long-text nodes' binding where it reads a node's text or value
    // (`syntax::NODE_READS`: the binding holds the batch every node read goes through, the corpus batch's in the
    // cross-file part).
    let read = |keep: &dyn Fn(&str) -> bool| -> BTreeSet<String> {
        let ids: std::collections::HashSet<_> = v.rules().filter(|r| keep(head(r))).flat_map(|r| r.reads().map(|a| a.rel())).collect();
        let mut names: BTreeSet<String> = ids.into_iter().map(|r| v.rel_name(r).to_owned()).collect();
        if v.rules().filter(|r| keep(head(r))).any(|r| reads_a_node(v, r)) {
            names.insert(crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES.to_owned());
        }
        names
    };
    let cross_reads = read(&|h| !is_local(h));
    let projection = |rel: &str| {
        let Some(id) = v.rel(rel) else { return false };
        let mut rules = v.heads(id).peekable();
        rules.peek().is_some()
            && !f.lattice(rel)
            && rules.all(|r| {
                let mut body = r.body();
                // Only a run constant's (an option, a setting, an earlier phase's export): a projection of a
                // document's facts (`mod_doc(d, m) :- doc(d, _, m)`, a matcher's `rr_ast_<k>`) derived again there read
                // the corpus batch, every file's rows (decision 0727: the cross part reads no base relation). It is
                // exported from its files instead, as a load answers the cone of requests' reads (decision 0065 §2a).
                match (body.next().map(|l| l.view()), body.next()) {
                    (Some(L::Atom(a)), None) => {
                        let input = v.rel_name(a.rel());
                        !a.neg() && f.is_input(input) && super::run_constant_fields(&f, input)
                    }
                    _ => false,
                }
            })
    };
    // A part's relation a cross-file rule of another part reads (decision 0345 stage 2) is read cross-file here too.
    let elsewhere = |rel: &str| f.qualified(rel, crate::code_rule_dsl::logic::plan::fields::PART_CROSS_READ);
    let mut projected: BTreeSet<String> = cross_reads.iter().map(String::as_str).chain(local.iter().map(String::as_str).filter(|r| elsewhere(r))).filter(|r| is_local(r) && projection(r)).map(str::to_owned).collect();
    // A guard (`STRATEGY`: a pair cache's `small`) chooses how its readers are evaluated, not their rows, and a chunk's
    // is the chunk's choice. The cross-file part reading one derives its own, and the relations it guards that it
    // reads (the pairs), from the factors it reads: an export of a guard names no document, and `locate` would move
    // it with every reader (decision 0708).
    let strategy = |rel: &str| is_local(rel) && f.qualified(rel, super::STRATEGY);
    let guards = |rel: &str| v.rel(rel).is_some_and(|id| v.heads(id).any(|r| r.body().any(|l| l.atom().is_some_and(|a| !a.neg() && strategy(v.rel_name(a.rel()))))));
    let guarded: Vec<&str> = cross_reads.iter().map(String::as_str).filter(|r| is_local(r) && !strategy(r) && guards(r)).collect();
    let own_guards: Vec<&str> = cross_reads
        .iter()
        .map(String::as_str)
        .chain(guarded.iter().flat_map(|g| v.rel(g).into_iter().flat_map(|id| v.heads(id).flat_map(|r| r.reads().map(|a| v.rel_name(a.rel())).collect::<Vec<_>>()))))
        .filter(|r| strategy(r))
        .collect();
    projected.extend(guarded.iter().chain(&own_guards).map(|r| (*r).to_owned()));
    // A covered view of values (`FileLocal::views`) a cross-file rule reads is the cross part's own too, derived there
    // over every file's rows as the whole program derives it, with the views its rules read and the natives read at
    // values (`match_all`'s, a rank's) over them: their rows name no document, so they cannot be handed on (decision
    // 0708). Each chunk keeps its own for its readers.
    let native_reads = |rel: &str| -> Vec<String> { f.natives().iter().filter(|n| v.rel_name(n.rel) == rel).flat_map(|n| n.reads.iter()).map(|&r| v.rel_name(r).to_owned()).collect() };
    let at_values = |rel: &str| {
        let reads = native_reads(rel);
        f.native(rel).is_some_and(|n| matches!(n.spec, ArchivedNativeSpec::MatchAll { .. } | ArchivedNativeSpec::Rank { .. })) && !reads.is_empty() && reads.iter().all(|r| views.contains(r))
    };
    // Not one whose rules read a node (`pt_aclosed_l_0` over `kind`, `field`) or a base relation (`mod_doc(d, m) :-
    // doc(d, _, m)`): derived in the cross part, it read every file's nodes or facts there (decision 0727: no node
    // reaches the cross part, and the cross part reads no base relation). Its rows are its files', handed on as an
    // export, through its located form. A run constant (an option, a setting, an earlier phase's export) is no file's.
    let holds_node = |rel: &str| f.columns(rel).is_some_and(|c| c.iter().any(|(_, t)| super::node_crossings::NODE_TYPES.contains(t)));
    let inputs: BTreeSet<&str> = f.inputs().collect();
    let base = |rel: &str| inputs.contains(rel) && !(super::run_stated(rel) || super::setting_of_fields(&f, rel).is_some() || crate::code_rule_dsl::logic::plan::phased::is_phased(rel));
    let reads_nodes = |rel: &str| v.rel(rel).is_some_and(|id| v.heads(id).any(|r| r.reads().any(|a| holds_node(v.rel_name(a.rel())) || base(v.rel_name(a.rel())))));
    let view = |rel: &str| is_local(rel) && (views.contains(rel) || at_values(rel)) && !reads_nodes(rel);
    // An output that is a view (a constant's, `FileLocal::run_values`) is the cross part's own, and it writes it
    // (`assemble`): one set of rows for the run, whether or not the run loads a file.
    let mut work: Vec<String> = cross_reads.iter().filter(|r| view(r)).cloned().chain(f.outputs().filter(|o| view(o)).map(str::to_owned)).collect();
    while let Some(x) = work.pop() {
        if !projected.insert(x.clone()) {
            continue;
        }
        let reads: Vec<String> = v.rel(&x).into_iter().flat_map(|id| v.heads(id).flat_map(|r| r.reads().map(|a| v.rel_name(a.rel()).to_owned()).collect::<Vec<_>>())).chain(native_reads(&x)).collect();
        for y in reads {
            if !projected.contains(&y) && view(&y) {
                work.push(y);
            }
        }
    }
    let in_cross = |rel: &str| !is_local(rel) || projected.contains(rel);
    let mut cross_reads = read(&|h| in_cross(h));
    cross_reads.extend(f.natives().iter().filter(|n| in_cross(v.rel_name(n.rel))).flat_map(|n| n.reads.iter()).map(|&r| v.rel_name(r).to_owned()));
    cross_reads.extend(local.iter().filter(|r| elsewhere(r)).cloned());
    let exports: Vec<String> = cross_reads.iter().filter(|r| is_local(r) && !projected.contains(*r)).cloned().collect();
    let base_read: Vec<String> = f.inputs().filter(|i| cross_reads.contains(*i)).map(str::to_owned).collect();
    // What the cross part reads, and no more: a finding's place is made in its node's file (decision 0727), so `node`
    // and `doc` are not bound to decode it.
    let base = base_read.clone();
    Crossing { exports, base_read, base, projected }
}

/// Whether `rule` never holds, whatever the facts: a comparison of two constants that is false (`-1 != -1`, where
/// `unset(x)` made `x` the empty value in a rule whose other branch tests `!unset(x)`), or a positive read of a base
/// relation at the empty value -1 in a column that places a document (`kind(-1, "none")`): no document's row holds
/// it. `placing` is a base relation's placing columns (empty for a derived one). Such a rule makes no row, so it places
/// nothing: it is per-file, and its relation's places are its other rules' (decision 0652; before decision 0677's
/// fix 2 such a rule's reading of `sym_of` made it cross-file, which hid it).
fn never_holds(v: &Version, rule: &RuleRef<'_>, placing: impl Fn(RelId) -> Vector<usize>) -> bool {
    const UNSET: i64 = crate::code_rule_dsl::logic::rr::lower::UNSET;
    rule.body().any(|l| match l.view() {
        L::Cmp { l: TermRef::Int(a), op, r: TermRef::Int(b) } => !match op {
            CmpOp::Eq => a == b,
            CmpOp::Ne => a != b,
            CmpOp::Lt => a < b,
            CmpOp::Le => a <= b,
            CmpOp::Gt => a > b,
            CmpOp::Ge => a >= b,
        },
        // But where the column holds it (`Rels::never_unset`): the tape's parent column at a root (decision 0709's
        // `a_read_at_unset_of_a_location_reads_no_document`: `tape(m, -1, _, _)` is any file's root).
        L::Atom(a) if !a.neg() => placing(a.rel()).iter().any(|&c| matches!(a.args().nth(c), Some(TermRef::Int(UNSET))) && Rels::never_unset(v.rel_name(a.rel()), c)),
        _ => false,
    })
}

/// A split's relations by `RelId`: what the split asks of each, asked once.
struct Rels<'v> {
    n: usize,
    derived_count: usize,
    derived: Vec<bool>,
    fact: Vec<bool>,
    placeless_input: Vec<bool>,
    chunk_value: Vec<bool>,
    test: Vec<bool>,
    /// Placed where its inputs are, and read as a test is where it is per-file: a native function of strings
    /// (`match_all`), or a relation that chooses its readers' evaluation, not their rows (`STRATEGY`).
    functional: Vec<bool>,
    text: Vec<Option<&'static [usize]>>,
    /// A base relation's columns that place its document: its locations and its path key (`Program::base_placing`).
    base_locs: Vec<Vector<usize>>,
    /// Its locations alone (`Program::base_locations`): what a row's document is read off.
    base_real: Vec<Vector<usize>>,
    candidate: Vec<bool>,
    output: Vec<bool>,
    /// A located form `locate` made (`super::LOCATED_FORM`, `q_at(d, …)`): the relation whose rows it holds, each with
    /// its document (decision 0680).
    twin_of: Vec<Option<u32>>,
    /// A derived relation's rules, by index in the program's order: those that can hold (`never_holds`), which alone say where
    /// its rows are.
    rules: Vec<Vector<usize>>,
    /// Each rule that never holds (`never_holds`): it makes no row, so it is per-file.
    never: Vec<bool>,
    /// The rules reading each relation, by index, each once, in order.
    reading: Vec<Vector<usize>>,
    /// Each rule's head.
    head: Vector<u32>,
    /// The tape's relation, whose parent column holds `unset` at a root.
    tape: Option<u32>,
    _v: std::marker::PhantomData<&'v ()>,
}

impl<'v> Rels<'v> {
    /// Whether a location column of `rel` never holds `unset` (-1): every one but the tape's parent column, whose root's
    /// parent is -1. A derived relation's nullable columns (decision 0649) are not its locations.
    fn never_unset(rel: &str, c: usize) -> bool {
        rel != "tape" || c != 1
    }

    /// Whether a read is at `unset` in one of its relation's location columns that never holds it: it matches no row
    /// of any document, so it reads none (a test, empty in every file). The patterns' lowering writes such reads for a
    /// metavariable a branch leaves unbound (`unset(T)`, then `kind(T, "none")`; `!file_descriptor(S)`).
    fn at_unset(&self, r: u32, unset: &[bool], locs: &[Vector<usize>]) -> bool {
        let columns = if self.is_derived(r) { &locs[r as usize] } else { &self.base_real[r as usize] };
        columns.iter().any(|&c| unset.get(c).copied().unwrap_or(false) && (Some(r) != self.tape || c != 1))
    }

    fn of(v: &'v Version, f: Fields<'v>, rules: &[RuleRef<'v>], staged: &BTreeSet<String>) -> Rels<'v> {
        let n = v.rel_end() as usize;
        let mut derived = vec![false; n];
        let mut by_head: Vec<Vector<usize>> = vec![Vector::new(); n];
        let mut reading: Vec<Vector<usize>> = vec![Vector::new(); n];
        let mut read = vec![false; n];
        let head: Vector<u32> = rules.iter().map(|r| r.head().rel().0).collect();
        for (k, r) in rules.iter().enumerate() {
            let h = head[k] as usize;
            derived[h] = true;
            by_head[h].push(k);
            for a in r.reads() {
                let at = a.rel().0 as usize;
                read[at] = true;
                if reading[at].last() != Some(&k) {
                    reading[at].push(k);
                }
            }
        }
        // A dead rule's head is derived, by no rule the split reads (`dead`).
        for r in v.rules().filter(|r| dead(v, *r) && !staged.contains(v.rel_name(r.head().rel()))) {
            derived[r.head().rel().0 as usize] = true;
        }
        let p = Program { v, f, rules: Vec::new(), rels: Rels::empty(), holds: Default::default(), docs: Default::default(), shared: None, alone: None, made: Default::default() };
        let name = |r: usize| v.rel_name(RelId(r as u32));
        // A part's relation another part derives is derived (`fields::GIVEN`), by no rule here.
        for (r, d) in derived.iter_mut().enumerate() {
            if !*d && read[r] && f.given(name(r)) {
                *d = true;
            }
        }
        let base = |r: usize| !derived[r] && read[r];
        let never: Vec<bool> = rules.iter().map(|r| never_holds(v, r, |rel| if base(rel.0 as usize) { p.base_placing(name(rel.0 as usize)) } else { Vector::new() })).collect();
        for ks in &mut by_head {
            ks.retain(|&k| !never[k]);
        }
        let test = |r: &str| r.starts_with(crate::code_rule_dsl::logic::strings::RELATION);
        let functional = |r: &str| f.native(r).is_some_and(|nat| matches!(nat.spec, ArchivedNativeSpec::MatchAll { .. })) || f.qualified(r, super::STRATEGY);
        Rels {
            n,
            derived_count: derived.iter().filter(|d| **d).count(),
            fact: (0..n).map(|r| base(r) && p.fact(name(r)) && !f.is_input(name(r))).collect(),
            // A stage's relations, and an earlier phase's export (decision 0709), are placeless: a file's memo entry is
            // keyed by the rows of them its probes read.
            placeless_input: (0..n).map(|r| (derived[r] || read[r]) && (p.placeless_input(name(r)) || staged.contains(name(r)) || (!derived[r] && crate::code_rule_dsl::logic::plan::phased::is_probed(name(r))))).collect(),
            chunk_value: (0..n).map(|r| base(r) && CHUNK_VALUES.contains(&name(r))).collect(),
            test: (0..n).map(|r| (derived[r] || read[r]) && test(name(r))).collect(),
            functional: (0..n).map(|r| derived[r] && functional(name(r))).collect(),
            // A filter (decision 0037) tests a string its reader holds from its own document, which that document's
            // texts then hold: `doc`'s path is such a string (a rule tests its own file's path), but its module is not.
            // `workspace_module(q) :- doc(_, _, q)` is the corpus's modules, read at an imported name, another file's
            // module (0677's `py_names`): a filter of it was a test of the chunk's modules alone.
            text: (0..n)
                .map(|r| match name(r) {
                    "doc" if derived[r] || read[r] => Some(&[1usize][..]),
                    rel if derived[r] || read[r] => crate::code_rule_dsl::logic::strings::TEXT_COLUMNS.iter().find(|(t, _)| *t == rel).map(|(_, c)| *c),
                    _ => None,
                })
                .collect(),
            base_locs: (0..n).map(|r| if base(r) && !staged.contains(name(r)) { p.base_placing(name(r)) } else { Vector::new() }).collect(),
            base_real: (0..n).map(|r| if base(r) && !staged.contains(name(r)) { p.base_locations(name(r)) } else { Vector::new() }).collect(),
            candidate: (0..n).map(|r| derived[r] && f.native(name(r)).is_none() && !f.lattice(name(r)) && !f.is_input(name(r))).collect(),
            output: (0..n).map(|r| derived[r] && f.is_output(name(r))).collect(),
            twin_of: (0..n)
                .map(|r| {
                    let at = name(r);
                    (derived[r] && f.qualified(at, super::LOCATED_FORM)).then(|| at.trim_end_matches('_').strip_suffix("_at")).flatten().and_then(|q| v.rel(q)).map(|q| q.0)
                })
                .collect(),
            rules: by_head,
            never,
            reading,
            head,
            derived,
            tape: v.rel("tape").map(|r| r.0),
            _v: std::marker::PhantomData,
        }
    }

    fn empty() -> Rels<'v> {
        Rels { n: 0, derived_count: 0, derived: Vec::new(), fact: Vec::new(), placeless_input: Vec::new(), chunk_value: Vec::new(), test: Vec::new(), functional: Vec::new(), text: Vec::new(), base_locs: Vec::new(), base_real: Vec::new(), candidate: Vec::new(), output: Vec::new(), twin_of: Vec::new(), never: Vec::new(), rules: Vec::new(), reading: Vec::new(), head: Vector::new(), tape: None, _v: std::marker::PhantomData }
    }

    fn is_derived(&self, r: u32) -> bool {
        self.derived[r as usize]
    }

    fn reading(&self, r: u32) -> &[usize] {
        &self.reading[r as usize]
    }

    /// The derived relations whose rules read any of `rels`, each once, in order.
    fn heads_reading(&self, rels: impl Iterator<Item = u32>, keep: impl Fn(u32) -> bool) -> Vector<u32> {
        let mut out: Vector<u32> = rels.flat_map(|r| self.reading[r as usize].iter().map(|&k| self.head[k])).filter(|&h| keep(h)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Each rule's form (`Form`), made the first time a split asks it.
struct Forms<'p, 'v> {
    p: &'p Program<'v>,
    made: Vec<std::cell::OnceCell<Form>>,
}

impl<'p, 'v> Forms<'p, 'v> {
    fn new(p: &'p Program<'v>) -> Forms<'p, 'v> {
        let own = if p.shared.is_some() { 0 } else { p.rules.len() };
        Forms { p, made: (0..own).map(|_| std::cell::OnceCell::new()).collect() }
    }
    fn get(&self, k: usize) -> &Form {
        let rule = self.p.rules[k];
        match self.p.shared.and_then(|s| s.forms.get(rule.id().0 as usize)) {
            Some(made) => made.get_or_init(|| Form::of(self.p.v, rule)),
            None => self.made[k].get_or_init(|| Form::of(self.p.v, rule)),
        }
    }
}

/// The value tapes of a rule (decision 0058 §4, O96) and where they stand, by slot: each class under the rule's `a =
/// b` named by its least slot. A value is made in the chunk of the document whose row gave its text, and is that
/// document's: `parse_of(x, g, t)`'s t stands with the one atom that binds x (two atoms binding x join two documents
/// on a string, which is no one document's), `splice_of(_, n, _, t3)`'s t3 with node n, and `sub_tape(n, _, t)`'s
/// t with node n.
struct ValueTapes {
    /// Each value tape's class and the body index of the atom that gave its text.
    by_binder: BTreeMap<u32, usize>,
    /// Each spliced tape's node and tape class.
    splices: Vec<(Slot, u32)>,
    class: Vector<u32>,
}

impl ValueTapes {
    fn of(v: &Version, rule: RuleRef<'_>) -> ValueTapes {
        // Fast skip: ~99.9% of rules read none of `parse_of`/`splice_of`/`sub_tape`; avoid union-find & Vec allocs.
        let has_vt = rule.body().any(|l| {
            matches!(l.view(), L::Atom(a) if !a.neg() && matches!(v.rel_name(a.rel()), "parse_of" | "splice_of" | "sub_tape"))
        });
        if !has_vt {
            return ValueTapes { by_binder: BTreeMap::new(), splices: Vec::new(), class: Vector::new() };
        }
        let n = rule.var_count();
        let mut root: Vector<u32> = (0..n as u32).collect();
        for l in rule.body() {
            if let L::Cmp { l: TermRef::Var(a), op: CmpOp::Eq, r: TermRef::Var(b) } = l.view() {
                join(&mut root, a.0, b.0);
            }
        }
        let class: Vector<u32> = (0..n as u32).map(|s| find(&mut root, s)).collect();
        let mut out = ValueTapes { by_binder: BTreeMap::new(), splices: Vec::new(), class };
        let body: Vec<L<'_>> = rule.body().map(|l| l.view()).collect();
        for l in &body {
            let L::Atom(a) = l else { continue };
            if a.neg() {
                continue;
            }
            let args: Vec<TermRef<'_>> = a.args().collect();
            match (v.rel_name(a.rel()), args.as_slice()) {
                ("parse_of", [TermRef::Var(x), _, TermRef::Var(t)]) => {
                    let x = out.class[x.0 as usize];
                    let binders: Vector<usize> = body
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| match l {
                            L::Atom(b) => {
                                let rel = v.rel_name(b.rel());
                                !b.neg() && !CHUNK_VALUES.contains(&rel) && rel != "tape_of" && b.args().any(|t| t.var().is_some_and(|s| out.class[s.0 as usize] == x))
                            }
                            _ => false,
                        })
                        .map(|(i, _)| i)
                        .collect();
                    if let [b] = binders[..] {
                        out.by_binder.insert(out.class[t.0 as usize], b);
                    }
                }
                ("splice_of", [_, TermRef::Var(n), _, TermRef::Var(t3)]) => out.splices.push((*n, out.class[t3.0 as usize])),
                // A guest's tape stands with its node: a guest and its host are one file (decision 0055), as a splice's
                // tape with its node (decision 0652: the lowering's finding for a guest that does not parse).
                ("sub_tape", [TermRef::Var(n), _, TermRef::Var(t)]) => out.splices.push((*n, out.class[t.0 as usize])),
                _ => {}
            }
        }
        out
    }

    /// `s`'s value tape (its class), when it is one.
    fn canonical(&self, s: Slot) -> Option<u32> {
        if self.by_binder.is_empty() && self.splices.is_empty() {
            return None;
        }
        let c = self.class[s.0 as usize];
        (self.by_binder.contains_key(&c) || self.splices.iter().any(|(_, t)| *t == c)).then_some(c)
    }
}

/// A body literal as the split reads it.
enum Lit {
    /// A read: its variables by argument, and its string constants by argument (decision 0665: a path written out,
    /// `bcgp_line("a.py", l, sp)`), each numbered among the rule's (`Form::paths`).
    /// `unset`: the arguments that are the empty value -1 (`unset(x)`).
    Read { neg: bool, plain: bool, rel: u32, args: Vec<Option<u32>>, consts: Vec<Option<u32>>, unset: Vec<bool>, binder: bool, tapes: Vector<u32> },
    /// An AST match (`ast(d, x, {...}, C: c)`): its document's, node's and captures' classes, one document's (the
    /// matcher reads document `d`'s tape alone).
    Ast(Vec<u32>),
    Nearest(u32, u32),
    Cmp,
    /// `@doc(a) = @doc(b)`, or `d = @doc(n)`: the two classes are of one document (decision 0652), as `docof` says.
    Same(u32, u32),
}

/// A side of `@doc(a) = @doc(b)` or `d = @doc(n)`: its variable, and whether it is the `@doc` call.
fn doc_side(v: &Version, t: TermRef<'_>) -> Option<(Slot, bool)> {
    match t {
        TermRef::Var(s) => Some((s, false)),
        TermRef::Call(f, mut args) if v.text(f) == "doc" => match (args.next(), args.next()) {
            (Some(TermRef::Var(s)), None) => Some((s, true)),
            _ => None,
        },
        _ => None,
    }
}

/// A rule body numbered for the split: its slots, each with its class under the body's equalities;
/// then its value tapes; then one id per body literal.
struct Form {
    /// Whether a term of the body names the slot (a head's variable is found only then, as the tree's `Form` finds it
    /// by name).
    named: Vec<bool>,
    class: Vector<u32>,
    lits: Vec<Lit>,
    splices: Vec<(u32, u32)>,
    ids: usize,
    binders: u32,
    /// The first id of the rule's string constants (`Lit::Read`'s `consts`), numbered after the literals: a string in
    /// a column that places a document is a file's path (a location is a node or a number), so each names one
    /// document, the same for every atom that writes it (decision 0665).
    paths: u32,
    /// A variable built from another (`x = f(y, …)`), by class: (x's, y's), where y leads the string x is built from
    /// (`name_built`). It names y's document where y does (decision 0665): a module from its file's path, a symbol
    /// from its module.
    built: Vec<(u32, u32)>,
    /// The classes the body tests set (`!unset(x)`, `x != -1`): a nullable location column's variable among them is a
    /// node of its row's document, so it places as a location column does (decision 0708).
    set: Vec<u32>,
    /// `v = min o : { … }` or `max`, by class: (v's, o's). `v` is one of `o`'s values, so of `o`'s document (under tape
    /// ids no `OrderNodes` helper reads it back with its row).
    picked: Vec<(u32, u32)>,
}

/// The functions a document's name is built through (decision 0665): a named group of a whole-text pattern (`match`'s
/// capture, `rx_group`), a replacement in a string (`@replace_all`), and a string the name leads (`cat`'s `concat`);
/// and a place in a file by its path (`@place(f, line)`), in that file's document: node's `program_start(d,
/// @place(f, 1))` for a file of no code, where no-unpublished-bin's finding is.
const NAME_BUILDERS: [&str; 4] = ["rx_group", "replace_all", "concat", "place"];

/// The variable a term's string is built from, where it leads it: the term itself, or the first argument of a
/// `NAME_BUILDERS` call, through each such call (`cat(cat(m, "."), q)`'s `m`).
fn name_built(v: &Version, t: TermRef<'_>) -> Option<crate::code_rule_dsl::logic::program_image::Slot> {
    match t {
        TermRef::Var(s) => Some(s),
        TermRef::Call(f, mut xs) if NAME_BUILDERS.contains(&v.text(f)) => xs.next().and_then(|x| name_built(v, x)),
        _ => None,
    }
}

impl Form {
    fn of(v: &Version, rule: RuleRef<'_>) -> Form {
        let n = rule.var_count();
        let mut named = vec![false; n];
        fn terms(t: TermRef<'_>, named: &mut [bool]) {
            match t {
                TermRef::Var(s) => named[s.0 as usize] = true,
                TermRef::Call(_, xs) => xs.for_each(|x| terms(x, named)),
                _ => {}
            }
        }
        for l in rule.body() {
            match l.view() {
                L::Atom(a) | L::Agg { atom: a, .. } => a.args().for_each(|t| terms(t, &mut named)),
                L::Cmp { l, r, .. } => {
                    terms(l, &mut named);
                    terms(r, &mut named);
                }
                // Both nodes are bound by the read of the tree (decision 0709).
                L::Nearest { n: x, a: y, .. } => {
                    named[x.0 as usize] = true;
                    named[y.0 as usize] = true;
                }
                // The match's document, node and captures, bound by the matcher's read of the document's tape.
                L::Ast { document, node, captures, .. } => [document, node].into_iter().chain(captures.map(|(_, c)| c)).for_each(|s| named[s.0 as usize] = true),
            }
        }
        let mut root: Vector<u32> = (0..n as u32).collect();
        for (a, b) in super::var_equalities_in(v, rule) {
            join(&mut root, a.0, b.0);
        }
        let class: Vector<u32> = (0..n as u32).map(|s| find(&mut root, s)).collect();
        let placed = ValueTapes::of(v, rule);
        // The value tapes, numbered after the slots.
        let mut tapes: BTreeMap<u32, u32> = BTreeMap::new();
        let mut tape = |t: u32| -> u32 {
            let k = n as u32 + tapes.len() as u32;
            *tapes.entry(t).or_insert(k)
        };
        let splices: Vec<(u32, u32)> = placed.splices.iter().map(|&(s, t)| (class[s.0 as usize], tape(t))).collect();
        let mut lits = Vec::new();
        let mut strings: BTreeMap<u32, u32> = BTreeMap::new();
        for (index, l) in rule.body().enumerate() {
            lits.push(match l.view() {
                lv @ (L::Atom(_) | L::Agg { .. }) => {
                    let (a, plain) = match lv {
                        L::Atom(a) => (a, true),
                        L::Agg { atom, .. } => (atom, false),
                        _ => unreachable!(),
                    };
                    let mut stand: Vector<u32> = if placed.by_binder.is_empty() {
                        Vector::new()
                    } else {
                        placed.by_binder.iter().filter(|(_, b)| **b == index).map(|(t, _)| tape(*t)).collect()
                    };
                    let check_tape_of = (!placed.by_binder.is_empty() || !placed.splices.is_empty()) && v.rel_name(a.rel()) == "tape_of";
                    let arity = a.arity();
                    let mut read_args = Vec::with_capacity(arity);
                    let mut read_consts = Vec::with_capacity(arity);
                    let mut read_unset = Vec::with_capacity(arity);
                    for (pos, t) in a.args().enumerate() {
                        if check_tape_of && pos == 1
                            && let Some(tv) = t.var()
                            && let Some(tc) = placed.canonical(tv)
                        {
                            stand.push(tape(tc));
                        }
                        read_args.push(t.var().map(|s| s.0));
                        read_consts.push(match t {
                            TermRef::Str(x) => {
                                let k = strings.len() as u32;
                                Some(*strings.entry(x.0).or_insert(k))
                            }
                            _ => None,
                        });
                        read_unset.push(matches!(t, TermRef::Int(crate::code_rule_dsl::logic::rr::lower::UNSET)));
                    }
                    Lit::Read {
                        neg: a.neg(),
                        plain,
                        rel: a.rel().0,
                        args: read_args,
                        consts: read_consts,
                        unset: read_unset,
                        binder: !placed.by_binder.is_empty() && placed.by_binder.values().any(|b| *b == index),
                        tapes: stand,
                    }
                }
                L::Ast { document, node, matcher, captures } => Lit::Ast(ast_places(v, rule, document, node, matcher, captures).map(|x| class[x.0 as usize]).collect()),
                L::Nearest { n, a, .. } => Lit::Nearest(class[n.0 as usize], class[a.0 as usize]),
                L::Cmp { l, op: CmpOp::Eq, r } => match (doc_side(v, l), doc_side(v, r)) {
                    (Some((a, x)), Some((b, y))) if x || y => Lit::Same(class[a.0 as usize], class[b.0 as usize]),
                    _ => Lit::Cmp,
                },
                L::Cmp { .. } => Lit::Cmp,
            });
        }
        let binders = (n + tapes.len()) as u32;
        let paths = binders + lits.len() as u32;
        let ids = paths as usize + strings.len();
        let built = rule
            .body()
            .filter_map(|l| match l.view() {
                L::Cmp { l: TermRef::Var(x), op: CmpOp::Eq, r: r @ TermRef::Call(..) } | L::Cmp { l: r @ TermRef::Call(..), op: CmpOp::Eq, r: TermRef::Var(x) } => {
                    name_built(v, r).map(|y| (class[x.0 as usize], class[y.0 as usize]))
                }
                _ => None,
            })
            .collect();
        let unset = crate::code_rule_dsl::logic::rr::lower::UNSET;
        let set = rule
            .body()
            .filter_map(|l| match l.view() {
                L::Cmp { l: TermRef::Var(x), op: CmpOp::Ne, r: TermRef::Int(u) } | L::Cmp { l: TermRef::Int(u), op: CmpOp::Ne, r: TermRef::Var(x) } if u == unset => Some(class[x.0 as usize]),
                _ => None,
            })
            .collect();
        let picked = rule
            .body()
            .filter_map(|l| match l.view() {
                L::Agg { var: x, op: crate::code_rule_dsl::logic::program_image::AggRef::Min | crate::code_rule_dsl::logic::program_image::AggRef::Max, over: Some(o), .. } => Some((class[x.0 as usize], class[o.0 as usize])),
                _ => None,
            })
            .collect();
        Form { named, class, lits, splices, ids, binders, paths, built, set, picked }
    }

    /// The slot a head argument is, when the body names it.
    fn var(&self, t: TermRef<'_>) -> Option<u32> {
        t.var().map(|s| s.0).filter(|&s| self.named.get(s as usize).copied().unwrap_or(false))
    }

    fn reads_constants(&self, rels: &Rels<'_>, constant: &[bool]) -> bool {
        self.lits.iter().all(|l| match l {
            Lit::Read { rel, .. } => {
                let r = *rel as usize;
                constant[r] || rels.placeless_input[r] || rels.fact[r]
            }
            Lit::Cmp | Lit::Same(..) => true,
            _ => false,
        })
    }

    /// The classes the placing columns place, and each built from one of them (`built`).
    fn placed_classes(&self, rels: &Rels<'_>, locs: &[Vector<usize>]) -> Bits {
        self.placed_classes_set(rels, locs, &[])
    }

    /// `placed_classes`, and the classes of the nullable location columns `nulls` (by relation; none where empty) whose
    /// variables the body tests set (`set`, decision 0708).
    fn placed_classes_set(&self, rels: &Rels<'_>, locs: &[Vector<usize>], nulls: &[Vector<usize>]) -> Bits {
        let mut out = self.placed_classes_over(rels, locs, &rels.base_locs);
        self.tested_set(rels, nulls, &mut out);
        loop {
            let grew: Vector<u32> = self.built.iter().filter(|&&(x, y)| out.has(y) && !out.has(x)).map(|&(x, _)| x).collect();
            if grew.is_empty() {
                return out;
            }
            grew.into_iter().for_each(|x| out.set(x));
        }
    }

    /// `placed_classes` with the base relations' columns `base`: their placing columns, or their locations alone.
    fn placed_classes_over(&self, rels: &Rels<'_>, locs: &[Vector<usize>], base: &[Vector<usize>]) -> Bits {
        let mut out = Bits::new(self.ids);
        for l in &self.lits {
            // `nearest(n, a, set)`: both are tree nodes, `a` an ancestor of `n` in `n`'s document. A head filled by
            // `a` (`rdefn(s, x, f) :- …, nearest(f, s, scope)`) is a location, as one filled by `n` is.
            if let Lit::Nearest(n, a) = l {
                out.set(*n);
                out.set(*a);
                continue;
            }
            // `ast(d, x, {...}, C: c)`: the matched node and its captures are tree nodes of `d`'s tape, locations as
            // `nearest`'s are.
            if let Lit::Ast(classes) = l {
                classes.iter().for_each(|&c| out.set(c));
                continue;
            }
            if let Lit::Read { neg: false, rel, args, .. } = l {
                let columns = if rels.is_derived(*rel) { &locs[*rel as usize] } else { &base[*rel as usize] };
                for &c in columns {
                    if let Some(Some(v)) = args.get(c) {
                        out.set(self.class[*v as usize]);
                    }
                }
            }
        }
        // `nearest(f, s, k)`: `s` is an ancestor of `f`, in its tree. One placed places the other (`rdefn(s, x, f)`,
        // a definition and its scope), as the prepared program's read of `nearest` from the transducer does.
        loop {
            let mut changed = false;
            for l in &self.lits {
                if let Lit::Nearest(n, a) = l
                    && out.has(*n) != out.has(*a)
                {
                    out.set(*n);
                    out.set(*a);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        out
    }

    /// The classes of the nullable location columns `nulls` of the body's positive reads whose variables it tests set.
    fn tested_set(&self, rels: &Rels<'_>, nulls: &[Vector<usize>], out: &mut Bits) {
        if self.set.is_empty() {
            return;
        }
        for l in &self.lits {
            if let Lit::Read { neg: false, rel, args, .. } = l
                && rels.is_derived(*rel)
            {
                for &c in nulls.get(*rel as usize).map(|c| &c[..]).unwrap_or(&[]) {
                    if let Some(Some(v)) = args.get(c)
                        && self.set.contains(&self.class[*v as usize])
                    {
                        out.set(self.class[*v as usize]);
                    }
                }
            }
        }
    }

    /// `placed_classes` with the classes nullable location columns place too (decision 0649).
    fn placed_or_null(&self, rels: &Rels<'_>, locs: &[Vector<usize>], nulls: &[Vector<usize>]) -> Bits {
        let mut out = self.placed_classes(rels, locs);
        for l in &self.lits {
            if let Lit::Read { neg: false, rel, args, .. } = l
                && rels.is_derived(*rel)
            {
                for &c in &nulls[*rel as usize] {
                    if let Some(Some(v)) = args.get(c) {
                        out.set(self.class[*v as usize]);
                    }
                }
            }
        }
        out
    }

    /// Head column `c` is a placed variable, or `unset`'s -1.
    fn head_placed_or_unset(&self, rule: RuleRef<'_>, c: usize, placed: &Bits) -> bool {
        matches!(rule.head().args().nth(c), Some(TermRef::Int(crate::code_rule_dsl::logic::rr::lower::UNSET))) || self.head_placed(rule, c, placed)
    }

    fn head_placed(&self, rule: RuleRef<'_>, c: usize, placed: &Bits) -> bool {
        rule.head().args().nth(c).and_then(|t| self.var(t)).is_some_and(|v| placed.has(self.class[v as usize]))
    }

    /// `head_placed`, or a string built from a placed variable (`name_built`): a placing column, not a location.
    fn head_placed_built(&self, v: &Version, rule: RuleRef<'_>, c: usize, placed: &Bits) -> bool {
        self.head_placed(rule, c, placed)
            || rule.head().args().nth(c).filter(|t| matches!(t, TermRef::Call(..))).and_then(|t| name_built(v, t)).is_some_and(|s| self.named[s.0 as usize] && placed.has(self.class[s.0 as usize]))
    }

    fn filters(&self, rule: RuleRef<'_>, rels: &Rels<'_>, filters: &[bool]) -> bool {
        let mut strings = Bits::new(self.ids);
        let reads_only_text = self.lits.iter().all(|l| match l {
            Lit::Read { plain: true, neg, rel, args, .. } => {
                let r = *rel;
                if rels.test[r as usize] || (rels.is_derived(r) && filters[r as usize]) {
                    true
                } else if let Some(cols) = rels.text[r as usize].filter(|_| !neg) {
                    cols.iter().filter_map(|&c| args.get(c).copied().flatten()).for_each(|v| strings.set(v));
                    true
                } else {
                    false
                }
            }
            Lit::Cmp | Lit::Same(..) => true,
            _ => false,
        });
        reads_only_text && rule.head().args().all(|t| self.var(t).is_some_and(|v| strings.has(v)))
    }

    fn one_document(&self, head: u32, rels: &Rels<'_>, placeless: &[bool], local: &[bool], filters: &[bool], covered: &[bool], locs: &[Vector<usize>], nulls: &[Vector<usize>], whole: &[bool], family: &[Option<u32>], root_held: &dyn Fn(u32, u32) -> bool) -> bool {
        self.documents(head, rels, placeless, local, filters, covered, locs, nulls, whole, family, root_held, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn documents(&self, head: u32, rels: &Rels<'_>, placeless: &[bool], local: &[bool], filters: &[bool], covered: &[bool], locs: &[Vector<usize>], nulls: &[Vector<usize>], whole: &[bool], family: &[Option<u32>], root_held: &dyn Fn(u32, u32) -> bool, open_own: bool) -> bool {
        let head_filter = filters[head as usize];
        // A nullable column joins its row's group only where a location column of this rule places its variable
        // (decision 0649): then it is no -1.
        let strict = self.placed_classes(rels, locs);
        // A negated read of a nullable column's variable that no location column places (decision 0652): where it
        // is -1 the negated read matches no row and reads no document, and otherwise it is a node of the row's
        // document, so the negated read is placed with the positive row that holds the column.
        let mut nullable_row: Vec<(u32, u32)> = Vec::new();
        for l in &self.lits {
            if let Lit::Read { neg: false, rel, args, .. } = l
                && rels.is_derived(*rel)
                && let Some(&anchor) = locs[*rel as usize].iter().find_map(|&c| args.get(c).copied().flatten()).as_ref()
            {
                for &c in &nulls[*rel as usize] {
                    if let Some(v) = args.get(c).copied().flatten()
                        && !strict.has(self.class[v as usize])
                    {
                        nullable_row.push((self.class[v as usize], self.class[anchor as usize]));
                    }
                }
            }
        }
        // A keyed family's reads at one key (decision 0680): its rows there follow from its root's row at that key
        // alone, so in a chunk they are as over every file wherever the chunk holds the root's row. A rule holds it
        // through a located read the root's rule maps into (`root_held`): its family reads at that key are tests. Or
        // through a positive read of the family, or of a located form of it (`twin_of`): they place that read's
        // document, the first such; a negated or aggregated one only where a positive one holds its key.
        let family_read = |rel: u32, args: &[Option<u32>]| -> Option<(u32, u32, u32, bool)> {
            let (q, at, twin) = match rels.twin_of[rel as usize] {
                Some(q) => (q, 1, true),
                None => (rel, 0, false),
            };
            if !rels.is_derived(q) || !local[q as usize] {
                return None;
            }
            let x = (*args.get(at)?)?;
            Some((family[q as usize]?, self.class[x as usize], x, twin))
        };
        let mut held: Vec<((u32, u32), u32)> = Vec::new();
        for (index, l) in self.lits.iter().enumerate() {
            if let Lit::Read { neg: false, plain: true, rel, args, .. } = l
                && rels.is_derived(*rel)
                && let Some((root, class, x, _)) = family_read(*rel, args)
                && !root_held(root, x)
                && !held.iter().any(|(h, _)| *h == (root, class))
            {
                held.push(((root, class), self.binders + index as u32));
            }
        }
        // The family keys its reads as tests are at, and whether each is positive (decision 0680).
        let mut tested: Vec<((u32, u32), bool)> = Vec::new();
        let mut root: Vector<u32> = (0..self.ids as u32).collect();
        let mut firsts: Vector<u32> = Vector::new();
        for &(n, t) in &self.splices {
            join(&mut root, n, t);
            firsts.push(n);
        }
        let mut group: Vector<u32> = Vector::new();
        for (index, l) in self.lits.iter().enumerate() {
            match l {
                Lit::Read { neg, plain, rel, args, consts, unset, binder, tapes } => {
                    let r = *rel;
                    let derived = rels.is_derived(r);
                    // A function of strings where it is per-file is read as a test is.
                    if placeless[r as usize] || head_filter || (rels.functional[r as usize] && local[r as usize]) {
                        continue;
                    }
                    if (derived && filters[r as usize]) || covered[r as usize] {
                        tested.extend(family_read(r, args).map(|(root, class, ..)| ((root, class), *plain && !*neg)));
                        continue;
                    }
                    if derived && !local[r as usize] {
                        return false;
                    }
                    // After a cross-file read's refusal, as `why_not_local`: a chunk holds no row of one.
                    if rels.at_unset(r, unset, locs) {
                        continue;
                    }
                    let family = if derived { family_read(r, args) } else { None };
                    let at_key = family.and_then(|(root, class, ..)| held.iter().find(|(h, _)| *h == (root, class)).map(|(_, at)| *at));
                    if let Some((root, _, x, twin)) = family {
                        // A twin read naming its document is located, and holds the key besides.
                        let named = twin && args.first().copied().flatten().is_some();
                        if root_held(root, x) && !named {
                            continue;
                        }
                        if let (Some(at), false) = (at_key, twin) {
                            firsts.push(at);
                            continue;
                        }
                    }
                    let columns = if derived { &locs[r as usize] } else { &rels.base_locs[r as usize] };
                    // The empty value in a location column no rule fills with it, and that never holds it (the tape's
                    // parent column holds it at a root, `Rels::never_unset`): a positive read never holds, and the rule
                    // makes nothing; a negated read, or an aggregate's, reads no row (`why_not_local`).
                    if columns.iter().any(|&c| unset.get(c).copied().unwrap_or(false) && !(derived && nulls[r as usize].contains(&c)) && (Some(r) != rels.tape || c != 1)) {
                        if *neg || !*plain {
                            continue;
                        }
                        return true;
                    }
                    group.clear();
                    group.extend(columns.iter().filter_map(|&c| args.get(c).copied().flatten().map(|v| self.class[v as usize])));
                    // A path written out places the one document of that path (decision 0665).
                    group.extend(columns.iter().filter_map(|&c| consts.get(c).copied().flatten().map(|k| self.paths + k)));
                    if *neg {
                        for k in group.iter_mut() {
                            if let Some(&(_, anchor)) = nullable_row.iter().find(|(x, _)| x == k) {
                                *k = anchor;
                            }
                        }
                    }
                    if derived {
                        group.extend(nulls[r as usize].iter().filter_map(|&c| args.get(c).copied().flatten().map(|v| self.class[v as usize])).filter(|&k| strict.has(k)));
                    }
                    if group.is_empty() && *plain && (*binder || (open_own && !*neg)) && !columns.is_empty() {
                        group.push(self.binders + index as u32);
                    }
                    // A read naming no variable of its document, of rows each one document's (decision 0680):
                    // `format_call(_, v)`, or a relation of values derived per file. Each row is its document's, so
                    // the read places a document of its own: alone it is a union, and joined with another read it is
                    // two documents.
                    if group.is_empty() && *plain && !*neg && if derived { whole[r as usize] } else { !columns.is_empty() } {
                        group.push(self.binders + index as u32);
                    }
                    if !group.is_empty() {
                        group.extend(tapes.iter().copied());
                        group.extend(at_key);
                    }
                    let Some(&first) = group.first() else { return false };
                    for &g in &group[1..] {
                        join(&mut root, first, g);
                    }
                    firsts.push(first);
                }
                Lit::Ast(classes) => {
                    let Some(&first) = classes.first() else { return false };
                    for &c in &classes[1..] {
                        join(&mut root, first, c);
                    }
                    firsts.push(first);
                }
                Lit::Nearest(n, a) => {
                    join(&mut root, *n, *a);
                    firsts.push(*n);
                }
                Lit::Cmp => {}
                Lit::Same(a, b) => join(&mut root, *a, *b),
            }
        }
        for &(x, o) in &self.picked {
            join(&mut root, x, o);
        }
        let mut roots: Vector<u32> = firsts.iter().map(|&f| find(&mut root, f)).collect();
        roots.sort_unstable();
        roots.dedup();
        // Reads all tests, of one family at one key, one of them positive: that key's rows (decision 0680).
        let one_key = tested.iter().any(|(_, positive)| *positive) && tested.iter().all(|(k, _)| *k == tested[0].0);
        roots.len() == 1 || (roots.is_empty() && (head_filter || one_key || open_own))
    }
}

/// Whether a rule derives nothing: a comparison of two constants in its body fails (`-1 != -1`, `1 = 2`). The
/// patterns' lowering writes one for a branch whose `unset(x)` and `!unset(x)` meet. The split leaves it out: it places
/// no column and joins no document (its head stays derived, `Rels::of`).
fn dead(v: &Version, rule: RuleRef<'_>) -> bool {
    rule.body().any(|l| match l.view() {
        L::Cmp { l: TermRef::Int(a), op, r: TermRef::Int(b) } => !match op {
            CmpOp::Eq => a == b,
            CmpOp::Ne => a != b,
            CmpOp::Lt => a < b,
            CmpOp::Le => a <= b,
            CmpOp::Gt => a > b,
            CmpOp::Ge => a >= b,
        },
        L::Cmp { l: TermRef::Str(a), op: CmpOp::Eq, r: TermRef::Str(b) } => v.text(a) != v.text(b),
        L::Cmp { l: TermRef::Str(a), op: CmpOp::Ne, r: TermRef::Str(b) } => v.text(a) == v.text(b),
        _ => false,
    })
}

/// An AST match's places: its document, its node and each capture that is a node, all of document `d`'s tape (the
/// matcher reads that tape alone). A capture is a node when the matcher names it as a metavariable (`$C`, `$$$C`), or
/// when the rule reads it in a location column (`text(n, s)`: a capture a policy's utility binds, `matches: "u"`). A
/// name only a regex group binds (`(?P<C>…)`) is that group's text, a symbol, and so no place: as in W, a metavariable
/// of the name shadows the group.
fn ast_places<'v>(v: &Version, rule: RuleRef<'_>, document: Slot, node: Slot, matcher: crate::code_rule_dsl::logic::program_image::AtomId, captures: impl Iterator<Item = (crate::code_rule_dsl::logic::program_image::AtomId, Slot)> + 'v) -> impl Iterator<Item = Slot> + 'v {
    let json = v.text(matcher);
    let read_as_location = |s: Slot| {
        rule.body().any(|l| match l.view() {
            L::Atom(a) if !a.neg() => v.columns_of(v.rel_name(a.rel())).is_some_and(|cols| {
                a.args().zip(cols).any(|(t, (_, ty))| t.var() == Some(s) && matches!(ty.as_str(), "node" | "line" | "match" | "token" | "place"))
            }),
            _ => false,
        })
    };
    let nodes: Vec<Slot> = captures.filter(|&(name, c)| metavariable(json, v.text(name)) || read_as_location(c)).map(|(_, c)| c).collect();
    [document, node].into_iter().chain(nodes)
}

/// Whether `json` (an AST matcher) writes `name` as a metavariable: `$name` or `$$$name`, not followed by a name's
/// character.
fn metavariable(json: &str, name: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    json.match_indices('$').any(|(i, _)| {
        let rest = json[i + 1..].trim_start_matches('$');
        rest.strip_prefix(name).is_some_and(|after| !after.starts_with(word)) && !json[..i].ends_with('$')
    })
}

fn find(root: &mut [u32], mut x: u32) -> u32 {
    while root[x as usize] != x {
        root[x as usize] = root[root[x as usize] as usize];
        x = root[x as usize];
    }
    x
}

fn join(root: &mut [u32], a: u32, b: u32) {
    let (a, b) = (find(root, a), find(root, b));
    if a != b {
        root[a.max(b) as usize] = a.min(b);
    }
}

/// A set of a body's ids.
struct Bits(Vector<u64>);

impl Bits {
    fn new(n: usize) -> Bits {
        Bits(rerail_blocks::vector![0; n.div_ceil(64)])
    }
    fn set(&mut self, i: u32) {
        self.0[i as usize / 64] |= 1 << (i % 64);
    }
    fn has(&self, i: u32) -> bool {
        self.0.get(i as usize / 64).is_some_and(|w| w & (1 << (i % 64)) != 0)
    }
}
