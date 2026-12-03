//! `k0_pass` on the host (decision 0736, B6; *0736: Operations* §10: read tapes, facts · write facts · rw control ·
//! emit): its signature, its twin registered as its reference (`rerail_delta_twins::k0`, today's walk, a statement
//! an item), and the call that runs it, one launch over every document of a run, into L1's δ runs blocks, a K-form
//! relation each. The documents are a docs block's entries (`docs_of`'s, the selection joined with the blobs' rows),
//! and the blocks they name are the docs block's names (AD-003 B7): the launch reaches them and reads them where they
//! lie.

use crate::dir::{BlockId, Directory};
use crate::drop::Parts;
use crate::files::Placed;
use crate::kform::{RELATIONS, Refused};
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::Table;
use rerail_blocks::layer::Runs;
use rerail_blocks::region::pin_block;
use rerail_delta_twins::Params;
use rerail_delta_twins::k0::{self as twin, DocsOfP, K0P, NamedP};

/// Control's reservation: the statements' places a launch can grow it to (address space, resident as written).
const CONTROL_RESERVE: usize = 64 << 20;

const fn ph(name: &'static str, across: Across, output: Output) -> Phase {
    Phase { name, found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across, output, bounds: &[] }
}

/// Emit (shape 11): count, scan, place; output in order, no atomics. Then keep: L1's cache written in place, grown
/// within its reservation.
static K0_PHASES: [Phase; 4] = [
    Phase { name: "count", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByIndex, bounds: &[Bound::Capacity(Over::Grow)] },
    ph("scan", Across::Ordered, Output::ByScan),
    ph("place", Across::Nothing, Output::ByScan),
    Phase { name: "keep", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::InPlace, bounds: &[Bound::Capacity(Over::Grow)] },
];

/// The UKL version's shape (`ukl/k0.uglykl`): its statements listed first, a threadgroup a document (counted, then
/// listed from the document's start), then count a lane a statement, the scan one threadgroup (its statements in
/// rounds), place a lane a statement, keep one threadgroup (a lane a document).
pub(crate) static K0_UKL: [Phase; 6] = [
    Phase { name: "docs", inside: Inside::GroupMemory, ..K0_PHASES[0] },
    Phase { name: "stmts", inside: Inside::GroupMemory, ..K0_PHASES[0] },
    Phase { unit: Unit::Lane, ..K0_PHASES[0] },
    Phase { inside: Inside::GroupMemory, ..K0_PHASES[1] },
    Phase { unit: Unit::Lane, ..K0_PHASES[2] },
    Phase { inside: Inside::GroupMemory, ..K0_PHASES[3] },
];

/// `k0_pass`: read the documents (a docs block, their tape and symbols blocks by reference) and the atoms · rw
/// control · read the documents gone (a parts block) · write each K-form relation's δ runs · rw L1's cache (Bootstrap,
/// Figure 2) · read the language's table.
pub static K0_PASS: Signature = Signature::of(
    &crate::op::interfaces::K0_PASS,
    ParamsLayout::of::<K0P>(),
    &K0_PHASES,
    Independence::Along("statements: a statement's rows are its own"),
    k0_facts,
);

static DOCS_OF_PHASE: [Phase; 1] = [ph("docs_of", Across::Nothing, Output::ByScan)];

/// `docs_of`: read the selection's rows (a runs block) and the blobs' rows (their head; the layers below by reference)
/// · write the docs block, a row a document: its module and where its blobs lie (AD-003 B7: the blocks it names, the
/// blobs' rows', reached by the launch through the directory's names).
pub static DOCS_OF: Signature = Signature::of(
    &crate::op::interfaces::DOCS_OF,
    ParamsLayout::of::<DocsOfP>(),
    &DOCS_OF_PHASE,
    Independence::Along("documents: a row's document is its own"),
    docs_of_facts,
);

/// `docs_of`'s written slot by meaning: the docs block's documents (module, blocks, places) and the first missing.
pub fn docs_of_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    let mut rows: Vec<Vec<i64>> = (0..twin::docs_n(bytes)).map(|i| vec![twin::docs_module(bytes, i)]).collect();
    rows.push(vec![twin::docs_missing(bytes).unwrap_or(i64::MIN)]);
    rows
}

