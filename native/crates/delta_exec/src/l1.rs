//! L1, the boot operation (decision 0736, B6; B§4, B§5, B§9; the rebuild plan's target): a delta operator of one
//! tape, no program, one production (K-form's eight relations) and facts in that are program globals (the symbols).
//!
//! Its ports, B§4's exactly:
//!
//! - **tape** (B4): a row a document, `(d, source, tape, symbols)`, each a blob by its id (P§11.4's document set,
//!   path → tape id): its source, its tape, and the node → symbol facts `intern` wrote for it; a changed file is its
//!   old row gone and its new row added, an unchanged one the identity;
//! - **no program**: L1 reads no K-form;
//! - **facts in** (B5): the program globals, a global port each (`contract::Global`): the atoms, the one every level
//!   shares, read in place;
//! - **output** (B2): P2's bistate in the program trace, a trace a K-form relation (`kform::shape`).
//!
//! Its strategy is file grain (B§4: "an edited l0 is read again whole and diffed against its kept rows"): the
//! documents added are read whole by one `k0_pass` launch into the outputs' δ runs; a document gone has its kept rows retracted, read in
//! its output traces where they lie (`drop_parts`, P§3: "the file's last result is its output trace's before, not
//! cache"), never its old tape; and `consolidate` nets the two, so the δ is the diff against the rows it kept. An
//! unchanged tape is L4's identity: no operation runs, and the cache is as it was.
//!
//! Its cache (Bootstrap, Figure 2: `k0_pass` rw L1's cache; Operations §6.1) holds what it reads to go fast and could
//! make again, partitioned by document: each document's sizes, the rows `k0_pass` gave it by relation. A run reads
//! them, before it writes the cache, for the room its outputs' runs need: the gone documents' kept rows, and the
//! added ones' as they were. Its runs opened at that room, it does not outgrow them and run again. `k0_pass` keeps
//! the sizes of the documents it reads and lets go of the gone ones'. The kept rows are not in it: they are the
//! output traces' before (P§3). Dropped, the cache costs the next run an attempt; its rows are the same (L5).
//! Its Rust beyond `k0_pass` and `drop_parts` is the wiring of these ports.

use crate::cache::Sizes;
use crate::contract::{Asks, At, CacheBody, CacheW, Cx, DeltaOp, In, Out, Port, PortGlobal, PortIn, PortOut, PortSet, Ports, Work, outs};
use crate::dir::{BlockId, Directory};
use crate::drop::{Parts, drop_parts_wide};
use crate::semi::{self, Side};
use crate::trace::open_runs;
use crate::files::{BlobId, DocIds};
use crate::k0::{DocsIn, DocsOf, RowCols, k0_pass, room_launch, room_read};
use crate::kform::{self, RELATIONS};
use rerail_blocks::bistate::Bistate;
use rerail_blocks::layer::{ColType, Shape};
use rerail_blocks::relation::View;

/// L1's port set (B§4's ports): the tape, the atoms, and K-form's eight relations.
pub struct L1Ports;

impl L1Ports {
    /// The tape port.
    pub const TAPE: PortIn<L1Ports> = PortIn::new(0);
    /// The atoms, the one program global.
    pub const ATOMS: PortGlobal<L1Ports> = PortGlobal::new(0);

    /// The output port of K-form relation `RELATIONS[k]`.
    pub fn relation(k: usize) -> PortOut<L1Ports> {
        assert!(k < RELATIONS.len(), "a K-form relation");
        PortOut::new(k)
    }
}

impl PortSet for L1Ports {
    const INS: usize = 1;
    const GLOBALS: usize = 1;
    const OUTS: usize = RELATIONS.len();

    fn ports() -> Ports {
        Ports {
            ins: vec![Port { name: "tape", shape: tape_shape() }],
            globals: vec!["atoms"],
            outs: RELATIONS.iter().enumerate().map(|(i, (name, _))| Port { name, shape: kform::shape(i) }).collect(),
        }
    }

    /// It asks of its tape port: the documents it needs, by key (P§7.1).
    const ASKED: &'static [usize] = &[0];
    /// A single-file wave: a module's K-form rows are its own document's tape read, its node ids in them (L9).
    const PER_PARTITION: bool = true;
}

