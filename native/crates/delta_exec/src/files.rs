//! A document through the engine's file layer (decision 0736, B4; *0736: Operations* §5, §9; P§12 item 1; B§4's
//! tape port, B§7).
//!
//! A document is named by its path relative to the root, and answered as the engine answers a path today:
//!
//! - the observer's digest step (`Observer::digest_step`) reuses the answer it holds while the file's stat holds,
//!   under the racy rule; no byte is read then;
//! - a file it must read is read once, by the observer's placed read (`DigestRead::read_placed`), into a room of a
//!   slab (`place_in`), and its digest recorded (`Observer::digest_read`); the slabs are the residency's, as the
//!   engine places a read (`rerail_slabs::placed`): blocks many documents share, each source and tape a room written
//!   once (`Directory::slab_room`), host memory or a block the device reads where the run is bound to one;
//! - the rr parser writes the tape into a room of the same slab (`rerail_rr_syntax::tape_in`, `InBlock`), where it
//!   lies; the rooms are then sealed: the document's source and tape, which an operation reads as a slot (`intern`,
//!   `k0_pass`) or through a reference to it;
//! - the source and the tape are each a blob (P§11.4: "source text, tapes: blobs, by content"), housed from their
//!   placed bytes (`Blobs::house`, P§12 item 1: `house(bytes: Placed) -> BlobId`, "takes bytes where they lie"), as
//!   the store houses objects: a row a blob, by its name, naming where its bytes lie, in a trace probed by name
//!   (`Blobs::get`); the bytes read where they lie, never
//!   versioned: changed bytes are a new blob. Each is its own blob, so a new source whose tape is the same bytes as
//!   an earlier document's (the tape holds the shape, not the text) has its tape where that one's lies: a document's
//!   source and tape may lie in two blocks, and every reader takes the two places (`reads`).
//!
//! The tape port's bistate (`Doc`) is ∅ → tape on the first answer, the identity while the digest is unchanged, and
//! the old tape → the new one when it changed: the file is the grain. A file that does not parse, is not UTF-8, or
//! cannot be read is refused, naming its path. Nothing here reads a file itself.

use crate::dir::{BlockId, Directory};
use crate::answer::{Ask, READ_ANYWAY, answer_load, code, parse_sources};
use crate::op::Runner;
use crate::plan::{Plan, Section, Tag};
use crate::trace::{Row, Trace};
use rerail_blocks::layer::{ColType, Shape};
use rerail_blocks::block::kind;
use rerail_observe::content_store::observe;
use rerail_store::content_store::ContentStore;
use rerail_store::content_store::DocumentPlaces;
use rerail_store_base::content_store::HashKey;
use rerail_blocks::region::{Frozen, Mutable};
use rerail_rr_syntax::tape_format::home;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use rerail_blocks::blob::{BlobId, Placed};

/// A home of blobs (P§12 item 1's `Blobs`, the trait in the blocks crate), housed as the store houses objects: a row a blob, named by its bytes' sha256,
/// that says where they lie (as an object's row names its segment, offset and length: `object_segments`), and the
/// bytes read in place there, in a frozen block. The rows are a trace, `(name's four words, block, at, len)`, a layer
/// a housing; a blob is found by a probe of its name at the trace's head.
pub struct BlobRows {
    rows: Trace,
    /// The host's record of where blobs lie (AD-003 B6): each place `house` added a row for, and each row a lookup
    /// found. A blob's row never changes while its block lives (a blob is never versioned), so an entry holds while
    /// no block has died: a slab retired or dropped (`known_at`, the residency's counts it was made at) lets the
    /// record go, since a dead block's id may name a new block, which `dir.alive` cannot tell from the old one.
    known: std::collections::HashMap<[i64; 4], Placed>, // copy: not block data (the host's record of its answers)
    known_at: Option<(u64, u64)>,
    /// The residency's counts (slabs retired, dropped) when the dead blobs were last forgotten (`forget_dead`): a
    /// blob's block goes only when the residency retires or drops its slab, so while they stay none died.
    checked: Option<(u64, u64)>,
}

/// The blobs' rows: `(name's four words, block, at, len)`, in that order.
pub fn blobs_shape() -> Shape {
    let c = vec![ColType::I64, ColType::I64, ColType::I64, ColType::I64, ColType::I32, ColType::I64, ColType::I64];
    Shape::run(c, (0..7).collect(), None)
}

impl Default for BlobRows {
    fn default() -> BlobRows {
        BlobRows::new()
    }
}

impl BlobRows {
    /// No blob.
    pub fn new() -> BlobRows {
        BlobRows { rows: Trace::new(&blobs_shape()).expect("a storable shape"), known: Default::default(), known_at: None, checked: None }
    }

    /// The blobs' rows placed at `place` (`dir::PLACE_KEPT`: they last across processes), at `head`.
    pub fn resumed(self, place: u32, head: Option<BlockId>) -> BlobRows {
        BlobRows { rows: self.rows.resumed(place, head), known: Default::default(), known_at: None, checked: None }
    }

    /// Their rows' trace.
    pub fn rows_trace(&self) -> &Trace {
        &self.rows
    }

    /// Their rows' head, as a run's pins and an operation's launch read it: every row housed committed
    /// (`commit`).
    pub fn head(&self) -> Option<BlockId> {
        debug_assert!(!self.rows.is_written(), "blobs housed and not committed: their rows' head is not the blobs'");
        self.rows.head()
    }

    /// Their rows' trace, to commit what was housed with a run's other traces (`Trace::commit_wide`).
    pub fn rows_mut(&mut self) -> &mut Trace {
        &mut self.rows
    }

    /// The blobs housed since the last commit, committed (one launch; none when nothing was housed).
    pub fn commit(&mut self, ops: &Runner, dir: &mut Directory) -> Result<(), String> {
        Trace::commit_open(ops, dir, &mut [&mut self.rows], crate::op::Tiling::WHOLE)
    }

