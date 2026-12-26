//! A corpus run's file-local results, memoised per file (decision 0052): what the chunks hand on for one document
//! (its rows of each exported relation and its file-local outputs' rows) under its content, its path and the run's
//! plan. A later run whose plan is the same reads a file's entry instead of parsing and evaluating it.
//!
//! The rows are replayable as they are because their values are stable across runs: a document's key is its path's in
//! the store (`doc_keys`, AD-017), a node is `key << 32 | index` in its tape (a function of the content and the grammar),
//! a kind is its grammar code, and a symbol is stored as its string (decision 0240 §4, `image`), and read as the
//! reading process's atom of it. The plan names everything else the rows depend on: the engine build, the
//! grammar version and the file-local program (its constants as atoms). It is one per run, so the run's manifest names
//! it (decision 0053); the document key is in the entry, and an entry under another key is a miss.

use crate::code_rule_dsl::logic::profile::CarriedExt;
use rerail_blocks::vector::Vector;
use crate::content_store::{ContentStore, HashKey, SourceId, StoreError, StoreResult};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub mod image;

/// Underlying block storage for a phase export: either an in-memory `InRel` from the phase's `setfix` run, or a
/// committed `blocks::layer::Layer` block mmap'd from disk / frozen in memory (Option A: one canonical block format).
#[derive(Clone)]
pub enum BlockData {
    InRel(std::sync::Arc<crate::code_rule_dsl::logic::native::component::InRel>),
    Layer(crate::code_rule_dsl::facts::layer_source::LayerBlock),
}

/// A phase export handed directly in its block-resident atom-space relation (`InRel` or committed `LayerBlock` —
/// CPU+GPU coherent, zero copy, zero string roundtrip).
#[derive(Clone)]
pub struct BlockExport {
    /// Block-resident atom-space relation.
    pub data: BlockData,
    /// Column domains (`Domain::Name`, `Domain::Path`, `Domain::Int`).
    pub domains: Vec<crate::code_rule_dsl::logic::plan::lower::Domain>,
    /// Whether the phase's cross-file maintenance reported this export unchanged (`0` delta).
    pub unchanged: bool,
    /// Delta row counts `(gone, added)` from cross-file maintenance, if maintained.
    pub delta: Option<(usize, usize)>,
    /// Optional row-major flat `(gone, added)` delta rows from cross-file maintenance (present when small enough to
    /// drive O(log N) probe-key invalidation in `CorpusMemoLayer`).
    pub delta_rows: Option<(Vector<i64>, Vector<i64>)>,
}

/// Phase exports carried in block-resident atom form alongside `Facts`.
pub type BlockFacts = BTreeMap<String, BlockExport>;

impl BlockExport {
    /// Wrap a live in-memory `InRel`.
    pub fn from_inrel(
        rel: std::sync::Arc<crate::code_rule_dsl::logic::native::component::InRel>,
        domains: Vec<crate::code_rule_dsl::logic::plan::lower::Domain>,
        unchanged: bool,
        delta: Option<(usize, usize)>,
    ) -> Self {
        Self { data: BlockData::InRel(rel), domains, unchanged, delta, delta_rows: None }
    }

    /// Wrap a committed / mmap'd `LayerBlock`.
    pub fn from_layer(
        layer: crate::code_rule_dsl::facts::layer_source::LayerBlock,
        domains: Vec<crate::code_rule_dsl::logic::plan::lower::Domain>,
        unchanged: bool,
        delta: Option<(usize, usize)>,
    ) -> Self {
        Self { data: BlockData::Layer(layer), domains, unchanged, delta, delta_rows: None }
    }

    /// Attach exact row-major `(gone, added)` delta rows from cross-file maintenance.
    pub fn with_delta_rows(mut self, rows: Option<(Vector<i64>, Vector<i64>)>) -> Self {
        self.delta_rows = rows;
        self
    }

    /// Order-independent wrapping-sum digest of row-major flat `i64` rows, matching `LayerHead::state_digest`.
    pub fn rows_digest_u64(flat: &[i64], width: usize) -> u64 {
        if width == 0 || flat.is_empty() {
            return 0;
        }
        let mut acc = 0u64;
        for row in flat.chunks_exact(width) {
            acc = acc.wrapping_add(rerail_blocks::layer::row_digest(row.iter().copied()));
        }
        acc
    }

    /// Order-independent wrapping-sum `state_digest` over all live rows, identical to `LayerBlock::state_digest()`.
    /// O(1) for `LayerBlock`; parallel scan for `InRel`.
    pub fn state_digest(&self) -> u64 {
        match &self.data {
            BlockData::Layer(lb) => lb.state_digest(),
            BlockData::InRel(rel) => {
                let live = self.live_ids();
                let k = rel.k;
                if live.len() >= 4096 {
                    use rayon::prelude::*;
                    crate::code_rule_dsl::logic::profile::on_cores(|| {
                        live.par_chunks(4096)
                            .carried()
                            .map(|chunk| {
                                let mut acc = 0u64;
                                for &id in chunk {
                                    let row = rel.at(id);
                                    acc = acc.wrapping_add(rerail_blocks::layer::row_digest((0..k).map(|c| row.at(c))));
                                }
                                acc
                            })
                            .reduce(|| 0u64, u64::wrapping_add)
                    })
                } else {
                    let mut acc = 0u64;
                    for id in live {
                        let row = rel.at(id);
                        acc = acc.wrapping_add(rerail_blocks::layer::row_digest((0..k).map(|c| row.at(c))));
                    }
                    acc
                }
            }
        }
    }

    /// Whether `domains` can be handed directly as a block export without dialect/node decoding.
    pub fn eligible_domains(domains: &[crate::code_rule_dsl::logic::plan::lower::Domain]) -> bool {
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        !domains.is_empty() && domains.iter().all(|d| matches!(d, Domain::Name | Domain::Path | Domain::Int))
    }

    /// Column count.
    pub fn arity(&self) -> usize {
        match &self.data {
            BlockData::InRel(rel) => rel.k,
            BlockData::Layer(lb) => lb.arity(),
        }
    }

    /// Live row count.
    pub fn row_count(&self) -> usize {
        match &self.data {
            BlockData::InRel(rel) => rel.rows(),
            BlockData::Layer(lb) => lb.len(),
        }
    }

    /// Zero-copy `Source` over the block relation (CPU+GPU readable in place via `in_block()`, O(1) statistics).
    pub fn source(&self, names: Vec<String>) -> std::sync::Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
        match &self.data {
            BlockData::InRel(rel) => rel.source(names),
            BlockData::Layer(lb) => lb.source(names),
        }
    }

    /// Live row indices (`0..len` excluding any `dead` tombstones).
    pub fn live_ids(&self) -> Vec<usize> {
        match &self.data {
            BlockData::InRel(rel) => {
                let n = rel.len();
                if rel.dead.is_empty() {
                    (0..n).collect()
                } else {
                    (0..n)
                        .filter(|&id| !crate::code_rule_dsl::logic::native::component::is_dead(&rel.dead, id as u32))
                        .collect()
                }
            }
            BlockData::Layer(lb) => (0..lb.len()).collect(),
        }
    }

    /// Read row `id`'s cells into `out` (`out.len() == self.arity()`).
    #[inline]
    pub fn row_into(&self, id: usize, out: &mut [i64]) {
        match &self.data {
            BlockData::InRel(rel) => {
                let r = rel.values(id);
                out.copy_from_slice(&r);
            }
            BlockData::Layer(lb) => lb.row_into(id as u32, out),
        }
    }

    /// Greatest store atom ID referenced in any `Name`/`Path` column (for `Atoms::reads_in_place` guard on reload).
    pub fn max_atom(&self) -> Option<u32> {
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        let has_atom = self.domains.iter().any(|d| matches!(d, Domain::Name | Domain::Path));
        if !has_atom || self.row_count() == 0 {
            return None;
        }
        let k = self.arity();
        let mut max_id = 0u32;
        let mut row = vec![0i64; k];
        for id in self.live_ids() {
            self.row_into(id, &mut row);
            for (&v, &d) in row.iter().zip(&self.domains) {
                match d {
                    Domain::Name if v > 0 => max_id = max_id.max(v as u32),
                    Domain::Path => {
                        let base = rerail_blocks::located::path_atom(v);
                        max_id = max_id.max(base);
                    }
                    _ => {}
                }
            }
        }
        (max_id > 0).then_some(max_id)
    }

    /// Persist this export as a committed `blocks::layer::Layer` `.blk` file (canonical Option A format, CPU+GPU
    /// mmap-readable in place via `LayerBlock::open`).
    pub fn write_layer(&self, path: &std::path::Path) -> std::result::Result<(crate::code_rule_dsl::facts::layer_source::LayerBlock, Option<u32>), String> {
        use crate::code_rule_dsl::facts::layer_source::LayerBlock;
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        use rerail_blocks::layer::{ColType, Placement, Shape};

        let k = self.arity();
        let mut shape = Shape::run(vec![ColType::I64; k], (0..k as u16).collect(), None);
        shape.placement = Placement::KeptFile;
        let live = self.live_ids();
        let n = live.len();
        // Track max atom in the same pass while writing cells.
        let max_atom = std::sync::atomic::AtomicU32::new(0);
        let has_atom = self.domains.iter().any(|d| matches!(d, Domain::Name | Domain::Path));
        let get_cell = |r: usize, c: usize| -> i64 {
            let id = live[r];
            let v = match &self.data {
                BlockData::InRel(rel) => rel.at(id).at(c),
                BlockData::Layer(lb) => lb.get(id as u32, c),
            };
            if has_atom {
                match self.domains[c] {
                    Domain::Name if v > 0 => {
                        max_atom.fetch_max(v as u32, std::sync::atomic::Ordering::Relaxed);
                    }
                    Domain::Path => {
                        let base = rerail_blocks::located::path_atom(v);
                        max_atom.fetch_max(base, std::sync::atomic::Ordering::Relaxed);
                    }
                    _ => {}
                }
            }
            v
        };
        let lb = LayerBlock::write(Some(path), &shape, n, false, false, &get_cell)?;
        let max = max_atom.load(std::sync::atomic::Ordering::Relaxed);
        Ok((lb, (max > 0).then_some(max)))
    }

    /// Decodes all live rows into `Vec<Vec<Value>>` using `atoms` (only needed when persisting round asks or
    /// falling back to legacy `Facts`).
    pub fn to_values(&self, atoms: &crate::content_store::atoms::Atoms) -> Vec<Vec<crate::code_rule_dsl::logic::front::Value>> {
        use crate::code_rule_dsl::logic::front::Value;
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        let k = self.arity();
        let live = self.live_ids();
        let mut out = Vec::with_capacity(live.len());
        let mut buf = vec![0i64; k];
        atoms.with_interner(|interner| {
            for id in live {
                self.row_into(id, &mut buf);
                let mut row = Vec::with_capacity(k);
                for (&v, &d) in buf.iter().zip(self.domains.iter()) {
                    match d {
                        Domain::Name => {
                            let s = interner.str(v as u32).unwrap_or("");
                            row.push(Value::Str(s.into()));
                        }
                        Domain::Path => {
                            let base = rerail_blocks::located::path_atom(v);
                            let s = interner.str(base).unwrap_or("");
                            let p = rerail_lang::code_rule_dsl::path_tables::path_text(s, v);
                            row.push(Value::Str(p.into()));
                        }
                        _ => row.push(Value::Int(v)),
                    }
                }
                out.push(row);
            }
        });
        out
    }
}

/// Hash a single block-export row identically to `rel_rows_digest` / `StageDigests::of` (`Value` encoding).
fn hash_block_row(
    row: &[i64],
    domains: &[crate::code_rule_dsl::logic::plan::lower::Domain],
    interner: &crate::content_store::atoms::Interner,
) -> [u8; 32] {
    use crate::code_rule_dsl::logic::plan::lower::Domain;
    let mut h = Sha256::new();
    for (&v, &d) in row.iter().zip(domains.iter()) {
        match d {
            Domain::Name => {
                let s = interner.str(v as u32).unwrap_or("");
                h.update(b"s");
                h.update((s.len() as u64).to_le_bytes());
                h.update(s.as_bytes());
            }
            Domain::Path => {
                let base = rerail_blocks::located::path_atom(v);
                let s = interner.str(base).unwrap_or("");
                let p = rerail_lang::code_rule_dsl::path_tables::path_text(s, v);
                h.update(b"s");
                h.update((p.len() as u64).to_le_bytes());
                h.update(p.as_bytes());
            }
            _ => {
                h.update(b"i");
                h.update(v.to_le_bytes());
            }
        }
    }
    h.finalize().into()
}