/// The tape port's rows, P§11.4's document set (path → tape id, grammar; indexed by path, partitioned by document):
/// `(d, path, grammar, source, tape, symbols)`: the document's key (decision 0052 §3, from its path's hash), its path's
/// symbol, its grammar's word, and each blob by its four words.
pub fn tape_shape() -> Shape {
    let c = [ColType::I32, ColType::I32].into_iter().chain(std::iter::repeat_n(ColType::I64, 13)).collect();
    let mut s = Shape::run(c, (0..15).collect(), Some(0));
    s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![TAPE_PATH as u16])];
    s
}

/// The tape port row's columns: the path's symbol, and the first word of each blob.
pub const TAPE_PATH: usize = 1;
pub const TAPE_SOURCE: usize = 3;
pub const TAPE_TAPE: usize = 7;
pub const TAPE_SYMS: usize = 11;
// The cross-file wave reads the document set's path and symbols blob where this row holds them.
const _: () = assert!(TAPE_PATH == rerail_delta_twins::wave::DOC_PATH_COL && TAPE_SYMS == rerail_delta_twins::wave::DOC_SYMS_COL);

/// Document `d`'s row in the tape port: at `path` (its symbol), in `grammar`, its blobs `doc` and its symbols blob.
pub fn tape_row(d: i64, path: i64, grammar: i64, doc: &DocIds, syms: &BlobId) -> [i64; 15] {
    let (src, tape, sy) = (doc.source.words(), doc.tape.words(), syms.words());
    [d, path, grammar, src[0], src[1], src[2], src[3], tape[0], tape[1], tape[2], tape[3], sy[0], sy[1], sy[2], sy[3]]
}

/// A tape port row's blobs: its source and tape, and its symbols.
pub fn row_blobs(row: &[i64]) -> (DocIds, BlobId) {
    let b = |c: usize| BlobId::of_words(&row[c..c + 4]);
    (DocIds { source: b(TAPE_SOURCE), tape: b(TAPE_TAPE) }, b(TAPE_SYMS))
}

/// What a file-grain operator reads its documents with (B§4's strategy, L1's): one pass over the documents read, their
/// rows (+1) into its outputs' δ runs, once the gone documents' kept rows are retracted (`drop_parts`). L1's is
/// `k0_pass`; a program's single-file wave (`wave::single_file`) is another.
pub trait Reader {
    /// Its cache: L1's keeps each document's sizes (`Sizes`, its pass's), read for its runs' room; `()` keeps none,
    /// its runs' room the documents' nodes and the kept rows.
    type Cache: CacheBody;
    /// Whether its pass keeps its documents' sizes in its cache.
    const SIZES: bool;
    /// The name of the operator it makes (`FileGrain`), in the work ledger.
    const OP: &'static str;
    /// Its one pass over documents `docs` into the runs `runs` (+1), the modules `gone` letting go of their sizes.
    fn pass(&self, cx: &mut Cx<'_>, atoms: BlockId, docs: &DocsIn, gone: &Parts, runs: &[BlockId; RELATIONS.len()], cache: Option<BlockId>) -> Result<(), String>;
}

/// L1's reader: `k0_pass`, which keeps each document's sizes.
pub struct K0;

impl Reader for K0 {
    type Cache = Sizes;
    const SIZES: bool = true;
    const OP: &'static str = "L1";