    /// Forgets the blobs whose block nothing holds: a slab the residency retired or dropped, or a new process's (a slab
    /// is the run's memory). Their bytes are in the store's objects, loaded again when asked.
    pub fn forget_dead(&mut self, ops: &Runner, dir: &mut Directory) -> Result<(), String> {
        // None died since the last look: no slab retired or dropped (P1: a run's cost is its change's; an eviction's
        // look reads every blob, the residency's event, not an edit's).
        let now = dir.residency();
        if self.checked == Some(now) {
            return Ok(());
        }
        // The rows housed this run and not yet committed, committed first: a dead one among them goes too.
        self.commit(ops, dir)?;
        // Its rows whose block nothing holds: the anti step of the rows against the directory's live blocks (AD-003
        // B4), which enter through the plan block, into runs as large as the rows can be.
        if let Some(head) = self.rows.head() {
            let live: Vec<(Vec<i64>, i32)> = dir.alive_ids().map(|b| (vec![i64::from(b.0)], 1)).collect(); // copy: not block data (the directory's own record)
            let shape = Shape::run(vec![ColType::I64], vec![0], None).encode()?;
            let plan = Plan::write(ops, dir, &[Section { tag: Tag::Live, shape, rows: &live }])?;
            let at = plan.at(Tag::Live).expect("its section");
            let room = self.rows.bound(dir);
            let runs = self.rows.room_for(ops, dir, room.max(1))?;
            let ran = crate::semi::anti_given(ops, dir, Some(head), self.rows.shape().arity(), 4, at, runs);
            plan.release(dir);
            ran?;
            // Committed now: a blob housed next probes the rows without the dead ones.
            self.commit(ops, dir)?;
        }
        self.checked = Some(now);
        Ok(())
    }

    /// The blocks the blobs' rows name beyond `kept` (kept state entering a process, AD-003 A6): the anti step of the
    /// rows against `kept` (B4's `anti_rows`, the keys in id order through the plan block), its rows' blocks read
    /// once (host point: enters the engine).
    pub fn named_beyond(&self, ops: &Runner, dir: &mut Directory, kept: &[BlockId]) -> Result<Vec<BlockId>, String> {
        let Some(head) = self.rows.head() else { return Ok(Vec::new()) };
        let keys: Vec<(Vec<i64>, i32)> = dir.alive_ids().filter(|b| kept.contains(b)).map(|b| (vec![i64::from(b.0)], 1)).collect(); // copy: not block data (the directory's own record)
        let shape = Shape::run(vec![ColType::I64], vec![0], None).encode()?;
        let plan = Plan::write(ops, dir, &[Section { tag: Tag::Live, shape, rows: &keys }])?;
        let at = plan.at(Tag::Live).expect("its section");
        let runs = self.rows.open(dir, self.rows.bound(dir).max(1));
        let ran = crate::semi::anti_given(ops, dir, Some(head), self.rows.shape().arity(), 4, at, runs).and_then(|()| {
            let l = dir.read("the blobs' rows' blocks", &[runs])?; // host point: enters the engine (the kept state's one read)
            let r = rerail_blocks::layer::Runs::new(l.block(0)); // host point: enters the engine
            Ok((0..r.len()).map(|i| BlockId(r.get(i, 4) as u32)).collect()) // copy: not block data (the blocks to keep)
        });
        plan.release(dir);
        dir.release(runs);
        ran
    }

    /// Where blob `id`'s bytes lie, while they are resident: its row, its block still held (a slab the residency
    /// retired, or dropped, holds no blob).
    pub fn get(&mut self, ops: &Runner, dir: &mut Directory, id: &BlobId) -> Result<Option<Placed>, String> {
        Ok(self.row(ops, dir, id)?.filter(|p| dir.alive(p.block)))
    }

    /// Blob `id`'s row, its block held or not: the host's record, else a lookup in the rows as the run has them
    /// (`Trace::lookup`, its open runs committed first), recorded.
    fn row(&mut self, ops: &Runner, dir: &mut Directory, id: &BlobId) -> Result<Option<Placed>, String> {
        let w = id.words();
        self.known_now(dir);
        if let Some(p) = self.known.get(&w) {
            return Ok(Some(*p));
        }
        self.commit(ops, dir)?;
        let p = self.rows.lookup(ops, dir, &[&w])?[0].map(|r| Placed { block: BlockId(r[4] as u32), at: r[5] as usize, len: r[6] as usize });
        if let Some(p) = p {
            self.known.insert(w, p);
        }
        Ok(p)
    }