/// Order-independent digest of one block export's live rows, identical to `rel_rows_digest`.
pub fn block_rows_digest(block: &BlockExport, atoms: &crate::content_store::atoms::Atoms) -> [u8; 32] {
    let live = block.live_ids();
    let k = block.arity();
    let mut row_hashes: Vec<[u8; 32]> = if live.len() >= 1024 {
        use rayon::prelude::*;
        crate::code_rule_dsl::logic::profile::on_cores(|| {
            let mut v: Vec<[u8; 32]> = live
                .par_chunks(2048)
                .carried()
                .flat_map_iter(|chunk| {
                    atoms.with_interner(|interner| {
                        let mut row = vec![0i64; k];
                        chunk
                            .iter()
                            .map(|&id| {
                                block.row_into(id, &mut row);
                                hash_block_row(&row, &block.domains, interner)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            v.sort_unstable();
            v
        })
    } else {
        let mut v: Vec<[u8; 32]> = atoms.with_interner(|interner| {
            let mut row = vec![0i64; k];
            live.iter()
                .map(|&id| {
                    block.row_into(id, &mut row);
                    hash_block_row(&row, &block.domains, interner)
                })
                .collect()
        });
        v.sort_unstable();
        v
    };
    let mut hash = Sha256::new();
    hash.update((row_hashes.len() as u64).to_le_bytes());
    for h in row_hashes.drain(..) {
        hash.update(h);
    }
    hash.finalize().into()
}

/// The memo's fact schema: bumped when an entry's meaning changes.
/// Its entries cannot outlive their plans (decision 0053: the plan names the engine build, and dead plans are
/// collected).
const SCHEMA: u32 = 9;


/// The entry's key for the identities of the relations it holds (decision 0225 §2): two words of each export's and
/// file-local output's identity (`identities`) it was made under. A relation's rows in an entry are its rows only
/// when its identity now is among them; a relation with no rows for the file has no key in `rows`, so whether it
/// is held is read here, not from `rows`. An `own:` key: it holds no symbol. An entry whose rows stand as stored
/// takes more of them kept over it (`identities_of`, decision 0280).
pub const COVERED: &str = "own:covered";

/// The entry's key for a stage's held relations a guest's rows reach in it (decision 0734, the run's `guest_rows`): each
/// relation's name's words (`guest_words`). A hit decodes it with its `own:` rows, where its other rows are not
/// decoded, so its stage's run drops those relations as an evaluated chunk's does. By name, not identity: a held
/// relation has none of its own (`COVERED` names exports and outputs), and a hit's plan is the program that named it.
pub const GUESTS: &str = "own:guests";

/// The words relation `rel` is held by in `GUESTS`: its name's SHA-256, two words.
pub fn guest_words(rel: &str) -> [i64; 2] {
    use sha2::Digest as _;
    let d: [u8; 32] = sha2::Sha256::digest(rel.as_bytes()).into();
    covered_words(&d)
}

/// What a hit read for its outputs alone decodes besides its outputs (decision 0117 step 1): its `own:` rows (its tree
/// counts and `COVERED`), not its export or base rows, which the kept inputs hold. An entry is one image (decision
/// 0240 §4), so it is held whole and only these are decoded; `Found::whole` decodes the rest if the kept inputs fail.
pub fn outputs_alone(rel: &str) -> bool {
    rel.starts_with("own:")
}

/// An entry's `outputs` key of the requests its chunk's fixpoint answered with tape values at a string of its file,
/// or of a value it asked for (decision 0431 §8: `rr_embed_req`'s string node and grammar, `@parse`'s and `@splice`'s
/// requests, `Answered`), in the order answered. A chunk that reads the entry makes its values in the corpus batch
/// from them, as the fixpoint admitted them (`Guests::admit`, `Guests::admit_value`): each tape found by its text among
/// the root's last runs' and its source named in the manifest (0431 R6), as the run that parsed it named it. A chunk of
/// partial hits whose cone sees guests admits them before its run, as far as the cone sees them: no entry keeps a
/// base relation's rows
/// (decision 0458 step 4), so they are made again. Not an output.
pub const VALUES: &str = "values:";

/// An entry's `outputs` key for a file's syntax or parse gap (`path`, `code`, `message`): carried beside its outputs so
/// warm runs (both RRIM per-file hits and `CorpusMemoLayer` batch hits) report the same per-file gaps as cold runs.
/// Not an output relation.
pub const SOURCE_GAP: &str = "source-gap:";

/// Whether `key` in `Entry::outputs` is entry metadata (`VALUES` or `SOURCE_GAP`), not a policy output relation.
pub fn is_meta_output(key: &str) -> bool {
    key == VALUES || key == SOURCE_GAP
}

/// Records a file's source gap (`path`, `code`, `message`) on `entry`.
pub fn put_source_gap(entry: &mut Entry, path: &str, code: &str, message: &str) {
    use crate::code_rule_dsl::logic::plan::output::{Cell, Rows, col};
    let mut rows = Rows::new(vec![col::TEXT, col::TEXT, col::TEXT]);
    rows.push(&[Cell::Text(path), Cell::Text(code), Cell::Text(message)]);
    entry.outputs.insert(SOURCE_GAP.to_owned(), (Vector::new(), rows));
}

/// The source gap (`code`, `message`) recorded on `entry`, if any.
pub fn source_gap(entry: &Entry) -> Option<(String, String)> {
    use crate::code_rule_dsl::logic::plan::output::Cell;
    let (_, rows) = entry.outputs.get(SOURCE_GAP)?;
    if rows.is_empty() || rows.width() < 3 {
        return None;
    }
    match (rows.cell(0, 1), rows.cell(0, 2)) {
        (Cell::Text(code), Cell::Text(message)) => Some((code.to_owned(), message.to_owned())),
        _ => None,
    }
}

/// Decodes `(path, (code, message))` entries from merged `SOURCE_GAP` rows (e.g. from `CorpusMemoLayer::collect_outputs`).
pub fn source_gaps_from_rows(rows: &crate::code_rule_dsl::logic::plan::output::Rows) -> Vec<(String, (String, String))> {
    use crate::code_rule_dsl::logic::plan::output::Cell;
    if rows.width() < 3 {
        return Vec::new();
    }
    (0..rows.len())
        .filter_map(|i| match (rows.cell(i, 0), rows.cell(i, 1), rows.cell(i, 2)) {
            (Cell::Text(path), Cell::Text(code), Cell::Text(message)) => {
                Some((path.to_owned(), (code.to_owned(), message.to_owned())))
            }
            _ => None,
        })
        .collect()
}

/// A request the fixpoint answered with a tape value (`VALUES`): a string asked as a grammar's (`rr_embed_req`), or
/// a value `@parse` or `@splice` asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    /// The string at node `at`, parsed as `grammar`; `source`, its tape value's source (the text's sha256), where one
    /// was made: a hit names it (`Parses::name_kept`) without its host's tree. Held in the row's text column, empty for
    /// none (as an entry made before kept it).
    Embed { at: i64, grammar: String, source: Option<[u8; 32]> },
    /// `@parse`'s or `@splice`'s request.
    Value(super::guests::Request),
}

impl Answered {
    /// Its tape value's grammar and source, where the row names one: an `@parse` value's text's sha256, or an
    /// embedded string's (`Guests::value_source`).
    pub fn source(&self) -> Option<(&str, [u8; 32])> {
        use sha2::Digest as _;
        match self {
            Self::Embed { grammar, source, .. } => source.map(|d| (grammar.as_str(), d)),
            Self::Value(super::guests::Request::Parse { grammar, text, .. }) => Some((grammar.as_str(), sha2::Sha256::digest(text.as_bytes()).into())),
            Self::Value(super::guests::Request::Splice { .. }) => None,
        }
    }

    /// The node it was asked at: the files that own its document keep it.
    pub fn at(&self) -> i64 {
        match self {
            Self::Embed { at, .. } | Self::Value(super::guests::Request::Parse { at, .. }) => *at,
            Self::Value(super::guests::Request::Splice { node, .. }) => *node,
        }
    }

    /// The rows `VALUES` holds them in: a kind (0 `Embed`, 1 `@parse`, 2 `@splice`), the node, and two texts (a
    /// grammar and a text, or the tape spliced in).
    pub fn rows() -> super::super::output::Rows {
        use super::super::output::col;
        super::super::output::Rows::new(vec![col::INT, col::INT, col::TEXT, col::TEXT])
    }

    /// Its row of `rows`.
    pub fn push(&self, rows: &mut super::super::output::Rows) {
        use super::super::output::Cell;
        let hex;
        let (kind, a, b) = match self {
            Self::Embed { grammar, source, .. } => {
                hex = source.map(|d| d.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap_or_default();
                (0, grammar.as_str(), hex.as_str())
            }
            Self::Value(super::guests::Request::Parse { grammar, text, .. }) => (1, grammar.as_str(), text.as_str()),
            Self::Value(super::guests::Request::Splice { with, .. }) => (2, with.as_str(), ""),
        };
        rows.push(&[Cell::Int(kind), Cell::Int(self.at()), Cell::Text(a), Cell::Text(b)]);
    }

    /// The requests `rows` hold (`push`'s), in order.
    pub fn read(rows: &super::super::output::Rows) -> Vec<Self> {
        use super::super::output::Cell;
        (0..rows.len())
            .filter_map(|i| match (rows.cell(i, 0), rows.cell(i, 1), rows.cell(i, 2), rows.cell(i, 3)) {
                (Cell::Int(0), Cell::Int(at), Cell::Text(g), t) => {
                    let source = match t {
                        Cell::Text(h) if h.len() == 64 => {
                            let mut d = [0u8; 32];
                            d.iter_mut().enumerate().all(|(i, b)| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).map(|x| *b = x).is_ok()).then_some(d)
                        }
                        _ => None,
                    };
                    Some(Self::Embed { at, grammar: g.to_owned(), source })
                }
                (Cell::Int(1), Cell::Int(at), Cell::Text(g), Cell::Text(t)) => Some(Self::Value(super::guests::Request::Parse { at, grammar: g.to_owned(), text: t.to_owned() })),
                (Cell::Int(2), Cell::Int(node), Cell::Text(w), _) => Some(Self::Value(super::guests::Request::Splice { node, with: w.to_owned() })),
                _ => None,
            })
            .collect()
    }
}

/// The words `identity` is held by in `COVERED`.
pub fn covered_words(identity: &[u8; 32]) -> [i64; 2] {
    [i64::from_le_bytes(identity[..8].try_into().expect("8 bytes")), i64::from_le_bytes(identity[8..16].try_into().expect("8 bytes"))]
}

/// The identities `entry` holds (`COVERED`).
pub fn covered(entry: &Entry) -> HashSet<[i64; 2]> {
    entry.rows.get(COVERED).map(|(_, v)| v.as_chunks::<2>().0.iter().map(|w| [w[0], w[1]]).collect()).unwrap_or_default()
}

/// Whether `a` and `b` hold the same rows (exported or output) of relation `rel`, in any order.
pub fn same_relation(a: &Entry, b: &Entry, rel: &str) -> bool {
    let rows = |e: &Entry| -> Option<(usize, Vec<Vector<i64>>)> {
        e.rows.get(rel).filter(|(_, v)| !v.is_empty()).map(|(w, v)| {
            let mut rows: Vec<Vector<i64>> = v.chunks_exact((*w).max(1)).map(Vector::<i64>::from).collect();
            rows.sort_unstable();
            (*w, rows)
        })
    };
    // An output's rows by their values (`Rows::shown`, sorted): two entries' texts are numbered apart.
    let lines = |e: &Entry| -> Option<Vec<Vec<String>>> { e.outputs.get(rel).filter(|(_, r)| !r.is_empty()).map(|(_, r)| r.shown()) };
    rows(a) == rows(b) && lines(a) == lines(b)
}

/// What is written of an entry whose rows stand as stored (decision 0280): the identities it holds now (`COVERED`),
/// kept over the stored entry, whose rows, lines and other identities they are.
pub fn identities_of(entry: &Entry) -> Entry {
    Entry { key: entry.key, rows: entry.rows.get(COVERED).map(|v| (COVERED.to_owned(), v.clone())).into_iter().collect(), ..Entry::default() }
}

/// Records that `entry` holds the relations of `identities`.
pub fn cover<'a>(entry: &mut Entry, identities: impl Iterator<Item = &'a [u8; 32]>) {
    // The rows written once, flat, sorted as pairs in place: a set of the held words, a list of pairs and the rows
    // made of it were 0.43 M on cold PostHog.
    let mut flat: Vector<i64> = entry.rows.get(COVERED).map(|(_, v)| v.as_slice()).unwrap_or_default().iter().copied().collect();
    flat.extend(identities.flat_map(covered_words));
    let (pairs, _) = flat.as_chunks_mut::<2>();
    pairs.sort_unstable();
    let mut kept = 0;
    for i in 0..pairs.len() {
        if kept == 0 || pairs[i] != pairs[kept - 1] {
            pairs[kept] = pairs[i];
            kept += 1;
        }
    }
    flat.truncate(2 * kept);
    match entry.rows.get_mut(COVERED) {
        Some(held) => *held = (2, flat),
        None => { entry.rows.insert(COVERED.to_owned(), (2, flat)); }
    }
}

/// Each of `rels`' identity in the file-local program `local` (decision 0225 §2): `plan::identities`, a digest of its
/// stratum's rules and of what they read down to the inputs, with the inputs whose rows are not in the program's
/// text digested with their values where a relation's rules reach them: the run's options (`option_input`) and the
/// earlier phases' exports (`phased`), and the projection the base rows are made under (`base`,
/// `Projection::rows_digest`), and the text tests' patterns (`patterns`, `Vocabulary::pattern_of`). So an export's
/// identity changes when a rule it is derived from does, or what the documents' rows are made of, and only then.
pub(in crate::code_rule_dsl) fn identities(
    local: &crate::code_rule_dsl::logic::plan::body::Placed,
    rels: &BTreeSet<String>,
    options: &serde_json::Value,
    phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
    base: &[u8; 32],
    patterns: &dyn Fn(&str) -> Option<String>,
) -> Result<BTreeMap<String, [u8; 32]>, String> {
    Ok(strata(local, rels)?.identities(options, phased, base, patterns))
}

/// What a relation's memo identity is made of in a file-local program (`identities`): its strata's identity (a
/// digest of its stratum's rules and of what they read down to the inputs), and the relations whose rows its rules
/// may be read with as values: the inputs and option inputs they reach. A function of the program alone, so a
/// prepared program keeps it (decision 0246 §4): a run adds the options, the earlier phases' rows and the projection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Strata {
    /// Each relation's strata identity, and the relations it reaches that may hold values (`identities`' leaves):
    /// relations that reach the same leaves share them.
    pub by_rel: BTreeMap<String, ([u8; 32], std::sync::Arc<[String]>)>,
}

/// `rels`' `Strata` in the file-local program `local`.
pub fn strata(local: &crate::code_rule_dsl::logic::plan::body::Placed, rels: &BTreeSet<String>) -> Result<Strata, String> {
    // Read from the program's version (t36 item 7): its components, dependencies first, and each one's rules by head.
    let sccs = local.components().map_err(|e| e.to_string())?;
    let ids = crate::code_rule_dsl::logic::plan::Leaves::of_placed(local.clone()).identities_by_heads(&sccs).map_err(|e| e.to_string())?;
    let v = &local.v;
    let at: HashMap<&str, usize> = sccs.iter().enumerate().flat_map(|(i, scc)| scc.iter().map(move |r| (r, i))).collect();
    let mut reads: Vec<Vec<&str>> = vec![Vec::new(); sccs.len()];
    for k in 0..local.len() {
        let rule = local.rule(k);
        if let Some(&i) = at.get(v.rel_name(rule.head().rel())) {
            reads[i].extend(rule.reads().map(|a| v.rel_name(a.rel())));
        }
    }
    // The leaves each stratum reaches, in the strata's order: an option input, or a relation its program does not
    // derive (an input; an earlier phase's export is one), where `identities` asks which hold values; through every
    // other derived relation.
    let mut reach: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for (scc, reads) in sccs.iter().zip(&reads) {
        let mut leaves: BTreeSet<&str> = BTreeSet::new();
        for &rel in reads {
            if crate::code_rule_dsl::typing::file_local::option_input(rel) || !at.contains_key(rel) {
                leaves.insert(rel);
            } else if let Some(more) = reach.get(rel) {
                leaves.extend(more.iter().copied());
            }
        }
        for rel in scc {
            reach.insert(rel, leaves.clone());
        }
    }
    let by_rel = rels
        .iter()
        .filter_map(|rel| {
            let id = *ids.get(rel)?;
            Some((rel.clone(), (id, reach.get(rel.as_str()).map(|l| l.iter().map(|r| (*r).to_owned()).collect()).unwrap_or_else(|| std::sync::Arc::from(Vec::new())))))
        })
        .collect();
    Ok(Strata { by_rel })
}

impl Strata {
    /// Each relation's identity (decision 0225 §2): its strata's, with the inputs whose rows are not in the program's
    /// text digested with their values where its rules reach them: the run's options (`option_input`) and the earlier
    /// phases' exports (`phased`), and the projection the base rows are made under (`base`,
    /// `Projection::rows_digest`). So an export's identity changes when a rule it is derived from does, or what the
    /// documents' rows are made of, and only then.
    /// `patterns`: what a text test's input relation tests (`Vocabulary::pattern_of`). Its rows are the batch's, made
    /// from the run's tests, so its relation's name says nothing of them: `strtest_0` is `contains("o")` in one program
    /// and `contains("a")` in its edit, whose rules are otherwise the same.
    pub fn identities(&self, options: &serde_json::Value, phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>, base: &[u8; 32], patterns: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, [u8; 32]> {
        self.identities_with(options, phased, base, patterns, &|r| crate::code_rule_dsl::typing::file_local::setting_input(r))
    }

    /// `identities`, with `is_setting` deciding which phased exports are keyed by `SettingsDigests` (covering both
    /// decision 0705 `.export` keys and decision 0710 `.decl ... setting/keyed/by_path` qualifiers).
    pub fn identities_with(
        &self,
        options: &serde_json::Value,
        phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
        base: &[u8; 32],
        patterns: &dyn Fn(&str) -> Option<String>,
        is_setting: &dyn Fn(&str) -> bool,
    ) -> BTreeMap<String, [u8; 32]> {
        self.identities_with_blocks_and_settings(options, phased, &BTreeMap::new(), None, base, patterns, is_setting)
    }

    pub fn identities_with_blocks(
        &self,
        options: &serde_json::Value,
        phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
        blocks: &BlockFacts,
        atoms: Option<&crate::content_store::atoms::Atoms>,
        base: &[u8; 32],
        patterns: &dyn Fn(&str) -> Option<String>,
    ) -> BTreeMap<String, [u8; 32]> {
        self.identities_with_blocks_and_settings(options, phased, blocks, atoms, base, patterns, &|r| crate::code_rule_dsl::typing::file_local::setting_input(r))
    }

    /// `identities_with_blocks`, with `is_setting` deciding which phased exports are keyed by `SettingsDigests`
    /// (covering both decision 0705 `.export` keys and decision 0710 `.decl ... setting/keyed/by_path` qualifiers).
    pub fn identities_with_blocks_and_settings(
        &self,
        options: &serde_json::Value,
        phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
        blocks: &BlockFacts,
        atoms: Option<&crate::content_store::atoms::Atoms>,
        base: &[u8; 32],
        patterns: &dyn Fn(&str) -> Option<String>,
        is_setting: &dyn Fn(&str) -> bool,
    ) -> BTreeMap<String, [u8; 32]> {
        let options_str = self.by_rel.values().any(|(_, reached)| reached.iter().any(|r| crate::code_rule_dsl::typing::file_local::option_input(r))).then(|| options.to_string());
        // Precompute each phased relation's row-set digest at most once instead of re-formatting and re-hashing
        // every phased table for every local relation that reaches it.
        let mut rel_digests: HashMap<&str, [u8; 32]> = HashMap::new();
        let mut out = BTreeMap::new();
        for (rel, (id, reached)) in &self.by_rel {
            let mut hash = Sha256::new();
            hash.update(b"rerail.corpus-local-identity/v2\0");
            hash.update(id);
            hash.update(base);
            if let Some(opts) = &options_str
                && reached.iter().any(|r| crate::code_rule_dsl::typing::file_local::option_input(r))
            {
                hash.update(opts.as_bytes());
            }
            for (r, pattern) in reached.iter().filter_map(|r| Some((r, patterns(r)?))) {
                hash.update(b"pattern\0");
                hash.update(r.as_bytes());
                hash.update([0]);
                hash.update(pattern.as_bytes());
                hash.update([0]);
            }
            // A setting (`file_local::setting_input` or 0710 `Setting::of`) keys a file's entry by the rows that file
            // can read of it (`SettingsDigests::identities`), not by all of them.
            // A stage's export (decision 0709) keys it by the rows of it the file reads, at its probes (`StageDigests`).
            let by_rows: Vec<&str> = reached
                .iter()
                .map(String::as_str)
                .filter(|r| (phased.contains_key(*r) || blocks.contains_key(*r)) && !is_setting(r) && !crate::code_rule_dsl::logic::plan::phased::is_probed(r))
                .collect();
            let digest: [u8; 32] = hash.finalize().into();
            let final_digest = if by_rows.is_empty() {
                with_row_digests(digest, std::iter::empty())
            } else {
                for &r in &by_rows {
                    rel_digests.entry(r).or_insert_with(|| {
                        if let (Some(b), Some(a)) = (blocks.get(r), atoms) {
                            block_rows_digest(b, a)
                        } else {
                            rel_rows_digest(&phased[r])
                        }
                    });
                }
                with_row_digests(digest, by_rows.iter().map(|&r| (r, rel_digests[r])))
            };
            out.insert(rel.clone(), final_digest);
        }
        out
    }
}

/// What a memoised relation's rows can read of the project's settings (decision 0665, `file_local::setting_input`):
/// the settings of its own file alone, or any file's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsScope {
    /// The file's own: its `package_for` and `tsconfig_for` rows, and the rows of the folders they name.
    OwnFile,
    /// Every file's.
    All,
}

/// How each of `rels` reads the settings in the file-local program `local` (decision 0665); a relation reading none is
/// left out. Per rule, a read of a setting keyed by a path (`package_for(p, dir)`) is its own file's where `p` is its
/// document's path (`doc(d, p, _)`), and a read of one keyed by a folder (`package_field(dir, …)`) is where `dir` is
/// a folder its own path's row names. A derived relation is keyed so too through a column its rules carry the key in
/// (`package_dep(dir, k, m) :- package_field(dir, k, m)`). A read through any other key (a constant, another file's
/// path, a variable its head drops) is of every file's rows, and so is a memoised relation still keyed by one.
pub fn settings_scopes(local: &crate::code_rule_dsl::logic::plan::body::Placed, rels: &BTreeSet<String>) -> BTreeMap<String, SettingsScope> {
    use crate::code_rule_dsl::logic::program_image::TermRef;
    use crate::code_rule_dsl::logic::plan::phased::{Keyed, declared_key};
    /// A relation's reads of the settings: of any file's, of its own file's, and keyed by its columns' paths or folders.
    #[derive(Clone, Default, PartialEq)]
    struct Reach {
        all: bool,
        own: bool,
        folder: BTreeSet<usize>,
        path: BTreeSet<usize>,
    }
    let v = &local.v;
    let fields = crate::code_rule_dsl::logic::plan::fields::Fields::of(local);
    // Each relation's declared key (`phased::declared_key`, or decision 0710 `.decl ... setting / keyed / by_path`),
    // looked up once: the fixpoints below read it for every atom of every rule, each round.
    let keys: std::cell::RefCell<Vec<Option<Option<Keyed>>>> = std::cell::RefCell::new(vec![None; v.rel_end() as usize]);
    let key = |a: &crate::code_rule_dsl::logic::program_image::AtomRef<'_>| -> Option<Keyed> {
        keys.borrow_mut()[a.rel().0 as usize]
            .get_or_insert_with(|| {
                let rel = v.rel_name(a.rel());
                declared_key(rel).or_else(|| {
                    fields.as_ref().and_then(|f| crate::code_rule_dsl::logic::front::ast::Setting::of(f.qualifiers_of(rel))).map(|s| match s {
                        crate::code_rule_dsl::logic::front::ast::Setting::Keyed => Keyed::ByKey(None),
                        crate::code_rule_dsl::logic::front::ast::Setting::ByPath(c) => Keyed::ByPath(c),
                        crate::code_rule_dsl::logic::front::ast::Setting::Whole => Keyed::Whole,
                    })
                })
            })
            .clone()
    };
    let base = |k: Option<Keyed>| -> Option<Reach> {
        match k? {
            Keyed::ByKey(_) => Some(Reach { folder: [0].into(), ..Reach::default() }),
            Keyed::ByPath(_) => Some(Reach { path: [0].into(), ..Reach::default() }),
            // Keyed by nothing (`env`, `py_names__dj_app_defers`): every file's rows.
            Keyed::Whole => Some(Reach { all: true, ..Reach::default() }),
        }
    };
    // Rule `rule`'s paths that are its own document's: `doc(d, p, _)`'s, and those a relation carries in a column
    // filled from one (`owned`, with `owned`'s columns so far).
    let own_paths = |rule: &crate::code_rule_dsl::logic::program_image::RuleRef<'_>, owned: &HashMap<String, BTreeSet<usize>>| -> HashSet<crate::code_rule_dsl::logic::program_image::Slot> {
        rule.body()
            .filter_map(|l| l.atom())
            .filter(|a| !a.neg())
            .flat_map(|a| {
                let name = v.rel_name(a.rel());
                let cols: Vec<usize> = if name == "doc" { vec![1] } else { owned.get(name).map(|c| c.iter().copied().collect()).unwrap_or_default() };
                cols.into_iter().filter_map(move |c| a.args().nth(c)?.var())
            })
            .collect()
    };
    // The columns each derived relation carries its own document's path in, to their fixed point as `named`'s
    // (decision 0786): a column every rule of it fills from its own path (`governed(d, f) :- doc(d, f, _), …`), so a
    // setting read by that column (`package_for(f, dir)` beside `governed(d, f)`) is its own file's row, not every
    // file's (a file added anywhere added a `package_for` row, and every file's entry missed).
    let owned: HashMap<String, BTreeSet<usize>> = {
        let mut owned: HashMap<String, BTreeSet<usize>> = HashMap::new();
        for rule in v.rules() {
            owned.entry(v.rel_name(rule.head().rel()).to_owned()).or_insert_with(|| (0..rule.head().args().count()).collect());
        }
        loop {
            let mut kept: HashMap<String, BTreeSet<usize>> = HashMap::new();
            for rule in v.rules() {
                let own = own_paths(&rule, &owned);
                let cols: BTreeSet<usize> = rule.head().args().enumerate().filter(|(_, t)| t.var().is_some_and(|x| own.contains(&x))).map(|(j, _)| j).collect();
                let head = v.rel_name(rule.head().rel()).to_owned();
                let both = kept.get(&head).map_or(cols.clone(), |had| had.intersection(&cols).copied().collect());
                kept.insert(head, both);
            }
            if kept == owned {
                owned.retain(|_, cols| !cols.is_empty());
                break owned;
            }
            owned = kept;
        }
    };
    // A rule's own paths (its document's, `doc(d, p, _)`, or carried in `owned`), and the folders its own file's rows
    // name: read at its own path (`package_for(p, dir)`), or carried in a column of a derived relation made from them
    // (`named`).
    let anchors = |rule: &crate::code_rule_dsl::logic::program_image::RuleRef<'_>, named: &HashMap<String, BTreeSet<usize>>| {
        let atoms: Vec<_> = rule.body().filter_map(|l| l.atom()).filter(|a| !a.neg()).collect();
        let own = own_paths(rule, &owned);
        let mut folders: HashSet<_> = atoms
            .iter()
            .filter_map(|a| match key(a) {
                Some(Keyed::ByPath(c)) => c.map(|c| (a, c)),
                _ => None,
            })
            .filter(|(a, _)| a.args().next().and_then(|t| t.var()).is_some_and(|p| own.contains(&p)))
            .filter_map(|(a, c)| a.args().nth(c).and_then(|t| t.var()))
            .collect();
        for a in &atoms {
            if let Some(cols) = named.get(v.rel_name(a.rel())) {
                folders.extend(cols.iter().filter_map(|&c| a.args().nth(c).and_then(|t| t.var())));
            }
        }
        // A key a row read under one of them names (`resolved(k, q) by_key 1`, `k` the file's own ask): the facts
        // under `q` are the file's own too.
        loop {
            let more: Vec<_> = atoms
                .iter()
                .filter_map(|a| match key(a) {
                    Some(Keyed::ByKey(c)) => c.map(|c| (a, c)),
                    _ => None,
                })
                .filter(|(a, _)| a.args().next().and_then(|t| t.var()).is_some_and(|k| folders.contains(&k)))
                .filter_map(|(a, c)| a.args().nth(c).and_then(|t| t.var()))
                .filter(|x| !folders.contains(x))
                .collect();
            if more.is_empty() {
                break;
            }
            folders.extend(more);
        }
        (own, folders)
    };
    // `named` first, greatest fixed point (review F3): a column is a derived relation's anchor when EVERY rule of it
    // fills the column from one, so a rule filling it from anything else makes it any file's key.
    let mut named: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for rule in v.rules() {
        named.entry(v.rel_name(rule.head().rel()).to_owned()).or_insert_with(|| (0..rule.head().args().count()).collect());
    }
    loop {
        let mut kept: HashMap<String, BTreeSet<usize>> = HashMap::new();
        for rule in v.rules() {
            let (_, folders) = anchors(&rule, &named);
            let cols: BTreeSet<usize> = rule.head().args().enumerate().filter(|(_, t)| t.var().is_some_and(|x| folders.contains(&x))).map(|(j, _)| j).collect();
            let head = v.rel_name(rule.head().rel()).to_owned();
            let both = kept.get(&head).map_or(cols.clone(), |had| had.intersection(&cols).copied().collect());
            kept.insert(head, both);
        }
        if kept == named {
            named.retain(|_, cols| !cols.is_empty());
            break;
        }
        named = kept;
    }
    let mut reach: HashMap<String, Reach> = HashMap::new();
    loop {
        let mut changed = false;
        for rule in v.rules() {
            let head = v.rel_name(rule.head().rel());
            let head_at = |t: TermRef<'_>| -> Option<usize> { t.var().and_then(|s| rule.head().args().position(|h| h.var() == Some(s))) };
            let atoms: Vec<_> = rule.body().filter_map(|l| l.atom()).collect();
            let (own, folders) = anchors(&rule, &named);
            let mut got = reach.get(head).cloned().unwrap_or_default();
            for a in &atoms {
                let rel = v.rel_name(a.rel());
                let Some(r) = base(key(a)).or_else(|| reach.get(rel).cloned()) else { continue };
                got.all |= r.all;
                got.own |= r.own;
                for (keys, by_folder) in [(&r.folder, true), (&r.path, false)] {
                    for &c in keys {
                        let t = a.args().nth(c);
                        let anchored = t.and_then(|t| t.var()).is_some_and(|x| if by_folder { folders.contains(&x) } else { own.contains(&x) });
                        match (anchored, t.and_then(head_at)) {
                            (true, _) => got.own = true,
                            (false, Some(j)) if by_folder => {
                                got.folder.insert(j);
                            }
                            (false, Some(j)) => {
                                got.path.insert(j);
                            }
                            (false, None) => got.all = true,
                        }
                    }
                }
            }
            if reach.get(head) != Some(&got) && got != Reach::default() {
                reach.insert(head.to_owned(), got);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    rels.iter()
        .filter_map(|rel| {
            let r = reach.get(rel.as_str())?;
            let all = r.all || !r.folder.is_empty() || !r.path.is_empty();
            Some((rel.clone(), if all { SettingsScope::All } else { SettingsScope::OwnFile }))
        })
        .collect()
}

/// The digests of the project's settings rows (decision 0665): all of them, and each file's own (`SettingsScope`), by
/// its path's atom. Made from the repository's relations as the run binds them, read where they are.
#[derive(Default)]
pub struct SettingsDigests {
    all: [u8; 32],
    /// Each setting keyed by a path, its rows by that path; keyed by a folder, by that folder: (relation, row).
    by_path: HashMap<i64, Vec<(usize, Vec<i64>)>>,
    /// The folder or target column of each relation keyed by a path (`file_local::setting_by_path`), by its index.
    hop: HashMap<usize, usize>,
    by_folder: HashMap<i64, Vec<(usize, Vec<i64>)>>,
    /// The column of each relation keyed in column 0 that names further keys (`file_local::setting_key_hop`).
    key_hop: HashMap<usize, usize>,
}

impl SettingsDigests {
    /// Of `rels`: each setting the run binds, by name (resolved via `phased::declared_key`).
    pub fn of(rels: &[(&str, &dyn crate::code_rule_dsl::facts::vtab::Source)]) -> Self {
        let keyed: Vec<(&str, Option<crate::code_rule_dsl::logic::plan::phased::Keyed>, &dyn crate::code_rule_dsl::facts::vtab::Source)> = rels
            .iter()
            .map(|&(name, source)| (name, crate::code_rule_dsl::logic::plan::phased::declared_key(name), source))
            .collect();
        Self::of_keyed(&keyed)
    }

    /// Of `rels`: each setting the run binds, with its resolved key (covering both decision 0705 `.export`/`.keyed` and
    /// decision 0710 `.decl ... setting/keyed/by_path`).
    pub fn of_keyed(rels: &[(&str, Option<crate::code_rule_dsl::logic::plan::phased::Keyed>, &dyn crate::code_rule_dsl::facts::vtab::Source)]) -> Self {
        use crate::code_rule_dsl::logic::plan::phased::Keyed;
        let mut out = SettingsDigests::default();
        let mut hash = Sha256::new();
        hash.update(b"rerail.settings/v1\0");
        let mut sorted: Vec<&(&str, Option<Keyed>, &dyn crate::code_rule_dsl::facts::vtab::Source)> = rels.iter().collect();
        sorted.sort_by_key(|(name, ..)| *name);
        for (k, (name, key, source)) in sorted.into_iter().enumerate() {
            let width = source.columns().len();
            let mut rows: Vec<Vec<i64>> = (0..source.len()).map(|i| (0..width).map(|c| source.value(i, c)).collect()).collect();
            rows.sort_unstable();
            hash.update(name.as_bytes());
            hash.update([0]);
            for row in &rows {
                row.iter().for_each(|x| hash.update(x.to_le_bytes()));
            }
            let keyed = match key {
                Some(Keyed::ByPath(hop)) => {
                    if let Some(c) = hop {
                        out.hop.insert(k, *c);
                    }
                    Some(&mut out.by_path)
                }
                Some(Keyed::ByKey(hop)) => {
                    if let Some(c) = hop {
                        out.key_hop.insert(k, *c);
                    }
                    Some(&mut out.by_folder)
                }
                Some(Keyed::Whole) | None => None,
            };
            if let Some(keyed) = keyed {
                for row in rows.into_iter().filter(|r| !r.is_empty()) {
                    keyed.entry(row[0]).or_default().push((k, row));
                }
            }
        }
        out.all = hash.finalize().into();
        out
    }

    /// The digest of every settings row.
    pub fn all(&self) -> [u8; 32] {
        self.all
    }

    /// The digest `scope` reads for the file whose path is atom `path`.
    pub fn digest(&self, scope: SettingsScope, path: i64) -> [u8; 32] {
        if scope == SettingsScope::All {
            return self.all;
        }
        let mut hash = Sha256::new();
        hash.update(b"rerail.settings-of-a-file/v1\0");
        let own = self.by_path.get(&path).map(Vec::as_slice).unwrap_or_default();
        // The keys its own rows name, and those the rows under them name in turn (`by_key C`), to their closure.
        let mut folders: BTreeSet<i64> = own.iter().filter_map(|(k, r)| r.get(*self.hop.get(k)?).copied()).collect();
        let mut todo: Vec<i64> = folders.iter().copied().collect();
        while let Some(f) = todo.pop() {
            for (k, r) in self.by_folder.get(&f).into_iter().flatten() {
                if let Some(&x) = self.key_hop.get(k).and_then(|c| r.get(*c))
                    && folders.insert(x)
                {
                    todo.push(x);
                }
            }
        }
        for (k, row) in own.iter().chain(folders.iter().flat_map(|f| self.by_folder.get(f).into_iter().flatten())) {
            hash.update((*k as u64).to_le_bytes());
            row.iter().for_each(|x| hash.update(x.to_le_bytes()));
            hash.update([0xff]);
        }
        hash.finalize().into()
    }

    /// `ids` for the file whose path is atom `path`: each relation that reads the settings (`scopes`) under the rows
    /// it can read of them.
    pub fn identities(&self, ids: &BTreeMap<String, [u8; 32]>, scopes: &BTreeMap<String, SettingsScope>, path: i64) -> BTreeMap<String, [u8; 32]> {
        let (own, all) = (self.digest(SettingsScope::OwnFile, path), self.all);
        ids.iter()
            .map(|(rel, id)| {
                let id = match scopes.get(rel) {
                    None => *id,
                    Some(scope) => {
                        let mut hash = Sha256::new();
                        hash.update(b"rerail.corpus-local-identity-settings/v1\0");
                        hash.update(id);
                        hash.update(if *scope == SettingsScope::All { all } else { own });
                        hash.finalize().into()
                    }
                };
                (rel.clone(), id)
            })
            .collect()
    }
}

/// A value of a stage's export's row or of a probe's, as one key's bytes: a text by its content, a number by its value.
fn key_bytes(out: &mut Vec<u8>, text: Option<&str>, int: i64) {
    match text {
        Some(t) => {
            out.push(b's');
            out.extend_from_slice(&(t.len() as u64).to_le_bytes());
            out.extend_from_slice(t.as_bytes());
        }
        None => {
            out.push(b'i');
            out.extend_from_slice(&int.to_le_bytes());
        }
    }
}

/// Compact digest list for a probe key: stores a single 32-byte row digest inline (avoiding a `Vec` heap allocation
/// for the common 1-row-per-key case) and spills to a `Vec` only on multi-row keys.
#[derive(Clone, Debug)]
enum SmallDigests {
    One([u8; 32]),
    Many(Vec<[u8; 32]>),
}

impl SmallDigests {
    fn push(&mut self, d: [u8; 32]) {
        match self {
            Self::One(first) => *self = Self::Many(vec![*first, d]),
            Self::Many(v) => v.push(d),
        }
    }

    fn sort_unstable(&mut self) {
        if let Self::Many(v) = self {
            v.sort_unstable();
        }
    }

    fn as_slice(&self) -> &[[u8; 32]] {
        match self {
            Self::One(d) => std::slice::from_ref(d),
            Self::Many(v) => v.as_slice(),
        }
    }
}

/// Specification of one placed probe keying a stage export.
#[derive(Clone, Debug)]
pub struct ProbeSpec {
    pub probe: String,
    pub export: String,
    pub cols: Vec<usize>,
    pub is_twin: bool,
}

/// Compact read-only map from encoded probe key bytes to sorted row SHA-256 digests.
/// Replaces `FxHashMap<Box<[u8]>, SmallDigests>` (~500 MB on PostHog) with contiguous key & digest arrays
/// plus an exact-sized `hashbrown::HashTable<u32>` (~90 MB, zero per-row `Box<[u8]>` or `Vec` heap allocations).
#[derive(Clone, Default)]
struct ProbeDigestTable {
    key_bytes: Vec<u8>,
    digests: Vec<[u8; 32]>,
    entries: Vec<ProbeKeyEntry>,
    table: hashbrown::HashTable<u32>,
}

#[derive(Clone, Copy)]
struct ProbeKeyEntry {
    key_off: u32,
    key_len: u32,
    dig_off: u32,
    dig_len: u32,
}

#[inline]
fn probe_key_hash(k: &[u8]) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut h = rustc_hash::FxHasher::default();
    k.hash(&mut h);
    h.finish()
}

impl ProbeDigestTable {
    #[inline]
    fn key_slice(&self, e: ProbeKeyEntry) -> &[u8] {
        let s = e.key_off as usize;
        &self.key_bytes[s..s + e.key_len as usize]
    }

    #[inline]
    fn get(&self, key: &[u8]) -> Option<&[[u8; 32]]> {
        let h = probe_key_hash(key);
        let &idx = self.table.find(h, |&i| self.key_slice(self.entries[i as usize]) == key)?;
        let e = self.entries[idx as usize];
        let s = e.dig_off as usize;
        Some(&self.digests[s..s + e.dig_len as usize])
    }

    fn from_map(map: rustc_hash::FxHashMap<Box<[u8]>, SmallDigests>) -> Self {
        let total_digs: usize = map.values().map(|d| d.as_slice().len()).sum();
        let total_keys: usize = map.keys().map(|k| k.len()).sum();
        let mut out = Self {
            key_bytes: Vec::with_capacity(total_keys),
            digests: Vec::with_capacity(total_digs),
            entries: Vec::with_capacity(map.len()),
            table: hashbrown::HashTable::with_capacity(map.len()),
        };
        for (k, mut ds) in map {
            ds.sort_unstable();
            let key_off = out.key_bytes.len() as u32;
            out.key_bytes.extend_from_slice(&k);
            let dig_off = out.digests.len() as u32;
            out.digests.extend_from_slice(ds.as_slice());
            let idx = out.entries.len() as u32;
            out.entries.push(ProbeKeyEntry {
                key_off,
                key_len: k.len() as u32,
                dig_off,
                dig_len: ds.as_slice().len() as u32,
            });
            let h = probe_key_hash(&k);
            out.table.insert_unique(h, idx, |&i| {
                let e = out.entries[i as usize];
                probe_key_hash(&out.key_bytes[e.key_off as usize..e.key_off as usize + e.key_len as usize])
            });
        }
        out
    }

    /// Builds a packed `ProbeDigestTable` from parallel chunk outputs `(chunk_key_bytes, [(off, len, digest)])`
    /// via parallel sort-grouping: zero per-row `Box<[u8]>` or `Vec` heap allocs and exact-sized hash table.
    fn from_chunks(chunks: Vec<(Vec<u8>, Vec<(u32, u32, [u8; 32])>)>, allow_par: bool) -> Self {
        use rayon::prelude::*;
        let total_rows: usize = chunks.iter().map(|(_, v)| v.len()).sum();
        if total_rows == 0 {
            return Self::default();
        }
        let mut key_bufs: Vec<Vec<u8>> = Vec::with_capacity(chunks.len());
        let mut recs: Vec<(u64, u32, u32, u32, [u8; 32])> = Vec::with_capacity(total_rows);
        for (ci, (kbuf, rows)) in chunks.into_iter().enumerate() {
            let ci32 = ci as u32;
            for (off, len, d) in rows {
                let k = &kbuf[off as usize..(off + len) as usize];
                recs.push((probe_key_hash(k), ci32, off, len, d));
            }
            key_bufs.push(kbuf);
        }
        let cmp = |a: &(u64, u32, u32, u32, [u8; 32]), b: &(u64, u32, u32, u32, [u8; 32])| {
            a.0.cmp(&b.0)
                .then_with(|| {
                    let ka = &key_bufs[a.1 as usize][a.2 as usize..(a.2 + a.3) as usize];
                    let kb = &key_bufs[b.1 as usize][b.2 as usize..(b.2 + b.3) as usize];
                    ka.cmp(kb)
                })
                .then_with(|| a.4.cmp(&b.4))
        };
        if allow_par && total_rows >= 4096 {
            crate::code_rule_dsl::logic::profile::on_cores(|| recs.par_sort_unstable_by(cmp));
        } else {
            recs.sort_unstable_by(cmp);
        }

        let mut digests: Vec<[u8; 32]> = Vec::with_capacity(total_rows);
        let mut key_bytes: Vec<u8> = Vec::new();
        let mut entries: Vec<ProbeKeyEntry> = Vec::new();
        let mut entry_hashes: Vec<u64> = Vec::new();

        let mut i = 0usize;
        while i < recs.len() {
            let (h, ci, off, len, d0) = recs[i];
            let k0 = &key_bufs[ci as usize][off as usize..(off + len) as usize];
            let key_off = key_bytes.len() as u32;
            key_bytes.extend_from_slice(k0);
            let dig_off = digests.len() as u32;
            digests.push(d0);
            i += 1;
            while i < recs.len() && recs[i].0 == h {
                let (_, ci2, off2, len2, d2) = recs[i];
                let k2 = &key_bufs[ci2 as usize][off2 as usize..(off2 + len2) as usize];
                if k2 != k0 {
                    break;
                }
                digests.push(d2);
                i += 1;
            }
            entries.push(ProbeKeyEntry {
                key_off,
                key_len: len,
                dig_off,
                dig_len: (digests.len() as u32) - dig_off,
            });
            entry_hashes.push(h);
        }
        drop(recs);
        drop(key_bufs);
        key_bytes.shrink_to_fit();
        entries.shrink_to_fit();

        let mut table = hashbrown::HashTable::with_capacity(entries.len());
        for (idx, &h) in entry_hashes.iter().enumerate() {
            table.insert_unique(h, idx as u32, |&j| entry_hashes[j as usize]);
        }
        Self { key_bytes, digests, entries, table }
    }
}

/// Materialized hash index of stage exports, built lazily only when more than [`STAGE_LAZY_THRESHOLD`] files query
/// [`StageDigests`] (so small edits skip building an index over millions of stage export rows).
#[derive(Default)]
struct StageIndex {
    /// Each probe: its export, and the export's rows by the probe's columns' values, each row's digest.
    probes: BTreeMap<String, (String, ProbeDigestTable)>,
    /// Each export read whole somewhere, by the digest of every row.
    whole: BTreeMap<String, [u8; 32]>,
}

/// Number of per-file `StageDigests` queries served by direct atom-space block scans before materializing the full
/// probe index.
const STAGE_LAZY_THRESHOLD: usize = 4;

/// The stages' exports (decision 0709 §3), each indexed by the columns its probes fix: a file's entry is kept under
/// the rows of an export at the values its probes (file-local outputs of its own rows) hold, not under every row.
#[derive(Default)]
pub struct StageDigests {
    /// Placed probes targeting local/twin relations.
    probe_specs: Vec<ProbeSpec>,
    /// Exports that must be hashed whole.
    whole_exports: BTreeSet<String>,
    /// Each memoised relation's exports reached, in order.
    reach: BTreeMap<String, Vec<String>>,
    /// The probes read from an entry's exported rows, not its outputs: a probe of values the split located (decision
    /// 0680), whose twin the cross part reads back. Their keys are the store's atoms, as the entry's rows hold them.
    twins: BTreeSet<String>,
    /// Block-resident exports captured from earlier phases (O(1) Arc/mmap clone).
    blocks: BlockFacts,
    /// Store atoms handle for decoding/matching block-resident exports.
    atoms_handle: Option<std::sync::Arc<crate::content_store::atoms::Atoms>>,
    /// Legacy `Vec<Vec<Value>>` rows for any referenced export not backed by `blocks`.
    phased_fallback: BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
    /// Pre-built probe maps for the rare case where a twin probe requires `atoms(...)` interning (`Domain::Path` or
    /// non-block `phased`).
    prebuilt_probes: BTreeMap<String, (String, ProbeDigestTable)>,
    /// Direct-scan query count before promoting to the full `StageIndex`.
    direct_calls: std::sync::atomic::AtomicUsize,
    /// Lazily materialized whole-export digests (used on the direct-scan path when `whole_exports` is non-empty).
    whole_digests: std::sync::OnceLock<BTreeMap<String, [u8; 32]>>,
    /// Lazily materialized full index across all probes and whole exports (releasable after chunks finish).
    index: parking_lot::RwLock<Option<std::sync::Arc<StageIndex>>>,
}

impl StageDigests {
    /// The exports a placed probe keys (`probes`): a declared one among them is keyed here, not by its declaration.
    pub fn probed(&self) -> BTreeSet<&str> {
        self.probe_specs.iter().map(|p| p.export.as_str()).collect()
    }

    /// Placed probe specifications (consumed by `CorpusMemoLayer`).
    pub fn probe_specs(&self) -> &[ProbeSpec] {
        &self.probe_specs
    }

    /// Stage exports read whole (consumed by `CorpusMemoLayer`).
    pub fn whole_exports(&self) -> &BTreeSet<String> {
        &self.whole_exports
    }

    /// Per-relation reached stage exports (consumed by `CorpusMemoLayer`).
    pub fn reach(&self) -> &BTreeMap<String, Vec<String>> {
        &self.reach
    }

    /// Twin probe names (consumed by `CorpusMemoLayer`).
    pub fn twins(&self) -> &BTreeSet<String> {
        &self.twins
    }

    /// Of the phases' rows (`phased`), the probes (`(probe, export, columns)`), the exports read whole, and the
    /// memoised relations' identities' leaves (`Strata`). A probe the file-local part does not output (`local`) keys
    /// nothing: its export is read whole, as is one a memoised relation reaches with no probe of it. A probe among
    /// `twins` is read from the entry's exported rows, its texts the store's atoms (`atoms`, of texts in order; `None`,
    /// or too few, and the export is read whole).
    pub fn of(
        phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
        probes: &[(String, String, Vec<usize>)],
        whole: &BTreeSet<String>,
        strata: &Strata,
        local: &dyn Fn(&str) -> bool,
        twins: &BTreeSet<String>,
        atoms: &dyn Fn(&[&str]) -> Option<Vec<i64>>,
    ) -> Self {
        Self::of_with_blocks(phased, &BTreeMap::new(), None, probes, whole, strata, local, twins, atoms)
    }

    /// Lazy construction of [`StageDigests`]: computes probe/reach metadata in O(1) without scanning or hashing any
    /// stage export rows upfront. The first [`STAGE_LAZY_THRESHOLD`] file queries scan only that file's probe keys
    /// directly on the block-resident exports; beyond that threshold the full `FxHashMap` index is materialized once
    /// in parallel.
    #[allow(clippy::too_many_arguments)]
    pub fn of_with_blocks(
        phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
        blocks: &BlockFacts,
        atoms_handle: Option<&std::sync::Arc<crate::content_store::atoms::Atoms>>,
        probes: &[(String, String, Vec<usize>)],
        whole: &BTreeSet<String>,
        strata: &Strata,
        local: &dyn Fn(&str) -> bool,
        twins: &BTreeSet<String>,
        atoms: &dyn Fn(&[&str]) -> Option<Vec<i64>>,
    ) -> Self {
        use crate::code_rule_dsl::logic::front::Value;
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        use rayon::prelude::*;

        let mut out = StageDigests {
            atoms_handle: atoms_handle.map(std::sync::Arc::clone),
            ..StageDigests::default()
        };
        // An export its phase declares a key for (decision 0705, a setting) is keyed here only where a placed probe
        // reads it, which is finer than its declaration; elsewhere its declaration keys it (`SettingsDigests`), never
        // every row: an asked phase's own read of its rounds' export has no probe, and read whole, each round missed
        // every file.
        let declared = |e: &str| crate::code_rule_dsl::typing::file_local::setting_input(e);
        let mut whole: BTreeSet<String> = whole.iter().filter(|e| !declared(e)).cloned().collect();
        whole.extend(probes.iter().filter(|(p, e, _)| !local(p) && !declared(e)).map(|(_, e, _)| e.clone()));
        let active_probes: Vec<&(String, String, Vec<usize>)> = probes.iter().filter(|(p, _, _)| local(p)).collect();
        for (rel, (_, leaves)) in &strata.by_rel {
            let reached: Vec<String> = leaves
                .iter()
                .filter(|l| (phased.contains_key(l.as_str()) || blocks.contains_key(l.as_str())) && crate::code_rule_dsl::logic::plan::phased::is_probed(l))
                .filter(|l| !declared(l) || active_probes.iter().any(|(_, x, _)| x == *l))
                .cloned()
                .collect();
            for e in &reached {
                if !active_probes.iter().any(|(_, x, _)| x == e) {
                    whole.insert(e.clone());
                }
            }
            if !reached.is_empty() {
                out.reach.insert(rel.clone(), reached);
            }
        }
        let mut needed_exports: BTreeSet<String> = whole.clone();
        for (probe, export, cols) in active_probes {
            let is_twin = twins.contains(probe);
            // Rare case: twin probe requiring the caller's `atoms` closure (`Domain::Path` or non-block `phased`).
            // Resolve it eagerly here because `atoms` is a borrowed closure.
            let block_ready = blocks.get(export).filter(|_| atoms_handle.is_some());
            let twin_has_path = is_twin && block_ready.is_some_and(|b| cols.iter().any(|&c| b.domains.get(c) == Some(&Domain::Path)));
            if is_twin && (block_ready.is_none() || twin_has_path) {
                let mut by: rustc_hash::FxHashMap<Box<[u8]>, SmallDigests> = rustc_hash::FxHashMap::default();
                let mut kbuf = Vec::new();
                let insert_key = |by: &mut rustc_hash::FxHashMap<Box<[u8]>, SmallDigests>, k: &[u8], d: [u8; 32]| {
                    if let Some(existing) = by.get_mut(k) {
                        existing.push(d);
                    } else {
                        by.insert(k.into(), SmallDigests::One(d));
                    }
                };
                if let (Some(block), Some(ah)) = (block_ready, atoms_handle) {
                    let live = block.live_ids();
                    let k = block.arity();
                    let mut path_texts: Vec<String> = Vec::new();
                    let mut row = vec![0i64; k];
                    ah.with_interner(|interner| {
                        for &id in &live {
                            block.row_into(id, &mut row);
                            for &c in cols {
                                if block.domains.get(c) == Some(&Domain::Path)
                                    && let Some(&v) = row.get(c)
                                {
                                    let base = rerail_blocks::located::path_atom(v);
                                    let s = interner.str(base).unwrap_or("");
                                    path_texts.push(rerail_lang::code_rule_dsl::path_tables::path_text(s, v));
                                }
                            }
                        }
                    });
                    let refs: Vec<&str> = path_texts.iter().map(String::as_str).collect();
                    let Some(ids) = atoms(&refs).filter(|ids| ids.len() == refs.len()) else {
                        whole.insert(export.clone());
                        needed_exports.insert(export.clone());
                        continue;
                    };
                    let mut ids = ids.into_iter();
                    by.reserve(live.len());
                    ah.with_interner(|interner| {
                        for &id in &live {
                            block.row_into(id, &mut row);
                            kbuf.clear();
                            for &c in cols {
                                if let Some(&v) = row.get(c) {
                                    if block.domains.get(c) == Some(&Domain::Path) {
                                        key_bytes(&mut kbuf, None, ids.next().expect("an atom for each path"));
                                    } else {
                                        key_bytes(&mut kbuf, None, v);
                                    }
                                }
                            }
                            insert_key(&mut by, &kbuf, hash_block_row(&row, &block.domains, interner));
                        }
                    });
                } else {
                    let rows = phased.get(export).map(Vec::as_slice).unwrap_or_default();
                    let texts: Vec<&str> = rows
                        .iter()
                        .flat_map(|row| {
                            cols.iter().filter_map(|&c| match row.get(c) {
                                Some(Value::Str(t)) => Some(t.as_str()),
                                _ => None,
                            })
                        })
                        .collect();
                    let Some(ids) = atoms(&texts).filter(|ids| ids.len() == texts.len()) else {
                        whole.insert(export.clone());
                        needed_exports.insert(export.clone());
                        continue;
                    };
                    let digests: Vec<[u8; 32]> = if rows.len() >= 1024 {
                        crate::code_rule_dsl::logic::profile::on_cores(|| rows.par_iter().carried().map(|r| hash_value_row(r)).collect())
                    } else {
                        rows.iter().map(|r| hash_value_row(r)).collect()
                    };
                    by.reserve(rows.len());
                    let mut ids = ids.into_iter();
                    for (row, d) in rows.iter().zip(digests) {
                        kbuf.clear();
                        for &c in cols {
                            match row.get(c) {
                                Some(Value::Str(_)) => key_bytes(&mut kbuf, None, ids.next().expect("an atom for each text")),
                                Some(Value::Int(i)) => key_bytes(&mut kbuf, None, *i),
                                Some(other) => key_bytes(&mut kbuf, Some(&format!("{other:?}")), 0),
                                None => {}
                            }
                        }
                        insert_key(&mut by, &kbuf, d);
                    }
                }
                out.twins.insert(probe.clone());
                out.prebuilt_probes.insert(probe.clone(), (export.clone(), ProbeDigestTable::from_map(by)));
                out.probe_specs.push(ProbeSpec { probe: probe.clone(), export: export.clone(), cols: cols.clone(), is_twin: true });
                needed_exports.insert(export.clone());
                continue;
            }
            if is_twin {
                out.twins.insert(probe.clone());
            }
            out.probe_specs.push(ProbeSpec { probe: probe.clone(), export: export.clone(), cols: cols.clone(), is_twin });
            needed_exports.insert(export.clone());
        }
        out.whole_exports = whole;
        for export in &needed_exports {
            if let Some(block) = blocks.get(export) {
                out.blocks.insert(export.clone(), block.clone());
            } else if let Some(rows) = phased.get(export) {
                out.phased_fallback.insert(export.clone(), rows.clone());
            }
        }
        out
    }

    /// Pre-materializes the full probe index on the calling thread (call before entering a parallel batch of
    /// `>= STAGE_LAZY_THRESHOLD` files so worker threads never block or nest `on_cores`).
    pub fn ensure_materialized(&self) {
        if !self.reach.is_empty() {
            let _ = self.materialize();
        }
    }

    /// Releases the materialized probe index once chunk evaluation is finished (before `cross`/`write`).
    pub fn release_index(&self) {
        *self.index.write() = None;
    }

    /// Computes whole-export digests on demand.
    fn whole_map(&self) -> &BTreeMap<String, [u8; 32]> {
        self.whole_digests.get_or_init(|| {
            use rayon::prelude::*;
            let allow_par = rayon::current_thread_index().is_none();
            let mut out = BTreeMap::new();
            for export in &self.whole_exports {
                let rows: Vec<[u8; 32]> = if let (Some(block), Some(ah)) = (self.blocks.get(export), self.atoms_handle.as_ref()) {
                    let live = block.live_ids();
                    let k = block.arity();
                    if allow_par && live.len() >= 1024 {
                        crate::code_rule_dsl::logic::profile::on_cores(|| {
                            let mut hashed: Vec<[u8; 32]> = live
                                .par_chunks(2048)
                                .carried()
                                .flat_map_iter(|chunk| {
                                    ah.with_interner(|interner| {
                                        let mut row = vec![0i64; k];
                                        chunk
                                            .iter()
                                            .map(|&id| {
                                                block.row_into(id, &mut row);
                                                hash_block_row(&row, &block.domains, interner)
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                })
                                .collect();
                            hashed.par_sort_unstable();
                            hashed
                        })
                    } else {
                        let mut hashed: Vec<[u8; 32]> = ah.with_interner(|interner| {
                            let mut row = vec![0i64; k];
                            live.iter()
                                .map(|&id| {
                                    block.row_into(id, &mut row);
                                    hash_block_row(&row, &block.domains, interner)
                                })
                                .collect()
                        });
                        hashed.sort_unstable();
                        hashed
                    }
                } else {
                    let slice = self.phased_fallback.get(export).map(Vec::as_slice).unwrap_or_default();
                    if allow_par && slice.len() >= 1024 {
                        crate::code_rule_dsl::logic::profile::on_cores(|| {
                            let mut hashed: Vec<[u8; 32]> = slice.par_iter().carried().map(|r| hash_value_row(r)).collect();
                            hashed.par_sort_unstable();
                            hashed
                        })
                    } else {
                        let mut hashed: Vec<[u8; 32]> = slice.iter().map(|r| hash_value_row(r)).collect();
                        hashed.sort_unstable();
                        hashed
                    }
                };
                let mut h = Sha256::new();
                rows.iter().for_each(|r| h.update(r));
                out.insert(export.clone(), h.finalize().into());
            }
            out
        })
    }

    /// Materializes the compact probe index once when queried beyond [`STAGE_LAZY_THRESHOLD`].
    fn materialize(&self) -> std::sync::Arc<StageIndex> {
        if let Some(existing) = self.index.read().as_ref() {
            return std::sync::Arc::clone(existing);
        }
        let mut guard = self.index.write();
        if let Some(existing) = guard.as_ref() {
            return std::sync::Arc::clone(existing);
        }
        use crate::code_rule_dsl::logic::front::Value;
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        use rayon::prelude::*;

        let _s = crate::code_rule_dsl::logic::profile::span(|| "stage digests: materialize index".into());
        let allow_par = rayon::current_thread_index().is_none();
        let mut idx = StageIndex {
            probes: self.prebuilt_probes.clone(),
            whole: self.whole_map().clone(),
        };
        for spec in &self.probe_specs {
            if idx.probes.contains_key(&spec.probe) {
                continue;
            }
            let cols = &spec.cols;
            let chunks: Vec<(Vec<u8>, Vec<(u32, u32, [u8; 32])>)> =
                if let (Some(block), Some(ah)) = (self.blocks.get(&spec.export), self.atoms_handle.as_ref()) {
                    let live = block.live_ids();
                    let k = block.arity();
                    if spec.is_twin {
                        let build_chunk = |chunk: &[usize]| -> (Vec<u8>, Vec<(u32, u32, [u8; 32])>) {
                            ah.with_interner(|interner| {
                                let mut row = vec![0i64; k];
                                let mut kb = Vec::with_capacity(chunk.len() * cols.len() * 9);
                                let mut out = Vec::with_capacity(chunk.len());
                                for &id in chunk {
                                    block.row_into(id, &mut row);
                                    let off = kb.len() as u32;
                                    for &c in cols {
                                        if let Some(&v) = row.get(c) {
                                            key_bytes(&mut kb, None, v);
                                        }
                                    }
                                    let len = (kb.len() as u32) - off;
                                    out.push((off, len, hash_block_row(&row, &block.domains, interner)));
                                }
                                (kb, out)
                            })
                        };
                        if allow_par && live.len() >= 1024 {
                            crate::code_rule_dsl::logic::profile::on_cores(|| live.par_chunks(2048).carried().map(build_chunk).collect())
                        } else {
                            vec![build_chunk(&live)]
                        }
                    } else {
                        let block_key = |row: &[i64], interner: &crate::content_store::atoms::Interner, kb: &mut Vec<u8>| {
                            for &c in cols {
                                let Some(&v) = row.get(c) else { continue };
                                match block.domains.get(c) {
                                    Some(Domain::Name) => key_bytes(kb, Some(interner.str(v as u32).unwrap_or("")), 0),
                                    Some(Domain::Path) => {
                                        let base = rerail_blocks::located::path_atom(v);
                                        let s = interner.str(base).unwrap_or("");
                                        let p = rerail_lang::code_rule_dsl::path_tables::path_text(s, v);
                                        key_bytes(kb, Some(&p), 0);
                                    }
                                    _ => key_bytes(kb, None, v),
                                }
                            }
                        };
                        let build_chunk = |chunk: &[usize]| -> (Vec<u8>, Vec<(u32, u32, [u8; 32])>) {
                            ah.with_interner(|interner| {
                                let mut row = vec![0i64; k];
                                let mut kb = Vec::with_capacity(chunk.len() * 32);
                                let mut out = Vec::with_capacity(chunk.len());
                                for &id in chunk {
                                    block.row_into(id, &mut row);
                                    let off = kb.len() as u32;
                                    block_key(&row, interner, &mut kb);
                                    let len = (kb.len() as u32) - off;
                                    out.push((off, len, hash_block_row(&row, &block.domains, interner)));
                                }
                                (kb, out)
                            })
                        };
                        if allow_par && live.len() >= 1024 {
                            crate::code_rule_dsl::logic::profile::on_cores(|| live.par_chunks(2048).carried().map(build_chunk).collect())
                        } else {
                            vec![build_chunk(&live)]
                        }
                    }
                } else {
                    let rows = self.phased_fallback.get(&spec.export).map(Vec::as_slice).unwrap_or_default();
                    let build_chunk = |chunk: &[Vec<Value>]| -> (Vec<u8>, Vec<(u32, u32, [u8; 32])>) {
                        let mut kb = Vec::with_capacity(chunk.len() * 32);
                        let mut out = Vec::with_capacity(chunk.len());
                        for row in chunk {
                            let off = kb.len() as u32;
                            for &c in cols {
                                match row.get(c) {
                                    Some(Value::Str(t)) => key_bytes(&mut kb, Some(t), 0),
                                    Some(Value::Int(i)) => key_bytes(&mut kb, None, *i),
                                    Some(other) => key_bytes(&mut kb, Some(&format!("{other:?}")), 0),
                                    None => {}
                                }
                            }
                            let len = (kb.len() as u32) - off;
                            out.push((off, len, hash_value_row(row)));
                        }
                        (kb, out)
                    };
                    if allow_par && rows.len() >= 1024 {
                        crate::code_rule_dsl::logic::profile::on_cores(|| rows.par_chunks(2048).carried().map(build_chunk).collect())
                    } else {
                        vec![build_chunk(rows)]
                    }
                };
            let table = ProbeDigestTable::from_chunks(chunks, allow_par);
            idx.probes.insert(spec.probe.clone(), (spec.export.clone(), table));
        }
        let arc = std::sync::Arc::new(idx);
        *guard = Some(std::sync::Arc::clone(&arc));
        arc
    }

    /// Whether direct atom-space block scanning is supported for `export` (avoiding full `FxHashMap` materialization).
    fn can_direct_scan_export(&self, export: &str) -> bool {
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        let Some(block) = self.blocks.get(export) else { return false };
        if self.atoms_handle.is_none() {
            return false;
        }
        self.probe_specs
            .iter()
            .filter(|s| s.export == export)
            .all(|s| !self.prebuilt_probes.contains_key(&s.probe) && s.cols.iter().all(|&c| matches!(block.domains.get(c), Some(Domain::Name | Domain::Int))))
    }

    /// Direct atom-space block scan for one probe's distinct keys: returns a map from atom-tuple key to sorted
    /// matching row SHA-256 digests, touching only the rows matching `wanted_keys` (zero string decode for non-matches).
    fn direct_scan_probe(
        block: &BlockExport,
        ah: &crate::content_store::atoms::Atoms,
        cols: &[usize],
        wanted_keys: &rustc_hash::FxHashSet<Vec<i64>>,
    ) -> rustc_hash::FxHashMap<Vec<i64>, SmallDigests> {
        use rayon::prelude::*;
        let mut out: rustc_hash::FxHashMap<Vec<i64>, SmallDigests> = rustc_hash::FxHashMap::default();
        if wanted_keys.is_empty() || cols.is_empty() {
            return out;
        }
        let live = block.live_ids();
        let k = block.arity();
        let allow_par = rayon::current_thread_index().is_none();
        let matches: Vec<(Vec<i64>, [u8; 32])> = if allow_par && live.len() >= 4096 {
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                live.par_chunks(4096)
                    .carried()
                    .flat_map_iter(|chunk| {
                        let mut key = vec![0i64; cols.len()];
                        let mut matched_ids: Vec<(usize, Vec<i64>)> = Vec::new();
                        let mut row = vec![0i64; k];
                        for &id in chunk {
                            block.row_into(id, &mut row);
                            for (dst, &c) in key.iter_mut().zip(cols) {
                                *dst = row.get(c).copied().unwrap_or(0);
                            }
                            if wanted_keys.contains(&key) {
                                matched_ids.push((id, key.clone()));
                            }
                        }
                        if matched_ids.is_empty() {
                            return Vec::new();
                        }
                        ah.with_interner(|interner| {
                            matched_ids
                                .into_iter()
                                .map(|(id, key)| {
                                    block.row_into(id, &mut row);
                                    (key, hash_block_row(&row, &block.domains, interner))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect()
            })
        } else {
            let mut key = vec![0i64; cols.len()];
            let mut row = vec![0i64; k];
            let mut matched_ids: Vec<(usize, Vec<i64>)> = Vec::new();
            for &id in &live {
                block.row_into(id, &mut row);
                for (dst, &c) in key.iter_mut().zip(cols) {
                    *dst = row.get(c).copied().unwrap_or(0);
                }
                if wanted_keys.contains(&key) {
                    matched_ids.push((id, key.clone()));
                }
            }
            if matched_ids.is_empty() {
                Vec::new()
            } else {
                ah.with_interner(|interner| {
                    matched_ids
                        .into_iter()
                        .map(|(id, key)| {
                            block.row_into(id, &mut row);
                            (key, hash_block_row(&row, &block.domains, interner))
                        })
                        .collect()
                })
            }
        };
        for (key, d) in matches {
            if let Some(existing) = out.get_mut(&key) {
                existing.push(d);
            } else {
                out.insert(key, SmallDigests::One(d));
            }
        }
        for ds in out.values_mut() {
            ds.sort_unstable();
        }
        out
    }

    /// Whether no memoised relation reads a stage.
    pub fn is_empty(&self) -> bool {
        self.reach.is_empty()
    }

    /// `ids` for `entry`'s file: each relation reaching a stage's export under the export's rows at the entry's
    /// probes (every row, where the export is read whole).
    pub fn identities(&self, ids: &BTreeMap<String, [u8; 32]>, entry: &Entry) -> BTreeMap<String, [u8; 32]> {
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        let use_direct = self.index.read().is_none()
            && self.direct_calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < STAGE_LAZY_THRESHOLD;
        let mut by_export: HashMap<String, [u8; 32]> = HashMap::new();
        let mut of_export = |export: &str| -> [u8; 32] {
            *by_export.entry(export.to_owned()).or_insert_with(|| {
                if use_direct && self.can_direct_scan_export(export) {
                    let block = &self.blocks[export];
                    let ah = self.atoms_handle.as_ref().expect("checked in can_direct_scan_export");
                    let mut h = Sha256::new();
                    h.update(b"rerail.stage-rows-of-a-file/v1\0");
                    if self.whole_exports.contains(export)
                        && let Some(w) = self.whole_map().get(export)
                    {
                        h.update(w);
                    }
                    // Iterate probes in `BTreeMap` order of probe name (matching `StageIndex.probes` iteration order!).
                    let mut specs: Vec<&ProbeSpec> = self.probe_specs.iter().filter(|s| s.export == export).collect();
                    specs.sort_by(|a, b| a.probe.cmp(&b.probe));
                    for spec in specs {
                        // Collect `(encoded_key_bytes, Option<atom_tuple>)` per distinct probe key.
                        // `None` atom_tuple means a text was not present in the interner (so 0 matching rows exist).
                        let mut key_pairs: Vec<(Vec<u8>, Option<Vec<i64>>)> = if spec.is_twin {
                            let Some((w, rows)) = entry.rows.get(&spec.probe) else { continue };
                            rows.chunks_exact((*w).max(1))
                                .map(|row| {
                                    let mut kb = Vec::new();
                                    let mut atoms_k = Vec::with_capacity(spec.cols.len());
                                    for &x in row.iter().skip(1) {
                                        key_bytes(&mut kb, None, x);
                                        atoms_k.push(x);
                                    }
                                    let valid = atoms_k.len() == spec.cols.len();
                                    (kb, valid.then_some(atoms_k))
                                })
                                .collect()
                        } else {
                            let Some((_, rows)) = entry.outputs.get(&spec.probe) else { continue };
                            ah.with_interner(|interner| {
                                (0..rows.len())
                                    .map(|i| {
                                        let mut kb = Vec::new();
                                        let mut atoms_k = Vec::with_capacity(spec.cols.len());
                                        let mut all_found = rows.width().saturating_sub(1) == spec.cols.len();
                                        for (pos, c) in (1..rows.width()).enumerate() {
                                            let dom = spec.cols.get(pos).and_then(|&bc| block.domains.get(bc));
                                            match rows.cell(i, c) {
                                                super::super::output::Cell::Text(t) => {
                                                    key_bytes(&mut kb, Some(t), 0);
                                                    if dom == Some(&Domain::Name) {
                                                        match interner.get(t) {
                                                            Some(a) => atoms_k.push(i64::from(a)),
                                                            None => all_found = false,
                                                        }
                                                    } else {
                                                        all_found = false;
                                                    }
                                                }
                                                super::super::output::Cell::Int(x) => {
                                                    key_bytes(&mut kb, None, x);
                                                    if dom == Some(&Domain::Int) {
                                                        atoms_k.push(x);
                                                    } else {
                                                        all_found = false;
                                                    }
                                                }
                                            }
                                        }
                                        (kb, all_found.then_some(atoms_k))
                                    })
                                    .collect()
                            })
                        };
                        key_pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
                        key_pairs.dedup_by(|a, b| a.0 == b.0);
                        let wanted: rustc_hash::FxHashSet<Vec<i64>> = key_pairs.iter().filter_map(|(_, ak)| ak.clone()).collect();
                        let matched = Self::direct_scan_probe(block, ah, &spec.cols, &wanted);
                        h.update(spec.probe.as_bytes());
                        for (kb, ak) in &key_pairs {
                            h.update(kb);
                            if let Some(ak) = ak
                                && let Some(ds) = matched.get(ak)
                            {
                                for row in ds.as_slice() {
                                    h.update(row);
                                }
                            }
                            h.update([0xff]);
                        }
                    }
                    return h.finalize().into();
                }
                let idx = self.materialize();
                let mut h = Sha256::new();
                h.update(b"rerail.stage-rows-of-a-file/v1\0");
                if let Some(w) = idx.whole.get(export) {
                    h.update(w);
                }
                for (probe, (e, by)) in idx.probes.iter().filter(|(_, (e, _))| e == export) {
                    let _ = e;
                    // Past the location, column 0: the values the probe fixed the export's read at.
                    let mut keys: Vec<Vec<u8>> = if self.twins.contains(probe) {
                        let Some((w, rows)) = entry.rows.get(probe) else { continue };
                        rows.chunks_exact((*w).max(1))
                            .map(|row| {
                                let mut k = Vec::new();
                                row.iter().skip(1).for_each(|&x| key_bytes(&mut k, None, x));
                                k
                            })
                            .collect()
                    } else {
                        let Some((_, rows)) = entry.outputs.get(probe) else { continue };
                        (0..rows.len())
                            .map(|i| {
                                let mut k = Vec::new();
                                for c in 1..rows.width() {
                                    match rows.cell(i, c) {
                                        super::super::output::Cell::Text(t) => key_bytes(&mut k, Some(t), 0),
                                        super::super::output::Cell::Int(x) => key_bytes(&mut k, None, x),
                                    }
                                }
                                k
                            })
                            .collect()
                    };
                    keys.sort_unstable();
                    keys.dedup();
                    h.update(probe.as_bytes());
                    for k in &keys {
                        h.update(k);
                        if let Some(ds) = by.get(k.as_slice()) {
                            for row in ds {
                                h.update(row);
                            }
                        }
                        h.update([0xff]);
                    }
                }
                h.finalize().into()
            })
        };
        ids.iter()
            .map(|(rel, id)| {
                let id = match self.reach.get(rel) {
                    None => *id,
                    Some(exports) => {
                        let mut h = Sha256::new();
                        h.update(b"rerail.corpus-local-identity-stages/v1\0");
                        h.update(id);
                        for e in exports {
                            h.update(of_export(e));
                        }
                        h.finalize().into()
                    }
                };
                (rel.clone(), id)
            })
            .collect()
    }

    /// Zero-copy completeness check directly against an opened memo [`output::Image`] (and optional `over` image):
    /// reads `r:own:covered` and `o:rr_probe_*` (or twin `r:<probe>`) directly out of the mapped image without
    /// allocating `output::Rows`, `Vec<String>`, per-row `Vec<u8>`, `HashSet`, or `BTreeMap`.
    pub(super) fn is_complete_in_image(
        &self,
        image: &super::super::output::Image,
        over: Option<&super::super::output::Image>,
        atoms: &crate::content_store::atoms::Atoms,
        ids: &BTreeMap<String, [u8; 32]>,
    ) -> StoreResult<bool> {
        use super::super::output::col;
        use crate::code_rule_dsl::logic::plan::lower::Domain;
        let (c0, c1) = image
            .rel("r:own:covered")
            .filter(|r| r.width == 2)
            .map_or((&[][..], &[][..]), |r| (r.col(0), r.col(1)));
        let (oc0, oc1) = over
            .and_then(|o| o.rel("r:own:covered"))
            .filter(|r| r.width == 2)
            .map_or((&[][..], &[][..]), |r| (r.col(0), r.col(1)));
        let has_covered = |w: [i64; 2]| -> bool {
            (0..c0.len()).any(|i| c0[i] == w[0] && c1[i] == w[1])
                || (0..oc0.len()).any(|i| oc0[i] == w[0] && oc1[i] == w[1])
        };
        // Fast reject on any unreached relation before touching any probe.
        for (rel, id) in ids {
            if !self.reach.contains_key(rel) && !has_covered(covered_words(id)) {
                return Ok(false);
            }
        }
        if self.reach.is_empty() {
            return Ok(true);
        }
        let use_direct = self.index.read().is_none()
            && self.direct_calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < STAGE_LAZY_THRESHOLD;
        let twin_ids = (!self.twins.is_empty())
            .then(|| image::atoms_of(image, &|r| self.twins.contains(r), atoms))
            .transpose()?;
        thread_local! {
            static PROBE_SCRATCH: std::cell::RefCell<(Vec<u8>, Vec<(u32, u32)>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
        }
        PROBE_SCRATCH.with(|cell| {
            let mut guard = cell.borrow_mut();
            let (key_buf, ranges) = &mut *guard;
            let mut by_export: Vec<(&str, [u8; 32])> = Vec::new();
            for (rel, id) in ids {
                let Some(exports) = self.reach.get(rel) else { continue };
                let mut h = Sha256::new();
                h.update(b"rerail.corpus-local-identity-stages/v1\0");
                h.update(id);
                for export in exports {
                    let digest = if let Some(&(_, d)) = by_export.iter().find(|&&(e, _)| e == export.as_str()) {
                        d
                    } else if use_direct && self.can_direct_scan_export(export) {
                        let block = &self.blocks[export.as_str()];
                        let ah = self.atoms_handle.as_ref().expect("checked in can_direct_scan_export");
                        let mut eh = Sha256::new();
                        eh.update(b"rerail.stage-rows-of-a-file/v1\0");
                        if self.whole_exports.contains(export.as_str())
                            && let Some(w) = self.whole_map().get(export.as_str())
                        {
                            eh.update(w);
                        }
                        let mut specs: Vec<&ProbeSpec> = self.probe_specs.iter().filter(|s| s.export == *export).collect();
                        specs.sort_by(|a, b| a.probe.cmp(&b.probe));
                        for spec in specs {
                            let mut key_pairs: Vec<(Vec<u8>, Option<Vec<i64>>)> = Vec::new();
                            if spec.is_twin {
                                let Some((_, prel)) = image.relations().find(|(n, _)| n.strip_prefix("r:") == Some(spec.probe.as_str())) else {
                                    continue;
                                };
                                let tids = twin_ids.as_ref().expect("resolved for twins");
                                let types = prel.types();
                                key_pairs.reserve(prel.rows);
                                for i in 0..prel.rows {
                                    let mut kb = Vec::new();
                                    let mut atoms_k = Vec::with_capacity(spec.cols.len());
                                    for (c, &ty) in types.iter().enumerate().take(prel.width).skip(1) {
                                        let v = prel.col(c)[i];
                                        let val = match ty {
                                            col::TEXT => tids.of(v)?,
                                            col::PATH => rerail_blocks::located::path(
                                                tids.of(i64::from(rerail_blocks::located::path_atom(v)))?,
                                                rerail_blocks::located::path_steps(v),
                                            ),
                                            _ => v,
                                        };
                                        key_bytes(&mut kb, None, val);
                                        atoms_k.push(val);
                                    }
                                    let valid = atoms_k.len() == spec.cols.len();
                                    key_pairs.push((kb, valid.then_some(atoms_k)));
                                }
                            } else {
                                let Some((_, prel)) = image.relations().find(|(n, _)| n.strip_prefix("o:") == Some(spec.probe.as_str())) else {
                                    continue;
                                };
                                let types = prel.types();
                                key_pairs.reserve(prel.rows);
                                ah.with_interner(|interner| -> StoreResult<()> {
                                    for i in 0..prel.rows {
                                        let mut kb = Vec::new();
                                        let mut atoms_k = Vec::with_capacity(spec.cols.len());
                                        let mut all_found = prel.width.saturating_sub(1) == spec.cols.len();
                                        for (pos, c) in (1..prel.width).enumerate() {
                                            let v = prel.col(c)[i];
                                            let dom = spec.cols.get(pos).and_then(|&bc| block.domains.get(bc));
                                            if types[c] == col::TEXT {
                                                let s = image
                                                    .checked_string(v as u32)
                                                    .map_err(|err| StoreError::Invalid(format!("a corpus memo entry {err}")))?;
                                                key_bytes(&mut kb, Some(s), 0);
                                                if dom == Some(&Domain::Name) {
                                                    match interner.get(s) {
                                                        Some(a) => atoms_k.push(i64::from(a)),
                                                        None => all_found = false,
                                                    }
                                                } else {
                                                    all_found = false;
                                                }
                                            } else {
                                                key_bytes(&mut kb, None, v);
                                                if dom == Some(&Domain::Int) {
                                                    atoms_k.push(v);
                                                } else {
                                                    all_found = false;
                                                }
                                            }
                                        }
                                        key_pairs.push((kb, all_found.then_some(atoms_k)));
                                    }
                                    Ok(())
                                })?;
                            }
                            key_pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
                            key_pairs.dedup_by(|a, b| a.0 == b.0);
                            let wanted: rustc_hash::FxHashSet<Vec<i64>> = key_pairs.iter().filter_map(|(_, ak)| ak.clone()).collect();
                            let matched = Self::direct_scan_probe(block, ah, &spec.cols, &wanted);
                            eh.update(spec.probe.as_bytes());
                            for (kb, ak) in &key_pairs {
                                eh.update(kb);
                                if let Some(ak) = ak
                                    && let Some(ds) = matched.get(ak)
                                {
                                    for row in ds.as_slice() {
                                        eh.update(row);
                                    }
                                }
                                eh.update([0xff]);
                            }
                        }
                        let d: [u8; 32] = eh.finalize().into();
                        by_export.push((export.as_str(), d));
                        d
                    } else {
                        let idx = self.materialize();
                        let mut eh = Sha256::new();
                        eh.update(b"rerail.stage-rows-of-a-file/v1\0");
                        if let Some(w) = idx.whole.get(export.as_str()) {
                            eh.update(w);
                        }
                        for (probe, (e, by)) in idx.probes.iter().filter(|(_, (e, _))| e == export) {
                            let _ = e;
                            key_buf.clear();
                            ranges.clear();
                            if self.twins.contains(probe) {
                                let Some((_, prel)) = image.relations().find(|(n, _)| n.strip_prefix("r:") == Some(probe.as_str())) else {
                                    continue;
                                };
                                let tids = twin_ids.as_ref().expect("resolved for twins");
                                let types = prel.types();
                                ranges.reserve(prel.rows);
                                for i in 0..prel.rows {
                                    let start = key_buf.len() as u32;
                                    for (c, &ty) in types.iter().enumerate().take(prel.width).skip(1) {
                                        let v = prel.col(c)[i];
                                        let val = match ty {
                                            col::TEXT => tids.of(v)?,
                                            col::PATH => rerail_blocks::located::path(
                                                tids.of(i64::from(rerail_blocks::located::path_atom(v)))?,
                                                rerail_blocks::located::path_steps(v),
                                            ),
                                            _ => v,
                                        };
                                        key_bytes(key_buf, None, val);
                                    }
                                    ranges.push((start, key_buf.len() as u32));
                                }
                            } else {
                                let Some((_, prel)) = image.relations().find(|(n, _)| n.strip_prefix("o:") == Some(probe.as_str())) else {
                                    continue;
                                };
                                let types = prel.types();
                                ranges.reserve(prel.rows);
                                for i in 0..prel.rows {
                                    let start = key_buf.len() as u32;
                                    for (c, &ty) in types.iter().enumerate().take(prel.width).skip(1) {
                                        let v = prel.col(c)[i];
                                        if ty == col::TEXT {
                                            let s = image
                                                .checked_string(v as u32)
                                                .map_err(|err| StoreError::Invalid(format!("a corpus memo entry {err}")))?;
                                            key_bytes(key_buf, Some(s), 0);
                                        } else {
                                            key_bytes(key_buf, None, v);
                                        }
                                    }
                                    ranges.push((start, key_buf.len() as u32));
                                }
                            }
                            ranges.sort_unstable_by(|&(a1, b1), &(a2, b2)| {
                                key_buf[a1 as usize..b1 as usize].cmp(&key_buf[a2 as usize..b2 as usize])
                            });
                            ranges.dedup_by(|(a1, b1), (a2, b2)| {
                                key_buf[*a1 as usize..*b1 as usize] == key_buf[*a2 as usize..*b2 as usize]
                            });
                            eh.update(probe.as_bytes());
                            for &(a, b) in ranges.iter() {
                                let k = &key_buf[a as usize..b as usize];
                                eh.update(k);
                                if let Some(ds) = by.get(k) {
                                    for row in ds {
                                        eh.update(row);
                                    }
                                }
                                eh.update([0xff]);
                            }
                        }
                        let d: [u8; 32] = eh.finalize().into();
                        by_export.push((export.as_str(), d));
                        d
                    };
                    h.update(digest);
                }
                let final_id: [u8; 32] = h.finalize().into();
                if !has_covered(covered_words(&final_id)) {
                    return Ok(false);
                }
            }
            Ok(true)
        })
    }
}

/// Hash a legacy `Vec<Value>` row identically to `hash_block_row`.
fn hash_value_row(row: &[crate::code_rule_dsl::logic::front::Value]) -> [u8; 32] {
    use crate::code_rule_dsl::logic::front::Value;
    let mut h = Sha256::new();
    for v in row {
        match v {
            Value::Str(t) => {
                h.update(b"s");
                h.update((t.len() as u64).to_le_bytes());
                h.update(t.as_bytes());
            }
            Value::Int(i) => {
                h.update(b"i");
                h.update(i.to_le_bytes());
            }
            other => {
                let s = format!("{other:?}");
                h.update(b"s");
                h.update((s.len() as u64).to_le_bytes());
                h.update(s.as_bytes());
            }
        }
    }
    h.finalize().into()
}

/// Which column of a base relation's row (in `input_columns` order) names the file the row is kept for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// A node or a document key: the row is its document's (`document_of`).
    Node(usize),
    /// A string: the row is each file's whose text holds it, as a text test's row is (`strings::TEXT_COLUMNS`).
    Text(usize),
}

/// The owner column of `rel`'s rows. Most base relations lead with their node or document; a pattern's spans and
/// matches lead with the pattern (`rx_span(p, c, …)`, `ast_match(p, n, …)`), so their node is the second column;
/// `value_type(v, t)` is keyed by the value itself, a string some file's `value(n, v)` holds.
pub fn owner(rel: &str) -> Owner {
    match rel {
        "rx_span" | "ast_match" => Owner::Node(1),
        "value_type" => Owner::Text(0),
        _ if rel.starts_with(crate::code_rule_dsl::logic::strings::RELATION) => Owner::Text(0),
        _ => Owner::Node(0),
    }
}

/// What the chunks handed on for one document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// The document key the rows were made under (`doc_keys`): their node ids are `key << 32 | index`.
    pub key: i64,
    /// The document's nodes (for the run's report).
    pub nodes: u64,
    /// Per exported relation: its width and its rows, flat.
    pub rows: BTreeMap<String, (usize, Vector<i64>)>,
    /// Per file-local output: its node columns and its rows, typed as the run handed them.
    pub outputs: BTreeMap<String, (Vector<usize>, crate::code_rule_dsl::logic::plan::output::Rows)>,
}

/// Each path's document key, in `1..2^30` (AD-017): the store's, as its guests' are (`GuestKeys`, decision 0391), one per
/// path, numbered from 1 in the order the store first saw the paths and never given out again, so a document's key
/// means the same in every run (decision 0052 §3) and a run's keys take as few bits as the paths the store has seen
/// (a path's hash took 30, which every key column sorted or packed in the cross part carried). The paths new to the
/// store are claimed in path order, whatever order the run lists them in. Guests (decision 0055) take `2^30..2^31`, so
/// every key's `key << 32` stays positive.
pub fn doc_keys(registry: &crate::content_store::guest_keys::GuestKeys, paths: &[String]) -> Vector<i64> {
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by(|&a, &b| paths[a].cmp(&paths[b]));
    let mut keys = vec![0i64; paths.len()];
    for i in order {
        keys[i] = i64::from(registry.next(doc_identity(&paths[i]), 1, DOC_KEYS, &paths[i]));
    }
    keys.into_iter().collect()
}

/// The keys documents take: `1..2^30`, below the guests'.
const DOC_KEYS: u32 = (1 << 30) - 1;

/// A document's identity among the store's keys (`GuestKeys`): its path's, apart from every guest's.
fn doc_identity(path: &str) -> crate::content_store::guest_keys::Identity {
    let mut hash = Sha256::new();
    hash.update(b"rerail.document-key/v1\0");
    hash.update(path.as_bytes());
    hash.finalize().into()
}

/// The memo's frames' program part (decision 0225 §2): the phase that runs, and the names of the file-local part's
/// relations (those an entry holds, those its rules derive, its inputs), not their rules, which each entry's
/// `COVERED` identities name. Two programs of other relations (a phase's, a nested run's) keep their entries apart;
/// a rule's edit keeps the space, and misses only the relations it reaches.
pub fn space_digest(ids: &BTreeMap<String, [u8; 32]>, local: &crate::code_rule_dsl::logic::plan::body::Placed, phase: Option<&str>) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-space/v2\0");
    hash.update(phase.unwrap_or("").as_bytes());
    if let Some(dialect) = super::lane::RunDialect::current() {
        hash.update(b"\0dialect\0");
        hash.update(dialect.as_bytes());
    }
    // Read from the program's version (t36 item 7).
    let v = &local.v;
    let derived: BTreeSet<&str> = (0..local.len()).map(|k| v.rel_name(local.rule(k).head().rel())).collect();
    let inputs: BTreeSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    for part in [ids.keys().map(String::as_str).collect::<BTreeSet<&str>>(), derived, inputs] {
        hash.update(b"\x01");
        for rel in part {
            hash.update(rel.as_bytes());
            hash.update(b"\0");
        }
    }
    hash.finalize().into()
}

/// Where the memo's space `space` names the whole file-local program whose entries it holds last (`set_last_program`).
/// Under the space's plan (`plan_digest`: the engine build, the grammar, the node ids' scheme), as its entries are
/// (`local_space`): another build's entries are not this build's hits, so its last program, and the statistics kept
/// under it, are not this build's either (Q102). Before, a new build read the old build's keeper, whose counts
/// trusted entries it could not read, and gave it up at the edited file.
fn last_key(space: &[u8; 32]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-last/v2\0");
    hash.update(plan_digest(space));
    hash.finalize().into()
}

/// The whole file-local program whose run last wrote the entries of space `space` (decision 0225 §2), if what is kept
/// of every file together (the kept statistics) is still of its entries: its run ended, or a run of it under way
/// started from what an ended run of it kept (`set_under_way`). Of no other program's.
pub fn last_program(store: &ContentStore, space: &[u8; 32]) -> Option<[u8; 32]> {
    let (whole, _) = super::keptstats::last(store, &last_key(space))?;
    (whole != [0; 32]).then_some(whole)
}

/// Records `whole` as `last_program` of `space`, queued behind the run's writes; `None`: a run is under way that
/// did not start from what is kept (another program's, or one after it): a run that stops leaves none of it valid.
pub fn set_last_program(store: &ContentStore, space: &[u8; 32], whole: Option<[u8; 32]>) {
    super::keptstats::put_last(store, &last_key(space), whole.unwrap_or([0; 32]), false);
}

/// Records a run of `whole` under way in `space`, one that started from what an ended run of `whole` kept: if it
/// stops, what is kept stays valid for the next (Q71). Its entries are of `whole` and of the contents it read, and the
/// contents the kept statistics count are still in the memo (its newest `MEMO_CONTENTS` of a path); a content whose
/// entry went gives the keeper up, as an entry dropped otherwise does.
pub fn set_under_way(store: &ContentStore, space: &[u8; 32], whole: [u8; 32]) {
    super::keptstats::put_last(store, &last_key(space), whole, true);
}

/// The run's plan: the engine build, the grammar version and `program` (a digest of the file-local part as lowered,
/// its atoms included).
pub fn plan_digest(program: &[u8; 32]) -> [u8; 32] {
    let mut hash = Sha256::new();
    // v5: an entry is one image in a pack (0240 §4), its outputs' rows typed, not their lines (0239).
    hash.update(b"rerail.corpus-local/v5\0");
    hash.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    hash.update(crate::code_rule_dsl::build_ids::grammar_version().to_le_bytes());
    // A memoised row's node ids are those of the scheme it was made under: preorder or tape positions.
    match crate::code_rule_dsl::facts::vtab::syntax::node_ids() {
        crate::code_rule_dsl::facts::vtab::syntax::NodeIds::Tape => hash.update(b"node-ids:tape\0"),
        crate::code_rule_dsl::facts::vtab::syntax::NodeIds::Preorder => {}
    }
    hash.update(program);
    hash.finalize().into()
}

/// A digest of a program part: its rules, declarations, inputs and outputs as lowered, every fact, those the engine
/// reads (a guest policy) as well as those its rules read, and the spans and patterns the batch matches for it, all
/// of which its version's image holds. The version's digest (decision 0173 §7), kept as the version was made: the
/// key reads no rule. A sum, so it does not see the rules' order, which a part's rows do not depend on.
pub fn program_digest(v: &crate::code_rule_dsl::logic::program_image::Version) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-program/v4\0");
    hash.update(v.digest().to_le_bytes());
    let digest: [u8; 32] = hash.finalize().into();
    // `RERAIL_MEMO_PROGRAM_DUMP=dir`: what the digest is of, a file a digest (to find what moved a memo's key).
    if let Some(dir) = std::env::var_os("RERAIL_MEMO_PROGRAM_DUMP") {
        let name: String = rerail_prof::code_rule_dsl::prof::lower_hex(&digest[..6]);
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.txt")), v.show());
    }
    digest
}

/// A local memo's stored statistics are a projection demanded by its consumers.
/// Include the projection in the key so a wider consumer cannot reuse a narrower frame.
pub fn with_tree_demand(digest: [u8; 32], tree: bool) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-tree-demand/v1\0");
    hash.update(digest);
    hash.update([u8::from(tree)]);
    hash.finalize().into()
}

/// `digest` with the modules named by package roots, not paths, folded in (`corpus::package_root_modules`): a file's
/// `doc` row names its module, which an `__init__.py` added or removed elsewhere in the tree changes. None leaves the
/// digest as it was.
pub fn with_modules(digest: [u8; 32], modules: &BTreeMap<String, String>) -> [u8; 32] {
    if modules.is_empty() {
        return digest;
    }
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-modules/v1\0");
    hash.update(digest);
    for (path, module) in modules {
        hash.update(path.as_bytes());
        hash.update(b"\0");
        hash.update(module.as_bytes());
        hash.update(b"\0");
    }
    hash.finalize().into()
}

/// `digest` with the folders whose Python files no regular package holds folded in (`corpus::package_root_modules`,
/// core.rerail's `unpackaged`): a file's `unpackaged` row follows from its folder, which an `__init__.py` added or removed
/// changes. A file added to such a folder changes nothing. None leaves the digest as it was.
pub fn with_unpackaged(digest: [u8; 32], folders: &BTreeSet<&str>) -> [u8; 32] {
    if folders.is_empty() {
        return digest;
    }
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-unpackaged/v1\0");
    hash.update(digest);
    for folder in folders {
        hash.update(folder.as_bytes());
        hash.update(b"\0");
    }
    hash.finalize().into()
}

/// `digest` with the run's options folded in: the key of a file-local part that reads them (`option_item`).
/// `digest` with the text tests a part reads folded in, each relation with what it tests (`Vocabulary::pattern_of`).
pub fn with_patterns<'a>(digest: [u8; 32], patterns: impl Iterator<Item = (&'a str, &'a str)>) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-patterns/v1\0");
    hash.update(digest);
    for (rel, pattern) in patterns {
        hash.update(rel.as_bytes());
        hash.update([0]);
        hash.update(pattern.as_bytes());
        hash.update([0]);
    }
    hash.finalize().into()
}

pub fn with_options(digest: [u8; 32], options: &serde_json::Value) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-options/v1\0");
    hash.update(digest);
    hash.update(options.to_string().as_bytes());
    hash.finalize().into()
}

/// `digest` with rows folded in, by relation: the key of a file-local part that reads relations whose rows are not in
/// its text (a phase's exports). The rows' order is not part of it.
/// Order-independent digest of one relation's rows, streaming values directly into SHA-256 without `format!("{r:?}")`
/// string allocations (parallelized for large relations).
pub fn rel_rows_digest(rows: &[Vec<crate::code_rule_dsl::logic::front::Value>]) -> [u8; 32] {
    use crate::code_rule_dsl::logic::front::Value;
    let hash_row = |row: &Vec<Value>| -> [u8; 32] {
        let mut h = Sha256::new();
        for v in row {
            match v {
                Value::Str(s) => {
                    h.update(*b"s");
                    h.update((s.len() as u64).to_le_bytes());
                    h.update(s.as_bytes());
                }
                Value::Int(i) => {
                    h.update(*b"i");
                    h.update(i.to_le_bytes());
                }
                Value::Branded(a) => {
                    h.update(*b"b");
                    h.update(a.value().to_le_bytes());
                }
            }
        }
        h.finalize().into()
    };
    let mut row_hashes: Vec<[u8; 32]> = if rows.len() >= 1024 {
        use rayon::prelude::*;
        crate::code_rule_dsl::logic::profile::on_cores(|| {
            let mut v: Vec<[u8; 32]> = rows.par_iter().carried().map(hash_row).collect();
            v.sort_unstable();
            v
        })
    } else {
        let mut v: Vec<[u8; 32]> = rows.iter().map(hash_row).collect();
        v.sort_unstable();
        v
    };
    let mut hash = Sha256::new();
    hash.update((row_hashes.len() as u64).to_le_bytes());
    for h in row_hashes.drain(..) {
        hash.update(h);
    }
    hash.finalize().into()
}

fn with_row_digests<'a>(digest: [u8; 32], rels: impl Iterator<Item = (&'a str, [u8; 32])>) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.corpus-local-rows/v2\0");
    hash.update(digest);
    for (rel, rd) in rels {
        hash.update(rel.as_bytes());
        hash.update([0]);
        hash.update(rd);
    }
    hash.finalize().into()
}

pub fn with_rows<'a>(digest: [u8; 32], rels: impl Iterator<Item = (&'a str, &'a Vec<Vec<crate::code_rule_dsl::logic::front::Value>>)>) -> [u8; 32] {
    with_row_digests(digest, rels.map(|(rel, rows)| (rel, rel_rows_digest(rows))))
}

