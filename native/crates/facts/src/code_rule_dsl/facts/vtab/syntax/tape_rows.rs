//! Relations whose rows are the tape's answers, read where the tape is (decision 0353 step 3): a row per item of a
//! document (a node, or a node or token) that has one, its values read off the tape when the row is read.
//!
//! `core_rr` and `tree` made each as rows for every document of a group, which a rule that read one whole made for
//! the batch with every other relation: `rr_token_named` and the four token neighbours were 40 of the 85 MB of each
//! chunk's batch of sources at the M3's 300-file peak (ab200). Each is now a `TapeRows`, served by one source
//! (`RowsView`): which items have a row, the row of each, and the lookups the tape answers.
//!
//! Which items have a row is an item of the projection's rank index (`ranks::Item`), marked by its walk: the numbering
//! the kernels and the JIT read too (`rerail_clif::ids::Numbering`, `num_is`, `num_rank`, `num_select`), so no
//! relation's rows are the host's alone. A row's number is its item's rank, its item the rank's select. What a row
//! reads that the tape holds no index of (a gap's or a digest's atom, a child's place among its parent's tape
//! children, the visit order) is a derived column of the projection (`Derived`), made on its first read into the
//! projection's block, which the document's view entry points at (`ViewDoc::gaps`, `named`, `visits`, `digests`).
//! `doc`'s rows are a batch's documents themselves, one each, of what the documents are given.

use super::cells::Cells;
use super::made::{ColKind, ViewCounts};
use super::ranks::Item;
use super::tokens::TokRel;
use super::{Batch, Projected, Shape};
use crate::code_rule_dsl::facts::core::NONE;
use crate::code_rule_dsl::facts::vtab::Source;
use rerail_blocks::vector::Vector;
use rerail_clif::view_reads::{TAPE, TOK};
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

/// A projection's derived columns of the tape's rows, each made on its first read into the projection's block, which
/// the document's view entry points at (`ViewDoc`'s runs) for the device.
#[derive(Default)]
pub struct Derived {
    /// `structural_before`'s and `structural_after`'s gaps' atoms, by the row's `Item::Child` rank.
    gaps: [OnceLock<Cells<u32>>; 2],
    /// `rr_token_named`'s: each row's parent (its local id) and place among its parent's tape children (anonymous ones
    /// counted), by the row's `Item::Child` rank (the root's, which is none of its rows, unused).
    named: OnceLock<Cells<[u32; 2]>>,
    /// Each node's place in `visit_index`'s order, by local id.
    visits: OnceLock<Cells<u32>>,
    /// Each node's `tree_digest` hash, its 32 bytes, by local id.
    digests: OnceLock<Cells<[u8; 32]>>,
    /// `text`'s rows' atoms as `view_text` reads them, by row (`texts`); `None` where a text could not be interned.
    texts: OnceLock<Option<Cells<u32>>>,
    /// Whether its entry points at its language's granule flags (`unit_flags`), for `def_unit`.
    unit: OnceLock<bool>,
    /// Each node's value's atom as W reads it, by local id (`values`); `None` where its document is one W reads no
    /// values of, or a value could not be interned.
    values: OnceLock<Option<Cells<u32>>>,
    /// `doc`'s row of a file: its path's and module's atoms (`DocRow::doc`'s), for its entry (`ViewDoc::doc_path`).
    doc: OnceLock<[u32; 2]>,
}

impl Derived {
    /// The columns made so far, as the view entry's runs take them: `[gaps before, gaps after, visits]`, `named`
    /// and the digests.
    pub(super) fn made(&self) -> ([Option<&Cells<u32>>; 3], Option<&Cells<[u32; 2]>>, Option<&Cells<[u8; 32]>>) {
        ([self.gaps[0].get(), self.gaps[1].get(), self.visits.get()], self.named.get(), self.digests.get())
    }
    /// `doc`'s atoms, where its program reads `doc` (`derive`).
    pub(super) fn doc(&self) -> Option<[u32; 2]> {
        self.doc.get().copied()
    }
    /// Whether its entry points at its language's granule flags (`unit_flags`).
    pub(super) fn unit_held(&self) -> bool {
        self.unit.get() == Some(&true)
    }
    /// Whether `text`'s rows are made for its entry (`texts`), every text interned.
    pub(super) fn texts_held(&self) -> bool {
        self.texts.get().is_some_and(Option::is_some)
    }
}

const _: () = assert!(rerail_clif::view_reads::UNIT_DEF == super::granules::DEF && rerail_clif::view_reads::UNIT_WRAPPER == super::granules::WRAPPER);

/// Document `doc`'s entry pointed at its language's granule flags by tape code (`granules::kind_flags` of each code's
/// kind, `ViewDoc::unit_flags`), which `view_unit` climbs by: one table a language in the batch's block, made at its
/// first document's ask, a byte a code. False where its language has no codes' table or no dialect.
pub(super) fn unit_flags(batch: &Batch, doc: usize) -> bool {
    let p = &batch.docs[doc];
    *p.derived.unit.get_or_init(|| {
        let tag = p.tag();
        let Some(d) = batch.dialects.get(tag) else { return false };
        let Some((_, table)) = batch.unit_flags.iter().find(|(t, _)| *t == tag) else { return false };
        let table = table.get_or_init(|| {
            let (kinds, fields) = (rerail_tape_format::codes_dir::kinds(tag), rerail_tape_format::codes_dir::fields(tag));
            // The language's `operator` and `operators` fields' atoms (`tree::node_operators`' fields).
            let operator: Vec<u32> = [d.operator, d.operators].into_iter().flatten().map(|f| rerail_tape_format::codes::field_atom(tag, f)).collect();
            (!kinds.is_empty()).then(|| {
                // Derived (each code's granule and name flags, by its kind's name, and whether its field is an
                // operator's: the tape holds the codes)
                Cells::build(&batch.block, kinds.len(), |out: &mut [u16]| {
                    for (k, (o, &atom)) in out.iter_mut().zip(kinds).enumerate() {
                        let op = fields.get(k).is_some_and(|f| operator.contains(f));
                        *o = u16::from(d.granule_kind(crate::code_rule_dsl::facts::core::kind_code(atom))) | if op { rerail_clif::view_reads::KIND_OPERATOR } else { 0 };
                    }
                    kinds.len()
                })
                .expect("a batch's block holds its granule flags")
            })
        });
        let Some(table) = table.as_ref() else { return false };
        // SAFETY: the entry lies in the projection's block from its making; its `unit_flags` is written by this alone,
        // inside the `OnceLock`, and read by a view's read only once the `OnceLock` holds it (`unit_held`).
        unsafe { rerail_clif::ids::Run::set(&raw mut (*p.entry().0.as_ptr()).unit_flags, table.as_ptr(), table.len()) };
        true
    })
}

