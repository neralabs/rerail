//! The boot's run, its first two lines (decision 0736, B6; B§8's `run`):
//!
//! ```text
//! pub fn run(l0: BlobId, globals: Facts, world: &dyn World, last: Option<&Pins>) -> Pins {
//!     let tape = world.tape(l0, Grammar::Rr);                  // the rr parser, as a world read
//!     let mut program = k0_pass(tape.since(last), last);        // L1: the file is its grain
//! ```
//!
//! `DocSet` is the document set the world's answerers give (P§11.4: path → tape id, grammar; indexed by path,
//! partitioned by document, each by its key, numbered from 1 as its paths come, AD-017): each read is the load answer
//! (`files::World::load`, a world reader: its leaf recorded, misses too), then for a changed document the parse
//! answer by content (resident, else loaded from the store's objects, else parsed and put there) and the intern
//! answer (B5) into the run's globals; the set moves to its next state, the document's old row retracted where the
//! set keeps it (`drop_parts`) and its new row added; an unchanged document is the identity (no layer).
//!
//! `run` is B§8's first two lines under demand (P§7.1). The run's productions (l0's K-form) are L1's want. L1 asks of
//! the document set what it needs, and the world answers what is asked, through the three answerers
//! (`files::Load`, `Parse`, `Intern`). Their leaves go into the run's one layer of the world's leaves, and what
//! nothing asks for any more is let go. A run is rounds of L1's step and the world's answers, ending at the first round
//! that moves nothing.
//!
//! A trace has two states, the committed one and the run's open layer on it (0736, "B2's trace: two states"). So
//! `Pins` are where the last run left each trace, and hold nothing back.
//! - A cold run (`last = None`) has every bistate from ∅ (L2), and L1's traces are emptied first.
//! - A later run is given the last run's pins (L3). Pins of any other state are refused.
//!
//! The instance's cache is read as ∅ unless it names the run's before (L5). Slabs are the residency's:
//! - it retires the least recently used slab whole, past its budget;
//! - it drops all of them `DROP_AFTER` an execution;
//! - a document whose slab went is loaded again from the store's objects where its places say (`DocSet::resident`).
//!
//! B§8's later lines (the loop over the program's levels, its loads and its δ) are the rest of the rebuild plan's
//! Figure 1, past the milestones of its §4, which build L1 and what it stands on.
//!
//! As agreed in B4, l0 is named by its path, which the file layer reads, not by a blob id the caller already holds; its
//! module is named by the caller, as the engine's load names it.
//!
//! What a run keeps lasts across processes where the directory keeps kept files: every trace's layers, the symbols
//! blocks, and the run's pins as a block that refers to every head (`Pins::keep`), with the store's atoms and objects
//! beside them. A later process opens them (`contract::Bench::open`, `Pins::open`) and its first run starts from those
//! pins: an unchanged root is L4's identity, no file read and nothing parsed.

use crate::contract::{Bench, Global, GlobalIn, Instance, Work};
use crate::dir::{BlockId, Directory};
use crate::drop::{Parts, drop_parts};
use crate::files::{Answer, Answerer, Doc, DocIds, Intern, Load, Load1, LeavesW, Parse, Reach, World};
use crate::kform::RELATIONS;
use crate::contract::asks_shape;
use crate::k0::named_blocks;
use crate::l1::{DOC_COLS, L1, L1Ports, TAPE_ARITY, TAPE_PATH, row_blobs, tape_row, tape_shape};
use crate::semi::{self, How, Side};
use crate::op::{Runner, Tiling};
use crate::sym::Atoms;
use crate::trace::{RollUp, Row, Trace, open_runs};
use rerail_blocks::block::kind;
use rerail_blocks::gens::BODY_AT;

/// The document set as the world and its answerers give it (B§7's first answerer, `load`, then `parse` and
/// `intern`): L1's tape port, P§11.4's document set.
pub struct DocSet {
    pub world: World,
    /// A row a document (`l1::tape_shape`): no roll-up while a run reads it (its before is a layer in its chain), then
    /// rolled up at the run's end (`Trace::roll_up_run`).
    pub tape: Trace,
    /// The last run's pins, kept (`Pins::keep`).
    kept: Option<BlockId>,
    /// The asks' head the set was last read against (`forget_unasked`; `None`: never), and the set's head then, its
    /// unasked documents gone: every document read since was asked there, so while the asks stay at it no document is
    /// unasked, and once they move the documents to let go are the change since those two states.
    covered: Option<(Option<BlockId>, Option<BlockId>)>,
    /// The residency's counts (slabs retired, drops) when every document of the set was last made resident
    /// (`resident`): while they stay, no slab of it went, and a document come since was placed by its read, so the
    /// set is resident still.
    resident_at: Option<(u64, u64)>,
    /// The asks' head and the keys the run named when it last checked them (`Asked::of`), and what it found: while both
    /// stay, the answer stays (the host's own record; a block id is never reused).
    asked_at: Option<(Option<BlockId>, Vec<i64>, Asked)>,
}

impl DocSet {
    /// The document set of `world`, at `head` (a kept run's; `None`: empty), placed where the directory keeps what
    /// lasts; `kept` the pins block that run left (let go when the next run keeps its own).
    pub fn new(world: World, dir: &Directory, head: Option<BlockId>, kept: Option<BlockId>) -> Result<DocSet, String> {
        let tape = Trace::new(&tape_shape())?.with_roll_up(RollUp::Never).resumed(dir.lasting(), head);
        Ok(DocSet { world, tape, kept, covered: None, resident_at: None, asked_at: None })
    }

    /// The document at `path` (decision 0052 §3: its key from its path's hash, the next one on a collision): its key
    /// and its row, when the set has one, else the key it takes. Each key probed in the set where it lies
    /// (`Trace::now`), from the path's hash, until a key holds no row or the path's own.
    fn walk(&mut self, bench: &mut Bench, atoms: Atoms, path: &str) -> Result<(i64, Option<Row>), String> {
        let p = match self.tape.head() {
            Some(_) => atoms.find(&bench.dir, path),
            None => None,
        };
        let mut k = rerail_blocks::blob::doc_key(path);
        loop {
            let row = match self.tape.head() {
                Some(_) => self.tape.now(&bench.dir, &[k])?,
                None => None,
            };
            match row {
                None => return Ok((k, None)),
                Some(r) if Some(r[TAPE_PATH]) == p => return Ok((k, Some(r))),
                Some(_) => k = rerail_blocks::blob::next_key(k),
            }
        }
    }