pub fn with_rows_and_blocks<'a>(
    digest: [u8; 32],
    rels: impl Iterator<Item = &'a str>,
    phased: &BTreeMap<String, Vec<Vec<crate::code_rule_dsl::logic::front::Value>>>,
    blocks: &BlockFacts,
    atoms: Option<&crate::content_store::atoms::Atoms>,
) -> [u8; 32] {
    with_row_digests(
        digest,
        rels.map(|rel| {
            let d = if let (Some(b), Some(a)) = (blocks.get(rel), atoms) {
                block_rows_digest(b, a)
            } else {
                rel_rows_digest(&phased[rel])
            };
            (rel, d)
        }),
    )
}

/// The stored source of `text`, stored if it is not.
pub fn source(store: &ContentStore, text: &str) -> StoreResult<SourceId> {
    let hash = HashKey::sha256(text.as_bytes());
    // Held (O95): a source the run finds is pinned with it, as one it stores is.
    match store.source_by_hash(hash)? {
        Some(id) => Ok(id),
        None => store.put_source_hashed(text.as_bytes(), hash, &[]),
    }
}

/// The source of `text` when the store holds it: one read, nothing written (the run's collection lease keeps it until
/// the manifest names it, decision 0306 step 4). `None`: not stored yet; `source`, run on the writer, stores it.
pub fn stored_source(store: &ContentStore, text: &str) -> StoreResult<Option<SourceId>> {
    Ok(store.sources_by_hashes(&[HashKey::sha256(text.as_bytes())])?.pop().flatten())
}