    /// The record as it holds now: gone when a block died since it was made.
    fn known_now(&mut self, dir: &Directory) {
        let now = dir.residency();
        if self.known_at != Some(now) {
            self.known.clear();
            self.known_at = Some(now);
        }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// Where blob `id`'s bytes lie, read on the host (a test's reading).
    pub fn place_now(&self, dir: &Directory, id: &BlobId) -> Result<Option<Placed>, String> {
        Ok(self.rows.now(dir, &id.words())?.map(|r| Placed { block: BlockId(r[4] as u32), at: r[5] as usize, len: r[6] as usize }).filter(|p| dir.alive(p.block)))
    }

    /// Houses the bytes at each of `places` where they lie, named by their SHA-256 (AD-003 B4): one launch of `house`
    /// over them all (a launch more for each `MAX_BLOCKS` blocks they lie in), which names them where they lie and adds
    /// a row for each new name to the rows' open runs, committed with the run's other traces. A second of the same
    /// bytes is the first; its place is not kept. Their names, in order (the run's answer).
    pub fn house_all(&mut self, ops: &Runner, dir: &mut Directory, places: &[Placed]) -> Result<Vec<BlobId>, String> {
        Ok(self.house_added(ops, dir, places)?.into_iter().map(|(n, _)| n).collect())
    }

    /// `house_all`, each name with whether its place added its row (then where the rows now say its bytes lie,
    /// recorded).
    pub fn house_added(&mut self, ops: &Runner, dir: &mut Directory, places: &[Placed]) -> Result<Vec<(BlobId, bool)>, String> {
        for p in places {
            if !dir.is_fixed(p.block, p.at + p.len) {
                return Err(format!("a blob's bytes in {}, not fixed: a block not frozen, or a slab's room not sealed (a blob is never versioned)", p.block));
            }
        }
        // A row whose block went names bytes no longer there: gone before a blob of the same bytes comes.
        self.forget_dead(ops, dir)?;
        let mut names = Vec::with_capacity(places.len()); // copy: not block data (the run's answer of the names)
        let mut rest = places;
        while !rest.is_empty() {
            // As many places as lie in `MAX_BLOCKS` blocks.
            let mut blocks: Vec<BlockId> = Vec::new(); // copy: not block data (the blocks seen)
            let mut k = 0;
            while k < rest.len() && (blocks.contains(&rest[k].block) || blocks.len() < rerail_delta_twins::house::MAX_BLOCKS) {
                if !blocks.contains(&rest[k].block) {
                    blocks.push(rest[k].block);
                }
                k += 1;
            }
            let runs = self.rows.room_for(ops, dir, k)?;
            let housed = crate::house::launch(ops, dir, &rest[..k], self.rows.head(), runs)?;
            self.known_now(dir);
            for (i, (n, added)) in housed.into_iter().enumerate() {
                if added {
                    self.known.insert(n.words(), rest[i]);
                }
                names.push((n, added));
            }
            rest = &rest[k..];
        }
        Ok(names)
    }

    /// `house_all` of one place.
    pub fn house(&mut self, ops: &Runner, dir: &mut Directory, p: Placed) -> Result<BlobId, String> {
        Ok(self.house_all(ops, dir, &[p])?[0])
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// How many it holds, the ones housed since the last commit among them (a test's reading).
    pub fn len(&self, dir: &Directory) -> Result<usize, String> {
        let n = self.rows.reading(dir, self.rows.head(), |s| rerail_blocks::bistate::Read::live_ids(s).count())?;
        Ok((n as i64 + self.rows.written_diff(dir)?) as usize)
    }
}

/// A document's two blobs: its source and its tape (P§11.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocIds {
    pub source: BlobId,
    pub tape: BlobId,
}

/// A document's reads, its source and its tape where they lie: `src_block` and `tape_block` the bytes of the blocks
/// they lie in (a launch's). The two are blobs of their own, by content, so they may lie in two blocks: a new
/// source whose tape is the same bytes as an earlier document's has its tape where that one's lies.
pub fn reads<'b>(src_block: &'b [u8], source: Placed, tape_block: &'b [u8], tape: Placed) -> crate::tape::Reads<'b> {
    let src = std::str::from_utf8(&src_block[source.at..source.at + source.len]).expect("a source the file layer checked is UTF-8");
    crate::tape::Reads::in_place(&tape_block[tape.at..tape.at + tape.len], src).expect("a tape the parser wrote")
}

/// A document's tape port: its path relative to the root, the module its answer names, and its bistate, from the
/// tape the last answer gave (`None`: a cold run) to this one's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doc {
    pub path: String,
    pub module: String,
    pub before: Option<DocIds>,
    pub after: DocIds,
}

impl Doc {
    /// Whether the tape is unchanged (L4's check).
    pub fn is_identity(&self) -> bool {
        self.before == Some(self.after)
    }
}

/// The store a run keeps across processes (*Operations* §5, kept as is): one folder holding the observer's store
/// (`objects.db.files`, its answers by path and stat, under the journal), the content store's objects (`objects.db` and its
/// segments: sources and tapes by content, a tape by its grammar), the store's atoms (`atoms.blk`, decision 0401) and
/// the kept traces' blocks (`kept/`, a file a block, named by its id).
pub struct Store {
    pub folder: PathBuf,
    pub objects: ContentStore,
}

/// The content store's provider registered once in a test's process, which has no boot to register it (a second
/// registration panics: `rerail_registry::Slot::register`). The process's one registration, as boot's is.
#[cfg(any(test, feature = "test-hooks"))]
fn register_store_for_tests() {
    static REGISTER: std::sync::Once = std::sync::Once::new();
    REGISTER.call_once(|| {
        if rerail_store_base::content_store::observer_store::base::STORE.try_get().is_none() {
            rerail_store::content_store::observer_store::register();
        }
    });
}

impl Store {
    /// The store in `folder`, made when there is none, the user's alone.
    pub fn open(folder: &Path) -> Result<Store, String> {
        // The observer keeps its answers in the content store's facts (`STORE`), which boot registers as the program
        // loads; a test's process, without boot, registers it on its first open.
        #[cfg(any(test, feature = "test-hooks"))]
        register_store_for_tests();
        // The user's alone (decision 0574): each folder made `0700`, and checked.
        rerail_blocks::mapped::make_folder(&folder.join("kept")).map_err(|e| format!("{}: {e}", folder.display()))?;
        let objects = ContentStore::open(&folder.join("objects.db")).map_err(|e| format!("{}: {e}", folder.display()))?;
        Ok(Store { folder: folder.to_path_buf(), objects })
    }

    /// The observer's store: the P0 store beside the content store (`observe::store_beside`, `<objects.db>.files`),
    /// its answers kept in the content store's facts across processes.
    pub fn observer(&self) -> PathBuf {
        observe::store_beside(&self.folder.join("objects.db"))
    }

    /// The kept traces' folder.
    pub fn kept(&self) -> PathBuf {
        self.folder.join("kept")
    }

    /// The store's atoms' file.
    pub fn atoms(&self) -> PathBuf {
        self.folder.join("atoms.blk")
    }
}

/// The pure answerers' tags in the answers trace (P§12 item 7: `AnswerKind::Pure`, kept by key, D4).
pub const PARSE: i64 = 1;
pub const INTERN: i64 = 2;

/// P§12 item 7's kinds of answerer: what can change an answer between runs (P§7.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnswerKind {
    /// The world, through a leaf the answer read: each leaf recorded, misses too (D3).
    World,
    /// Nothing: the key is the whole input; kept by key for every run and workspace (D4).
    Pure,
    /// The sub-run's own inputs.
    SubRun,
}

/// An answer (P§12 item 7): a blob, or a miss (a world reader's key with nothing there).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Blob(BlobId),
    Miss,
}

/// An answerer (P§12 item 7): maps a request's key to its answer, a row or a blob. Its kind says what can change the
/// answer between runs.
pub trait Answerer {
    const KIND: AnswerKind;
    /// One key. A world reader writes every leaf it read, misses too (D3), into `leaves`, the run's layer of the
    /// world's leaves; a pure answerer reads no leaf.
    fn answer(&mut self, key: &[i64], leaves: &mut LeavesW) -> Result<Answer, String>;
}

/// What an answerer reaches: the world, the runner, the directory and the blobs.
pub struct Reach<'a> {
    pub world: &'a mut World,
    pub ops: &'a Runner,
    pub dir: &'a mut Directory,
    pub blobs: &'a mut BlobRows,
}