/// Document `doc`'s `text` rows' atoms as the views' reads read them (`view_text`, decision 0656 step 4), 4 bytes a
/// row: each row's text interned as the host's reads intern it (`text_atoms`, which fills the term table they read
/// after), made once where its program reads `text` (`derive`) and its entry's run pointed at them. A row's node or
/// position is read (`Projected::text_local`'s, by the counts the entry is given with them: `ViewDoc::text_nodes`),
/// not held. `None` where a text could not be interned: the device is refused the view (`Viewed::device_view`).
pub(super) fn texts(batch: &Batch, doc: usize) -> Option<&Cells<u32>> {
    let p = &batch.docs[doc];
    p.derived
        .texts
        .get_or_init(|| {
            let rows: Vec<(u32, u32)> = (0..p.text_rows()).map(|i| p.text_local(i)).collect();
            let atoms = p.text_atoms(&*batch.atoms, &rows);
            let atoms: Vec<u32> = atoms.iter().map(|&a| u32::try_from(a).ok()).collect::<Option<_>>()?;
            let n = rows.len();
            // What it holds: 8 bytes a row in the block, and the texts it interned (each atom's bytes in the store's
            // atoms, where no read interned it before).
            crate::code_rule_dsl::prof::count("views.texts.rows", n);
            crate::code_rule_dsl::prof::count("views.texts.text_bytes", rows.iter().map(|&(l, x)| p.text_str(l, x).len()).sum());
            // Each text row's interned text: the tape holds the bytes, not their atoms
            let cells = Cells::build(p.block(), n.max(1), |out: &mut [u32]| {
                out[0] = NONE;
                out[..n].copy_from_slice(&atoms);
                n.max(1)
            })
            .expect("a projection's block holds a view's texts");
            let [text_nodes, text_tokens, text_source] = p.text_counts();
            // SAFETY: the entry lies in the projection's block from its making; its `texts` and its rows' counts are
            // written by this alone, inside the `OnceLock`, and read by a view's read only once the `OnceLock` holds
            // them (`texts_held`).
            unsafe {
                let e = p.entry().0.as_ptr();
                rerail_clif::ids::Run::set(&raw mut (*e).texts, cells.as_ptr(), n);
                ((*e).text_nodes, (*e).text_tokens, (*e).text_source) = (text_nodes, text_tokens, text_source);
            }
            Some(cells)
        })
        .as_ref()
}

/// Document `doc`'s values as W reads them (`value`'s, decision 0174), 4 bytes a numbered node: each node's value's
/// atom by local id, `NONE` (`NO_ROW`) for a node with none, read once off its tape (`core::value_reader`) at the
/// first ask, its values interned in the batch's atoms, and its entry's run pointed at them (`ViewDoc::values`). The
/// host's `value_any` and the views' `view_value` read this one run. Made where a batch derives `rr_value_req`
/// (`derive`, and `value_any`'s first ask); `None` for a document W reads no values of (`Batch::valued`), or where a
/// value could not be interned: its entry's run stays empty, which the device reads as unheld.
pub(super) fn values(batch: &Batch, doc: usize) -> Option<&Cells<u32>> {
    batch.valued.get(doc)?.as_ref()?;
    values_for_doc(batch, doc)
}

/// Like [`values`], but checks `Dialect::values` directly so `cone_vm` can evaluate `value(n, v)` on demand
/// even when `rr_value_req` has been absorbed and dropped from the batch projection.
pub(super) fn values_for_doc(batch: &Batch, doc: usize) -> Option<&Cells<u32>> {
    const _: () = assert!(NONE == rerail_clif::view_reads::NO_ROW);
    let p = &batch.docs[doc];
    p.derived
        .values
        .get_or_init(|| {
            if !batch.dialects.get(p.tag()).is_some_and(|d| d.values) {
                return None;
            }
            let mut found: Vec<(u32, String)> = Vec::new();
            if let Some(reader) = crate::code_rule_dsl::facts::core::value_reader() {
                let doc_in = batch.docs.input(doc);
                let mut record = |followed: bool, ordinal: u32, v: Option<String>, _: &[&'static str]| {
                    let local = p.local_of_node(ordinal);
                    if !followed && local != NONE && let Some(v) = v {
                        found.push((local, v));
                    }
                };
                if let Some((tape, file)) = &doc_in.tape {
                    reader.values(&super::in_batch(tape, batch.docs.cache()), file.as_ref(), true, false, &mut record);
                } else if let (Some(tape), Some(grammar), Some(lang)) = (
                    doc_in.facts.tape.as_ref(),
                    doc_in.facts.grammar(),
                    crate::code_rule_dsl::language::from_tape_tag(doc_in.facts.tag).and_then(crate::code_rule_dsl::language::label),
                ) {
                    // A tape value (decision 0431, e.g., a parsed annotation) keeps its tape on `facts.tape` rather
                    // than eagerly storing a `TapeDoc` on `Document::tape`; view it on demand when `value()` asks.
                    let td = crate::code_rule_dsl::tape::TapeDoc::over(Arc::clone(tape), Arc::clone(grammar), Arc::clone(&doc_in.facts.lines));
                    let file = crate::code_rule_dsl::facts::core::Source { language: lang.to_owned(), source: Arc::clone(&doc_in.facts.source) };
                    reader.values(&super::in_batch(&td, batch.docs.cache()), &file, true, false, &mut record);
                }
            }
            let texts: Vec<&str> = found.iter().map(|(_, v)| v.as_str()).collect();
            let atoms = batch.atoms.intern_all(&texts).ok()?;
            let n = p.len() as usize;
            crate::code_rule_dsl::prof::count("views.values.nodes", n);
            crate::code_rule_dsl::prof::count("views.values.values", found.len());
            // Each node's value interned: the tape holds its literal's bytes, not W's reading of them
            let cells = Cells::build(p.block(), n.max(1), |out: &mut [u32]| {
                out.fill(NONE);
                for (&(local, _), &atom) in found.iter().zip(atoms.iter()) {
                    if let Some(o) = out.get_mut(local as usize) {
                        *o = atom;
                    }
                }
                n.max(1)
            })
            .expect("a projection's block holds a document's values");
            // SAFETY: the entry lies in the projection's block from its making; its `values` is written by this alone,
            // inside the `OnceLock`, and read by a view's read only once the `OnceLock` holds it.
            unsafe { rerail_clif::ids::Run::set(&raw mut (*p.entry().0.as_ptr()).values, cells.as_ptr(), n.max(1)) };
            Some(cells)
        })
        .as_ref()
}

/// Which of a document's items a `TapeRows` has a row of.
#[derive(Clone, Copy)]
pub(super) enum Rows {
    None,
    /// The document itself: one row, its item 0.
    Doc,
    /// The tape nodes its projection's rank index marks `item`, past the first `skip` of them: a row's item is its
    /// tape node, its number the node's rank less `skip`.
    Ranked { item: Item, skip: u32 },
}

impl Rows {
    fn count(self, p: Option<&Projected>) -> u32 {
        match (self, p) {
            (Rows::Doc, _) => 1,
            (Rows::Ranked { item, skip }, Some(p)) => p.ranks().count(item).saturating_sub(skip),
            _ => 0,
        }
    }
    /// Whether `x` has a row, and its number.
    fn rank(self, p: &Projected, x: u32) -> Option<u32> {
        match self {
            Rows::None => None,
            Rows::Doc => (x == 0).then_some(0),
            Rows::Ranked { item, skip } => p.ranks().local(item, x).and_then(|r| r.checked_sub(skip)),
        }
    }
    /// Row `k`'s item.
    fn select(self, p: Option<&Projected>, k: u32) -> u32 {
        match (self, p) {
            (Rows::Ranked { item, skip }, Some(p)) => p.ranks().select(item, k + skip).expect("a row of the view"),
            _ => 0,
        }
    }
}