/// The source of `text` for the run's manifest (`late`, which the manifest reads as the writer runs it), all of it
/// on the store's writer, behind the run (decision 0104): the source the store holds then, pinned, or, where `store`,
/// one it stores. Queued after a write that stores it (FIFO), it finds that one. `stored_by`: what that write is
/// queued under (`write_back::Key`), where only it stores the text.
pub fn named_source(cache: &ContentStore, text: String, store: bool, stored_by: Option<&crate::content_store::write_back::Key>, late: &std::sync::Arc<std::sync::Mutex<Vec<SourceId>>>) {
    // Whether the write that stores it is queued, asked before the store is: a write the writer applies between the
    // two is then found stored, where asked after it was neither stored nor queued, and the manifest lost the source.
    let queued = stored_by.map(|key| cache.queued(key));
    // Stored already (decision 0228): named now, and only its pin queued (a lock, as `stored_source` takes it). The
    // writer is for what a queued write stores: the lookup there was a write a warm run made.
    if let Some(id) = stored_source(cache, &text).ok().flatten() {
        late.lock().expect("the late sources").push(id);
        return;
    }
    // Not stored, and nothing queued stores it: the writer would find nothing either.
    if !store && queued == Some(false) {
        return;
    }
    // In the run's record (decision 0306): found, or stored, as the writer applies it.
    fn apply(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> StoreResult<()> {
        let (text, store): (String, bool) = crate::content_store::record::codec::from_body("a source the manifest names", body)?;
        let hash = HashKey::sha256(text.as_bytes());
        let found = match cx.store.source_by_hash(hash)? {
            Some(id) => Some(id),
            None if store => Some(cx.store.put_source_hashed(text.as_bytes(), hash, &[])?),
            None => None,
        };
        cx.name(found);
        Ok(())
    }
    cache.record("a source the manifest names", Vec::new(), &(text, store), None, apply);
}

/// The sources of contents the run named by their digests (`Content::Unstored`: read in the waves, where the store is
/// not asked, by files the stat index does not trust yet), for the run's manifest: looked up together in the run's
/// record (decision 0306), behind the writes queued before (a new content's tape stores its source), and named there
/// (`Apply::name`), kept from collection by the run's lease until the manifest names them (0306 step 4). A second run
/// in one process finds those files' tapes held and writes none, so only this names them (Q24).
pub fn named_digests(cache: &ContentStore, digests: Vector<[u8; 32]>) {
    if digests.is_empty() {
        return;
    }
    fn apply(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> StoreResult<()> {
        let digests: Vector<[u8; 32]> = crate::content_store::record::codec::from_body("the sources the manifest names by digest", body)?;
        let hashes: Vec<HashKey> = digests.iter().map(|d| HashKey::from_sha256_digest(*d)).collect();
        let found: Vec<SourceId> = cx.store.sources_by_hashes(&hashes)?.into_iter().flatten().collect();
        cx.name(found);
        Ok(())
    }
    cache.record("the sources the manifest names by digest", Vec::new(), &digests, None, apply);
}

/// How many contents of one path the memo keeps (decision 0117): the newest, by their last use. Worktrees or
/// branches that take turns at a file keep theirs (decision 0146 §4); an edited file's earlier contents go.
const MEMO_CONTENTS: usize = 4;

/// A memo plan's symbol columns, by relation (decision 0170): its program's columns that hold atoms, by their domains
/// (`Name`). Made once by the run that reads or writes its entries, and carried with its program (`Program`).
///
/// Not its declaration's `sym` columns: a kind's or a field's is a `sym` that holds the grammar's code
/// (`core::kind_atom`, `syntax::field_atom`: `node`'s `kind` 1132, `field`'s `f` 65555), not an atom, and so is a
/// derived relation's column the domains find holds one. Taken as atoms, a forked process would map those codes as
/// this process's ids, and the check where an entry is made refused it (`symbol 65555 is no atom of this process's`).
///
/// Beside them, its node path columns (decision 0722): an atom in a path's high 32 bits, mapped and written so.
#[derive(Clone, Default)]
pub struct Syms(std::sync::Arc<HashMap<String, Vec<bool>>>, std::sync::Arc<HashMap<String, Vec<bool>>>);

impl Syms {
    pub fn of(domains: &super::super::lower::Domains) -> Syms {
        let of = |want: super::super::lower::Domain| std::sync::Arc::new(domains.iter().map(|(r, cols)| (r.clone(), cols.iter().map(|d| *d == want).collect())).collect());
        Syms(of(super::super::lower::Domain::Name), of(super::super::lower::Domain::Path))
    }

    /// The node path columns of an entry's rows under `key`, `width` wide: none in the `own:` rows (`columns`).
    pub fn paths(&self, key: &str, width: usize) -> Option<Vec<bool>> {
        if key.starts_with("own:") {
            return Some(vec![false; width]);
        }
        self.1.get(key).cloned()
    }

    /// The symbol columns of an entry's rows under `key` (`Entry::rows`), `width` wide: a relation's own; the `own:`
    /// rows hold none. None for a relation the plan does not declare.
    ///
    /// A posting (`own:postings:rel:col`) is a count of a program's integer constant (`Own::constants`) in a column,
    /// as the column's source encodes it: a kind's or a field's is the grammar's code (`field`'s `f`, 65555), not an
    /// atom, whatever the column is declared. Its value is no symbol, and is not mapped: a forked process's counts for
    /// a constant that is an atom are of its numbering (estimates, as the kept statistics' sketches are). Read as one,
    /// the posting's column was looked up by number, found none, and a forked run refused every entry holding one.
    pub fn columns(&self, key: &str, width: usize) -> Option<Vec<bool>> {
        if key.starts_with("own:") {
            return Some(vec![false; width]);
        }
        self.0.get(key).cloned()
    }

}

/// A memo's program (its key, `plan_digest`'s input) with its symbol columns: what reads and writes its entries.
#[derive(Clone)]
pub struct Program {
    pub id: [u8; 32],
    pub syms: Syms,
}

impl Program {
    pub fn new(id: [u8; 32], domains: &super::super::lower::Domains) -> Program {
        Program { id, syms: Syms::of(domains) }
    }
}

impl std::ops::Deref for Program {
    type Target = [u8; 32];
    fn deref(&self) -> &[u8; 32] {
        &self.id
    }
}

/// The first symbol of `entries`' rows (by a memo plan's columns, `syms`) that is no atom of an arena of `atoms` atoms:
/// its key and value. An entry is made of the run's rows, so each symbol in it is this process's; one past its atoms
/// came from a read that gave the store's ids unmapped (decision 0170), and is caught here, where the entry is made,
/// not by the writer mapping it later.
pub fn foreign_symbol(entries: &[&Entry], syms: &Syms, atoms: usize) -> Option<(String, i64)> {
    for entry in entries {
        for (key, (w, rows)) in &entry.rows {
            let Some(cols) = syms.columns(key, *w) else { continue };
            let at: Vector<usize> = (0..(*w).min(cols.len())).filter(|&c| cols[c]).collect();
            // A node path's atom is its high 32 bits.
            let paths = syms.paths(key, *w).unwrap_or_default();
            let path_at: Vector<usize> = (0..(*w).min(paths.len())).filter(|&c| paths[c]).collect();
            if (at.is_empty() && path_at.is_empty()) || *w == 0 {
                continue;
            }
            if let Some(v) = rows.chunks_exact(*w).flat_map(|row| at.iter().map(move |&c| row[c]).chain(path_at.iter().map(move |&c| i64::from(rerail_blocks::located::path_atom(row[c]))))).find(|&v| v < 0 || v as u64 >= atoms as u64) {
                return Some((key.clone(), v));
            }
        }
    }
    None
}

/// The part an entry of content `digest` at `path` is kept under (0103 §8's `local_key(d, h, p)`, its `p` the space).
fn part_of(digest: &[u8; 32], path: &str) -> i64 {
    let mut hash = Sha256::new();
    hash.update(b"rerail.local-key/v1\0");
    hash.update(digest);
    hash.update(path.as_bytes());
    let h: [u8; 32] = hash.finalize().into();
    i64::from_le_bytes(h[..8].try_into().expect("8 bytes")) & i64::MAX
}

#[derive(Clone)]
enum FrameSource {
    Blob(std::sync::Arc<crate::content_store::MemoBlob>),
    Layer {
        layer: std::sync::Arc<super::memo_layer::LoadedMemoLayer>,
        path_atom: i64,
    },
}

/// A memo entry as stored, not decoded: the document's path and key, its content's digest, and its backing frame or
/// canonical `CorpusMemoLayer`.
#[derive(Clone)]
pub struct Frame {
    pub path: String,
    key: i64,
    digest: [u8; 32],
    source: FrameSource,
    /// The atoms its symbols are read as: its reader's store's.
    atoms: std::sync::Arc<crate::content_store::atoms::Atoms>,
}

impl Frame {
    fn of(blob: std::sync::Arc<crate::content_store::MemoBlob>, atoms: std::sync::Arc<crate::content_store::atoms::Atoms>) -> Frame {
        Frame { path: blob.path.clone(), key: blob.key, digest: blob.digest, source: FrameSource::Blob(blob), atoms }
    }

    fn from_layer(
        path: String,
        key: i64,
        digest: [u8; 32],
        layer: std::sync::Arc<super::memo_layer::LoadedMemoLayer>,
        path_atom: i64,
        atoms: std::sync::Arc<crate::content_store::atoms::Atoms>,
    ) -> Frame {
        Frame { path, key, digest, source: FrameSource::Layer { layer, path_atom }, atoms }
    }

    fn entry(&self) -> StoreResult<Entry> {
        self.projected(&|_| true)
    }

    fn projected(&self, keep: &dyn Fn(&str) -> bool) -> StoreResult<Entry> {
        match &self.source {
            FrameSource::Blob(blob) => {
                let mut entry = Entry { key: self.key, ..image::decode(&blob.bytes, keep, &self.atoms)? };
                // The identities a later run found its rows hold (decision 0280), kept over it: with those it was made under,
                // all true while it stands. Bytes kept over it that do not decode add none: the relations are a partial hit's.
                if let Some(bytes) = blob.over.as_ref().filter(|_| keep(COVERED))
                    && let Ok(more) = image::decode(bytes, &|k| k == COVERED, &self.atoms)
                {
                    let held: Vector<[i64; 2]> = covered(&more).into_iter().collect();
                    if !held.is_empty() {
                        let mut all: Vector<[i64; 2]> = covered(&entry).into_iter().chain(held).collect();
                        all.sort_unstable();
                        all.dedup();
                        entry.rows.insert(COVERED.to_owned(), (2, all.into_iter().flatten().collect()));
                    }
                }
                Ok(entry)
            }
            FrameSource::Layer { layer, path_atom } => {
                let mut entry = layer
                    .full_entry_for_doc(self.key, *path_atom, &self.atoms)
                    .ok_or_else(|| StoreError::Invalid(format!("a corpus memo layer entry for {} is missing", self.path)))?;
                entry.rows.retain(|k, _| keep(k));
                entry.outputs.retain(|k, _| is_meta_output(k) || keep(k));
                Ok(entry)
            }
        }
    }
}

/// Holds the atoms an entry's symbols name (`image::hold`), as it is read before a run's waves: none of an entry whose
/// symbols this process holds already. The profile says how many it read.
pub fn hold<'a>(store: &ContentStore, blobs: impl IntoIterator<Item = &'a crate::content_store::MemoBlob>) -> StoreResult<()> {
    let bytes: Vec<_> = blobs.into_iter().map(|b| &b.bytes).collect();
    if bytes.is_empty() {
        return Ok(());
    }
    let read = image::hold(&bytes, &store.atoms_handle())?;
    crate::code_rule_dsl::prof::count("corpus.memo_entries_held_read", read);
    crate::code_rule_dsl::logic::profile::decision("the memo's entries' atoms, before the first wave (decision 0397)", || {
        format!("{read} of {} entries read; the others' symbols held already", bytes.len())
    });
    Ok(())
}

/// The newest corpus run of `root`: the relations its memo plan holds, by name, as recorded (`.decl` columns as
/// JSON), and its documents' frames, not decoded, by path. A frame's document key is `frame_key`, its entry
/// `decode_frame`.
pub fn read_run(store: &ContentStore, root: &str) -> StoreResult<Option<(BTreeMap<String, String>, Vec<Frame>)>> {
    let Some((plan, sources, relations)) = store.corpus_run_of(root)? else { return Ok(None) };
    let source_ids: HashSet<i64> = sources.iter().copied().collect();
    let ids: Vec<SourceId> = sources.into_iter().map(SourceId::from_raw).collect();
    let contents: HashSet<[u8; 32]> = store.source_digests(&ids)?.into_iter().flatten().collect();
    let atoms = store.atoms_handle();
    let mut frames: Vec<Frame> = store
        .all_memo_entries(&crate::content_store::local_space(&plan))?
        .into_values()
        .map(|b| Frame::of(b, std::sync::Arc::clone(&atoms)))
        .filter(|f| contents.contains(&f.digest))
        .collect();
    let covered: HashSet<i64> = frames.iter().map(|f| f.key).collect();
    let layer_key = super::memo_layer::layer_key_for_plan(root, &plan, None);
    if let Some(layer) = super::memo_layer::LoadedMemoLayer::open_raw(store, layer_key) {
        let layer = std::sync::Arc::new(layer);
        for (doc_key, path, path_atom, sid, digest) in layer.doc_entries(&atoms) {
            if covered.contains(&doc_key) {
                continue;
            }
            let matches = sid.is_some_and(|id| source_ids.contains(&id))
                || digest.is_some_and(|d| contents.contains(&d));
            if matches {
                frames.push(Frame::from_layer(
                    path,
                    doc_key,
                    digest.unwrap_or([0; 32]),
                    std::sync::Arc::clone(&layer),
                    path_atom,
                    std::sync::Arc::clone(&atoms),
                ));
            }
        }
    }
    frames.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Some((relations.into_iter().collect(), frames)))
}