/// The load answerer (B§7's `load`: path → bytes), a world reader: key `[d]`, a document `named` names (its path, its
/// module, the blobs it was last answered with); its answer, its source's blob, read through Δanswer's operations
/// (`World::answer`), or a miss. Its leaf is written, misses too.
pub struct Load<'a> {
    pub at: Reach<'a>,
    pub named: &'a [Load1],
}

impl Load<'_> {
    /// The answer to every document `named` names, at once (one `answer_load` over all of them, and one `parse` of the
    /// sources no home holds): each its source's blob, or a miss; a document the world could not read refused.
    pub fn answer_all(&mut self, leaves: &mut LeavesW) -> Result<Vec<Answer>, String> {
        let Reach { world, ops, dir, blobs } = &mut self.at;
        world.answer(ops, dir, blobs, self.named, leaves)?.into_iter().map(|a| Ok(a?.map_or(Answer::Miss, |doc| Answer::Blob(doc.after.source)))).collect()
    }
}

impl Answerer for Load<'_> {
    const KIND: AnswerKind = AnswerKind::World;
    fn answer(&mut self, key: &[i64], leaves: &mut LeavesW) -> Result<Answer, String> {
        let a = self.named.iter().find(|a| a.d == key[0]).ok_or_else(|| format!("a load of document {}, which no request names", key[0]))?;
        let Reach { world, ops, dir, blobs } = &mut self.at;
        match world.answer(ops, dir, blobs, std::slice::from_ref(a), leaves)?.pop().expect("one answer")? {
            Some(doc) => Ok(Answer::Blob(doc.after.source)),
            None => Ok(Answer::Miss),
        }
    }
}

/// The parse answerer ((content, grammar) → tape), pure: key a source's four words; its answer, the tape's blob, from
/// a home that holds it (the residency, else the store's objects), else the source parsed where it lies (the `parse`
/// operation) and put in the store's objects; a miss when no home holds the source either.
pub struct Parse<'a> {
    pub at: Reach<'a>,
}

impl Answerer for Parse<'_> {
    const KIND: AnswerKind = AnswerKind::Pure;
    fn answer(&mut self, key: &[i64], _: &mut LeavesW) -> Result<Answer, String> {
        let Reach { world, ops, dir, blobs } = &mut self.at;
        let g = BlobId::of_words(&key[..4]);
        if let Some(ids) = world.by_content(ops, dir, blobs, g)? {
            return Ok(Answer::Blob(ids.tape));
        }
        let Some(src) = blobs.get(ops, dir, &g)? else { return Ok(Answer::Miss) };
        let tape = parse_sources(ops, dir, src.block, &[(src.at, src.len)])?.pop().expect("one");
        dir.seal(src.block)?;
        world.asked.parses += 1;
        Ok(Answer::Blob(world.parsed(ops, dir, blobs, src.block, g, src, tape)?.tape))
    }
}

/// The intern answerer ((tape, path, module) → symbols), pure over the store's atoms, which never give an id out again:
/// key `[d, source's four words, tape's four words]`, a document `named` names; its answer, the symbols' blob.
pub struct Intern<'a> {
    pub at: Reach<'a>,
    pub atoms: crate::sym::Atoms,
    pub named: &'a [Load1],
}

impl Answerer for Intern<'_> {
    const KIND: AnswerKind = AnswerKind::Pure;
    fn answer(&mut self, key: &[i64], _: &mut LeavesW) -> Result<Answer, String> {
        let a = self.named.iter().find(|a| a.d == key[0]).ok_or_else(|| format!("an intern of document {}, which no request names", key[0]))?;
        let Reach { world, ops, dir, blobs } = &mut self.at;
        let doc = Doc { path: a.path.clone(), module: a.module.clone(), before: a.before, after: DocIds { source: BlobId::of_words(&key[1..5]), tape: BlobId::of_words(&key[5..9]) } };
        Ok(Answer::Blob(world.intern_answer(ops, dir, blobs, self.atoms, &doc)?))
    }
}

/// A run's layer of the world's leaves (P§12's `leaves: &mut LayerW`): each leaf a world reader read, `(d, digest,
/// found)`, against the row the committed trace holds for its key, pushed as its change into a δ runs block, and
/// committed as the run's layer (`World::commit_leaves`). A key's leaf is written once a run (its answer is).
pub struct LeavesW {
    _run: (),
}

/// The leaves' rows (P§11.4: "leaves read: path, digest, hit or miss", the world's before): `(d, digest's four words,
/// found)`, a document's key and what its path held when last read (found 0: no readable file there, a miss).
pub fn leaves_shape() -> Shape {
    let c = vec![ColType::I32, ColType::I64, ColType::I64, ColType::I64, ColType::I64, ColType::I32];
    Shape::run(c, (0..6).collect(), Some(0))
}

/// The pure answers' rows (P§11.4: "blobs, plus a trace from key to blob id"): `(answerer, six key words, blob's four
/// words)`, partitioned by answerer and ordered by key, so a key's probe is a prefix of the canonical order.
pub fn answers_shape() -> Shape {
    let c = std::iter::once(ColType::I32).chain(std::iter::repeat_n(ColType::I64, 10)).collect();
    Shape::run(c, (0..11).collect(), Some(0))
}

/// The documents' places (decision 0494; *Operations* §5, kept as is): `(d, source's segment, offset and length, the
/// tape's hash (its algorithm and four lanes), its segment, offset and length, its length)`, so a later process reads a
/// document's source and tape where the store's segments hold them, with no SQL, each checked by its hash.
pub fn places_shape() -> Shape {
    let c = std::iter::once(ColType::I32).chain(std::iter::repeat_n(ColType::I64, 12)).collect();
    Shape::run(c, (0..13).collect(), Some(0))
}

/// The first row of `t` whose leading columns are `key`, as the run has it (its head, then what the run wrote: `Trace::now`),
/// read where it lies.
#[cfg(any(test, feature = "test-hooks"))]
pub fn probe(dir: &Directory, t: &Trace, key: &[i64]) -> Result<Option<Row>, String> {
    t.now(dir, key)
}