static ROOM_OF_PHASE: [Phase; 1] = [ph("room_of", Across::Nothing, Output::InPlace)];

/// `room_of`: read L1's cache · read the documents gone (a parts block) · read the documents read (a docs block) ·
/// write the room each K-form relation's runs need (control).
pub static ROOM_OF: Signature = Signature::of(
    &crate::op::interfaces::ROOM_OF,
    ParamsLayout::of::<rerail_delta_twins::NoParams>(),
    &ROOM_OF_PHASE,
    Independence::Not("a sum over every document"),
    room_of_facts,
);

pub fn room_of_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    vec![twin::room(bytes).iter().map(|&n| n as i64).collect()]
}

/// The room each K-form relation's runs need for a run that retracts `gone` and reads `docs`, from L1's cache
/// `cache` (holding the run's before): one launch of `room_of`.
pub fn room_of(ops: &Runner, dir: &mut Directory, cache: BlockId, gone: &Parts, docs: &DocsIn) -> Result<[u64; RELATIONS.len()], String> {
    let room = room_launch(ops, dir, cache, gone, docs.first)?;
    room_read(dir, room)
}

/// `room_of`'s launch alone, over the docs block `docs` (written, or queued to be: AD-002): the block its rooms go to,
/// read by `room_read`.
pub fn room_launch(ops: &Runner, dir: &mut Directory, cache: BlockId, gone: &Parts, docs: BlockId) -> Result<BlockId, String> {
    let room = dir.make(kind::CONTROL, 8 * RELATIONS.len());
    match ops.run(dir, &ROOM_OF, &[cache, gone.id(), docs, room], &[], Tiling::WHOLE) {
        Ok(()) => Ok(room),
        Err(e) => {
            dir.release(room);
            Err(e)
        }
    }
}

/// The rooms `room_launch`'s block holds, read (its relations' words, a range read: counters the host sizes the run's
/// runs blocks by); the block let go.
pub fn room_read(dir: &mut Directory, room: BlockId) -> Result<[u64; RELATIONS.len()], String> {
    let ran = dir.words("room_of", room, rerail_blocks::gens::BODY_AT);
    dir.release(room);
    ran
}

static NAMED_PHASE: [Phase; 1] = [ph("named_blocks", Across::Nothing, Output::ByScan)];

/// `named_blocks`: read the document set and the blobs' rows (their heads; the layers below by reference) · write the
/// blocks the set's documents' blobs lie in · write the documents whose source or tape no blobs' row names.
pub static NAMED_BLOCKS: Signature = Signature::of(
    &crate::op::interfaces::NAMED_BLOCKS,
    ParamsLayout::of::<NamedP>(),
    &NAMED_PHASE,
    Independence::Along("documents: a document's blobs are its own"),
    named_facts,
);

pub fn named_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    rerail_delta_twins::drop::parts(bytes).map(|p| vec![p]).collect()
}

/// The blocks the document set at `set` (`arity` columns, its documents' blobs at `cols`) names, by the blobs' rows
/// at `blobs`, and its documents whose source or tape no blobs' row names (to load), each a sealed parts block: one
/// launch of `named_blocks` over the set's `n` ids at most.
#[allow(clippy::too_many_arguments)]
pub fn named_blocks(ops: &Runner, dir: &mut Directory, set: BlockId, arity: usize, n: usize, blobs: BlockId, cols: RowCols) -> Result<(Parts, Parts), String> {
    let blocks = Parts::open(dir, 3 * n)?;
    let missing = match Parts::open(dir, n) {
        Ok(m) => m,
        Err(e) => {
            dir.release(blocks);
            return Err(e);
        }
    };
    let mut p = [0u8; NamedP::SIZE];
    NamedP { set: u64::from(set.0), blobs: u64::from(blobs.0), arity: arity as u32, module: cols.module as u32, source: cols.source as u32, tape: cols.tape as u32, syms: cols.syms as u32, pad: 0 }.write(&mut p);
    // Each as its launch sealed it, at most its room (AD-003 B1: nothing counted on the host).
    let ran = ops.run(dir, &NAMED_BLOCKS, &[set, blobs, blocks, missing], &p, Tiling::WHOLE).map(|()| (Parts::bounded(blocks, 3 * n), Parts::bounded(missing, n)));
    if ran.is_err() {
        dir.release(blocks);
        dir.release(missing);
    }
    ran
}