/// The document key of a frame's entry.
pub fn frame_key(frame: &Frame) -> StoreResult<i64> {
    Ok(frame.key)
}

/// A frame's entry.
pub fn decode_frame(frame: &Frame) -> StoreResult<Entry> {
    frame.entry()
}

/// The memoised entry of the document at `path` (key `key`, content `source`) under `program`.
pub(super) fn lookup(store: &ContentStore, source: SourceId, path: &str, key: i64, program: &Program) -> StoreResult<Option<Entry>> {
    match found_all(store, program, &[(source, path)])?.pop().flatten() {
        Some(found) => found.entry(key),
        None => Ok(None),
    }
}

/// `lookup` of many documents, each `(source, path, key)`, in their order: one statement whatever their number.
pub(super) fn lookup_all(store: &ContentStore, program: &Program, docs: &[(SourceId, &str, i64)]) -> StoreResult<Vec<Option<Entry>>> {
    let keys: Vec<(SourceId, &str)> = docs.iter().map(|(s, p, _)| (*s, *p)).collect();
    found_all(store, program, &keys)?.into_iter().zip(docs).map(|(f, (_, _, key))| f.map_or(Ok(None), |f| f.entry(*key))).collect()
}

/// A memo entry found before it is decoded: its frame, stored or in a queued write's segment (decision 0295 §1).
/// A run finds its documents' entries before its first wave and decodes each in its wave (decision 0104).
#[derive(Clone)]
pub enum Found {
    Frame(Frame),
}