    fn pass(&self, cx: &mut Cx<'_>, atoms: BlockId, docs: &DocsIn, gone: &Parts, runs: &[BlockId; RELATIONS.len()], cache: Option<BlockId>) -> Result<(), String> {
        k0_pass(cx.ops, cx.dir, atoms, docs, gone, 1, runs, cache).map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// A file-grain operator over L1's ports: its tape port's changed documents read by its reader, its operations the
/// runner's (`Cx::ops`).
pub struct FileGrain<R>(pub R);

/// L1: `k0_pass` over its tape port's changed documents.
pub type L1 = FileGrain<K0>;
pub const L1: L1 = FileGrain(K0);

/// The want rows' key column (`contract::want_shape`: `(port, key)`, partitioned by key): L1's is a document.
const WANT_KEY: usize = 1;

/// Where a tape port row's module and its blobs lie: `k0::DocsIn::of_rows`'s columns.
pub const DOC_COLS: RowCols = RowCols { module: 0, source: TAPE_SOURCE, tape: TAPE_TAPE, syms: TAPE_SYMS };

/// The tape port's arity (`tape_shape`).
pub const TAPE_ARITY: usize = 15;

/// L1's selection, written where it lies: which documents a run retracts (a parts block) and reads (a runs block of
/// their tape rows, +1), and its asks of the tape port, by `semi_change` of the tape port's change with the want's
/// on the document (`change_rows`, with no want: every document wanted). Each id of the tape port is a row of the
/// selection once at most, and only a change of the want reaches its kept rows: the room is the change's counts
/// (the layers', P§1), or the tape's ids when the want moved.
struct Selected {
    rows: BlockId,
    parts: BlockId,
    /// Its parts' room: a bound on the partitions it retracts, the host's; 0 where it did not launch (nothing wrote
    /// its parts, AD-003 B5).
    parts_cap: usize,
    /// Its rows' bound, the host's: the documents it may read (its runs block's room is at least this).
    rows_cap: usize,
}

impl Selected {
    fn release(self, dir: &mut Directory) {
        dir.release(self.rows);
        dir.release(self.parts);
    }

    /// Its parts, as the selection sealed them, read once its launch is done; refused where its rows outgrew their
    /// room (their bound is wrong).
    fn sealed(&self) -> Parts {
        // Its parts as the selection sealed them, read by the next operation as they lie (AD-003 B1): at most its room.
        // Rows past their room are `docs_of`'s to refuse (it reads them).
        Parts::bounded(self.parts, self.parts_cap)
    }
}

impl<R: Reader> FileGrain<R> {
    /// The reader's pass over documents `docs`, into the outputs' runs (+1), their sizes kept in `cache` where the
    /// modules `gone` let go of theirs.
    #[allow(clippy::too_many_arguments)]
    fn pass(&self, cx: &mut Cx<'_>, atoms: BlockId, docs: &DocsIn, gone: &Parts, out: &Out<L1Ports>, cache: Option<BlockId>, work: &mut Work) -> Result<(), String> {
        let runs: [BlockId; RELATIONS.len()] = core::array::from_fn(|k| out.block(L1Ports::relation(k)));
        work.rows_read += docs.n as u64;
        // The rows it placed are counted by its outputs' commits (AD-003 B1).
        self.0.pass(cx, atoms, docs, gone, &runs, cache)
    }
}

impl<R: Reader> DeltaOp for FileGrain<R> {
    type Ports = L1Ports;
    type Cache = R::Cache;
    // Its work is operations: its inputs stay where they lie, and the host's record of their layers sizes it.
    const READS_STATES: bool = false;
    const NAME: Option<&'static str> = Some(R::OP);

    fn delta(&self, cx: &mut Cx<'_>, ins: &In<'_, L1Ports>, _no_states: Option<&Bistate<View<'_>>>, cache: &mut CacheW<R::Cache>, out: &mut Out<L1Ports>, asks: &mut Asks<L1Ports>) -> Result<Work, String> {
        let work = Work::default();
        // L1's grain is the document: a wanted relation of a document is all of that document's relations
        // (over-demand at its grain, which D1 allows).
        if ins.is_identity() && ins.want_changed().is_none_or(|c| c == 0) {
            return Ok(work);
        }
        let atoms = ins.global(L1Ports::ATOMS).block;
        let sel = self.select(cx, ins, asks)?;
        // The documents read: the selection's added rows, joined with the blobs' rows by `docs_of`, at most its room
        // (the host's bound): nothing read before the launches that read them are queued (AD-002).
        let cap = sel.rows_cap;
        let named = cx.blobs.blocks(cx.dir);
        let docs = match DocsIn::launch(cx.ops, cx.dir, sel.rows, cap, DOC_COLS, cx.blobs.head(), &named) {
            Ok(d) => d,
            Err(e) => {
                sel.release(cx.dir);
                return Err(e);
            }
        };
        let ran = self.retract_and_read(cx, atoms, docs, &sel, cache, out, work);
        sel.release(cx.dir);
        ran
    }

    fn run(&self, cx: &mut Cx<'_>, ins: &At<'_, L1Ports>, out: &mut Out<L1Ports>) -> Result<(), String> {
        // Every document of the tape port: its state's rows, from ∅ (`change_rows`, cold), read whole.
        let atoms = ins.global(L1Ports::ATOMS).block;
        let a = Side { before: None, after: ins.head(L1Ports::TAPE), arity: TAPE_ARITY, col: 0 };
        let n = ins.bound(L1Ports::TAPE);
        let rows = open_runs(cx.dir, &tape_shape().encode()?, n);
        let none = match Parts::open(cx.dir, 0) {
            Ok(p) => p,
            Err(e) => {
                cx.dir.release(rows);
                return Err(e);
            }
        };
        // Its parts are the documents gone k0 is given: none retracted from ∅ (the host's own count, nothing read),
        // sealed by the selection's launch, which every document k0 reads needs.
        let named = cx.blobs.blocks(cx.dir);
        let docs = semi::select(cx.ops, cx.dir, &a, None, semi::How::RETRACTED, rows, none).and_then(|_| DocsIn::of_rows(cx.ops, cx.dir, rows, n, DOC_COLS, cx.blobs.head(), &named));
        cx.dir.release(rows);
        let docs = match docs {
            Ok(d) => d,
            Err(e) => {
                cx.dir.release(none);
                return Err(e);
            }
        };
        let mut work = Work::default();
        let ran = self.pass(cx, atoms, &docs, &Parts::bounded(none, 0), out, None, &mut work);
        cx.dir.release(none);
        docs.release(cx.dir);
        ran
    }
}

impl<R: Reader> FileGrain<R> {
    /// The run's selection (`Selected`): one launch.
    fn select(&self, cx: &mut Cx<'_>, ins: &In<'_, L1Ports>, asks: &Asks<L1Ports>) -> Result<Selected, String> {
        let (before, after) = ins.heads(L1Ports::TAPE);
        let a = Side { before, after, arity: TAPE_ARITY, col: 0 };
        // The rooms, from the host's record of the layers between the heads (bounds: a row gone and added again
        // counts twice), nothing read.
        let changed = ins.changed(L1Ports::TAPE);
        let want_changed = ins.want_changed().unwrap_or(0);
        let rows_cap = if want_changed > 0 { ins.bound(L1Ports::TAPE) } else { changed };
        // The rows gone, which the parts name: none from the empty state (a cold port, a first want).
        let gone = if before.is_some() { changed } else { 0 };
        let want_gone = if matches!(ins.want_heads(), Some((Some(_), _))) { want_changed } else { 0 };
        let b = match ins.want_heads() {
            Some((before, after)) => Some((Side { before, after, arity: crate::contract::want_shape().columns.len(), col: WANT_KEY }, asks.block(L1Ports::TAPE)?)),
            None => None,
        };
        let rows = open_runs(cx.dir, &tape_shape().encode()?, rows_cap);
        let parts = match Parts::open(cx.dir, gone + want_gone) {
            Ok(p) => p,
            Err(e) => {
                cx.dir.release(rows);
                return Err(e);
            }
        };
        // Read after the launches that read it are queued (`Selected::sealed`, AD-002).
        let ran = semi::select(cx.ops, cx.dir, &a, b.as_ref().map(|(s, k)| (s, *k)), semi::How::RETRACTED, rows, parts);
        match ran {
            Ok(launched) => Ok(Selected { rows, parts, parts_cap: if launched { gone + want_gone } else { 0 }, rows_cap }),
            Err(e) => {
                cx.dir.release(rows);
                cx.dir.release(parts);
                Err(e)
            }
        }
    }

    /// A delta's retractions and reads, its documents `docs` launched and its selection `sel` written: the room its
    /// runs need from the cache's sizes, then `drop_parts` over each kept output and one `k0_pass`. What `docs_of`,
    /// the selection, `cache_open` and `room_of` wrote is read at one host point, all four queued first (AD-002).
    #[allow(clippy::too_many_arguments)]
    fn retract_and_read(&self, cx: &mut Cx<'_>, atoms: BlockId, docs: DocsOf, sel: &Selected, cache: &mut CacheW<R::Cache>, out: &mut Out<L1Ports>, mut work: Work) -> Result<Work, String> {
        if sel.rows_cap == 0 && sel.parts_cap == 0 {
            // Only its demand moved (or a document no one wants): nothing to read or retract.
            docs.release(cx.dir);
            return Ok(work);
        }
        // The cache opened for the run, and the room its retractions need (`room_of`, over the parts the selection
        // may name), queued behind `docs_of`: a reader that keeps no sizes opens none.
        let bounded = Parts::bounded(sel.parts, sel.parts_cap);
        let queued = (|| {
            if !R::SIZES {
                return Ok((None, None));
            }
            let cache_id = cache.write(cx)?;
            let room = if bounded.is_empty() { None } else { Some(room_launch(cx.ops, cx.dir, cache_id, &bounded, docs.docs)?) };
            Ok::<_, String>((Some(cache_id), room))
        })();
        let (cache_id, room) = match queued {
            Ok(q) => q,
            Err(e) => {
                docs.release(cx.dir);
                return Err(e);
            }
        };
        // The the selection's parts, whether the cache held the run's before, the rooms.
        let docs = match docs.finish(cx.ops, cx.dir) {
            Ok(d) => d,
            Err(e) => {
                if let Some(r) = room {
                    cx.dir.release(r);
                }
                return Err(e);
            }
        };
        let ran = (|| {
            // The partitions it lists, by its count word (its room is the host's bound on them).
            let parts = sel.sealed();
            let parts = if parts.is_empty() {
                parts
            } else {
                let [n] = cx.dir.words("a parts block's answer", parts.id(), rerail_delta_twins::drop::N_AT)?;
                Parts::bounded(parts.id(), n as usize)
            };
            let room = room.map(|r| room_read(cx.dir, r)).transpose()?;
            let sized = match cache_id {
                Some(c) => cache_held(cx.dir, c)?,
                None => false,
            };
            Ok::<_, String>((parts, room, sized))
        })();
        let (parts, room, sized) = match ran {
            Ok(r) => r,
            Err(e) => {
                docs.release(cx.dir);
                return Err(e);
            }
        };
        let ran = self.read_docs(cx, atoms, &docs, &parts, room, sized, cache_id, out, &mut work);
        docs.release(cx.dir);
        ran.map(|()| work)
    }

    /// `retract_and_read`'s launches, its documents, parts and rooms in hand: each runs block's room, `drop_parts`
    /// over each kept output, then one `k0_pass`. In an open batch the rows they push are counted by a check of the
    /// runs once they are done (AD-002), into the late work.
    #[allow(clippy::too_many_arguments)]
    fn read_docs(&self, cx: &mut Cx<'_>, atoms: BlockId, docs: &DocsIn, parts: &Parts, room: Option<[u64; RELATIONS.len()]>, sized: bool, cache: Option<BlockId>, out: &mut Out<L1Ports>, work: &mut Work) -> Result<(), String> {
        if docs.is_empty() && parts.is_empty() {
            return Ok(());
        }
        // The room the run needs, so it never outgrows its runs and runs again: each gone document's kept rows, from
        // the cache's sizes (`room_of`), and each read one's nodes, a bound on its rows. A cache read as ∅ names no
        // gone document's: their retractions are then bounded by each kept relation's rows, read at its head.
        let need = match (parts.is_empty(), room) {
            (false, Some(r)) => r,
            _ => [docs.nodes; RELATIONS.len()],
        };
        // A kept relation's rows bound its retractions: the host's record of its trace (AD-003 B1), no read.
        for (k, n) in need.into_iter().enumerate() {
            let kept = if out.kept(L1Ports::relation(k)).is_some() && !sized && !parts.is_empty() { out.kept_rows(L1Ports::relation(k)) } else { 0 };
            out.room(cx.dir, L1Ports::relation(k), n as usize + kept)?;
        }
        work.rows_read += parts.len() as u64;
        // The pairs its launches push are their own count (AD-003 B1): nothing counted on the host; an outgrown runs
        // block is the commit's to answer.
        // One launch over every kept output (each its own instance).
        let each: Vec<(BlockId, BlockId)> = outs::<L1Ports>().filter_map(|k| out.kept(k).map(|kept| (kept, out.block(k)))).collect();
        drop_parts_wide(cx.ops, cx.dir, &each, parts, -1)?;
        self.pass(cx, atoms, docs, parts, out, cache, work)?;
        Ok(())
    }
}

/// Whether L1's cache held the run's before when `cache_open` opened it (its `held` word), read where it lies.
fn cache_held(dir: &Directory, cache: BlockId) -> Result<bool, String> {
    let [held] = dir.words("cache", cache, rerail_delta_twins::cache::HELD_AT)?;
    Ok(held != 0)
}

#[cfg(test)]
#[path = "l1_tests.rs"]
mod tests;