    /// The row of the document at `path`, when the set has one.
    fn row_at(&mut self, bench: &mut Bench, atoms: Atoms, path: &str) -> Result<Option<Row>, String> {
        Ok(self.walk(bench, atoms, path)?.1)
    }

    /// The key of the document at `path` (decision 0052 §3, from its path's hash): its row's, when the set has one.
    pub fn key(&mut self, bench: &mut Bench, atoms: Atoms, path: &str) -> Result<i64, String> {
        Ok(self.walk(bench, atoms, path)?.0)
    }

    /// The documents nothing asks for any more let go (P§7, "a file goes as X → ∅ when nothing asks for it"): one
    /// launch of `semi_change`, the set read cold against the asks of it (`asks`: none, nothing is asked), its rows
    /// whose document no ask holds (`How::UNMATCHED`), their documents into a parts block; then each such document's
    /// rows retracted where the set keeps them, and its places, by `drop_parts` over that block.
    pub fn forget_unasked(&mut self, bench: &mut Bench, asks: Option<&Trace>) -> Result<(), String> {
        // Asks where the set was last read against them: the set holds only what they ask (each read is of an ask).
        let at = asks.and_then(Trace::head);
        if self.covered.map(|c| c.0) == Some(at) {
            return Ok(());
        }
        let Some(h) = self.tape.head() else {
            self.covered = Some((at, None));
            return Ok(());
        };
        // The change since the set was last read against the asks, where both those states lie in their chains: the
        // set then held no row the asks did not ask, so the rows it holds unasked now are the change of `A ▷ B` since
        // (its rows of sign +1), found from the change's candidates (P1). Else, from ∅: every row of the set.
        let chained = |t: &Trace, at: Option<BlockId>| at.is_none_or(|b| t.holds(b));
        let since = match (self.covered, asks) {
            (Some((ca, cs)), Some(t)) if chained(&self.tape, cs) && chained(t, ca) => Some((ca, cs)),
            _ => None,
        };
        let n = self.tape.bound(&bench.dir);
        let a = Side { before: since.and_then(|s| s.1), after: Some(h), arity: TAPE_ARITY, col: 0 };
        let b = asks.map(|t| Side { before: since.and_then(|s| s.0), after: t.head(), arity: 1, col: 0 });
        let nk = match asks {
            Some(t) => t.bound(&bench.dir),
            None => 0,
        };
        let (rows, keys) = (self.tape.open_scratch(&mut bench.dir, n), open_runs(&mut bench.dir, &asks_shape().encode()?, nk));
        let release = |dir: &mut Directory| [rows, keys].into_iter().for_each(|x| dir.release(x));
        let parts = match Parts::open(&mut bench.dir, n) {
            Ok(p) => p,
            Err(e) => {
                release(&mut bench.dir);
                return Err(e);
            }
        };
        let chosen = semi::select(&bench.ops, &mut bench.dir, &a, b.as_ref().map(|b| (b, keys)), How::UNMATCHED, rows, parts).map(|l| semi::parts_of(l, parts, n));
        release(&mut bench.dir);
        let parts = match chosen {
            Ok(p) => p,
            Err(e) => {
                bench.dir.release(parts);
                return Err(e);
            }
        };
        let dropped = self.drop_from(bench, &parts);
        parts.release(&mut bench.dir);
        if dropped.is_ok() {
            self.covered = Some((at, self.tape.head()));
        }
        dropped
    }

    /// The set's tape and L1's tape port's asks folded at a run's end (`Trace::roll_up_run`), the tape from `tape_was`
    /// and the asks from `asks_was` to `asks_now`: where the set was last read against the asks, each of the two heads
    /// that was folded is so still at its new head (a fold changes no state); and the asks' answer against the names
    /// the run named, at the asks' head.
    pub fn rolled_up(&mut self, tape_was: Option<BlockId>, asks_was: Option<BlockId>, asks_now: Option<BlockId>) {
        // Each head follows its own fold (the same state at a new head): the asks the set was last read against
        // still cut off, whatever the tape did since.
        if let Some(c) = self.covered.as_mut() {
            if c.0 == asks_was {
                c.0 = asks_now;
            }
            if c.1 == tape_was {
                c.1 = self.tape.head();
            }
        }
        if let Some(a) = self.asked_at.as_mut().filter(|a| a.0 == asks_was) {
            a.0 = asks_now;
        }
    }

    /// The documents `parts` lists retracted from the set and from the world's places, where each keeps them.
    fn drop_from(&mut self, bench: &mut Bench, parts: &Parts) -> Result<(), String> {
        if parts.is_empty() {
            return Ok(());
        }
        for t in [&mut self.tape, &mut self.world.places] {
            let Some(h) = t.head() else { continue };
            let runs = t.try_open(&mut bench.dir, 4)?;
            if let Err(e) = drop_parts(&bench.ops, &mut bench.dir, h, parts, -1, runs) {
                bench.dir.release(runs);
                return Err(e);
            }
            t.push(&bench.ops, &mut bench.dir, runs, Tiling::WHOLE)?;
        }
        Ok(())
    }

    /// Reads document `path` as module `module` (B§8's first line; the engine's load names both): `read_all` of it.
    pub fn read(&mut self, bench: &mut Bench, leaves: &mut LeavesW, atoms: Atoms, path: &str, module: &str) -> Result<Doc, String> {
        Ok(self.read_all(bench, leaves, atoms, &[(path, module)])?.pop().expect("one document read"))
    }

    /// The set's documents the journal names as changed since the last run (`World::changed`), read (P1: an edit's
    /// read is of what changed, not of every document); `module` names a path's module, as the caller named it when
    /// it first read it. A path the set holds no document of is not one of its documents: a new one is the caller's
    /// to name (`read_all`). `None` where the journal cannot say: every document is then the caller's to read.
    pub fn read_changed(&mut self, bench: &mut Bench, leaves: &mut LeavesW, atoms: Atoms, module: &dyn Fn(&str) -> String) -> Result<Option<Vec<Doc>>, String> {
        let Some(named) = self.world.changed() else { return Ok(None) };
        let mut held = Vec::new();
        for p in named {
            let Some(path) = p.to_str() else { continue };
            if self.row_at(bench, atoms, path)?.is_some() {
                held.push((path.to_string(), module(path)));
            }
        }
        let docs: Vec<(&str, &str)> = held.iter().map(|(p, m)| (p.as_str(), m.as_str())).collect();
        self.read_all(bench, leaves, atoms, &docs).map(Some)
    }