/// The written slots' facts by meaning: control's refusal and rows placed; a relation's runs, its `(row, diff)`s; L1's
/// cache, its entries.
pub fn k0_facts(table: &Table<'_>, slot: usize, bytes: &[u8], sealed: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::CACHE {
        return crate::cache::cache_facts(table, slot, bytes, sealed);
    }
    if slot == twin::CONTROL {
        let r = twin::refused(bytes).map_or(vec![-1, -1, -1], |(d, n, why)| vec![d, n as i64, twin::WHY.iter().position(|w| *w == why).map_or(-1, |w| w as i64)]);
        return vec![r, vec![twin::placed(bytes) as i64]];
    }
    let r = Runs::new(bytes);
    let arity = RELATIONS[slot - twin::RUNS].1;
    (0..r.len()).map(|i| (0..arity).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect()
}

/// The module's operations declared, each from its UKL interface, and their twins registered as references: the
/// runner's registry (`Runner::new`), the one place they are registered.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let k0_pass = reg.declare(&K0_PASS)?;
    reg.register_reference(Version::twin(k0_pass, "k0_pass twin", twin::K0_PASS, &K0_PHASES))?;
    let docs_of = reg.declare(&DOCS_OF)?;
    reg.register_reference(Version::twin(docs_of, "docs_of twin", twin::DOCS_OF, &DOCS_OF_PHASE))?;
    let room_of = reg.declare(&ROOM_OF)?;
    reg.register_reference(Version::twin(room_of, "room_of twin", twin::ROOM_OF, &ROOM_OF_PHASE))?;
    let named_blocks = reg.declare(&NAMED_BLOCKS)?;
    reg.register_reference(Version::twin(named_blocks, "named_blocks twin", twin::NAMED_BLOCKS, &NAMED_PHASE))?;
    Ok(())
}

/// One document for `k0_pass`: its module, where its source and its tape lie (each a blob, in a frozen block, which
/// may be one), and its symbols block (frozen).
#[derive(Clone, Copy, Debug)]
pub struct K0Doc {
    pub module: i64,
    pub src: Placed,
    pub tape: Placed,
    pub syms: BlockId,
}

/// A run's documents for `k0_pass`: one docs block, frozen, a row a document (`twin::put_doc`: its module and where its
/// blobs lie), `docs_of`'s. The blocks its rows name are the blobs' rows' (AD-003 B7): the directory's names of the
/// docs block (`Directory::name`, from the host's record of where it housed blobs), so a launch that reads the docs
/// block reaches them; nothing is bound per document.
pub struct DocsIn {
    pub first: BlockId,
    pub n: usize,
    /// A bound on its documents' nodes (`docs_of`'s), so on each K-form relation's rows of them.
    pub nodes: u64,
    /// Whether its docs block was written (by `docs_of`, or the host's test documents): with no rows to read there are
    /// no documents, nothing wrote it, and nothing reads it.
    written: bool,
}

/// A docs block `docs_of` was launched to write (`DocsIn::launch`): read and frozen by `finish`.
pub struct DocsOf {
    pub docs: BlockId,
    /// Whether `docs_of` was launched to write it: with no rows to read, it was not, and there are no documents (the
    /// docs block is never read).
    opened: bool,
}

impl DocsOf {
    /// Its documents' count and nodes read where the docs block holds them, and the docs block frozen. Refused, naming
    /// the document, when a blob a row names is in no blobs' row.
    pub fn finish(self, _: &Runner, dir: &mut Directory) -> Result<DocsIn, String> {
        let DocsOf { docs, opened } = self;
        let read = if opened {
            (|| {
                // Its count, missing document and nodes: three words, read alone.
                let [n, missing, nodes] = dir.words("k0_pass's docs", docs, twin::DOCS_N_AT)?;
                const { assert!(twin::DOCS_MISSING_AT == twin::DOCS_N_AT + 8 && twin::DOCS_NODES_AT == twin::DOCS_N_AT + 16) };
                match missing as i64 {
                    twin::NO_DOC => Ok((n as usize, nodes)),
                    d => Err(format!("document {d}: a blob the tape port names, which nothing holds")),
                }
            })()
        } else {
            Ok((0, 0))
        };
        match read.and_then(|r| dir.freeze(docs).map(|()| r)) {
            Ok((n, nodes)) => Ok(DocsIn { first: docs, n, nodes, written: opened }),
            Err(e) => {
                dir.release(docs);
                Err(e)
            }
        }
    }