impl Found {
    /// The entry, when it is the document's (`key`).
    pub fn entry(&self, key: i64) -> StoreResult<Option<Entry>> {
        self.projected(key, &|_| true)
    }

    /// The whole entry this was found for: an entry is found whole (decision 0240 §4: no frame of its outputs alone).
    pub fn whole(&self, _store: &ContentStore, _program: &Program) -> StoreResult<Option<Found>> {
        Ok(Some(self.clone()))
    }

    /// Decode only demanded relations. Skipped relations' rows are checked, not kept.
    pub fn projected(&self, key: i64, keep: &dyn Fn(&str) -> bool) -> StoreResult<Option<Entry>> {
        let entry = match self {
            Found::Frame(f) => f.projected(keep)?,
        };
        Ok(Some(entry).filter(|e| e.key == key))
    }

    /// Zero-copy fast path for `kept_route`: verifies `key`, `r:own:covered`, and `stages` probes directly against
    /// the mapped image without allocating `output::Rows` for probes, then decodes only `keep_r` and `keep_out`.
    pub fn projected_outputs_if_complete(
        &self,
        key: i64,
        keep_r: &dyn Fn(&str) -> bool,
        keep_out: &dyn Fn(&str) -> bool,
        ids: &BTreeMap<String, [u8; 32]>,
        stages: &StageDigests,
    ) -> StoreResult<Option<Entry>> {
        let Found::Frame(f) = self;
        if f.key != key {
            return Ok(None);
        }
        let FrameSource::Blob(blob) = &f.source else {
            return Ok(None);
        };
        let image = image::image_for_check(
            &blob.bytes,
            &|r| r == COVERED || keep_r(r) || stages.twins.contains(r),
            &|o| keep_out(o) || stages.probe_specs.iter().any(|s| s.probe == o),
            keep_out,
        )?;
        let over = blob.over.as_ref().and_then(|b| image::covered_in(b).ok());
        if !stages.is_complete_in_image(&image, over.as_ref(), &f.atoms, ids)? {
            return Ok(None);
        }
        let entry = Entry { key: f.key, ..image::decode_from_image(&image, keep_r, keep_out, &f.atoms)? };
        Ok(Some(entry))
    }

}