    /// Reads the documents `docs` names (each its path and its module; B§8's first line) through the three answerers
    /// (P§12 item 7), their leaves into the run's layer `leaves`: the load answer of all of them at once (one
    /// `answer_load`, and one `parse` of the sources no home holds; a miss refused, naming the path); for each that
    /// changed, the parse answer (its tape) and the intern answer (its symbols, into `atoms`) and its places; and the
    /// document set's next state, one change of it: each changed document's old row retracted where the set keeps it and
    /// its new row added (one `replace_rows`). An unchanged document is the identity; the read's writes are committed
    /// once. So a read of the set costs its launches in what changed, not in how many documents it holds (P1).
    pub fn read_all(&mut self, bench: &mut Bench, leaves: &mut LeavesW, atoms: Atoms, docs: &[(&str, &str)]) -> Result<Vec<Doc>, String> {
        let mut named = Vec::with_capacity(docs.len());
        for &(path, module) in docs {
            let kept = self.row_at(bench, atoms, path)?;
            let d = match &kept {
                Some(r) => r[0],
                None => self.key(bench, atoms, path)?,
            };
            named.push(Load1 { d, path: path.to_string(), module: module.to_string(), before: kept.as_ref().map(|r| row_blobs(r).0) });
        }
        let answers = {
            let Bench { ops, dir, blobs, .. } = &mut *bench;
            (Load { at: Reach { world: &mut self.world, ops, dir, blobs }, named: &named }).answer_all(leaves)?
        };
        let mut out = Vec::with_capacity(docs.len());
        let mut rows = Vec::new();
        for (a, answer) in named.iter().zip(answers) {
            let source = match answer {
                Answer::Blob(s) => s,
                _ => return Err(format!("{}: not a readable file", a.path)),
            };
            let Bench { ops, dir, blobs, .. } = &mut *bench;
            macro_rules! reach {
                () => {
                    Reach { world: &mut self.world, ops, dir, blobs }
                };
            }
            let blob = |x: Answer, what: &str| match x {
                Answer::Blob(b) => Ok(b),
                x => Err(format!("{}: the {what} answer is {x:?}", a.path)),
            };
            let doc = match a.before {
                Some(b) if b.source == source => Doc { path: a.path.clone(), module: a.module.clone(), before: a.before, after: b },
                _ => {
                    let tape = blob((Parse { at: reach!() }).answer(&source.words(), leaves)?, "parse")?;
                    Doc { path: a.path.clone(), module: a.module.clone(), before: a.before, after: DocIds { source, tape } }
                }
            };
            if !doc.is_identity() {
                let (s, t) = (doc.after.source.words(), doc.after.tape.words());
                let key = [a.d, s[0], s[1], s[2], s[3], t[0], t[1], t[2], t[3]];
                let one = std::slice::from_ref(a);
                let syms = blob((Intern { at: reach!(), atoms, named: one }).answer(&key, leaves)?, "intern")?;
                self.world.place(&bench.ops, &mut bench.dir, a.d, Some(doc.after.source))?;
                let p = atoms.find(&bench.dir, &a.path).ok_or("the path, interned")?;
                rows.push(tape_row(a.d, p, rerail_rr_syntax::grammar()[1], &doc.after, &syms));
            }
            out.push(doc);
        }
        // The answers, given where they are made: the documents' rows of the set, by key. Their change of the set (each
        // old row gone where it differs, each new row come) is `replace_rows`', in the read's one wide launch of them.
        for r in &rows {
            self.tape.give(&bench.dir, &r[..1], Some(Row::new(&r[..])))?;
        }
        self.commit_read(bench, leaves, None)?;
        Ok(out)
    }

    /// A read's writes pushed (`Trace::push_wide`, AD-004: no commit): the blobs it housed, the answers and places it
    /// kept, the leaves it read so far (the run's next in runs of their own) and the document set's change `tape`.
    fn commit_read(&mut self, bench: &mut Bench, leaves: &mut LeavesW, tape: Option<BlockId>) -> Result<(), String> {
        let Bench { ops, dir, blobs, .. } = &mut *bench;
        let w = &mut self.world;
        let mut items: Vec<(&mut Trace, BlockId)> = Vec::new();
        let _ = leaves;
        // Each trace's rows: those the host gave (their change `replace_rows`', B6: one wide launch of every trace's)
        // or those a producer wrote; a runs block nothing began holds nothing (`push_wide`).
        let mut traces = [blobs.rows_mut(), &mut w.answers, &mut w.places, &mut w.leaves, &mut self.tape];
        let given = Trace::given_runs_wide(ops, dir, &mut traces)?;
        for (t, g) in traces.into_iter().zip(given) {
            if let Some(r) = g.or_else(|| t.take_written()) {
                items.push((t, r));
            }
        }
        let _ = tape;
        if items.is_empty() {
            return Ok(());
        }
        Trace::push_wide(ops, dir, &mut items, Tiling::WHOLE)?.map_err(|rooms| format!("a read's runs outgrew their room: {rooms:?}"))
    }

    /// Every document of the set resident (B§8's `world.tape`: a tape read where the residency holds it), its slabs
    /// used now: one whose source and tape the residency no longer holds (retired under the budget, dropped after an
    /// execution, or a process started since) is loaded from the store where its places say. Which documents those are,
    /// and which blocks the set names, is `named_blocks`' (the set joined with the blobs' rows, kept to the blocks the
    /// directory holds by the blob store's `forget_dead`); the loads are the file layer's and the touches the residency's.
    pub fn resident(&mut self, bench: &mut Bench) -> Result<(), String> {
        let Some(h) = self.tape.head() else { return Ok(()) };
        // Resident still: no slab retired or dropped since, and each document come since placed by its read (L4: an
        // identity run's are its checks; P1: an edit's, its change's). An eviction's look names every document's
        // blocks, the residency's event, not an edit's.
        let at = bench.dir.residency();
        if self.resident_at == Some(at) {
            return Ok(());
        }
        bench.blobs.forget_dead(&bench.ops, &mut bench.dir)?;
        let n = self.tape.bound(&bench.dir);
        let (blocks, missing) = match bench.blobs.head() {
            Some(b) => named_blocks(&bench.ops, &mut bench.dir, h, TAPE_ARITY, n, b, DOC_COLS)?,
            // No blob at all: every document is to load (`change_rows` from ∅, the keys of the rows it adds).
            None => {
                (Parts::bounded(Parts::open(&mut bench.dir, 0)?, 0), self.every_document(bench, h, n)?)
            }
        };
        let loaded = (|| {
            // The documents to load from disk: the host reads files, outside the engine, so it reads which (one read
            // of the launch's answer, no count before it).
            for d in answered(&bench.dir, &missing)? {
                let row = crate::files::lookup(&bench.dir, &self.tape, &[d])?.ok_or("a document the set names, its row")?;
                self.world.resident(&bench.ops, &mut bench.dir, &mut bench.blobs, d, row_blobs(&row).0)?;
            }
            // The blocks the set names, kept resident: the residency's own record (its answer).
            for b in answered(&bench.dir, &blocks)? {
                bench.dir.touch(BlockId(b as u32));
            }
            // The blobs loaded, housed, committed before a launch reads their rows.
            bench.blobs.commit(&bench.ops, &mut bench.dir)
        })();
        blocks.release(&mut bench.dir);
        missing.release(&mut bench.dir);
        if loaded.is_ok() {
            self.resident_at = Some(at);
        }
        loaded
    }