/// The row of `key` in `t` as the run has it: `Trace::lookup`'s (AD-003 B6).
pub fn lookup(ops: &Runner, dir: &mut Directory, t: &mut Trace, key: &[i64]) -> Result<Option<Row>, String> {
    Ok(t.lookup(ops, dir, &[key])?[0])
}

/// `t`'s row keyed by `key` (its leading columns) replaced by `row` (`None`: taken out), written into its open runs
/// (`Trace::write`), committed with the run's other traces; nothing written when it holds that row already.
pub fn put_row(_: &Runner, _: &mut Directory, t: &mut Trace, key: &[i64], row: Option<Row>) -> Result<(), String> {
    // The host's own row, given (B5): its change against the state is `replace_rows`', at the commit (B6).
    t.give(key, row);
    Ok(())
}

/// A document's key (decision 0052 §3, `rerail_blocks::blob::doc_key`): from its path's hash, the next free one on a
/// collision, `taken` saying which are.
pub fn key_of(path: &str, taken: impl Fn(i64) -> bool) -> i64 {
    let mut k = rerail_blocks::blob::doc_key(path);
    while taken(k) {
        k = rerail_blocks::blob::next_key(k);
    }
    k
}

/// `key_of`, `taken` a lookup that may fail.
pub fn key_of_checked(path: &str, mut taken: impl FnMut(i64) -> Result<bool, String>) -> Result<i64, String> {
    let mut k = rerail_blocks::blob::doc_key(path);
    while taken(k)? {
        k = rerail_blocks::blob::next_key(k);
    }
    Ok(k)
}

/// What answering a document asked of the world and its answerers (the observer's counts are the files'): the files
/// read and placed, the documents loaded from the store's objects (a hit: no read, no parse), and the parses.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Asked {
    pub reads: u64,
    pub loads: u64,
    pub parses: u64,
    pub interns: u64,
}

/// The world a run reads (P§7, *Operations* §5): the root's files through the engine's file layer as it is, the
/// observer's digest step under the journal and the racy rule, the placed read into a slab room, and the content
/// store's objects; with what it keeps across runs as kept traces: the leaves it read (the world's before), the pure
/// answers by key, and the documents' places.
pub struct World {
    root: PathBuf,
    pub store: Store,
    grammar: [i64; 3],
    pub leaves: Trace,
    pub answers: Trace,
    pub places: Trace,
    pub asked: Asked,
    /// The names answers read (AD-003 B9): the paths' and modules' symbols, the atoms' count.
    pub names: crate::sym::Answered,
    /// The journal's cursors for the root as the last run began (`Observer::mark`), and as this one did: what the
    /// journal names after the last run's is what changed since that run read the files (`changed`).
    cursors: [Option<Vec<String>>; 2],
}

impl World {
    /// The world of the files under `root`, kept in `store`, its traces at `heads` (`[leaves, answers, places]`, a
    /// kept run's; `None`: empty), each placed where the directory keeps what lasts.
    pub fn new(root: PathBuf, store: Store, dir: &Directory, heads: [Option<BlockId>; 3]) -> Result<World, String> {
        let place = dir.lasting();
        let t = |shape: Shape, head| Ok::<_, String>(Trace::new(&shape)?.resumed(place, head));
        Ok(World {
            root,
            store,
            grammar: rerail_rr_syntax::grammar(),
            leaves: t(leaves_shape(), heads[0])?,
            answers: t(answers_shape(), heads[1])?,
            places: t(places_shape(), heads[2])?,
            asked: Asked::default(),
            names: crate::sym::Answered::default(),
            cursors: [None, None],
        })
    }

    /// The traces' heads (`[leaves, answers, places]`), as a run's pins record them: everything written committed
    /// (`commit`).
    pub fn heads(&self) -> [Option<BlockId>; 3] {
        debug_assert!(!self.answers.is_written() && !self.places.is_written(), "the world's answers or places written and not committed");
        [self.leaves.head(), self.answers.head(), self.places.head()]
    }

    /// The grammar's one word in a key: its version (the tag and the format are the rr grammar's).
    fn grammar_word(&self) -> i64 {
        self.grammar[1]
    }

    /// Starts a run (decision 0105): the observer asks the journal once what changed under the root since the run
    /// before, and trusts the rest with no `stat`.
    pub fn begin(&mut self) {
        let root = self.root.clone();
        self.cursors[1] = observe::with(Some(&self.store.observer()), |o| {
            o.begin();
            o.mark(&[root])
        });
    }

    /// The files under the root the journal names as changed since the last run began, each relative to the root, in
    /// a run (`begin`): P1's read of an edit is of these alone. `None` where it cannot say (a first run, a cursor the
    /// journal no longer replays from): every file is then read, its `stat` checked.
    pub fn changed(&self) -> Option<Vec<PathBuf>> {
        let cursors = self.cursors[0].clone()?;
        let root = self.root.clone();
        let named = observe::with(Some(&self.store.observer()), |o| o.changed_since("", std::slice::from_ref(&root), &cursors))?;
        let real = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
        // Each once, in the journal's order (the host orders nothing).
        let mut seen = std::collections::HashSet::new();
        Some(named.iter().filter_map(|p| p.strip_prefix(&root).or_else(|_| p.strip_prefix(&real)).ok().map(Path::to_path_buf)).filter(|p| seen.insert(p.clone())).collect())
    }

    /// Ends a run: the observer's answers written, the journal's cursor kept, and this run's taken as the one the
    /// next run's changes are named since.
    pub fn end(&mut self) {
        observe::with(Some(&self.store.observer()), |o| o.flush());
        self.cursors[0] = self.cursors[1].take();
    }

    /// The observer's counts (its stats, reuses, files read and hashed).
    pub fn counts(&self) -> observe::Counts {
        observe::with(Some(&self.store.observer()), |o| o.counts)
    }

    /// Leaf `d`'s row as read now: `digest` (`None`: a miss), written when it changed (D3: every leaf, misses too).
    fn leaf(&mut self, ops: &Runner, dir: &mut Directory, leaves: &mut LeavesW, d: i64, digest: Option<[u8; 32]>) -> Result<(), String> {
        let w = digest.map_or([0; 4], |g| BlobId(g).words());
        let row = Row::new(&[d, w[0], w[1], w[2], w[3], i64::from(digest.is_some())]);
        // The host's own leaf, given (B5): its change against the leaves is `replace_rows`', at the commit (B6).
        let _ = (ops, dir, leaves);
        self.leaves.give(&[d], Some(row));
        Ok(())
    }