    /// Lets go of its block, unread.
    pub fn release(self, dir: &mut Directory) {
        dir.release(self.docs);
    }
}

/// Where a selection row's module and its source's, tape's and symbols' blob ids lie (`docs_of`'s params).
#[derive(Clone, Copy)]
pub struct RowCols {
    pub module: usize,
    pub source: usize,
    pub tape: usize,
    pub syms: usize,
}

/// A docs block of no document, frozen: the cross-file wave's (its chains read no document's tape).
pub fn empty_docs(dir: &mut Directory) -> Result<BlockId, String> {
    let id = dir.make(kind::CONTROL, twin::docs_bytes(1));
    {
        let b = dir.block(id).ok_or("a docs block, held by nothing")?;
        let mut w = pin_block(&b, "an empty docs block", true)?;
        let b = w.bytes_mut().expect("a write pin");
        twin::open_docs(b);
        twin::seal_docs(b, 0);
    }
    if let Err(e) = dir.freeze(id) {
        dir.release(id);
        return Err(e);
    }
    Ok(id)
}

impl DocsIn {
    /// The documents the runs block `rows` reads (its +1 rows, of at most `cap` rows), their blobs found where the
    /// blobs' rows at `blobs` lie, which name blocks of `named` (`BlobRows::blocks`): one launch of `docs_of` writes the
    /// docs block. Refused, naming the document, when a blob a row names is in no blobs' row.
    #[allow(clippy::too_many_arguments)]
    pub fn of_rows(ops: &Runner, dir: &mut Directory, rows: BlockId, cap: usize, cols: RowCols, blobs: Option<BlockId>, named: &[BlockId]) -> Result<DocsIn, String> {
        DocsIn::launch(ops, dir, rows, cap, cols, blobs, named)?.finish(ops, dir)
    }

    /// `of_rows`' launch alone: the docs block written by `docs_of`, read later (`DocsOf::finish`), so the launches
    /// that read it where it lies queue behind it with no host point between (AD-002).
    pub fn launch(ops: &Runner, dir: &mut Directory, rows: BlockId, cap: usize, cols: RowCols, blobs: Option<BlockId>, named: &[BlockId]) -> Result<DocsOf, String> {
        // Its words are `docs_of`'s (AD-003 A4). With no rows there are no documents, and nothing writes or reads it.
        let docs = dir.make(kind::CONTROL, twin::docs_bytes(cap.max(1)));
        // Rows nothing began (their writer wrote none: AD-003 A4) are no documents, and are not read.
        let opened = cap > 0 && dir.begun(rows);
        if opened {
            let ran = (|| {
                let b = blobs.ok_or_else(|| format!("{cap} documents' blobs, and no blobs' rows hold any"))?;
                // The blocks the blobs' rows name, reached through the docs block (AD-003 B7).
                for &id in named {
                    dir.name(docs, id)?;
                }
                let mut p = [0u8; DocsOfP::SIZE];
                DocsOfP { blobs: u64::from(b.0), module: cols.module as u32, source: cols.source as u32, tape: cols.tape as u32, syms: cols.syms as u32 }.write(&mut p);
                ops.run(dir, &DOCS_OF, &[rows, b, docs], &p, Tiling::WHOLE)
            })();
            if let Err(e) = ran {
                dir.release(docs);
                return Err(e);
            }
        }
        Ok(DocsOf { docs, opened })
    }