/// `lookup_all`, each entry found and not decoded: the contents' digests in one read, their frames in one more. A
/// lookup writes nothing, and marks nothing (decisions 0104, 0227).
pub(super) fn found_all(store: &ContentStore, program: &Program, docs: &[(SourceId, &str)]) -> StoreResult<Vec<Option<Found>>> {
    let atoms = store.atoms_handle();
    let held: Vec<Option<Found>> = docs.iter().map(|(s, p)| pending(store, &queued(*s, p, program), &atoms)).collect();
    let asked: Vector<usize> = (0..docs.len()).filter(|i| held[*i].is_none()).collect();
    let digests = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "memo lookup: the contents' digests".into());
        store.source_digests(&asked.iter().map(|i| docs[*i].0).collect::<Vec<_>>())?
    };
    let mut out: Vec<Option<Found>> = held;
    // An entry queued while its content was not stored yet is queued under its digest (`queued_unstored`): a reader
    // that knows the content as stored since (the keeper's file, `Keeper::resolve`) reads it there until it is
    // written. The store's row of it, read without waiting, lags its queued write (decision 0102).
    let mut wanted: Vec<(usize, [u8; 32])> = Vec::new();
    for (i, d) in asked.iter().zip(&digests) {
        let Some(d) = *d else { continue };
        match pending(store, &queued_unstored(&d, docs[*i].1, program), &atoms) {
            Some(found) => out[*i] = Some(found),
            None => wanted.push((*i, d)),
        }
    }
    let paths: Vec<&str> = docs.iter().map(|(_, p)| *p).collect();
    for (i, f) in by_digest(store, program, &paths, wanted)? {
        out[i] = Some(f);
    }
    Ok(out)
}

/// The entries of `wanted`, each `(at, content digest)` of the document at `paths[at]`: an entry's part is its
/// content's and path's, and the entry names both. No source is read. Before the waves, from the store (the
/// snapshot holds a run's entries only for what its waves look up: `admit_memo_entries`); in them, from the
/// snapshot, in memory. A hit marks nothing (decision 0227): an entry is kept while its plan is live and a kept
/// manifest names its content (`collect_unreachable_memo`), not by the runs that read it.
fn by_digest(store: &ContentStore, program: &Program, paths: &[&str], wanted: Vec<(usize, [u8; 32])>) -> StoreResult<Vec<(usize, Found)>> {
    let stored = !crate::code_rule_dsl::logic::profile::inside_waves();
    let space = crate::content_store::local_space(&plan_digest(program));
    // Inside the waves only the entries admitted before them are read (decision 0104): a space not admitted (a cold
    // run's, whose plan no earlier run stored) holds none here, and its values' rows are made again.
    if !stored && !store.memo_admitted(&space) {
        return Ok(Vec::new());
    }
    let wanted: Vec<(usize, [u8; 32], i64)> = wanted.into_iter().map(|(i, d)| (i, d, part_of(&d, paths[i]))).collect();
    let parts: Vector<i64> = wanted.iter().map(|(_, _, p)| *p).collect();
    let mut blobs = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "memo lookup: the entries read".into());
        store.memo_entries(&space, &parts, stored)?
    };
    if stored {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "memo lookup: the entries' atoms held".into());
        hold(store, blobs.values().map(|b| &**b))?;
    }
    let atoms = store.atoms_handle();
    let mut out = Vec::new();
    for (i, digest, part) in wanted {
        let Some(blob) = blobs.remove(&part) else { continue };
        // A part another content or path collides into is a miss.
        if blob.digest == digest && blob.path == paths[i] {
            out.push((i, Found::Frame(Frame::of(blob, std::sync::Arc::clone(&atoms)))));
        }
    }
    Ok(out)
}