/// One of a batch's documents, as a `TapeRows` reads it: its projection made only where a relation asks for it
/// (`p`), so a relation of what the documents are given (`DocRow`) makes none.
pub(super) struct At<'a> {
    pub(super) batch: &'a Batch,
    pub(super) doc: usize,
}

impl At<'_> {
    /// Its projection: its document made, if it is not.
    pub(super) fn p(&self) -> &Projected {
        &self.batch.docs[self.doc]
    }
}

/// A relation of the tape's answers, or of what a batch's documents are given: a row per item of a document that has
/// one (a tape node of an item of its rank index; a document itself), its values read where they are.
pub(super) trait TapeRows: Send + Sync + 'static {
    /// What a document's rows read beyond its projection, made once per document.
    type Doc: Send + Sync;
    fn name(&self) -> &'static str;
    /// Its slot of the batch's views' directory, which holds its first rows by document (`Batch::firsts_at`,
    /// `view_reads::TAPE`, `TOK`).
    fn slot(&self) -> usize;
    fn columns(&self) -> &'static [&'static str];
    /// The column holding the row's own item's id, which a lookup addresses.
    fn own(&self) -> usize;
    /// The order a document's rows lie in: by the row's own item's id (`own`), which rises with the tape position its
    /// rows are read in (decision 0724 §1: a node's or a token's id is its tape position). A document's rows are a
    /// run of its own; documents' ids lie apart, in no order of the batch's.
    fn order(&self) -> rerail_blocks::order::Order {
        rerail_blocks::order::Order::on(self.own(), &[])
    }
    /// A column holding a node whose rows the tape lists (a parent's children: `under`), if any.
    fn parent(&self) -> Option<usize> {
        None
    }
    /// Which items of the document have rows.
    fn rows(&self, at: &At) -> Rows;
    /// Its rows in document `doc`, whose views' counts `counts` gives (`Docs::counts`: those kept, else its
    /// projection's, made for them), as `rows` has them: no document made where its counts are kept (decision 0494).
    fn counted(&self, batch: &Batch, doc: usize, counts: &dyn Fn() -> ViewCounts) -> u32;
    fn doc(&self, at: &At) -> Self::Doc;
    /// Item `item`'s row, the document's `k`th, every column.
    fn row(&self, at: &At, d: &Self::Doc, item: u32, k: u32, out: &mut [i64]);
    /// The tape nodes under tape node `x` that may have a row whose `parent()` column is `x`, in order.
    fn under(&self, _at: &At, _x: u32, _each: &mut dyn FnMut(u32)) {}
    /// What column `column` holds where the batch alone bounds it (`Batch::bounds_of`, `Source::col_bounds`): none
    /// said.
    fn col_kind(&self, _column: usize) -> Option<ColKind> {
        None
    }
    /// Whether a lookup on `column` finds its items (`find`).
    fn keyed(&self, column: usize) -> bool {
        column == self.own() || Some(column) == self.parent()
    }
    /// The items (each with its document) a lookup of `value` on a `keyed` column may find, with a row or not: by the
    /// row's own id, its tape node; by a parent's, the nodes under it.
    fn find(&self, batch: &Batch, column: usize, value: i64, each: &mut dyn FnMut(usize, u32)) {
        let Some((doc, _)) = batch.cell_at(value, &mut 0) else { return };
        let at = At { batch, doc };
        let p = at.p();
        let Some(local) = p.local_of(p.position_of(value)) else { return };
        if column == self.own() {
            let x = p.place_node(local);
            if x != NONE {
                each(doc, x);
            }
        } else if local < p.len() {
            self.under(&at, p.node(local), &mut |x| each(doc, x));
        }
    }
    /// Its statistics without its rows read (as `syntax::measured` gives them), where it knows them.
    fn statistics(&self, _batch: &Batch) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        None
    }
    /// Its view's device code (`device_chunk::VIEW_*`), where the views' reads read its rows in place (decision 0353
    /// step 4), and whether document `doc`'s entry holds what they read: `None` where no read does.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_read(&self, _batch: &Batch, _doc: usize) -> Option<(u32, bool)> {
        None
    }
}

/// Whether every entry of `batch`'s documents holds what view `view`'s read reads of it (`TapeRows::device_read`):
/// `doc`'s atoms where its program reads it. A reader over several batches' directory (`values::Layered`, its tape
/// values') asks it of each: a batch whose projection reads no `doc` holds none.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub(super) fn entries_hold(view: u32, batch: &Batch) -> bool {
    let read = |doc| match view {
        super::device_chunk::VIEW_DOC => DocRow.device_read(batch, doc),
        super::device_chunk::VIEW_VISIT => VisitIndex.device_read(batch, doc),
        // Their derived columns, each document's (`texts`, `unit_flags`), as `Viewed::device_view` asks of its batch.
        super::device_chunk::VIEW_TEXT => Some((view, batch.docs[doc].derived.texts_held())),
        super::device_chunk::VIEW_UNIT => Some((view, batch.docs[doc].derived.unit_held())),
        _ => Some((view, true)),
    };
    let held = (0..batch.docs.len()).all(|doc| read(doc).is_some_and(|(_, held)| held));
    if !held {
        crate::code_rule_dsl::prof::count("views.refused.not_derived", 1);
    }
    held
}

/// A document's rows of a `TapeRows`.
struct Per<D> {
    doc: D,
    rows: Rows,
}

/// The most columns a `TapeRows` has.
const COLUMNS: usize = 8;

/// A `TapeRows` over a batch's documents: each document's rows at its offset, in item order.
pub(super) struct RowsView<R: TapeRows> {
    batch: Arc<Batch>,
    rows: R,
    per: Box<[OnceLock<Per<R::Doc>>]>,
    /// Its index's home where the device reads it in place (`device_view`), as a view's (`Viewed::home`): room for an
    /// index at every entry of its directory, found again by every later binding.
    home: OnceLock<Option<crate::code_rule_dsl::facts::rows::Part>>,
}

impl<R: TapeRows> RowsView<R> {
    pub(super) fn new(batch: &Arc<Batch>, rows: R) -> Self {
        let per = (0..batch.docs.len()).map(|_| OnceLock::new()).collect();
        RowsView { batch: Arc::clone(batch), rows, per, home: OnceLock::new() }
    }

    fn at(&self, doc: usize) -> At<'_> {
        At { batch: &self.batch, doc }
    }

    /// Document `doc`'s rows: their count checked by its first rows, which its kept counts may have given.
    fn per(&self, doc: usize) -> &Per<R::Doc> {
        self.per[doc].get_or_init(|| {
            let at = self.at(doc);
            let rows = self.rows.rows(&at);
            let made = rows.count(matches!(rows, Rows::Ranked { .. }).then(|| at.p()));
            let given = self.firsts().range(doc).len();
            if made as usize != given {
                self.batch.docs.fail(format!("{}: {made} rows of document {doc} read, its counts gave {given} (decision 0494)", self.rows.name()));
            }
            Per { doc: self.rows.doc(&at), rows }
        })
    }

    /// Its first rows by document, in the batch's views' directory (decision 0353 step 3), from each document's counts
    /// (decision 0494): those kept, else its projection's (`count`).
    fn firsts(&self) -> super::made::Firsts<'_> {
        self.batch.firsts_at(self.rows.slot())
    }

    /// Row `row`'s document and its number there (the directory's search).
    fn locate(&self, row: usize) -> (usize, u32) {
        let firsts = self.firsts();
        let doc = firsts.doc_of(row, 0);
        (doc, (row - firsts.at(doc)) as u32)
    }

    /// Document `doc`'s row `k`, every column.
    fn read(&self, doc: usize, k: u32, out: &mut [i64; COLUMNS]) {
        let per = self.per(doc);
        let at = self.at(doc);
        let item = per.rows.select(matches!(per.rows, Rows::Ranked { .. }).then(|| at.p()), k);
        self.rows.row(&at, &per.doc, item, k, out);
    }
}