    /// A run's layer of its leaves, open (`LeavesW`).
    pub fn leaves_w(&self, dir: &mut Directory) -> LeavesW {
        let _ = dir;
        LeavesW { _run: () }
    }

    /// The run's leaves committed as a layer of the leaves trace (none when it read nothing new).
    pub fn commit_leaves(&mut self, ops: &Runner, dir: &mut Directory, leaves: LeavesW) -> Result<(), String> {
        let _ = leaves;
        Trace::commit_open(ops, dir, &mut [&mut self.leaves], crate::op::Tiling::WHOLE)
    }

    /// Document `d` at `path` through Δanswer, `before` the blobs it was last answered with (`answer`, for one), its
    /// leaf written in `leaves`: a miss refused, naming the path.
    #[allow(clippy::too_many_arguments)]
    pub fn load(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, leaves: &mut LeavesW, d: i64, path: &str, module: &str, before: Option<DocIds>) -> Result<Doc, String> {
        let ask = Load1 { d, path: path.to_string(), module: module.to_string(), before };
        self.answer(ops, dir, blobs, std::slice::from_ref(&ask), leaves)?.pop().expect("one answer")?.ok_or_else(|| format!("{path}: not a readable file"))
    }

    /// The load answers for `asks` (Δanswer, *Operations* §10: `answer_load`, then `parse` for the contents no home
    /// holds; `intern` follows, `intern_answer`): each ask's leaf recorded, misses too (D3), and its document, the
    /// identity while its digest is unchanged. A file the observer answers by its stat is not read; one whose content
    /// a home holds (the residency, else the store's objects) is not parsed (a hit skips the parse, §6.2); only a new
    /// content is parsed, its source and tape then put in the store's objects. An ask's refusal names its path.
    pub fn answer(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, asks: &[Load1], leaves: &mut LeavesW) -> Result<Vec<Result<Option<Doc>, String>>, String> {
        let doc = |a: &Load1, after| Some(Doc { path: a.path.clone(), module: a.module.clone(), before: a.before, after });
        let mut out: Vec<Option<Result<Option<Doc>, String>>> = vec![None; asks.len()];
        // (ask, its flags), and the room the next pass's slab needs.
        let mut pending: Vec<(usize, i64)> = (0..asks.len()).map(|k| (k, 0)).collect(); // copy: derived (the asks left)
        let mut need = room(0);
        let observer = self.store.observer();
        while !pending.is_empty() {
            let (slab, _) = dir.slab_room(kind::TAPE, need)?;
            let plan: Vec<Ask> = pending.iter().map(|&(k, flags)| Ask { d: asks[k].d, path: asks[k].path.clone(), before: asks[k].before.map(|b| b.source.0), flags }).collect(); // copy: derived (the load δ)
            let (facts, reads) = answer_load(ops, dir, slab, &self.root, &observer, &plan)?;
            dir.seal(slab)?;
            self.asked.reads += reads;
            let mut next = Vec::new();
            let mut parse: Vec<(usize, BlobId, usize, usize)> = Vec::new();
            need = room(0);
            for (&(k, _), f) in pending.iter().zip(&facts) {
                let a = &asks[k];
                let g = (f[2] != 0).then(|| BlobId::of_words(&f[3..7]));
                match f[1] {
                    code::NO_ROOM => {
                        need = need.max(f[9] as usize);
                        next.push((k, 0));
                        continue;
                    }
                    // Known by its digest, no home holds it: read it, its leaf written when it is.
                    code::KNOWN if self.by_content(ops, dir, blobs, g.expect("a known digest"))?.is_none() => {
                        next.push((k, READ_ANYWAY));
                        continue;
                    }
                    code::UNREAD => self.leaf(ops, dir, leaves, a.d, None)?,
                    _ => self.leaf(ops, dir, leaves, a.d, g.map(|g| g.0))?,
                }
                out[k] = match (f[1], g) {
                    (code::MISS, _) => Some(Ok(None)),
                    (code::UNREAD, _) => Some(Err(format!("{}: could not be read", a.path))),
                    (code::SAME, _) => Some(Ok(doc(a, a.before.expect("its digest was its last answer's")))),
                    (code::READ, Some(g)) if a.before.is_some_and(|b| b.source == g) => Some(Ok(doc(a, a.before.expect("kept")))),
                    (code::KNOWN | code::READ, Some(g)) => match self.by_content(ops, dir, blobs, g)? {
                        Some(ids) => Some(Ok(doc(a, ids))),
                        None => {
                            parse.push((k, g, f[7] as usize, f[8] as usize));
                            None
                        }
                    },
                    _ => Some(Err(format!("{}: answer_load gave {f:?}", a.path))),
                };
            }
            if !parse.is_empty() {
                let sources: Vec<(usize, usize)> = parse.iter().map(|p| (p.2, p.3)).collect(); // copy: derived (the sources to parse)
                let tapes = parse_sources(ops, dir, slab, &sources)?;
                dir.seal(slab)?;
                for (&(k, g, at, len), t) in parse.iter().zip(tapes) {
                    self.asked.parses += 1;
                    out[k] = Some(self.parsed(ops, dir, blobs, slab, g, Placed { block: slab, at, len }, t).map(|ids| doc(&asks[k], ids)).map_err(|e| format!("{}: {e}", asks[k].path)));
                }
            }
            pending = next;
        }
        Ok(out.into_iter().map(|o| o.expect("every ask answered")).collect())
    }

    /// A source `src` (content `g`) and the tape `parse` gave it in slab `slab`: refused when its parse was, or when a
    /// statement does not parse (the parser writes it as an ERROR leaf); else both housed as blobs, put in the store's
    /// objects, and its parse answer kept.
    #[allow(clippy::too_many_arguments)]
    fn parsed(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, slab: BlockId, g: BlobId, src: Placed, tape: crate::answer::Parsed) -> Result<DocIds, String> {
        let t = parsed_tape(dir, slab, src, tape)?;
        let [source, tape] = blobs.house_all(ops, dir, &[src, t])?[..] else { unreachable!("two names") };
        if source != g {
            return Err(format!("its bytes are {source:?}, the observer's digest {g:?}"));
        }
        let ids = DocIds { source, tape };
        self.put_object(ops, dir, blobs, ids)?;
        Ok(ids)
    }