    /// Every document of the set at `h` (of `n` ids at most), a sealed parts block.
    fn every_document(&self, bench: &mut Bench, h: BlockId, n: usize) -> Result<Parts, String> {
        let rows = self.tape.open_scratch(&mut bench.dir, n);
        let parts = match Parts::open(&mut bench.dir, n) {
            Ok(p) => p,
            Err(e) => {
                bench.dir.release(rows);
                return Err(e);
            }
        };
        let a = Side { before: None, after: Some(h), arity: TAPE_ARITY, col: 0 };
        let ran = semi::select(&bench.ops, &mut bench.dir, &a, None, How { neg: false, parts_sign: 1 }, rows, parts).map(|l| semi::parts_of(l, parts, n));
        bench.dir.release(rows);
        if ran.is_err() {
            bench.dir.release(parts);
        }
        ran
    }
}

/// The partitions a sealed parts block lists, read once as the run's answer: what the host acts on outside the engine
/// (files to load, the residency's record).
fn answered(dir: &Directory, parts: &Parts) -> Result<Vec<i64>, String> {
    if parts.is_empty() {
        return Ok(Vec::new());
    }
    use rerail_delta_twins::drop::{N_AT, PARTS_AT};
    // Its count, then its partitions: the bytes it lists, read alone.
    let [n] = dir.words("a parts block's answer", parts.id(), N_AT)?;
    if n == 0 {
        return Ok(Vec::new());
    }
    let r = dir.read_range("a parts block's answer", parts.id(), PARTS_AT, 8 * n as usize)?;
    Ok(r.bytes().as_chunks::<8>().0.iter().map(|w| i64::from_le_bytes(*w)).collect())
}

/// Where a run left each trace it read or wrote (B§8's `Pins`): the document set's head, L1's outputs' heads, its
/// globals' counts, and the world's and the blobs' heads. A record: it holds no block (a trace has two states, and a
/// run reads from the committed one). Kept (`keep`) as a block that refers to every head, so a later process opens
/// each trace where the last run left it (`open`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pins {
    pub tape: Option<BlockId>,
    pub outs: Vec<Option<BlockId>>,
    pub atoms: Global,
    pub world: [Option<BlockId>; 3],
    pub blobs: Option<BlockId>,
    /// L1's want (its productions) and its requests of each input port (P§7.1).
    pub want: Option<BlockId>,
    pub asks: Vec<Option<BlockId>>,
}

/// A kept pins block's first word.
const PINS_MAGIC: i64 = i64::from_le_bytes(*b"PINS0736");

/// A kept pins block's words before its requests' and outputs' heads: the magic, the atoms' count, the outputs' and
/// requests' counts, then the tape's, the world's three, the blobs' and the want's heads.
const HEAD: usize = 10;

/// The rounds a run may take (each a step of L1, then the world answering what it asked) before it is refused: the
/// boot's demand is l0 alone, answered in the round after it is first asked.
const MAX_ROUNDS: usize = 4;