impl<R: TapeRows> Source for RowsView<R> {
    fn syntax_batch(&self) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        Some(Arc::clone(&self.batch) as _)
    }
    fn cells(&self) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>> {
        Some(Arc::clone(&self.batch) as _)
    }
    /// Its rows read in place through the batch's views' directory (decision 0353 step 4), as a view's
    /// (`Viewed::device_view`), where a view's read reads them (`TapeRows::device_read`) and every document's entry
    /// holds what it reads; nothing makes its rows.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::DeviceView> {
        if self.batch.docs.is_empty() {
            return None;
        }
        // The directory first: its documents made, their derived columns with them (`derive`).
        let in_place = super::device_chunk::views_in_place(&self.batch)?;
        let (view, _) = self.rows.device_read(&self.batch, 0)?;
        if !entries_hold(view, &self.batch) {
            return None;
        }
        let in_place = in_place.read_of(view, Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync>)?;
        let rows = self.len();
        let home = self.home.get_or_init(|| crate::code_rule_dsl::facts::rows::Part::for_device_indexed(0, rows, rerail_blocks::relation::ADDED_INDEXES).ok()).clone()?;
        Some(crate::code_rule_dsl::facts::vtab::DeviceView { view, rows, in_place, home })
    }
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn columns(&self) -> Vec<String> {
        self.rows.columns().iter().map(|c| (*c).to_owned()).collect()
    }
    /// A run a document, in the rows' order (`TapeRows::order`).
    fn laid(&self) -> rerail_blocks::order::Laid {
        let (firsts, order) = (self.firsts(), self.rows.order());
        let mut laid = rerail_blocks::order::Laid::no_rows();
        for doc in 0..firsts.len() {
            laid.push(firsts.range(doc).len() as u32, order.clone());
        }
        laid
    }
    /// By what the column holds (`TapeRows::col_kind`), over the batch's documents: none of its rows read.
    fn col_bounds(&self, column: usize) -> Option<[i64; 2]> {
        self.rows.col_kind(column).map(|k| self.batch.bounds_of(k))
    }
    /// The rows as the run's kept statistics count them, or its own statistics do, until a read makes them (decision
    /// 0494: a batch given its counts makes no document for a `len`); then checked by the kept ones.
    fn len(&self) -> usize {
        let given = self.batch.given_rows(self.rows.name());
        if !self.batch.firsts_written()
            && let Some(n) = given.or_else(|| self.rows.statistics(&self.batch).map(|s| s[0].1 as usize))
        {
            return n;
        }
        let len = self.firsts().total();
        if let Some(n) = given.filter(|&n| n != len) {
            self.batch.docs.fail(format!("{}: {len} rows read, its kept statistics counted {n} (decision 0494)", self.rows.name()));
        }
        len
    }
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        self.rows.statistics(&self.batch)
    }
    fn failure(&self) -> Option<String> {
        self.batch.docs.failure()
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        let (doc, k) = self.locate(row);
        let mut out = [0; COLUMNS];
        self.read(doc, k, &mut out);
        out[column]
    }
    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let (doc, k) = self.locate(row);
        let mut all = [0; COLUMNS];
        self.read(doc, k, &mut all);
        for (o, &c) in out.iter_mut().zip(columns) {
            *o = all[c];
        }
    }
    /// Document after document, each one's rows in its items' order: no row's place searched.
    fn for_rows(&self, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) {
        let (mut all, mut row) = ([0; COLUMNS], vec![0; columns.len()]);
        let firsts = self.firsts();
        for doc in 0..self.per.len() {
            let (per, at, first) = (self.per(doc), self.at(doc), firsts.at(doc));
            let mut emit = |k: u32, item: u32| {
                self.rows.row(&at, &per.doc, item, k, &mut all);
                for (o, &c) in row.iter_mut().zip(columns) {
                    *o = all[c];
                }
                each(first + k as usize, &row);
            };
            match per.rows {
                Rows::None => {}
                Rows::Doc => emit(0, 0),
                Rows::Ranked { item, skip } => {
                    for (r, x) in at.p().ranks().iter(item).skip(skip as usize) {
                        emit(r - skip, x);
                    }
                }
            }
        }
    }
    fn rows_of_documents(&self, docs: &BTreeSet<u32>) -> Option<Vector<usize>> {
        let firsts = self.firsts();
        Some(docs.iter().filter_map(|&k| self.batch.docs.position(k)).flat_map(|i| firsts.range(i)).collect())
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        let per = if column == self.rows.own() {
            1
        } else if self.rows.keyed(column) {
            4
        } else {
            (self.len() / 64).max(1)
        };
        if batch { per * 8 } else { per }
    }
    fn indexed(&self, column: usize) -> bool {
        self.rows.keyed(column)
    }
    /// The items `find` gives that have rows, each its row.
    fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
        if !self.rows.keyed(column) {
            return None;
        }
        let mut rows = Vector::new();
        self.found(column, values, &mut |r| rows.push(r));
        rows.sort_unstable();
        rows.dedup();
        Some(rows)
    }
    /// `lookup`'s rows in its order, sorted in the probe's frame: a list made a probe was 2.07 M on cold PostHog.
    fn lookup_each(&self, column: usize, values: &[i64], each: &mut dyn FnMut(usize)) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(usize) = &mut |r| { let _caller = _kind.paused(); outer(r) };
        if !self.rows.keyed(column) {
            return false;
        }
        rerail_blocks::frame::op(|fr| {
            let mut rows = fr.vec::<u64>();
            self.found(column, values, &mut |r| rows.push(r as u64));
            rows.sort_unstable();
            let mut last = None;
            for &r in rows.iter() {
                if last != Some(r) {
                    each(r as usize);
                    last = Some(r);
                }
            }
        });
        true
    }
}

/// The token relations' names (`TokenNeighbour`), core.rerail's: `first_token(n, t)`, `last_token(n, t)`,
/// `token_before(x, t)`, `token_after(x, t)` (`tokens::VIEWS`).
pub const TOKENS: [&str; 4] = super::tokens::VIEWS;

/// `rr_token_named(p, i, c, start, end)` (`NamedChild`).
pub const NAMED: &str = "rr_token_named";

/// `doc(d, path, module)` (`DocRow`).
pub const DOC: &str = "doc";

/// core.rerail's `structural_before(n, s)`, `structural_after(n, s)` (`Gap`).
pub const STRUCTURAL: [&str; 2] = ["structural_before", "structural_after"];

/// `visit_index(n, i)` (`VisitIndex`).
pub const VISIT: &str = "visit_index";

/// `tree_digest(n, s)` (`TreeDigest`).
pub const DIGEST: &str = "tree_digest";