    /// The parse answer for content `source` (`Parse`, pure: (content, grammar) → tape), when a home holds it: the
    /// residency (its blobs resident), else the store's objects (its source and tape loaded into a slab room, a load,
    /// not a parse). `None`: a content no home holds, to read and parse.
    pub fn by_content(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, source: BlobId) -> Result<Option<DocIds>, String> {
        let key = parse_key(source, self.grammar_word());
        if let Some(row) = lookup(ops, dir, &mut self.answers, &key)? {
            let tape = BlobId::of_words(&row[7..11]);
            if blobs.get(ops, dir, &source)?.is_some() && blobs.get(ops, dir, &tape)?.is_some() {
                return Ok(Some(DocIds { source, tape }));
            }
        }
        let Some(places) = self.store.objects.document_places(source.0, self.grammar).map_err(|e| e.to_string())? else { return Ok(None) };
        let ids = self.load_places(ops, dir, blobs, &places)?;
        put_row(ops, dir, &mut self.answers, &key, Some(answer_row(&key, ids.tape)))?;
        Ok(Some(ids))
    }

    /// The source and tape `places` names, read where the store's segments hold them (no SQL) and loaded into a room
    /// of a slab, the residency's home (a load to their exact bytes: 0353), then housed. Refused when the store no
    /// longer holds them there.
    fn load_places(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, places: &DocumentPlaces) -> Result<DocIds, String> {
        let src = self.store.objects.placed_source(places).ok_or("a document's source, gone from the store's segments")?;
        let tape = self.store.objects.placed_tape(places).ok_or("a document's tape, gone from the store's segments")?;
        let tape = tape.bytes().map_err(|e| e.to_string())?;
        let (src, tape): (&[u8], &[u8]) = (&src, &tape);
        let (block, b) = dir.slab_room(kind::TAPE, src.len() + tape.len() + 64)?;
        let put = |bytes: &[u8]| {
            let mut m = Mutable::<u8>::alloc_aligned(&b, bytes.len().max(1) + 16, 64, "a document loaded from the store").ok_or("a slab's room")?;
            m.write()[..bytes.len()].copy_from_slice(bytes); // copy: load (the store's object to its exact bytes in the residency's slab)
            let at = m.region().at();
            drop(m.freeze());
            Ok::<_, String>(Placed { block, at, len: bytes.len() })
        };
        let (s, t) = (put(src)?, put(tape)?);
        drop(b);
        dir.seal(block)?;
        let [source, tape] = blobs.house_all(ops, dir, &[s, t])?[..] else { unreachable!("two names") };
        self.asked.loads += 1;
        Ok(DocIds { source, tape })
    }

    /// A parsed document's source and tape put in the store's objects (the bytes read where they lie, written once to
    /// a segment of their own), and its parse answer kept.
    fn put_object(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, ids: DocIds) -> Result<(), String> {
        let (s, t) = (blobs.get(ops, dir, &ids.source)?.ok_or("a source just housed")?, blobs.get(ops, dir, &ids.tape)?.ok_or("a tape just housed")?);
        {
            // host point: leaves the engine (the store's disk)
            let l = dir.read("a document put in the store", &[s.block, t.block])?;
            let (src, tape) = (&l.block(0)[s.at..s.at + s.len], &l.block(1)[t.at..t.at + t.len]);
            let [g, v, f] = self.grammar;
            self.store.objects.put_source_and_tape(src, HashKey::from_sha256_digest(ids.source.0), g, v, f, tape).map_err(|e| e.to_string())?;
        }
        let key = parse_key(ids.source, self.grammar_word());
        put_row(ops, dir, &mut self.answers, &key, Some(answer_row(&key, ids.tape)))
    }

    /// Document `d`'s places, as the store's objects hold its source `source` and its tape: kept, so a later process
    /// reads them where they lie.
    pub fn place(&mut self, ops: &Runner, dir: &mut Directory, d: i64, source: Option<BlobId>) -> Result<(), String> {
        let row = match source {
            None => None,
            Some(s) => {
                let p = self.store.objects.document_places(s.0, self.grammar).map_err(|e| e.to_string())?.ok_or("a document's source and tape, not in the store")?;
                Some(std::iter::once(d).chain(p.source).chain(p.tape_hash).chain(p.tape).chain([p.tape_length]).collect::<Row>())
            }
        };
        put_row(ops, dir, &mut self.places, &[d], row)
    }

    /// Document `d`'s blobs resident: loaded from the store where its places say, when the residency no longer
    /// holds them (a slab retired, or a process started since). The sha256 its source has is the place's check.
    pub fn resident(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, d: i64, ids: DocIds) -> Result<(), String> {
        if blobs.get(ops, dir, &ids.source)?.is_some() && blobs.get(ops, dir, &ids.tape)?.is_some() {
            return Ok(());
        }
        let row = lookup(ops, dir, &mut self.places, &[d])?.ok_or("a document's places, not kept")?;
        let places = DocumentPlaces {
            sha256: ids.source.0,
            source: row[1..4].try_into().expect("three"),
            tape_hash: row[4..9].try_into().expect("five"),
            tape: row[9..12].try_into().expect("three"),
            tape_length: row[12],
        };
        let got = self.load_places(ops, dir, blobs, &places)?;
        if got != ids {
            return Err(format!("document {d}'s places hold {got:?}, not {ids:?}"));
        }
        Ok(())
    }

    /// The intern answer (`Intern`, pure) for `doc`'s tape at its path and module: its symbols blob, kept by key
    /// while the atoms keep their ids; `intern` runs only for a key not answered.
    #[allow(clippy::too_many_arguments)]
    pub fn intern_answer(&mut self, ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, atoms: crate::sym::Atoms, doc: &Doc) -> Result<BlobId, String> {
        let key = self.names.all(ops, dir, atoms, &[&doc.path, &doc.module])?.map(|s| intern_key(doc.after.tape, s[0], s[1]));
        if let Some(k) = &key
            && let Some(row) = lookup(ops, dir, &mut self.answers, k)?
        {
            let s = BlobId::of_words(&row[7..11]);
            if blobs.get(ops, dir, &s)?.is_some() {
                return Ok(s);
            }
        }
        let missing = || format!("{}: a blob nothing holds", doc.path);
        let src = blobs.get(ops, dir, &doc.after.source)?.ok_or_else(missing)?;
        let tape = blobs.get(ops, dir, &doc.after.tape)?.ok_or_else(missing)?;
        let i = crate::intern::interned(ops, dir, blobs, atoms, src, tape, &doc.path, &doc.module, crate::op::Tiling::WHOLE)?;
        let s = i.blob;
        self.asked.interns += 1;
        // intern's answer: its path and module, and the atoms' count after it.
        self.names.note(atoms, &doc.path, &doc.module, i);
        let k = intern_key(doc.after.tape, i.path, i.module);
        put_row(ops, dir, &mut self.answers, &k, Some(answer_row(&k, s)))?;
        Ok(s)
    }
}