impl Pins {
    fn heads(&self) -> impl Iterator<Item = Option<BlockId>> + '_ {
        [self.tape].into_iter().chain(self.world).chain([self.blobs, self.want]).chain(self.asks.iter().copied()).chain(self.outs.iter().copied())
    }

    /// Kept: a frozen block, its words the pins and a reference to every head, where the directory keeps what lasts.
    /// Its id (a later one's is larger: the newest pins are the largest id's).
    pub fn keep(&self, ops: &Runner, dir: &mut Directory) -> Result<BlockId, String> {
        // Its words written where they lie: the magic, the atoms' count, the outputs' and requests' counts, each head.
        let words = [PINS_MAGIC, self.atoms.count as i64, self.outs.len() as i64, self.asks.len() as i64].into_iter().chain(self.heads().map(|h| h.map_or(-1, |b| i64::from(b.0))));
        // The run's answer kept (AD-003 A6): the host's own record of its heads, entering as a launch's input does.
        let id = ops.input_placed(dir, dir.lasting(), kind::FACTS, 8 * (HEAD + self.asks.len() + self.outs.len()), |bytes| {
            for (i, x) in words.enumerate() {
                rerail_blocks::gens::set_word::<i64>(bytes, BODY_AT + 8 * i, x);
            }
        })?;
        // Its references, each head's body: written by `refs` (AD-003 A4).
        let heads: Vec<(BlockId, usize)> = self.heads().flatten().map(|h| (h, BODY_AT)).collect();
        ops.refer(dir, id, &heads)?;
        dir.freeze(id)?;
        Ok(id)
    }

    /// The pins a kept run left in `dir`, and their block (the newest, the largest id, should a process have stopped
    /// between keeping one and letting the last go): `None` when none was kept. The atoms' block is the store's own,
    /// opened by its path: its count is the pins'.
    pub fn open(dir: &Directory) -> Result<Option<(BlockId, Pins)>, String> {
        let word = |b: &[u8], i: usize| -> Option<i64> {
            let at = i.checked_mul(8).and_then(|o| BODY_AT.checked_add(o))?;
            let end = at.checked_add(8)?;
            b.get(at..end)?;
            Some(rerail_blocks::gens::word::<i64>(b, at))
        };
        let validate_counts = |b: &[u8]| -> Result<(usize, usize, u64), String> {
            let atoms_count = word(b, 1).and_then(|v| u64::try_from(v).ok()).ok_or_else(|| "a kept pins block, bad atoms count".to_string())?;
            let outs = word(b, 2).and_then(|v| usize::try_from(v).ok()).ok_or_else(|| "a kept pins block, bad outs count".to_string())?;
            let asks = word(b, 3).and_then(|v| usize::try_from(v).ok()).ok_or_else(|| "a kept pins block, bad asks count".to_string())?;
            let total_words = HEAD
                .checked_add(outs)
                .and_then(|x| x.checked_add(asks))
                .ok_or_else(|| "a kept pins block, count overflow".to_string())?;
            let end_byte = total_words
                .checked_mul(8)
                .and_then(|n| BODY_AT.checked_add(n))
                .ok_or_else(|| "a kept pins block, byte overflow".to_string())?;
            if end_byte > b.len() {
                return Err("a kept pins block, short".to_string());
            }
            Ok((outs, asks, atoms_count))
        };
        let mut best = None;
        // Kept state enters the engine as a load of its exact bytes (AD-003 A6): the run's answer a kept run left.
        for id in dir.unreferred() {
            let l = dir.read("the run's pins", &[id])?;
            let b = l.block(0);
            if word(b, 0) != Some(PINS_MAGIC) {
                continue;
            }
            let _ = validate_counts(b)?;
            best = Some(id);
        }
        let Some(id) = best else { return Ok(None) };
        // Its words read where the block holds them.
        let l = dir.read("the run's pins", &[id])?;
        let b = l.block(0);
        let (outs, asks, atoms_count) = validate_counts(b)?;
        let w = |i: usize| word(b, i).expect("a kept pins block's word");
        let head = |x: i64| -> Result<Option<BlockId>, String> {
            if x < 0 {
                Ok(None)
            } else {
                u32::try_from(x).map(|id| Some(BlockId(id))).map_err(|_| format!("a kept pins block, bad block id {x}"))
            }
        };
        let mut ask_vec = Vec::with_capacity(asks);
        for i in HEAD..HEAD + asks {
            ask_vec.push(head(w(i))?);
        }
        let mut out_vec = Vec::with_capacity(outs);
        for i in HEAD + asks..HEAD + asks + outs {
            out_vec.push(head(w(i))?);
        }
        Ok(Some((id, Pins {
            tape: head(w(4))?,
            world: [head(w(5))?, head(w(6))?, head(w(7))?],
            blobs: head(w(8))?,
            want: head(w(9))?,
            asks: ask_vec,
            outs: out_vec,
            atoms: Global { block: BlockId(u32::MAX), count: atoms_count },
        })))
    }
}

/// The asks against the documents a run names (B6): the requests it names no path for, and whether any named one is
/// asked.
#[derive(Clone)]
struct Asked {
    unnamed: Vec<i64>,
    asked: bool,
}

impl Asked {
    /// One `replace_rows` of the asks' state (`asks`: none, nothing asked) by `named` (a plan block, AD-003 A5), the
    /// whole set given: its rows gone are the requests not named, and a named key asked is one not come. Read at the
    /// run's answer.
    fn of(bench: &mut Bench, docs: &mut DocSet, asks: Option<&Trace>, named: &[i64]) -> Result<Asked, String> {
        let head = asks.and_then(Trace::head);
        if let Some((h, n, a)) = &docs.asked_at
            && *h == head
            && n[..] == named[..]
        {
            return Ok(a.clone());
        }
        let found = Asked::launch(bench, asks, named)?;
        docs.asked_at = Some((head, named.to_vec(), found.clone()));
        Ok(found)
    }

    fn launch(bench: &mut Bench, asks: Option<&Trace>, named: &[i64]) -> Result<Asked, String> {
        let shape = crate::contract::asks_shape().encode()?;
        let rows: Vec<(Vec<i64>, i32)> = named.iter().map(|&k| (vec![k], 1)).collect();
        let plan = crate::plan::Plan::write(&bench.ops, &mut bench.dir, &[crate::plan::Section { tag: crate::plan::Tag::Asked, shape, rows: &rows }])?;
        let head = asks.and_then(Trace::head);
        let held = match (asks, head) {
            (Some(t), Some(_)) => t.bound(&bench.dir),
            _ => 0,
        };
        let runs = crate::trace::open_runs(&mut bench.dir, &shape, held + named.len());
        let at = plan.at(crate::plan::Tag::Asked).expect("the section just written");
        let done = crate::semi::replace_given(&bench.ops, &mut bench.dir, head, 1, 1, at, true, runs);
        plan.release(&mut bench.dir);
        if let Err(e) = done {
            bench.dir.release(runs);
            return Err(e);
        }
        let mut out = Asked { unnamed: Vec::new(), asked: true };
        if bench.dir.begun(runs) {
            let l = bench.dir.read("the run's answer: its asks against its names", &[runs])?;
            let r = rerail_blocks::layer::Runs::new(l.block(0));
            for i in 0..r.len() {
                match r.diff(i) {
                    d if d < 0 => out.unnamed.push(r.get(i, 0)),
                    _ => out.asked = false,
                }
            }
        }
        bench.dir.release(runs);
        Ok(out)
    }
}