/// The views' counts' places (`made::view_counts`): the nodes, the token order's places (with a token, one before,
/// one after), and the nodes with a numbered tape parent and the root (`Item::Child`).
const NODES: usize = 0;
const LEADS: usize = 6;
const CHILDREN: usize = 10;

/// The relations `RowsView` serves, a batch of `shape`'s: none of them made as rows.
pub(super) fn served(shape: Shape) -> impl Iterator<Item = &'static str> {
    [DOC, NAMED, VISIT].into_iter().chain(TOKENS.into_iter().chain(STRUCTURAL).chain([DIGEST]).filter(move |_| shape == Shape::Core))
}

/// Relation `name`'s columns that hold a node's or a token's cell (`syntax::node_columns`), where `served` serves it:
/// those its kind says are nodes, and of those of no kind said, its own and its parent's, and a token relation's token.
/// `None` for a relation it does not serve.
pub(super) fn node_columns(name: &str) -> Option<Vec<usize>> {
    fn of(rows: &impl TapeRows) -> Vec<usize> {
        (0..rows.columns().len())
            .filter(|&c| match rows.col_kind(c) {
                Some(ColKind::Node | ColKind::NodeOrNone) => true,
                Some(_) => false,
                None => c == rows.own() || Some(c) == rows.parent(),
            })
            .collect()
    }
    let rels = [TokRel::First, TokRel::Last, TokRel::Before, TokRel::After];
    Some(match name {
        DOC => of(&DocRow),
        NAMED => of(&NamedChild),
        VISIT => of(&VisitIndex),
        DIGEST => of(&TreeDigest),
        _ => match (rels.into_iter().find(|&r| TOKENS[r as usize] == name), STRUCTURAL.iter().position(|t| *t == name)) {
            // A node and its token, whose id is a cell as a node's is (decision 0724 §9).
            (Some(rel), _) => (0..TokenNeighbour(rel).columns().len()).collect(),
            (_, Some(0)) => of(&Gap(Side::Before)),
            (_, Some(_)) => of(&Gap(Side::After)),
            _ => return None,
        },
    })
}

/// The views `served` names over `batch`.
pub(super) fn views(batch: &Arc<Batch>) -> Vec<(&'static str, Arc<dyn Source>)> {
    let mut out: Vec<(&'static str, Arc<dyn Source>)> = vec![
        (DOC, Arc::new(RowsView::new(batch, DocRow::new(batch)))),
        (NAMED, Arc::new(RowsView::new(batch, NamedChild))),
        (VISIT, Arc::new(RowsView::new(batch, VisitIndex))),
    ];
    if batch.shape == Shape::Core {
        out.push((DIGEST, Arc::new(RowsView::new(batch, TreeDigest))));
        for rel in [TokRel::First, TokRel::Last, TokRel::Before, TokRel::After] {
            out.push((TOKENS[rel as usize], Arc::new(RowsView::new(batch, TokenNeighbour(rel)))));
        }
        for side in [Side::Before, Side::After] {
            out.push((STRUCTURAL[side as usize], Arc::new(RowsView::new(batch, Gap(side)))));
        }
    }
    out
}

/// The directory's slots whose rows a document's views' counts do not give: `doc`'s, a row a file (decision 0494: a
/// read of `doc` alone makes no document). `Batch::firsts_at` writes them apart (`count_free`), and the views' fill
/// leaves them as written.
pub(super) fn free_slots() -> [usize; 1] {
    [DocRow.slot()]
}

/// Document `doc`'s rows of each relation at a slot of `free_slots`, in that order, none of its counts asked.
pub(super) fn count_free(batch: &Batch, doc: usize) -> [usize; 1] {
    [DocRow.counted(batch, doc, &|| unreachable!("doc's rows are counted by its files, not by its views")) as usize]
}

/// Document `doc`'s rows of each relation `views` serves over `batch`, at its slot (`TapeRows::slot`) of `by`, a row of
/// the views' directory's first rows (`Batch::firsts_at`), from its views' counts `counts`.
pub(super) fn count(batch: &Batch, doc: usize, counts: &ViewCounts, by: &mut [usize]) {
    fn put<R: TapeRows>(r: R, batch: &Batch, doc: usize, counts: &ViewCounts, by: &mut [usize]) {
        by[r.slot()] = r.counted(batch, doc, &|| *counts) as usize;
    }
    put(DocRow, batch, doc, counts, by);
    put(NamedChild, batch, doc, counts, by);
    put(VisitIndex, batch, doc, counts, by);
    if batch.shape == Shape::Core {
        put(TreeDigest, batch, doc, counts, by);
        for rel in [TokRel::First, TokRel::Last, TokRel::Before, TokRel::After] {
            put(TokenNeighbour(rel), batch, doc, counts, by);
        }
        for side in [Side::Before, Side::After] {
            put(Gap(side), batch, doc, counts, by);
        }
    }
}

/// Document `doc`'s derived columns that its program reads, made before a device reads its view entry (`ViewDoc`'s
/// runs point at them; an executor reads them as the host does).
pub(super) fn derive(batch: &Batch, doc: usize, device: bool) {
    let at = At { batch, doc };
    let wants = |rel: &str| batch.projection.wants(rel);
    if batch.shape == Shape::Core {
        for side in [Side::Before, Side::After] {
            if wants(STRUCTURAL[side as usize]) {
                Gap(side).atoms(&at);
            }
        }
        if wants(DIGEST) {
            TreeDigest::hashes(&at);
        }
    }
    if wants(NAMED) {
        NamedChild::places(&at);
    }
    if wants(VISIT) && batch.dialects.get(batch.docs.tag(doc)).is_some() {
        VisitIndex::places(&at);
    }
    // `text`'s rows, read in place (`view_text`): a node's or position's text interned, as a text test's scan interns
    // them all (`made::TextTest::scan`).
    if batch.shape == Shape::Core && wants("text") {
        texts(batch, doc);
    }
    // `def_unit`'s granule flags, read in place (`view_unit`), `name`'s kinds (`view_kind_flags`, `@rr_node_name` on
    // the device) and `op_at`'s fields (`view_op_at`): its language's one table.
    if wants("def_unit") || wants("name") || wants("op_at") {
        unit_flags(batch, doc);
    }
    // `value`'s values (`view_value`, `@rr_node_value` on the device): a valued document's, read once off its tape,
    // here where a device reads the directory (its kernels cannot ask for them later). The host's readers make a
    // document's at their first ask (`value_any`), its entry's run then pointed at them: a directory read by the host
    // alone (the join classes', which read no values) made every document's (data layer, 50 files: 81 samples, the
    // walk's 14 of the documents it read).
    if device && batch.projection.derived.contains(super::VALUE_REQ) {
        values(batch, doc);
    }
    // `doc`'s row, read in place (`view_doc`): its atoms in its entry, a file's alone (a tape value has none).
    // Written into the entry here, whenever its other fields were (`view_docs::ViewEntry::fill`): these two are
    // `derive`'s alone, written once, before a directory over the entry is made.
    if wants(DOC) && DocRow::is_file(batch, doc) {
        let p = at.p();
        p.derived.doc.get_or_init(|| {
            let [path, module] = DocRow.doc(&at).map(|a| u32::try_from(a).expect("an atom of 32 bits"));
            let e = p.entry().0.as_ptr();
            // SAFETY: the entry lies in the projection's block from its making; its `doc_path` and `doc_module` are
            // written by this alone, inside the `OnceLock`, and read once a directory over it is made, after.
            unsafe { ((*e).doc_path, (*e).doc_module) = (path, module) };
            [path, module]
        });
    }
}