/// A queued entry, as its write left it for this process's readers: its image in the segment the run wrote.
fn pending(store: &ContentStore, key: &crate::content_store::write_back::Key, atoms: &std::sync::Arc<crate::content_store::atoms::Atoms>) -> Option<Found> {
    store.pending::<crate::content_store::MemoBlob>(key).map(|blob| Found::Frame(Frame::of(blob, std::sync::Arc::clone(atoms))))
}

/// What a memo entry's write is queued under (`write_back`): the row's source, path and program.
fn queued(source: SourceId, path: &str, program: &[u8; 32]) -> crate::content_store::write_back::Key {
    crate::content_store::write_back::Key::of(&[b"facts_memo/corpus", &source.raw().to_le_bytes(), path.as_bytes(), program])
}

/// `queued`, for a content the store does not hold yet: by its digest.
fn queued_unstored(digest: &[u8; 32], path: &str, program: &[u8; 32]) -> crate::content_store::write_back::Key {
    crate::content_store::write_back::Key::of(&[b"facts_memo/corpus/unstored", digest, path.as_bytes(), program])
}

/// What an entry is queued under, by its content.
fn queued_content(content: Content, path: &str, program: &[u8; 32]) -> Option<crate::content_store::write_back::Key> {
    match content {
        Content::Stored(id) => Some(queued(id, path, program)),
        Content::Unstored(d) => Some(queued_unstored(&d, path, program)),
    }
}

/// `source` of many texts, in their order: the stored ones found (and pinned) in one statement, the others stored.
pub(super) fn sources(store: &ContentStore, texts: &[&str]) -> StoreResult<Vec<SourceId>> {
    let hashes: Vec<HashKey> = texts.iter().map(|t| HashKey::sha256(t.as_bytes())).collect();
    let found = store.sources_by_hashes(&hashes)?;
    texts.iter().zip(hashes).zip(found).map(|((text, hash), id)| match id { Some(id) => Ok(id), None => store.put_source_hashed(text.as_bytes(), hash, &[]) }).collect()
}

/// The stored sources of many contents, by their SHA-256 digests, in their order: one read and nothing written (a
/// lookup writes nothing, decision 0104; the run's collection lease keeps them, decision 0306 step 4).
pub fn found_sources(store: &ContentStore, digests: &[[u8; 32]]) -> StoreResult<Vec<Option<SourceId>>> {
    let hashes: Vec<HashKey> = digests.iter().map(|d| HashKey::from_sha256_digest(*d)).collect();
    store.sources_by_hashes(&hashes)
}

/// Memoises many documents' entries at once, each `(content, path, key, entry)` under `program`: their bytes in one
/// append to the store's pack and their rows in one transaction (decision 0240 §4). Queued behind the run (decision 0102): encoded and written by the store's
/// writer, each entry read from memory until it is written. A content is keyed by its digest, so one the store
/// does not hold yet is written with the others.
pub fn remember_all(store: &ContentStore, program: &Program, entries: Vec<(Content, String, i64, Entry)>) -> StoreResult<()> {
    remember_all_but(store, program, entries.into_iter().map(|(c, p, k, e)| (c, p, k, e, false, None)).collect())
}

/// `remember_all`, each entry with whether its rows stand as stored (decision 0225 §2): its relations were derived
/// again and found as they were, so only the identities they now hold are written, kept over the stored entry
/// (decision 0280). Each with its content's digest where the run has it: in the waves, a stored source's digest
/// is not read (decision 0104).
pub(super) fn remember_all_but(store: &ContentStore, program: &Program, entries: Vec<(Content, String, i64, Entry, bool, Option<[u8; 32]>)>) -> StoreResult<()> {
    let standing: HashSet<(String, i64)> = entries.iter().filter(|e| e.4).map(|e| (e.1.clone(), e.2)).collect();
    let known: HashMap<String, [u8; 32]> = entries.iter().filter_map(|e| Some((e.1.clone(), e.5?))).collect();
    let entries: Vec<(Content, String, i64, Entry)> = entries.into_iter().map(|(c, p, k, e, _, _)| (c, p, k, e)).collect();
    let plan = plan_digest(program);
    // The atom table the entries' symbols are numbered by: the writer reads their strings from it.
    let made_under = store.atoms_handle();
    let atoms = made_under.len();
    if let Some((key, v)) = foreign_symbol(&entries.iter().map(|e| &e.3).collect::<Vec<_>>(), &program.syms, atoms) {
        return Err(StoreError::Invalid(format!("the memo's entry for {key}: symbol {v} is no atom of this process's (it holds {atoms}): a read gave the store's ids unmapped")));
    }
    if crate::code_rule_dsl::logic::profile::on() {
        let _t = crate::code_rule_dsl::logic::profile::span(|| "tally the entries (profiling)".into());
        tally(entries.iter().map(|e| &e.3));
    }
    let _queue = crate::code_rule_dsl::logic::profile::span(|| "write the entries into their segments".into());
    let held: Vec<(Content, String, Entry)> = entries.into_iter().map(|(content, path, key, entry)| (content, path, Entry { key, ..entry })).collect();
    // Nothing to keep is no job: an empty one still takes the writer's transaction (`RERAIL_WARM`).
    if held.is_empty() {
        return Ok(());
    }
    let estimate: usize = held.iter().map(|(_, path, e)| if standing.contains(&(path.clone(), e.key)) { identities_of(e).bytes() } else { e.bytes() } * 2 + 4096).sum();
    if estimate > 64 << 20 && crate::code_rule_dsl::logic::profile::on() {
        let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (_, _, e) in &held {
            for (r, (w, v)) in &e.rows {
                let at = by.entry(r.as_str()).or_default();
                at.0 += v.len() / (*w).max(1);
                at.1 += v.len() * 8;
            }
            for (r, (_, rows)) in &e.outputs {
                by.entry(r.as_str()).or_default().1 += rows.bytes();
            }
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|b| std::cmp::Reverse(b.1.1));
        let top: Vec<String> = by.iter().take(12).map(|(r, (n, b))| format!("{r}: {n} rows, {:.1} MB", *b as f64 / 1048576.0)).collect();
        eprintln!("rerail: the memo's entries: {:.1} MB over {} documents; by relation: {}", estimate as f64 / 2097152.0, held.len(), top.join("; "));
    }
    // Each content's digest, which names its entry's part: the run's, else a stored source's read, in one statement
    // (before the waves only). A source collected since the run found it leaves the entry unwritten: the next run
    // misses it.
    let ids: Vec<SourceId> = held.iter().filter(|(_, p, _)| !known.contains_key(p)).filter_map(|(c, _, _)| match c { Content::Stored(id) => Some(*id), _ => None }).collect();
    let mut stored = store.source_digests(&ids)?.into_iter();
    let digests: Vec<Option<[u8; 32]>> = held
        .iter()
        .map(|(c, p, _)| match c {
            Content::Stored(_) => match known.get(p) {
                Some(d) => Some(*d),
                None => stored.next().flatten(),
            },
            Content::Unstored(d) => Some(*d),
        })
        .collect();
    // Written here, by the run (decision 0295 §1): each entry's image made into the segment's mapped pages, its
    // symbols as their strings, read from the table it was made under (no numbering to map, forked or not). Of an
    // entry whose rows stand, only the identities it now holds, kept over the stored entry (decision 0280). The
    // decoded entries go once written: the run's readers of a queued entry read its image (`Found::Frame`).
    let mut w = crate::content_store::SegmentWriter::new(&store.memo_dir(), digests.iter().flatten().count(), estimate);
    let mut rows: Vec<crate::content_store::MemoRow> = Vec::with_capacity(held.len());
    let mut contents: Vec<Content> = Vec::with_capacity(held.len());
    // Each entry's image encoded in parallel (they are independent), then written in order (t50 step 8: on the run's
    // thread, about 30 ms a chunk).
    let encoded: Vec<StoreResult<(Content, String, i64, [u8; 32], bool, crate::code_rule_dsl::logic::plan::output::Finished)>> = {
        use rayon::prelude::*;
        let items: Vec<((Content, String, Entry), [u8; 32])> = held.into_iter().zip(digests).filter_map(|(h, d)| Some((h, d?))).collect();
        // On the machine's cores, as every parallel loop of the engine (`check_machine_pool.py`).
        crate::code_rule_dsl::logic::profile::on_cores(|| {
            items
                .into_par_iter().carried()
                .map(|((content, path, e), digest)| {
                    let over = standing.contains(&(path.clone(), e.key));
                    let image = if over { image::encode_parts(&identities_of(&e), &program.syms, &made_under)? } else { image::encode_parts(&e, &program.syms, &made_under)? };
                    Ok((content, path, e.key, digest, over, image))
                })
                .collect()
        })
    };
    for done in encoded {
        let (content, path, key, digest, over, image) = done?;
        w.put(image.len(), key, &digest, |out| image.write(out))?;
        rows.push(crate::content_store::MemoRow { part: part_of(&digest, &path), path, digest, key, over });
        contents.push(content);
    }
    let segments = w.seal();
    if rows.is_empty() {
        return Ok(());
    }
    // What a queued entry's readers find (`pending`): its image where it is. Of an entry kept over the stored one,
    // the stored entry with the new identities over it, as the store reads it once written; where the stored entry
    // is not found (collected meanwhile), nothing: the write is dropped, and a reader misses.
    let space = crate::content_store::local_space(&plan);
    let over_parts: Vector<i64> = rows.iter().filter(|r| r.over).map(|r| r.part).collect();
    let stored_ok = !crate::code_rule_dsl::logic::profile::inside_waves();
    let mut under = if over_parts.is_empty() || (!stored_ok && !store.memo_admitted(&space)) {
        HashMap::new()
    } else {
        store.memo_entries(&space, &over_parts, stored_ok)?
    };
    let keys: Vec<(crate::content_store::write_back::Key, Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>)> = rows
        .iter()
        .zip(&contents)
        .enumerate()
        .filter_map(|(i, (r, c))| {
            let key = queued_content(*c, &r.path, program)?;
            let bytes = segments.entry(i);
            let blob = if !r.over {
                Some(crate::content_store::MemoBlob { path: r.path.clone(), digest: r.digest, key: r.key, bytes, over: None })
            } else {
                under
                    .remove(&r.part)
                    .or_else(|| store.pending::<crate::content_store::MemoBlob>(&key))
                    .filter(|b| b.digest == r.digest && b.key == r.key && b.path == r.path)
                    .map(|b| crate::content_store::MemoBlob { path: b.path.clone(), digest: b.digest, key: b.key, bytes: b.bytes.clone(), over: Some(bytes) })
            };
            Some((key, blob.map(|b| std::sync::Arc::new(b) as std::sync::Arc<dyn std::any::Any + Send + Sync>)))
        })
        .collect();
    // The queue's measure: what the job holds in memory, its rows; the images are the OS's pages.
    let bytes = rows.iter().map(|r| r.path.len() + 96).sum();
    // A path's earlier contents: its newest `MEMO_CONTENTS` kept (an edited file's entry each edit, 15 MB for one file
    // of the 20, was kept 32 runs: 450 MB of one space).
    store.queue_memo_segments("the memo's entries", bytes, keys, space, segments, rows, MEMO_CONTENTS);
    Ok(())
}

impl Entry {
    /// The bytes the entry holds (its rows and lines), about.
    fn bytes(&self) -> usize {
        self.rows.iter().map(|(r, (_, v))| r.len() + v.len() * 8).sum::<usize>() + self.outputs.iter().map(|(r, (c, rows))| r.len() + c.len() * 8 + rows.bytes()).sum::<usize>()
    }
}

/// What the run's memo entries held, by relation (rows, values), and the documents' nodes: counted when profiling,
/// so the profile names what makes the memo large (t31 A2). Read and cleared by `sizes`. The run's own
/// (`run::local`, decision 0442).
#[derive(Default)]
struct Sizes(std::sync::Mutex<(u64, BTreeMap<String, (u64, u64)>)>);

fn tally<'a>(entries: impl Iterator<Item = &'a Entry>) {
    let sizes = crate::code_rule_dsl::logic::run::local::<Sizes>();
    let mut sizes = sizes.0.lock().expect("the memo's sizes");
    for entry in entries {
        sizes.0 += entry.nodes;
        for (rel, (width, values)) in &entry.rows {
            let at = sizes.1.entry(rel.clone()).or_default();
            at.0 += (values.len() / (*width).max(1)) as u64;
            at.1 += values.len() as u64;
        }
    }
}

/// The nodes of the documents remembered, and each relation's (rows, values) over their entries, since the last call.
pub fn sizes() -> (u64, BTreeMap<String, (u64, u64)>) {
    crate::code_rule_dsl::logic::run::local_if_any::<Sizes>().map(|s| std::mem::take(&mut *s.0.lock().expect("the memo's sizes"))).unwrap_or_default()
}

/// Where a run's memo is: the tape cache's store (decision 0052), a session's as a new process's (t33 step 3).
#[derive(Clone, Copy)]
pub enum Memo<'a> {
    Stored(&'a ContentStore),
}

/// A file's content as the memo knows it: its stored source; a content the store does not hold yet, by its digest
/// (its source is written by the store's writer, behind the run, with its tape: decision 0104).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Content {
    Stored(SourceId),
    Unstored([u8; 32]),
}

impl Content {
    /// The stored source, which a run's manifest names (decision 0053).
    pub fn stored(self) -> Option<SourceId> {
        match self {
            Content::Stored(id) => Some(id),
            Content::Unstored(_) => None,
        }
    }

    /// The source on the store's writer, where a content queued before is written by now.
    pub fn resolve(self, store: &ContentStore) -> StoreResult<Option<SourceId>> {
        match self {
            Content::Stored(id) => Ok(Some(id)),
            Content::Unstored(d) => store.source_by_hash(HashKey::from_sha256_digest(d)),
        }
    }
}

impl Memo<'_> {
    /// `text` as the memo knows it.
    pub(super) fn content(self, text: &str) -> StoreResult<Content> {
        match self {
            Memo::Stored(store) => source(store, text).map(Content::Stored),
        }
    }

    /// `content` of many texts, in their order (`sources`).
    pub(super) fn contents(self, texts: &[&str]) -> StoreResult<Vec<Content>> {
        match self {
            Memo::Stored(store) => Ok(sources(store, texts)?.into_iter().map(Content::Stored).collect()),
        }
    }

    /// The contents of many texts as the memo knows them, by their SHA-256 digests, in their order: `None` for a
    /// text the store does not hold yet (its source is stored with its tape). Nothing is written (`found_sources`).
    pub fn found(self, digests: &[[u8; 32]]) -> StoreResult<Vec<Option<Content>>> {
        match self {
            Memo::Stored(store) => Ok(found_sources(store, digests)?.into_iter().map(|id| id.map(Content::Stored)).collect()),
        }
    }

    /// `lookup` of many documents, each `(content, path, key)`, in their order: stored ones in one statement.
    pub(super) fn lookup_all(self, program: &Program, docs: &[(Content, &str, i64)]) -> StoreResult<Vec<Option<Entry>>> {
        match self {
            Memo::Stored(store) => {
                let mut out: Vec<Option<Entry>> = vec![None; docs.len()];
                let (at, stored): (Vector<usize>, Vec<(SourceId, &str, i64)>) = docs.iter().enumerate().filter_map(|(i, (c, p, k))| c.stored().map(|id| (i, (id, *p, *k)))).unzip();
                for (i, e) in at.into_iter().zip(lookup_all(store, program, &stored)?) {
                    out[i] = e;
                }
                Ok(out)
            }
        }
    }

    /// The entries of many documents, each `(content, path)`, found and not decoded (`Found`): stored ones in one
    /// statement, queued ones from their segment.
    pub fn found_all(self, program: &Program, docs: &[(Content, &str)]) -> StoreResult<Vec<Option<Found>>> {
        match self {
            Memo::Stored(store) => {
                let mut out: Vec<Option<Found>> = (0..docs.len()).map(|_| None).collect();
                let (at, stored): (Vector<usize>, Vec<(SourceId, &str)>) = docs.iter().enumerate().filter_map(|(i, (c, p))| c.stored().map(|id| (i, (id, *p)))).unzip();
                for (i, e) in at.into_iter().zip(found_all(store, program, &stored)?) {
                    out[i] = e;
                }
                // A content not known to be stored: one this process queued, else a frame of its digest's.
                let mut by_frame = Vec::new();
                for (i, (c, p)) in docs.iter().enumerate() {
                    if let Content::Unstored(d) = c {
                        out[i] = pending(store, &queued_unstored(d, p, program), &store.atoms_handle());
                        if out[i].is_none() {
                            by_frame.push((i, *d));
                        }
                    }
                }
                if !by_frame.is_empty() {
                    let paths: Vec<&str> = docs.iter().map(|(_, p)| *p).collect();
                    for (i, f) in by_digest(store, program, &paths, by_frame)? {
                        out[i] = Some(f);
                    }
                }
                Ok(out)
            }
        }
    }

    /// `found_all`, for a file whose outputs alone are read (decision 0117 step 1): an entry is read whole, its
    /// other relations not decoded (`Found::projected`). Its outputs were a frame of their own (`local_out`), a
    /// second copy of them written with every entry; decision 0240 §4.
    pub fn found_outputs_all(self, program: &Program, docs: &[(Content, &str)]) -> StoreResult<Vec<Option<Found>>> {
        self.found_all(program, docs)
    }

    pub fn lookup(self, content: Content, path: &str, key: i64, program: &Program) -> StoreResult<Option<Entry>> {
        match (self, content) {
            (Memo::Stored(store), Content::Stored(id)) => lookup(store, id, path, key, program),
            (Memo::Stored(store), Content::Unstored(d)) => match pending(store, &queued_unstored(&d, path, program), &store.atoms_handle()) {
                Some(found) => found.entry(key),
                // Found in the waves by its digest (`by_digest`): its frame.
                None => match by_digest(store, program, &[path], vec![(0, d)])?.pop() {
                    Some((_, found)) => found.entry(key),
                    None => Ok(None),
                },
            },
        }
    }

    /// `remember` of many documents, stored ones written as one wave (`remember_all`), behind the run.
    pub(super) fn remember_all(self, program: &Program, entries: Vec<(Content, String, i64, Entry)>) -> StoreResult<()> {
        self.remember_all_but(program, entries.into_iter().map(|(c, p, k, e)| (c, p, k, e, false, None)).collect())
    }

    /// `remember_all`, each with whether its stored rows frame stands (`remember_all_but`).
    pub fn remember_all_but(self, program: &Program, entries: Vec<(Content, String, i64, Entry, bool, Option<[u8; 32]>)>) -> StoreResult<()> {
        let Memo::Stored(store) = self;
        remember_all_but(store, program, entries)
    }

    pub(super) fn remember(self, content: Content, path: &str, key: i64, program: &Program, entry: &Entry) -> StoreResult<()> {
        match (self, content) {
            (Memo::Stored(store), c) => remember_all(store, program, vec![(c, path.to_owned(), key, entry.clone())]),
        }
    }
}

/// The document a row's location value names: a node (`key << 32 | index`) or a document key.
pub fn document_of(value: i64) -> i64 {
    rerail_blocks::located::document_of(value)
}

// cratify: `tests` is rerail-logic's (it mounts it: it reads the language, `rr::parse_version`, or the corpus's root)