/// B§8's run, its first two lines, under demand (P§7.1): the run's productions, l0's K-form (every relation of it, by
/// l0's key), are the want on L1; L1 asks of its tape port the documents it needs, and the world answers what is asked
/// (its load, parse and intern answers; the names it interns into `globals`), and lets go what is no longer asked. A
/// run is rounds: L1 stepped over the document set since the last round, then every key asked answered (the first
/// round's answers each kept request again, the world's cover; a later round's, those asked since), until a round
/// moves nothing. `last`: `None` is cold (every bistate from ∅, L1's traces emptied first); refused when not where the
/// last run left the traces. The run's pins, kept where the directory keeps what lasts; l0's answer; L1's work.
#[allow(clippy::too_many_arguments)]
pub fn run<R: crate::l1::Reader>(l1: &crate::l1::FileGrain<R>, inst: &mut Instance, l0: &str, module: &str, globals: Atoms, docs: &mut DocSet, bench: &mut Bench, last: Option<&Pins>) -> Result<(Pins, Doc, Work), String> {
    match last {
        Some(p) if p.tape != docs.tape.head() || p.outs != inst.heads() || p.want != inst.want.head() || p.asks != inst.ask_heads() || p.atoms.count != u64::from(globals.count(&bench.dir)) => {
            return Err(format!("pins of another state: {p:?} (a run starts where the last run left its traces)"));
        }
        Some(_) => {}
        None => inst.clear(&mut bench.dir),
    }
    docs.world.begin();
    let mut leaves = docs.world.leaves_w(&mut bench.dir);
    // The run's device launches queued as one command between the host's points (AD-001): flushed where the host
    // reads what they wrote, and at the run's end.
    bench.ops.open_batch(&bench.dir);
    let ran = (|| {
        // The blobs of slabs the residency retired or dropped since, forgotten (their documents load again).
        bench.blobs.forget_dead(&bench.ops, &mut bench.dir)?;
        // The run's productions: the want on L1's outputs. A request is answered by the spelling the run names it by.
        let d = docs.key(bench, globals, l0)?;
        let productions = crate::contract::AtKey { ports: RELATIONS.len(), key: d };
        // The run's want through its plan block (AD-003 A5), the host's own input: unchanged, nothing launched.
        let (wb, wa) = inst.set_want(&mut bench.cx(), &productions)?;
        let mut want = (wb, wa);
        let mut from = (last.and_then(|p| p.tape), last.map(|p| p.atoms.count));
        // Whether l0, the one document the run names, was answered in an earlier round.
        let (mut work, mut doc, mut answered) = (Work::default(), None, false);
        for round in 0.. {
            if round == MAX_ROUNDS {
                return Err(format!("a run past {MAX_ROUNDS} rounds: each asked what the last answered"));
            }
            docs.resident(bench)?;
            let count = u64::from(globals.count(&bench.dir));
            let ins = [(&docs.tape, from.0, docs.tape.head())];
            let atoms = [GlobalIn { block: globals.0, before: from.1, after: count }];
            work += inst.step(l1, &mut bench.cx(), &ins, &atoms, Some(want))?;
            from = (docs.tape.head(), Some(count));
            want = (wa, wa);
            // Demand reaches the world as reads: what is asked answered, what is no longer asked let go. The asks and
            // the document set are read where their states lie.
            let asks = inst.asks_of(L1Ports::TAPE.index());
            docs.forget_unasked(bench, asks)?;
            // The asks against the documents the run names (B6): one `replace_rows` of the asks' state by the named
            // keys, a plan block's (A5), the whole set given: a request the run names no path for comes back as a row
            // gone, and a named document not asked as a row come. Read at the run's answer.
            let named = Asked::of(bench, docs, asks, &[d])?;
            if let Some(k) = named.unnamed.first() {
                return Err(format!("a request for document {k}, which the run names no path for"));
            }
            if named.asked && !(round > 0 && answered) {
                doc = Some(docs.read(bench, &mut leaves, globals, l0, module)?);
                answered = true;
            }
            if docs.tape.head() == from.0 && u64::from(globals.count(&bench.dir)) == count {
                break;
            }
        }
        // Its delta read, the run's before is no longer a member the set needs: the folds due by size (P§11.4's
        // roll-up, the document set's; AD-004).
        let (tape_was, asks_was) = (docs.tape.head(), inst.ask_heads());
        docs.tape.roll_up_run(&bench.ops, &mut bench.dir, Tiling::WHOLE)?;
        inst.roll_up_want(&mut bench.cx())?;
        inst.roll_up_asks(&mut bench.cx())?;
        let t = L1Ports::TAPE.index();
        docs.rolled_up(tape_was, asks_was[t], inst.ask_heads()[t]);
        let doc = doc.ok_or("l0 was not asked")?;
        Ok::<_, String>((doc, work, from.1.unwrap_or(0)))
    })();
    // The leaves the run read, its layer of the world's leaves (D3: misses too).
    let committed = docs.world.commit_leaves(&bench.ops, &mut bench.dir, leaves);
    let flushed = bench.dir.close_batch();
    docs.world.end();
    let ran = committed.and(flushed).and(ran);
    // An execution ended: the residency drops everything `DROP_AFTER` from now, unless another run comes first.
    bench.dir.executed();
    let (doc, work, count) = ran?;
    let pins = Pins { tape: docs.tape.head(), outs: inst.heads(), atoms: Global { block: globals.0, count }, world: docs.world.heads(), blobs: bench.blobs.head(), want: inst.want.head(), asks: inst.ask_heads() };
    if bench.dir.lasting() == crate::dir::PLACE_KEPT {
        let id = pins.keep(&bench.ops, &mut bench.dir)?;
        if let Some(old) = docs.kept.replace(id) {
            bench.dir.release(old);
        }
    }
    Ok((pins, doc, work))
}

/// l0's K-form by meaning after a cold run of it (B§8's first two lines, no pins) on `bench`, from a root of its own
/// under `base` holding l0: each relation's rows at its trace's head, in `RELATIONS`' order. What a device's run is
/// checked against the CPU's by.
#[cfg(any(test, feature = "test-hooks"))]
pub fn cold_k_form(bench: &mut Bench, base: &std::path::Path) -> Result<Vec<std::collections::BTreeSet<Vec<i64>>>, String> {
    const PATH: &str = "bootstrap-l0.rerail";
    let root = base.join("root");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    // Written a minute ago: past the window in which a file's stat does not tell an edit.
    std::fs::write(root.join(PATH), crate::L0).map_err(|e| e.to_string())?;
    let f = std::fs::File::options().write(true).open(root.join(PATH)).map_err(|e| e.to_string())?;
    f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(60)).map_err(|e| e.to_string())?;
    let store = crate::files::Store::open(&base.join("store"))?;
    let atoms = Atoms::new(&mut bench.dir);
    let world = World::new(root, store, &bench.dir, [None; 3])?;
    let mut inst = Instance::new(&L1, &mut bench.dir)?;
    let mut docs = DocSet::new(world, &bench.dir, None, None)?;
    run(&L1, &mut inst, PATH, "bootstrap-l0", atoms, &mut docs, bench, None)?;
    inst.outs.iter().map(|t| crate::contract::oracle_rows(&bench.dir, t, t.head())).collect()
}