/// A parse answer's key: the answerer, the source's four words, the grammar's word, and a word unused.
fn parse_key(source: BlobId, grammar: i64) -> Row {
    std::iter::once(PARSE).chain(source.words()).chain([grammar, 0]).collect()
}

/// An intern answer's key: the answerer, the tape's four words, the path's and the module's symbols.
fn intern_key(tape: BlobId, path: i64, module: i64) -> Row {
    std::iter::once(INTERN).chain(tape.words()).chain([path, module]).collect()
}

/// An answer's row: its key, then the blob.
fn answer_row(key: &[i64], blob: BlobId) -> Row {
    key.iter().copied().chain(blob.words()).collect()
}

/// One ask of the load δ: document `d` at `path`, as `module`, last answered with `before`.
#[derive(Clone, Debug)]
pub struct Load1 {
    pub d: i64,
    pub path: String,
    pub module: String,
    pub before: Option<DocIds>,
}

#[cfg(any(test, feature = "test-hooks"))]
/// A document of a source in hand (a test's, the bootstrap's own), in a slab's room as a read places one, parsed by
/// the `parse` operation into a room of the same slab, and the two housed as blobs.
pub fn doc_of(ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, src: &str) -> Result<DocIds, String> {
    let (block, b) = dir.slab_room(kind::TAPE, room(src.len()))?;
    let home = place_in(&b, src.len(), &mut |out| {
        out.copy_from_slice(src.as_bytes()); // copy: load (a source in hand, written into its room)
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    let (at, _) = room_at(&home).ok_or("a source placed in its slab")?;
    drop((home, b));
    let s = Placed { block, at, len: src.len() };
    let tape = parse_sources(ops, dir, block, &[(at, src.len())])?.pop().expect("one");
    dir.seal(block)?;
    let t = parsed_tape(dir, block, s, tape)?;
    let [source, tape] = blobs.house_all(ops, dir, &[s, t])?[..] else { unreachable!("two names") };
    blobs.commit(ops, dir)?;
    Ok(DocIds { source, tape })
}

/// The tape `parse` gave the source at `src` in slab `slab`, where it lies: refused when the parse was, or when a
/// statement does not parse (the parser writes it as an ERROR leaf, and a file the engine refuses to run still has a
/// tape).
fn parsed_tape(dir: &Directory, slab: BlockId, src: Placed, tape: crate::answer::Parsed) -> Result<Placed, String> {
    let p = tape.map_err(|c| if c == crate::answer::NOT_UTF8 { "not UTF-8".to_string() } else { "the parser refused it".to_string() })?;
    let t = Placed { block: slab, at: p.at, len: p.len };
    // Its first ERROR node, the parser's word (B8): the tape is read only to name the refused statement.
    if let Some(i) = p.error {
        let l = dir.read("a refused statement's text", &[slab])?; // host point: a message (a refusal's text)
        let r = reads(l.block(0), src, l.block(0), t); // host point: a message (a refusal's text)
        return Err(format!("a statement that does not parse: {:?}", r.text(i)));
    }
    Ok(t)
}

/// Where a placed source's room lies in its slab, and the source's length.
pub(crate) fn room_at(h: &home::Home) -> Option<(usize, usize)> {
    match h {
        home::Home::Placed(r) => r.as_any().downcast_ref::<SourceRoom>().map(|r| (r.region.region().at(), r.len)),
        home::Home::Own(_) => None,
    }
}

/// A source's room in its tape block: a region of it, frozen once the read has written it.
struct SourceRoom {
    region: Frozen<u8>,
    len: usize,
}

impl std::fmt::Debug for SourceRoom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SourceRoom {{ at: {}, len: {} }}", self.region.region().at(), self.len)
    }
}

impl home::Room for SourceRoom {
    fn bytes(&self) -> &[u8] {
        &self.region[..self.len]
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `len` bytes written by `fill` into a room of block `b` (the placer a read is given): with a word's room past them,
/// as the slabs' placer leaves.
pub(crate) fn place_in(b: &Arc<rerail_blocks::block::Block>, len: usize, fill: &mut dyn FnMut(&mut [u8]) -> std::io::Result<()>) -> std::io::Result<home::Home> {
    let mut m = Mutable::<u8>::alloc_aligned(b, len + 16, 64, "a document's source").ok_or_else(|| std::io::Error::other("a tape block's room"))?;
    fill(&mut m.write()[..len])?;
    Ok(home::Home::Placed(Arc::new(SourceRoom { region: m.freeze(), len })))
}

/// The room a document of a source of `len` bytes needs in its slab: the source and a word past it, and the parser's
/// tape at its bound (80 times the source). It is address space; what is resident is what the two write.
pub(crate) fn room(len: usize) -> usize {
    81 * len + (64 << 10)
}

impl rerail_blocks::blob::Blobs for BlobRows {
    type Dir = Directory;
    type Reg = Runner;

    fn get(&mut self, ops: &Runner, dir: &mut Directory, id: &BlobId) -> Result<Option<Placed>, String> {
        BlobRows::get(self, ops, dir, id)
    }

    fn house(&mut self, ops: &Runner, dir: &mut Directory, bytes: Placed) -> Result<(BlobId, bool), String> {
        let (id, added) = BlobRows::house_added(self, ops, dir, &[bytes])?[0];
        // New when its row names these bytes' place (bytes housed before at this place keep their row).
        Ok((id, added || self.known.get(&id.words()) == Some(&bytes)))
    }
}

#[cfg(test)]
#[path = "files_tests.rs"]
pub(crate) mod tests;