    /// A run's documents `docs`, written in turn (the tests' documents in hand), the blocks they lie in named.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn of(_: &Runner, dir: &mut Directory, docs: &[K0Doc]) -> Result<DocsIn, String> {
        DocsIn::written(dir, docs)
    }

    /// Its documents as two runs' docs blocks, its first half and the rest, in its order: a pass that reaches more
    /// blocks than a kernel binds runs over each in turn (decision 0749 rule 2, `k0_pass`).
    fn halves(&self, dir: &mut Directory) -> Result<(DocsIn, DocsIn), String> {
        let docs: Vec<K0Doc> = {
            let l = dir.read("k0_pass's docs", &[self.first])?;
            let b = l.block(0);
            (0..twin::docs_n(b))
                .map(|i| {
                    let d = twin::doc(b, i);
                    let placed = |block: u32, (at, len): (u64, u64)| Placed { block: BlockId(block), at: at as usize, len: len as usize };
                    K0Doc { module: d.module, src: placed(d.source, d.src), tape: placed(d.tape, d.at), syms: BlockId(d.syms) }
                })
                .collect() // The host's list of the documents it splits
        };
        let (a, b) = docs.split_at(docs.len() / 2);
        let a = DocsIn::written(dir, a)?;
        match DocsIn::written(dir, b) {
            Ok(b) => Ok((a, b)),
            Err(e) => {
                a.release(dir);
                Err(e)
            }
        }
    }

    /// A run's documents `docs` in hand, written in turn into a docs block of their own, its blocks bound.
    fn written(dir: &mut Directory, docs: &[K0Doc]) -> Result<DocsIn, String> {
        let id = dir.make(kind::CONTROL, twin::docs_bytes(docs.len().max(1)));
        // Their nodes, as their symbols blocks count them.
        let mut nodes = 0u64;
        for d in docs {
            nodes += rerail_delta_twins::intern::count(dir.read("a document's symbols", &[d.syms])?.block(0)) as u64;
        }
        {
            let b = dir.block(id).ok_or("a docs block, held by nothing")?;
            let mut w = pin_block(&b, "k0_pass's docs", true)?;
            let b = w.bytes_mut().expect("a write pin");
            twin::open_docs(b);
            for (i, d) in docs.iter().enumerate() {
                twin::put_doc(b, i, &twin::DocAt { module: d.module, source: d.src.block.0, tape: d.tape.block.0, syms: d.syms.0, src: (d.src.at as u64, d.src.len as u64), at: (d.tape.at as u64, d.tape.len as u64) });
            }
            twin::seal_docs(b, docs.len());
            rerail_blocks::gens::set_word::<u64>(b, twin::DOCS_NODES_AT, nodes);
        }
        let named = (|| {
            for d in docs {
                for b in [d.src.block, d.tape.block, d.syms] {
                    dir.name(id, b)?;
                }
            }
            dir.freeze(id)
        })();
        match named {
            Ok(()) => Ok(DocsIn { first: id, n: docs.len(), nodes, written: true }),
            Err(e) => {
                dir.release(id);
                Err(e)
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// `f` of each document's module, read where its docs block holds it (a test's reading).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn each_module(&self, dir: &Directory, f: &mut dyn FnMut(i64)) -> Result<(), String> {
        let l = dir.read("k0_pass's docs", &[self.first])?;
        let b = l.block(0);
        (0..twin::docs_n(b)).for_each(|i| f(twin::docs_module(b, i)));
        Ok(())
    }

    /// Lets go of its docs block, and with it the blocks it names.
    pub fn release(self, dir: &mut Directory) {
        dir.release(self.first);
    }
}

/// Runs `k0_pass` once over the documents `docs` (their docs blocks, sealed), their rows pushed into `runs` (a K-form
/// relation's δ runs block each) with sign `diff`, and their sizes kept in `cache` (L1's, opened for the run), where
/// the modules the parts block `gone` lists let go of theirs: the rows it placed, or its first refusal by document and
/// node order. With no cache (the plain function, which reads none) the sizes go to a block of the launch's own.
#[allow(clippy::too_many_arguments)]
pub fn k0_pass(ops: &Runner, dir: &mut Directory, atoms: BlockId, docs: &DocsIn, gone: &Parts, diff: i32, runs: &[BlockId], cache: Option<BlockId>) -> Result<u64, Refused> {
    let fail = |why: String| Refused { module: -1, rule: -1, why };
    if docs.is_empty() && gone.is_empty() {
        return Ok(0);
    }
    if !docs.written {
        return Err(fail("k0_pass over documents gone, with a docs block nothing wrote (no rows were read)".into()));
    }
    assert_eq!(runs.len(), RELATIONS.len(), "a δ runs block a K-form relation");
    // Control's room for a first guess of statements; `count` grows it to what they need (its capacity bound).
    let control = dir.make_capped(kind::CONTROL, twin::control_bytes(64), 0, CONTROL_RESERVE);
    let own_cache = cache.is_none().then(|| crate::cache::OpCache::new(dir).0);
    // Set where the pass reaches more blocks than a kernel binds: it runs over each half of its documents instead.
    let mut wide = false;
    let ran = (|| {
        {
            let b = dir.block(control).expect("just made");
            let mut w = pin_block(&b, "k0_pass", true).map_err(fail)?;
            twin::init_control(w.bytes_mut().expect("a write pin"));
        }
        let mut p = [0u8; K0P::SIZE];
        K0P { docs: u64::from(docs.first.0), diff: i64::from(diff) }.write(&mut p);
        let lang = crate::intern::language(ops, dir).map_err(fail)?;
        let mut slots = [control; twin::LANG + 1];
        (slots[twin::DOCS], slots[twin::ATOMS], slots[twin::GONE]) = (docs.first, atoms, gone.id());
        // Block ids, into the launch's slots.
        slots[twin::RUNS..twin::CACHE].copy_from_slice(runs);
        slots[twin::CACHE] = cache.or(own_cache).expect("a cache");
        slots[twin::LANG] = lang;
        // Each document's symbols are a block of their own (a pure answer, kept by key), so the blocks a pass reaches
        // grow with its documents: past a kernel's slots, it runs over halves of them, each halved again while it
        // does (decision 0749 rule 2: scheduling, the same kernel over fewer documents).
        if docs.n > 1 && dir.slots_reached(&slots) > rerail_blocks::descriptor::BLOCK_SLOTS {
            wide = true;
            return Ok(0);
        }
        let run = ops.run(dir, &K0_PASS, &slots, &p, Tiling::WHOLE);
        let read = move |dir: &Directory| -> Result<u64, Refused> {
            // Its refusal and the rows it placed: four words, read alone.
            const { assert!(twin::REFUSED_WHY == twin::REFUSED_NODE + 8 && twin::PLACED == twin::REFUSED_NODE + 16 && twin::REFUSED_MODULE == twin::REFUSED_NODE + 24) };
            let [node, why, placed, module] = dir.words("k0_pass", control, twin::REFUSED_NODE).map_err(fail)?;
            match node {
                u64::MAX => Ok(placed),
                n => Err(Refused { module: module as i64, rule: n as i64, why: twin::WHY[why as u32 as usize].to_string() }),
            }
        };
        match run {
            Err(e) => Err(fail(e)),
            // In an open batch, its refusal is its check's, once it is done (AD-002); the rows it placed are counted
            // by its caller, in its runs.
            Ok(()) if dir.puts_checks_off() => {
                let held = dir.block(control);
                dir.check_after(Box::new(move |dir: &Directory| {
                    let _held = held;
                    read(dir).map(|_| ()).map_err(|r| r.to_string())
                }))
                .map_err(fail)?;
                Ok(0)
            }
            Ok(()) => read(dir),
        }
    })();
    dir.release(control);
    if let Some(c) = own_cache {
        dir.release(c);
    }
    if wide {
        // The modules `gone` lets go of, with the first half; its documents' rows, then the second's, which lets go of
        // none (a parts block of no partitions, as a new block's zero count reads: `Parts::open`).
        let (a, b) = docs.halves(dir).map_err(fail)?;
        let none = Parts::open(dir, 0).map_err(fail)?;
        let first = k0_pass(ops, dir, atoms, &a, gone, diff, runs, cache);
        let second = match &first {
            Ok(_) => k0_pass(ops, dir, atoms, &b, &Parts::bounded(none, 0), diff, runs, cache),
            Err(_) => Ok(0),
        };
        dir.release(none);
        a.release(dir);
        b.release(dir);
        return Ok(first? + second?);
    }
    ran
}