/// One run of a boot chain (`boot_chain`): the pins it started from and where it left every trace, its document, its
/// work, its launches (`Runner::launches`), the digest of L1's cache block, L1's K-form at its outputs' heads and the
/// plain function's K-form on the document set as the run left it (L1's reference, by the same atoms).
#[cfg(any(test, feature = "test-hooks"))]
pub struct Ran {
    pub before: Option<Pins>,
    pub after: Pins,
    pub doc: Doc,
    pub work: Work,
    /// The world's reads, loads, parses and interns in the run.
    pub asked: crate::files::Asked,
    pub launches: u64,
    pub cache: u64,
    pub kform: Vec<std::collections::BTreeSet<Vec<i64>>>,
    pub plain: Vec<std::collections::BTreeSet<Vec<i64>>>,
}

/// l0's boot run once per version of `versions`, on `bench`, each from the last run's pins (B§8): the file at a root of
/// its own under `base` is written again only when a version's text differs from the one before (then with another
/// modification time, older than the racy window), so an unchanged version is the same file with the same stat.
#[cfg(any(test, feature = "test-hooks"))]
pub fn boot_chain(bench: &mut Bench, base: &std::path::Path, versions: &[&str]) -> Result<Vec<Ran>, String> {
    boot_chain_touched(bench, base, versions, &[])
}

/// `boot_chain`, the file also written again before each run of `touched` (by its place in `versions`): the same bytes
/// under a new modification time.
#[cfg(any(test, feature = "test-hooks"))]
pub fn boot_chain_touched(bench: &mut Bench, base: &std::path::Path, versions: &[&str], touched: &[usize]) -> Result<Vec<Ran>, String> {
    const PATH: &str = "bootstrap-l0.rerail";
    let root = base.join("root");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let store = crate::files::Store::open(&base.join("store"))?;
    let atoms = Atoms::new(&mut bench.dir);
    let world = World::new(root.clone(), store, &bench.dir, [None; 3])?;
    let mut inst = Instance::new(&L1, &mut bench.dir)?;
    let mut docs = DocSet::new(world, &bench.dir, None, None)?;
    let (mut last, mut text): (Option<Pins>, Option<&str>) = (None, None);
    let mut out = Vec::with_capacity(versions.len());
    for (k, &v) in versions.iter().enumerate() {
        if text != Some(v) || touched.contains(&k) {
            std::fs::write(root.join(PATH), v).map_err(|e| e.to_string())?;
            let f = std::fs::File::options().write(true).open(root.join(PATH)).map_err(|e| e.to_string())?;
            f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(600 - 10 * k as u64)).map_err(|e| e.to_string())?;
            text = Some(v);
        }
        let (launched, a0) = (bench.ops.launches(), docs.world.asked);
        let (pins, doc, work) = run(&L1, &mut inst, PATH, "bootstrap-l0", atoms, &mut docs, bench, last.as_ref())?;
        let launches = bench.ops.launches() - launched;
        let a = docs.world.asked;
        let asked = crate::files::Asked { reads: a.reads - a0.reads, loads: a.loads - a0.loads, parses: a.parses - a0.parses, interns: a.interns - a0.interns };
        let cache = rerail_blocks::maps::hash_bytes(bench.dir.read("L1's cache", &[inst.cache.0])?.block(0));
        let kform = inst.outs.iter().map(|t| crate::contract::oracle_rows(&bench.dir, t, t.head())).collect::<Result<_, _>>()?;
        let globals = [Global { block: atoms.0, count: u64::from(atoms.count(&bench.dir)) }];
        let plain = crate::contract::apply(&L1, &mut bench.cx(), &[(&docs.tape, docs.tape.head())], &globals)?;
        out.push(Ran { before: last.replace(pins.clone()), after: pins, doc, work, asked, launches, cache, kform, plain });
    }
    Ok(out)
}

/// l0's versions for the boot chain: as shipped, the same again, comments only (above the first rule, between two
/// rules, inside a body, after the last), and the comments' version with one rule added after the last.
#[cfg(any(test, feature = "test-hooks"))]
pub fn chain_versions() -> [String; 4] {
    let first = "kind(d, c, \"clause\"), ";
    let second = "k_arg(d, c, -1, -1, i, a) :-";
    assert!(crate::L0.contains(first) && crate::L0.contains(second));
    let comments = format!("// more comments: above the rules,\n{}// and after the last.\n", crate::L0.replacen(first, "kind(d, c, \"clause\"), // inside a body\n    ", 1).replacen(second, &format!("// between two rules\n{second}"), 1));
    let added = format!("{comments}b6_added(c, h) :- k_rule(_, c, h), !k_wild(_, c).\n");
    [crate::L0.to_string(), crate::L0.to_string(), comments, added]
}

/// What a run of the boot chain must show (0736: Shape and Invariants, §3), whatever runs its launches: cold, ∅ → l0's
/// rules (L2); unchanged, every trace where it was, the cache unchanged, no read and no launch (L4); comments only,
/// a new source and tape and the same program by value (what leaves a module is judged by value, L9); a rule added,
/// by value exactly that rule's rows added and none gone; and every run's K-form the plain function's on the document
/// set as the run left it (L1, L3).
#[cfg(any(test, feature = "test-hooks"))]
pub fn check_boot_chain(runs: &[Ran], atoms: impl Fn(&str) -> Option<i64>) {
    use crate::kform::by_value;
    let [cold, same, comments, added] = runs else { panic!("four runs") };
    for (k, r) in runs.iter().enumerate() {
        assert_eq!(r.kform, r.plain, "run {k}: L1's K-form is the plain function's on the document set");
    }
    // Cold.
    assert!(cold.before.is_none() && !cold.doc.is_identity());
    assert_eq!(cold.kform[0].len(), crate::L0_RULES, "l0's rules");
    // Unchanged: the identity everywhere.
    assert!(same.doc.is_identity());
    assert_eq!(same.before.as_ref(), Some(&same.after), "an unchanged run leaves every trace where it was");
    assert!(same.work.is_checks_only(), "{:?}", same.work);
    assert_eq!(same.launches, 1, "an identity run's launches are its checks: l0's stat (answer_load, D2)");
    assert_eq!((same.cache, &same.kform), (cold.cache, &cold.kform), "the cache and the K-form unchanged");
    // Comments only.
    let (b, a) = (comments.doc.before.expect("a document before"), comments.doc.after);
    assert!(b.source != a.source && b.tape != a.tape, "a new source and a new tape");
    assert_eq!(by_value(&comments.kform), by_value(&same.kform), "comments only: the same program by value");
    // A rule added: by value, its rows alone.
    let (was, now) = (by_value(&comments.kform), by_value(&added.kform));
    let gone: usize = was.iter().zip(&now).map(|(w, n)| w.difference(n).count()).sum();
    assert_eq!(gone, 0, "a rule added takes no row away");
    let new: Vec<Vec<Vec<i64>>> = was.iter().zip(&now).map(|(w, n)| n.difference(w).cloned().collect()).collect();
    let head = atoms("b6_added").expect("the new rule's head interned");
    assert_eq!(new[0].len(), 1, "one rule added: {:?}", new[0]);
    let (m, rule) = (new[0][0][0], new[0][0][1]);
    assert_eq!(new[0][0][2], head, "the new rule writes b6_added");
    let terms: std::collections::BTreeSet<i64> = new[2].iter().map(|r| r[5]).collect();
    assert!(new[1].iter().chain(&new[2]).all(|r| r[0] == m && r[1] == rule), "every added step and argument is the new rule's");
    assert!(new[3..7].iter().flatten().all(|r| r[0] == m && terms.contains(&r[1])), "every added term is one of its arguments");
    assert_eq!((new[1].len(), new[2].len(), new[3].len(), new[6].len()), (2, 7, 5, 2), "two steps, seven arguments (two in the head), five variables, two wildcards");
    assert!(new[7].is_empty(), "the module's stratum unchanged");
}