/// The strings the views of `batch` that its projection reads hold (each interned when read), of every document: a
/// text test's scan tests the batch's strings (`Batch::vocabulary`), which a relation made as rows put in its strings
/// as it was made. Without them, a scan missed what a probe found: `match(…, g)` over `structural_before(n, g)`
/// found 463 or 467 violations by the plan the run chose (ab218).
pub(super) fn strings(batch: &Batch, wants: &dyn Fn(&str) -> bool, each: &mut dyn FnMut(&str)) {
    let doc = wants(DOC);
    let gaps: Vec<Gap> = [Side::Before, Side::After].into_iter().filter(|&s| batch.shape == Shape::Core && wants(STRUCTURAL[s as usize])).map(Gap).collect();
    for d in 0..batch.docs.len() {
        if doc {
            let docs = &batch.docs;
            each(docs.path(d));
            each(&super::doc_module(docs.path(d), docs.module(d), batch.shape == Shape::Core));
        }
        if gaps.is_empty() {
            continue;
        }
        let p = At { batch, doc: d };
        let p = p.p();
        let source = p.facts.source.as_str();
        for g in &gaps {
            g.walk(p, &mut |_, a, b| each(if a < b { &source[a as usize..b as usize] } else { "" }));
        }
    }
}

/// Atoms made into a projection's block: `texts` interned, in order.
fn interned(at: &At, texts: &[&str], what: &str) -> Cells<u32> {
    let syms = at.batch.atoms.intern_all(texts).unwrap_or_else(|e| panic!("{what} interned: {e}"));
    Cells::build(at.p().block(), syms.len().max(1), |out: &mut [u32]| {
        out[..syms.len()].copy_from_slice(&syms);
        syms.len().max(1)
    })
    .expect("a projection's block holds a view's atoms")
}

/// Which side of a node its gap is (`Gap`).
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum Side {
    Before,
    After,
}

/// core.rerail's `structural_before(n, s)` and `structural_after(n, s)`: the source between node `n` and its
/// neighbour on that side (the sibling before or after it on the tape, anonymous ones too, else its parent's edge); a
/// root's, between it and the source's edge. A row per node of the projection that is the tape's root or a child of
/// one of its nodes (`Item::Child`). `n` is the tape's; `s` is the gap's text interned, once per row on the
/// document's first read (a derived column: the tape holds the gap, not its atom). Made as rows they were 27 MB of
/// each chunk's block of sources at the M3's 300-file peak (ab217), `n` and `s` a row each.
pub(super) struct Gap(pub(super) Side);

impl Gap {
    /// Each row's gap, `(tape node, from, to)` in bytes of the source, in the tape's order of their parents.
    fn walk(&self, p: &Projected, each: &mut dyn FnMut(u32, u32, u32)) {
        let f = p.f();
        if !f.is_empty() && p.local_of_node(0) != NONE {
            match self.0 {
                Side::Before => each(0, 0, f.start(0)),
                Side::After => each(0, f.end(0), p.facts.source.len() as u32),
            }
        }
        for (_, q) in p.nodes() {
            let children = f.children(q);
            for (k, &c) in children.iter().enumerate() {
                if p.local_of_node(c) == NONE {
                    continue;
                }
                match self.0 {
                    Side::Before => each(c, if k == 0 { f.start(q) } else { f.end(children[k - 1]) }, f.start(c)),
                    Side::After => each(c, f.end(c), children.get(k + 1).map_or(f.end(q), |&d| f.start(d))),
                }
            }
        }
    }

    /// Each row's gap's atom, by its `Item::Child` rank: made on the document's first read, in one walk.
    fn atoms<'a>(&self, at: &'a At) -> &'a Cells<u32> {
        let p = at.p();
        p.derived.gaps[self.0 as usize].get_or_init(|| {
            let source = p.facts.source.as_str();
            let ranks = p.ranks();
            let mut texts: Vec<&str> = vec![""; ranks.count(Item::Child) as usize];
            self.walk(p, &mut |x, a, b| {
                if a < b {
                    texts[ranks.rank(Item::Child, x) as usize] = &source[a as usize..b as usize];
                }
            });
            interned(at, &texts, "a document's gaps")
        })
    }
}

impl TapeRows for Gap {
    type Doc = ();
    fn name(&self) -> &'static str {
        STRUCTURAL[self.0 as usize]
    }
    fn slot(&self) -> usize {
        TAPE + self.0 as usize
    }
    fn columns(&self) -> &'static [&'static str] {
        &["n", "s"]
    }
    fn own(&self) -> usize {
        0
    }
    fn rows(&self, _: &At) -> Rows {
        Rows::Ranked { item: Item::Child, skip: 0 }
    }
    fn counted(&self, _: &Batch, _: usize, counts: &dyn Fn() -> ViewCounts) -> u32 {
        counts()[CHILDREN]
    }
    fn doc(&self, _: &At) {}
    fn row(&self, at: &At, _: &(), x: u32, k: u32, out: &mut [i64]) {
        let p = at.p();
        out[0] = p.global(p.local_of_node(x));
        out[1] = i64::from(self.atoms(at)[k as usize]);
    }
}

/// core.rerail's tokens of a node or token (ESLint's token store, `tokens`): the first and last inside it, the one
/// before it and the one after it, read off the rank index (a rank and a select of the lexemes). Its rows are the
/// places that have one (`TokRel::rows`: `Item::Leads`, `Follows`, `Precedes`), marked by the projection's walk where
/// its program reads one.
pub(super) struct TokenNeighbour(pub(super) TokRel);

impl TapeRows for TokenNeighbour {
    type Doc = ();
    fn name(&self) -> &'static str {
        TOKENS[self.0 as usize]
    }
    fn slot(&self) -> usize {
        TOK + self.0 as usize
    }
    fn columns(&self) -> &'static [&'static str] {
        self.0.columns()
    }
    fn own(&self) -> usize {
        0
    }
    fn rows(&self, _: &At) -> Rows {
        Rows::Ranked { item: self.0.rows(), skip: 0 }
    }
    fn counted(&self, batch: &Batch, _: usize, counts: &dyn Fn() -> ViewCounts) -> u32 {
        let at = LEADS
            + match self.0.rows() {
                Item::Leads => 0,
                Item::Follows => 1,
                _ => 2,
            };
        if batch.shape == Shape::Core && batch.projection.wants(self.name()) { counts()[at] } else { 0 }
    }
    fn doc(&self, _: &At) {}
    /// By its place's id, which rises with its tape position where a token's id is its tape position (the default);
    /// under preorder ids a token's local id follows every node's, so its rows are in no order of their ids.
    fn order(&self) -> rerail_blocks::order::Order {
        assert!(matches!(super::node_ids(), super::NodeIds::Tape), "{}: its rows lie in order of their places' ids under tape ids alone", self.name());
        rerail_blocks::order::Order::on(self.own(), &[])
    }
    fn row(&self, at: &At, _: &(), x: u32, _: u32, out: &mut [i64]) {
        let p = at.p();
        let place = p.place_of(x);
        out[0] = p.global(place);
        out[1] = p.token_of(self.0, place);
    }
}