/// l0 with a rule added, then that rule's neighbour changed, then a rule removed: the edits the harness's chains
/// thread through L1.
#[cfg(any(test, feature = "test-hooks"))]
pub fn chain_edits() -> [String; 3] {
    let l0 = crate::L0;
    let added = format!("{l0}\nb6_added(c, h) :- k_rule(_, c, h), !k_wild(_, c).\n");
    let changed = added.replace("k_wild(d, t) :- kind(d, t, \"wildcard\").", "k_wild(d, t) :- kind(d, t, \"wildcard\"), node(d, t, _, _, _).");
    let line = changed.lines().find(|l| l.starts_with("k_num(")).expect("a k_num rule").to_string();
    let removed = changed.replace(&format!("{line}\n"), "");
    assert!(added != l0 && changed != added && removed != changed);
    [added, changed, removed]
}

/// l0's chain of edits on disk, read into a document set of its own under `base`: each version (an unchanged one read
/// again, the identity) through the file layer. The set (its tape the chain's input), the atoms, and at each state
/// (the first ∅) the tape's head and the atoms' count.
#[cfg(any(test, feature = "test-hooks"))]
#[allow(clippy::type_complexity)]
pub fn l0_edit_chain(bench: &mut Bench, base: &std::path::Path, wants: bool) -> Result<(DocSet, Atoms, Vec<Vec<Option<BlockId>>>, Vec<Vec<Global>>), String> {
    let root = base.join("root");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let store = crate::files::Store::open(&base.join("store"))?;
    let atoms = Atoms::new(&mut bench.dir);
    let world = World::new(root.clone(), store, &bench.dir, [None; 3])?;
    let mut docs = DocSet::new(world, &bench.dir, None, None)?;
    let [added, changed, removed] = chain_edits();
    let l0 = crate::L0.to_string();
    // Each edit's stat differs from the one before (its size, its modification time); `None` reads the file again.
    let chain: Vec<Option<&String>> = if wants {
        vec![Some(&l0), None, Some(&added), None, Some(&changed), None, Some(&removed), Some(&l0)]
    } else {
        vec![Some(&l0), None, Some(&added), Some(&changed), None, Some(&removed), Some(&l0)]
    };
    let count = |dir: &Directory| Global { block: atoms.0, count: u64::from(atoms.count(dir)) };
    let (mut heads, mut globals) = (vec![vec![None]], vec![vec![count(&bench.dir)]]);
    for (k, e) in chain.into_iter().enumerate() {
        if let Some(text) = e {
            std::fs::write(root.join(L0_PATH), text).map_err(|e| e.to_string())?;
            let f = std::fs::File::options().write(true).open(root.join(L0_PATH)).map_err(|e| e.to_string())?;
            f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(600 - 10 * k as u64)).map_err(|e| e.to_string())?;
        }
        let mut leaves = docs.world.leaves_w(&mut bench.dir);
        docs.read(bench, &mut leaves, atoms, L0_PATH, "bootstrap-l0")?;
        docs.world.commit_leaves(&bench.ops, &mut bench.dir, leaves)?;
        heads.push(vec![docs.tape.head()]);
        globals.push(vec![count(&bench.dir)]);
    }
    if heads[1] != heads[2] {
        return Err("an unchanged file is the identity: the set's head moved".into());
    }
    Ok((docs, atoms, heads, globals))
}

/// l0's path in the edit chains' roots.
#[cfg(any(test, feature = "test-hooks"))]
const L0_PATH: &str = "bootstrap-l0.rerail";

/// The harness's laws (L1 to L5, and D1 under `wants`) for L1 over a chain of edits of l0 on disk, on `bench`: the file
/// layer reads each version into the document set (an unchanged one twice, the identity), and `contract::harness_on`
/// threads the set's states through L1, its cache dropped at a step each seed of `seeds` picks. Under `wants`, the want
/// cycles through all of l0's relations, two of them and none.
#[cfg(any(test, feature = "test-hooks"))]
pub fn harness_over_edits(bench: &mut Bench, base: &std::path::Path, wants: bool, seeds: std::ops::RangeInclusive<u64>) -> Result<(), String> {
    use std::collections::BTreeSet;
    let (mut docs, atoms, heads, globals) = l0_edit_chain(bench, base, wants)?;
    let wanted = if wants {
        let d = docs.key(bench, atoms, L0_PATH)?;
        let all: BTreeSet<(usize, i64)> = (0..RELATIONS.len()).map(|k| (k, d)).collect();
        let cycle = [all.clone(), BTreeSet::from([(1, d), (3, d)]), BTreeSet::new(), BTreeSet::new(), all];
        Some((0..heads.len()).map(|k| cycle[k % cycle.len()].clone()).collect::<Vec<_>>())
    } else {
        None
    };
    for seed in seeds {
        let drop_at = 1 + (rerail_blocks::layer::mix(seed) % (heads.len() as u64 - 1)) as usize;
        crate::contract::harness_on(&L1, bench, std::slice::from_mut(&mut docs.tape), &heads, &globals, drop_at, wanted.as_deref()).map_err(|b| format!("seed {seed}: {b:?}"))?;
    }
    Ok(())
}