/// `rr_token_named(p, i, c, start, end)`: node `p`'s child `c`, its `i`th on the tape (anonymous ones counted), a named
/// node of the projection, and its byte span: the named part of `token`'s answer (decision 0174), whose anonymous
/// part (`rr_token_anon`) holds their texts. A row per node whose tape parent is a node of the projection
/// (`Item::Child` past the root).
pub(super) struct NamedChild;

impl NamedChild {
    /// The root's `Item::Child` mark, which is none of its rows.
    fn skip(p: &Projected) -> u32 {
        u32::from(p.ranks().is(Item::Child, 0))
    }

    /// Each row's parent (its local id) and `i`, by its `Item::Child` rank: made on the first read of a row, in one
    /// walk of the nodes' children (the tape holds no child's place among its siblings, and a node's parent is a
    /// search back on format 15).
    fn places<'a>(at: &'a At) -> &'a Cells<[u32; 2]> {
        let p = at.p();
        p.derived.named.get_or_init(|| {
            let ranks = p.ranks();
            let n = ranks.count(Item::Child) as usize;
            Cells::build(p.block(), n.max(1), |out: &mut [[u32; 2]]| {
                for (lq, q) in p.nodes() {
                    let mut i = 0;
                    p.f().each_child(q, |c| {
                        if let Some(r) = ranks.local(Item::Child, c) {
                            out[r as usize] = [lq, i];
                        }
                        i += 1;
                    });
                }
                n.max(1)
            })
            .expect("a projection's block holds a view's places")
        })
    }
}

impl TapeRows for NamedChild {
    type Doc = ();
    fn name(&self) -> &'static str {
        NAMED
    }
    fn slot(&self) -> usize {
        TAPE + 2
    }
    fn columns(&self) -> &'static [&'static str] {
        &["p", "i", "c", "start", "end_"]
    }
    fn own(&self) -> usize {
        2
    }
    fn parent(&self) -> Option<usize> {
        Some(0)
    }
    fn rows(&self, at: &At) -> Rows {
        Rows::Ranked { item: Item::Child, skip: Self::skip(at.p()) }
    }
    /// Its `Item::Child` marks but the root's, which the walk marks where tape node 0 is numbered (`skip`): a file's
    /// own tree's, and a guest's whose root is its tape's node 0 (a program on a tape of its own; not a fragment's
    /// expression inside its wrapper). A guest is walked with no anchors, so each numbered node but its first has a
    /// numbered parent: its marks are its nodes less one, and the root's. So the counts tell, no document made.
    fn counted(&self, batch: &Batch, doc: usize, counts: &dyn Fn() -> ViewCounts) -> u32 {
        let counts = counts();
        let root = counts[NODES] > 0 && (batch.docs.guest(doc).is_none() || counts[CHILDREN] >= counts[NODES]);
        counts[CHILDREN].saturating_sub(u32::from(root))
    }
    fn doc(&self, _: &At) {}
    fn row(&self, at: &At, _: &(), x: u32, k: u32, out: &mut [i64]) {
        let p = at.p();
        let [parent, i] = Self::places(at)[(k + Self::skip(p)) as usize];
        out[0] = p.global(parent);
        out[1] = i64::from(i);
        out[2] = p.global(p.local_of_node(x));
        out[3] = i64::from(p.f().start(x));
        out[4] = i64::from(p.f().end(x));
    }
    fn under(&self, at: &At, x: u32, each: &mut dyn FnMut(u32)) {
        at.p().f().each_child(x, each);
    }
}

/// core.rerail's and T's `doc(d, path, module)`: a row a file of the batch (a tape value, decision 0431, is no file's),
/// its key, its path and its module (`syntax::doc_module`), what its documents are given: none made for it. Made as
/// rows, a scan of it made every document's every relation (ab203: `exists_25`'s `doc($d, $p, _)` led its text
/// test's probe, and made the chunk's 260 documents whole, 61 MB of the block of sources at the M3's peak).
pub(super) struct DocRow;

impl DocRow {
    fn new(_: &Batch) -> Self {
        DocRow
    }

    /// Whether document `doc` is a file's: a tape value is none.
    fn is_file(batch: &Batch, doc: usize) -> bool {
        !batch.docs.guest(doc).is_some_and(|g| matches!(g.made, super::Made::Tape { .. }))
    }
}

impl TapeRows for DocRow {
    /// Its path's and its module's atoms.
    type Doc = [i64; 2];
    fn name(&self) -> &'static str {
        DOC
    }
    fn slot(&self) -> usize {
        rerail_clif::view_reads::DOC_VIEW
    }
    fn columns(&self) -> &'static [&'static str] {
        &["d", "path", "module"]
    }
    fn own(&self) -> usize {
        0
    }
    /// A file's key, and its path's and module's atoms.
    fn col_kind(&self, column: usize) -> Option<super::made::ColKind> {
        use super::made::ColKind;
        match column {
            0 => Some(ColKind::Key),
            1 | 2 => Some(ColKind::Atom),
            _ => None,
        }
    }
    fn rows(&self, at: &At) -> Rows {
        if Self::is_file(at.batch, at.doc) { Rows::Doc } else { Rows::None }
    }
    fn counted(&self, batch: &Batch, doc: usize, _: &dyn Fn() -> ViewCounts) -> u32 {
        u32::from(Self::is_file(batch, doc))
    }
    fn doc(&self, at: &At) -> [i64; 2] {
        let docs = &at.batch.docs;
        let module = super::doc_module(docs.path(at.doc), docs.module(at.doc), at.batch.shape == Shape::Core);
        let atoms = at.batch.atoms.intern_all(&[docs.path(at.doc), module.as_str()]).expect("a document's path and module interned");
        [i64::from(atoms[0]), i64::from(atoms[1])]
    }
    fn row(&self, at: &At, d: &[i64; 2], _: u32, _: u32, out: &mut [i64]) {
        out[0] = i64::from(at.batch.docs.key(at.doc));
        out[1] = d[0];
        out[2] = d[1];
    }
    fn keyed(&self, column: usize) -> bool {
        column < 3
    }
    /// By its key, its document; by its path or module, the documents the batch's interned paths and modules name.
    fn find(&self, batch: &Batch, column: usize, value: i64, each: &mut dyn FnMut(usize, u32)) {
        let keys = match column {
            // By its key: the one document, no list made (a list of the key a probe was 2.06 M on cold PostHog).
            0 => {
                if let Ok(k) = u32::try_from(value) && let Some(doc) = batch.docs.position(k) {
                    each(doc, 0);
                }
                return;
            }
            1 => batch.keys_of_paths(&[value]).unwrap_or_default(),
            _ => batch.keys_of_modules(&[value]).unwrap_or_default(),
        };
        for k in keys {
            if let Some(doc) = batch.docs.position(k) {
                each(doc, 0);
            }
        }
    }
    /// `view_doc`, its atoms in the entry where its program reads it (`derive`); a tape value's entry holds no row.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_read(&self, batch: &Batch, doc: usize) -> Option<(u32, bool)> {
        let held = !Self::is_file(batch, doc) || batch.docs[doc].derived.doc().is_some();
        Some((super::device_chunk::VIEW_DOC, held))
    }
    fn statistics(&self, batch: &Batch) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        batch.doc_statistics()
    }
}

/// `visit_index(n, i)`: node `n`'s key in the language's visit order, by granule run (`tree::keys_by_run`), in
/// `tree::visit_order`'s order (CPython's `ast` order in a Python document, the tape's elsewhere), of every document
/// with a grammar, a guest's too (decision 0597). A row a node (`Item::Node`); the order is a walk of the tape that the tape holds no index of: each
/// node's place is kept, 4 bytes a node of the projection, made on the document's first read (`//`).
/// Made as rows it was 13.7 MB of each chunk's block of sources at the M3's 300-file peak (ab200), `n` and `i` a row
/// each.
pub(super) struct VisitIndex;

impl VisitIndex {
    fn places<'a>(at: &'a At) -> &'a Cells<u32> {
        let p = at.p();
        p.derived.visits.get_or_init(|| {
            let dialect = at.batch.dialects.get(p.tag()).expect("a document with rows has a grammar");
            let python = crate::code_rule_dsl::language::tape_tag(crate::code_rule_dsl::language::GrammarDialect::Python) == Some(p.tag());
            let n = p.len() as usize;
            // Each node's key in the visit order, a walk the tape holds no index of
            let places = Cells::build(p.block(), n.max(1), |out: &mut [u32]| {
                out.fill(NONE);
                let mut order = Vec::with_capacity(n);
                super::tree::visit_order(p, dialect, python, &mut |l, i| {
                    out[l as usize] = i;
                    order.push(l);
                });
                super::tree::keys_by_run(&order, |l| (p.global(l) as u32) >> rerail_clif::ids::INDEX_BITS, out);
                n.max(1)
            })
            .expect("a projection's block holds a view's places");
            // Its entry's run (`view_visit` reads it), written here alone, whoever makes the places first: a host read
            // of the rows before its entry was filled, or `derive` after.
            // SAFETY: the entry lies in the projection's block from its making; its `visits` is written by this alone,
            // inside the `OnceLock`, and read by a view's read only once the `OnceLock` holds it (`device_read`).
            unsafe { rerail_clif::ids::Run::set(&raw mut (*p.entry().0.as_ptr()).visits, places.as_ptr(), places.len()) };
            places
        })
    }
}

impl TapeRows for VisitIndex {
    type Doc = ();
    fn name(&self) -> &'static str {
        VISIT
    }
    fn slot(&self) -> usize {
        rerail_clif::view_reads::VISIT_VIEW
    }
    fn columns(&self) -> &'static [&'static str] {
        &["n", "i"]
    }
    fn own(&self) -> usize {
        0
    }
    fn rows(&self, at: &At) -> Rows {
        if at.batch.dialects.get(at.batch.docs.tag(at.doc)).is_some() { Rows::Ranked { item: Item::Node, skip: 0 } } else { Rows::None }
    }
    fn counted(&self, batch: &Batch, doc: usize, counts: &dyn Fn() -> ViewCounts) -> u32 {
        if batch.dialects.get(batch.docs.tag(doc)).is_some() { counts()[NODES] } else { 0 }
    }
    fn doc(&self, _: &At) {}
    fn row(&self, at: &At, _: &(), _: u32, k: u32, out: &mut [i64]) {
        out[0] = at.p().global(k);
        out[1] = i64::from(Self::places(at)[k as usize]);
    }
    /// `view_visit`, each node's place in its entry's `visits`, which `places` points it at where its program reads
    /// `visit_index` (`derive`); a document with no grammar has no row.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_read(&self, batch: &Batch, doc: usize) -> Option<(u32, bool)> {
        let held = batch.dialects.get(batch.docs.tag(doc)).is_none() || batch.docs[doc].derived.visits.get().is_some();
        Some((super::device_chunk::VIEW_VISIT, held))
    }
}

/// `tree_digest(n, h)` (`@tree_digest(n)`): a structural hash of each node's subtree (`core_rr::digests`), of the
/// nodes of a document with a grammar that parsed (a withheld one numbers none). A row a node (`Item::Node`); `h` is
/// the hash's 64-bit value (`core_rr::digest_value`), a number, no text. A hash is of the whole subtree, which the
/// tape holds no digest of: each node's 32 bytes are a derived column of the projection's block, 32 bytes a node,
/// made on the document's first read, and read in place by the row and by `@tree_digest_hex` (the 64 hex digits, a
/// text made only where a rule asks a node's). They were the nodes' atoms, interned on the first read: every node's
/// 64 digits, 9,484 of the 15,048 hex atoms of the Python pack over 10 files, for PYI062's few Literal members. Made
/// as rows it was 6.8 MB of each chunk's block of sources at the M3's 300-file peak (ab200).
pub(super) struct TreeDigest;

impl TreeDigest {
    /// Each node's hash, by local id: made on the document's first read; zero for a document with no grammar, or
    /// withheld.
    pub(super) fn hashes<'a>(at: &'a At) -> &'a Cells<[u8; 32]> {
        let p = at.p();
        p.derived.digests.get_or_init(|| {
            let len = p.len() as usize;
            let dialect = at.batch.dialects.get(at.batch.docs.tag(at.doc)).filter(|_| !at.batch.docs.withheld(at.doc));
            // The subtrees' hashes: the tape holds the nodes, not their digests
            Cells::build(p.block(), len.max(1), |out: &mut [[u8; 32]]| {
                if let Some(dialect) = dialect {
                    let (hash, _) = super::core_rr::digests(p.f(), dialect, true, false);
                    for (local, id, _) in p.node_ids() {
                        out[local as usize] = hash[id as usize];
                    }
                }
                len.max(1)
            })
            .expect("a projection's block holds a view's digests")
        })
    }
}

impl TapeRows for TreeDigest {
    type Doc = ();
    fn name(&self) -> &'static str {
        DIGEST
    }
    fn slot(&self) -> usize {
        TAPE + 3
    }
    fn columns(&self) -> &'static [&'static str] {
        &["n", "s"]
    }
    fn own(&self) -> usize {
        0
    }
    fn rows(&self, at: &At) -> Rows {
        VisitIndex.rows(at)
    }
    fn counted(&self, batch: &Batch, doc: usize, counts: &dyn Fn() -> ViewCounts) -> u32 {
        VisitIndex.counted(batch, doc, counts)
    }
    fn doc(&self, _: &At) {}
    fn row(&self, at: &At, _: &(), _: u32, k: u32, out: &mut [i64]) {
        out[0] = at.p().global(k);
        out[1] = super::core_rr::digest_value(&Self::hashes(at)[k as usize]);
    }
}

impl<R: TapeRows> RowsView<R> {
    /// The rows `find` gives of `values` on `column` (a keyed one), each given to `each`, unsorted and maybe twice.
    fn found(&self, column: usize, values: &[i64], each: &mut dyn FnMut(usize)) {
        let firsts = self.firsts();
        for &v in values {
            self.rows.find(&self.batch, column, v, &mut |doc, x| {
                let per = self.per(doc);
                let at = self.at(doc);
                let rank = match per.rows {
                    Rows::Ranked { .. } => per.rows.rank(at.p(), x),
                    Rows::Doc => (x == 0).then_some(0),
                    Rows::None => None,
                };
                if let Some(k) = rank {
                    each(firsts.at(doc) + k as usize);
                }
            });
        }
    }
}
