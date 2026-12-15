//! The directory: block ids, references between generations, and a launch's pins and descriptor table (decision
//! 0736; *0736: Operations* §2, E1, E2).
//!
//! Host Rust, handles only: the directory hands out a block's id, keeps a handle of each block, and keeps a `Frozen`
//! handle for each reference one block makes to another, so that a referenced generation lives while anything refers
//! to it. It never reads a row. What a block refers to is in the block itself (its reference table, `gens`), written
//! here through a write pin, and only to a frozen block: the one-writer rule holds across references.
//!
//! A launch (`Directory::launch`) pins every slot by its mode, then read-pins every block the slots refer to,
//! transitively, and writes the CPU's descriptor table of all of them, its slots too (O§2: "per block id it can reach
//! (its slots, and what they refer to, transitively)"): their host addresses, lengths, kinds and versions.
//! Any conflict refuses the start, naming the operation, and nothing stays pinned.
//!
//! A launch's table on a device (`gens::device_table`, over `Launch::pins`) is the same rows, each block's address the
//! device's: its memory wrapped in place, nothing uploaded; on a discrete GPU's memory domain, each block's replica's
//! there (`Directory::replicate`, `gens::device_rows_in`). The caller makes it on the device it launches on: this
//! crate names no device (B§7: blocks and rr_syntax alone). A kernel finds a row by id through `gens::DESC_READS`.
//!
//! On a device (E1), the launch's pins are handed to the device's fence (`Launch::to_fence`): each a GPU use until the
//! fence completes, with the same checks, nothing open between the CPU's pin and the GPU's.

use rerail_blocks::block::kind;
use rerail_blocks::gens::{self, BODY_AT, Desc, Table};
use rerail_blocks::ledger::Fence;
use rerail_blocks::region::{BlockPin, pin_block};
use rerail_blocks::{Block, Frozen};
use std::path::{Path, PathBuf};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Weak};

/// A block's id: the directory's handle, the same on every device (P§12 item 1's, in the blocks crate).
pub use rerail_blocks::blob::BlockId;

/// A referenced block, held: a frozen one, or a slab, whose sealed rooms are fixed while the slab takes more.
#[derive(Clone)]
enum Held {
    /// Held only so the generation lives while its referrer does: never read through.
    Frozen(#[expect(dead_code, reason = "a holder: its drop lets the generation go")] Frozen),
    /// Held only so the slab lives while a referrer points into its sealed rooms.
    Slab(#[expect(dead_code, reason = "a holder: its drop lets the slab go")] Arc<Block>),
}

enum Own {
    Open(Arc<Block>),
    Frozen(Frozen),
    /// The directory's own handle let go: the block lives while a referrer holds it.
    Released,
}

struct Entry {
    own: Own,
    /// Its whole-block region's handle, kept while it has a replica (`replicate`, `place`): the region holds the
    /// replica. Set through `&self`, as a launch places the blocks it reaches (AD-003's residency).
    placed: RefCell<Option<rerail_blocks::region::Shared<u8>>>,
    /// Its whole-block region's handle, kept from its first pin while the directory holds the block (`keep_whole`):
    /// a pin then finds it, and does not make it again (its access lists, its locks) each launch.
    whole: RefCell<Option<rerail_blocks::region::Shared<u8>>>,
    /// The blocks it refers to, each held while it does.
    held: Vec<(BlockId, Held)>,
    /// A slab's (`slab_room`): how far its rooms are sealed, each written once and never again (0: no slab).
    sealed: Cell<usize>,
    /// Its body's used bytes, as the last launch that wrote it reported them (the meter's `sealed`: AD-003 A4), what
    /// its freeze keeps; none before an operation wrote it.
    used: Cell<Option<usize>>,
    /// Whether a δ runs block has been begun: by the launch that wrote it first (its header phase, `op::with_begins`), or
    /// by the host filling it with its own rows (`runs_pin`). A block nothing began is not read.
    begun: Cell<bool>,
    weak: Weak<Block>,
    /// Its body's bytes, as made: what a freeze trims to the body's used length.
    body: usize,
    /// A kept block's file (`Placement::KeptFile`): removed once the block is gone.
    file: Option<PathBuf>,
    /// Its capacity: how far its allocations may reach, from its start (0: its whole reservation). An operation's
    /// bound on its output's capacity grows it within the reservation (`grow`), the bytes never moving.
    cap: Cell<usize>,
    /// What its maker noted of it, a host value (`note`): a runs block's room in pairs, the bound a commit sizes its
    /// layer from without reading the block (AD-002).
    noted: Cell<usize>,
}

/// The launch budget of an evaluation (0540, 0601: `KERNEL_LAUNCH_LIMIT`): an evaluation needing more is code to
/// restructure, not work to move elsewhere.
pub const LAUNCH_BUDGET: u32 = 200;

/// The launch ledger (0601: "every launch counts in one ledger, and past it is a hard failure"): the launches of the
/// open evaluation, each phase's turn one, by operation and phase. An operation run with no evaluation open is one
/// of its own. A directory is one thread's (its operations are launched from one host loop), so its ledger is too.
#[derive(Default)]
struct Ledger {
    /// Evaluations open (`Directory::evaluation`), nested ones joining the outermost.
    open: Cell<u32>,
    budget: Cell<u32>,
    launches: Cell<u32>,
    account: RefCell<Vec<(&'static str, &'static str, u32)>>,
}

/// An open evaluation (`Directory::evaluation`): the launches made while it lives count against its budget.
pub struct Evaluation<'d> {
    ledger: &'d Ledger,
}

impl Drop for Evaluation<'_> {
    fn drop(&mut self) {
        self.ledger.open.set(self.ledger.open.get() - 1);
    }
}

/// A documents' slab's bytes: the residency's (`rerail_slabs::SLAB_BYTES`, PIAT §20.2.1's default, one definition),
/// reserved as address space, resident as rooms are written.
pub use rerail_accel::budget::SLAB_BYTES;

/// Where a block's memory is (P§12's `Placement`, as a shape holds it: `ShapeW::placement`).
pub const PLACE_RUN: u32 = 0;
pub const PLACE_KEPT: u32 = 1;
pub const PLACE_SLAB: u32 = 2;

/// A source of pinned slabs (`Placement::PinnedSlab`): memory for a block of so many bytes, the device's to read in
/// place (the engine's pool, `rerail_accel::gpu::shared::lease_block`; this crate names no device). `None`: none free.
pub type Slabs = Box<dyn Fn(usize) -> Option<Box<dyn rerail_blocks::block::Backing>> + Send + Sync>;

/// Whose use a launch's pins are (`Directory::pin_as`): the host's (a CPU-placed launch, a host read), whose bytes
/// must be the latest; a device's run now; or a device's queued in the open batch.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pins {
    Host,
    Device,
    Queued,
}

/// Every block the executor's operations use, by id; where kept blocks' files go, and where pinned slabs come from.
#[derive(Default)]
pub struct Directory {
    entries: Vec<Entry>,
    /// The slab documents' rooms go to now (`slab_room`).
    slab: Option<BlockId>,
    /// A documents' slab's bytes (0: `SLAB_BYTES`).
    slab_bytes: usize,
    kept: Option<PathBuf>,
    slabs: Option<Slabs>,
    ledger: Ledger,
    /// The slabs' residency (`residency`): they are its, not the directory's.
    residency: crate::residency::Residency,
    /// The `.rerail` language's table for `intern` (`intern::language`), made once.
    pub(crate) language: Option<BlockId>,
    /// The waves' scratch blocks (`wave::Scratch::kept`), kept between runs at the capacity the runs grew them to.
    pub(crate) wave_scratch: Option<crate::wave::Scratch>,
    /// The validation mode's (`validate`): each operation's work, measured inside its launches.
    work: Work,
    /// The open batch (AD-001): the device launches queued into one command, flushed when the host reaches a block
    /// they use (`flush_for`).
    batch: RefCell<Option<Batch>>,
    /// The host's steps on blocks the open batch writes, put off until its launches are done (AD-002), in the order
    /// they were made (`make_put_off`).
    later: Vec<Later>,
    /// The rows read and written that the open batch's checks counted (AD-002), until the step that made them takes
    /// them (`take_late`).
    late: Cell<(u64, u64)>,
    /// The moves of a block's bytes to the host from a device's copy, and their bytes (`moved`).
    moved: Cell<(u64, u64)>,
    /// Where its blocks' memory comes from (`with_memory`): none, the host's.
    memory: Option<Slabs>,
    /// The copies `place` made in device domains, and their bytes (`placings`).
    placings: Cell<(u64, u64)>,
    /// The bytes the device domain's copies may hold (`with_device_budget`; AD-003's R6): none, no bound.
    budget: Option<u64>,
    /// The blocks with a copy in a device's domain, each with its copy's bytes and when a launch last reached it.
    resident: RefCell<Vec<(BlockId, u64, u64)>>,
    /// The launches' clock `resident` stamps by.
    clock: Cell<u64>,
    /// The copies evicted past the budget, and their bytes (`evicted`).
    evictions: Cell<(u64, u64)>,
    /// The moves to the host by the host use that named them (`moves_by_use`).
    moves_by: RefCell<Vec<(&'static str, u64, u64)>>,
    /// The blocks made in a device's memory (`made_in_memory`).
    in_memory: Cell<u64>,
    /// The host's range reads of blocks so far, by what read them (`range_reads`).
    range_reads: std::cell::RefCell<Vec<(&'static str, u64)>>,
    /// Whether its small blocks are chunks of regions (`with_regions`).
    regions: bool,
    /// Its regions, oldest first, each with its group, while a chunk of each lives (`region_block`; decision 0749
    /// 3'a).
    regions_made: RefCell<Vec<(u64, Weak<DirRegion>)>>,
    /// The group its new blocks are made in (`set_group`): 0, the shared regions.
    group: Cell<u64>,
    /// The launches' descriptor tables' blocks kept for the next launches (`table_block`): each with where its table
    /// starts and the bytes it holds.
    tables: RefCell<Vec<(Arc<Block>, usize, usize)>>,
    /// The blocks let go and not yet gone (`sweep`'s): what it visits, its cost the blocks live, not every block made.
    released: Vec<BlockId>,
}

/// The group of the blocks that become traces' layers (`Directory::set_group`): long-lived, they lie in regions apart
/// from the blocks an operation makes and lets go, so the regions they keep alive hold the layers, not one layer each
/// among the dead blocks of the time it was made.
pub const LAYERS: u64 = 1;

/// An empty reference table: its magic, and no references.
const EMPTY_REFS: [u8; 8] = {
    let m = gens::REFS_MAGIC.to_le_bytes();
    [m[0], m[1], m[2], m[3], 0, 0, 0, 0]
};

/// A region's bytes: the directory's blocks of at most a quarter of it are chunks of one. A directory that keeps
/// copies in a device's domain (`with_device_budget`) copies a region whole there (`region_copy`): its regions are
/// smaller, so the copies fit the domain's budget.
const REGION_BYTES: usize = 64 << 20;
const REGION_BYTES_COPIED: usize = 16 << 20;

/// A region (decision 0749 3'a, as the device pool's `rerail_accel::gpu::shared::Region`): one block of `REGION_BYTES`
/// whose chunks are the directory's small blocks, so that a launch binds a few regions however many blocks it reaches
/// (a reference to a block in one names the region: `Ledger::named`). A chunk let go is taken again by the next block
/// of its size, and a block takes the first room in the oldest region: the long-lived small blocks (a trace's layers)
/// gather in a few regions, not one each of the times they were made. It goes with its last chunk. Its pages go back as each chunk is let go, and it goes with its
/// last chunk.
struct DirRegion {
    block: Block,
    /// Its copies in device domains (`Directory::region_copy`): each its chunks' copies there are ranges of.
    copies: std::sync::Mutex<Vec<(u32, Arc<dyn rerail_blocks::region::Mirror>)>>,
}

/// A block's memory: `len` bytes at `at` of its region.
struct Chunk {
    region: Arc<DirRegion>,
    at: usize,
    len: usize,
    /// Whether its bytes read zero (its region's do, unless the directory's memory's slab held earlier bytes).
    fresh: bool,
}

impl rerail_blocks::block::Backing for Chunk {
    fn base(&self) -> *mut u8 {
        // SAFETY: the chunk lies in its region's reservation, which it keeps alive.
        unsafe { self.region.block.base_ptr().add(self.at) }
    }
    fn len(&self) -> usize {
        self.len
    }
    fn reads_zero(&self) -> bool {
        self.fresh
    }
    fn outer(&self) -> Option<(&Block, usize)> {
        Some((&self.region.block, self.at))
    }
}

impl Drop for Chunk {
    /// Back to its region's free list, for the next block of its size (its pages to the OS, where they are the
    /// host's): its block is let go, its GPU work done (`Block`'s drop).
    fn drop(&mut self) {
        self.region.block.free_chunk(self.at, self.len);
    }
}

/// The descriptor tables' blocks a directory keeps for its launches: a run of launches one after another reuses one.
const TABLES: usize = 8;

/// An open batch (AD-001): its device, the launches queued (in order) and every block they pin, and the checks of
/// what they wrote (AD-002), each after the launches queued before it.
pub(crate) struct Batch {
    pub(crate) device: std::rc::Rc<dyn crate::op::Kernels>,
    pub(crate) queued: Vec<crate::op::Queued>,
    touched: std::collections::HashSet<BlockId>,
    pub(crate) checks: Vec<(usize, Check)>,
}

/// A check of what a batch's launches wrote (AD-002): a refusal's reason, a size the host keeps. Run when the launches
/// queued before it are done, in order; its `Err` fails the flush.
pub type Check = Box<dyn FnOnce(&Directory) -> Result<(), String>>;

/// A host step on a block an open batch writes (AD-002), put off until its launches are done: a freeze, a reference
/// from a block a queued launch writes, the hold of a block referred to (its reference written, the block frozen
/// once its launch is done), or a release of a block a step put off names.
enum Later {
    Freeze(BlockId),
    Refer(BlockId, BlockId, usize),
    Hold(BlockId, BlockId),
    Release(BlockId),
}

impl Later {
    fn names(&self, id: BlockId) -> bool {
        match *self {
            Later::Freeze(b) | Later::Release(b) => b == id,
            Later::Refer(f, t, _) | Later::Hold(f, t) => f == id || t == id,
        }
    }
}

/// What one turn of a phase did, for `Directory::account`: `first`, its launch's first turn; `items`, the items it
/// took; `reads`, its state reads; `walked`, the items it walked; `stopped`, whether it stopped short.
#[derive(Clone, Copy, Default)]
pub(crate) struct Turn {
    pub first: bool,
    pub items: u64,
    pub reads: u64,
    pub walked: u64,
    pub stopped: bool,
}

/// One operation's phase's work over the launches since the ledger was last taken (`Directory::take_work`): its
/// launches and turns, its items, and its state reads (each row, liveness word and kill a twin's reads of a trace's
/// state touch, counted by the launch's table: `gens::Table::counting`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhaseWork {
    pub op: &'static str,
    pub phase: &'static str,
    pub launches: u64,
    pub turns: u64,
    pub items: u64,
    pub reads: u64,
    /// The rows its probes and walks examined (P1's touched rows: a scan's grow with the state, an index's do not).
    pub walked: u64,
    /// The versions its probes read that no fold had removed yet (a row of the key killed above): the traces'
    /// log-structured work, which the run's total amortizes, not the edit's.
    pub unfolded: u64,
    /// Its turns stopped at a slot's capacity and run again over it grown (or the launch from its first phase): their
    /// items and rows walked are the room's sizing (what the runs before it needed), not the program's, and are not
    /// in `items` and `walked`.
    pub stopped: u64,
}

/// A turn's work, as the turn log keeps it (`log_turns`): its operation and phase, its launch's first four params words
/// (a wave's position, whether it opens, its mode and its group), its items and rows walked.
#[derive(Clone, Debug)]
pub struct TurnWork {
    pub op: &'static str,
    pub phase: &'static str,
    pub params: [u32; 4],
    pub items: u64,
    pub walked: u64,
}

std::thread_local! {
    /// The turn log, where it is on: every turn the ledger counts, in the order run, on the thread that runs it (the
    /// ladder's trace mode: where an edit's work goes, launch by launch). A twin's tiles run on the launching thread.
    static TURNS: RefCell<Option<Vec<TurnWork>>> = const { RefCell::new(None) };
    /// The params of the launch whose turns are being counted.
    static PARAMS: Cell<[u32; 4]> = const { Cell::new([0; 4]) };
}

/// The turn log turned on (emptied) or off, on this thread.
pub fn log_turns(on: bool) {
    TURNS.with(|t| *t.borrow_mut() = on.then(Vec::new));
}

/// The turns logged since last taken, on this thread (none where the log is off).
pub fn take_turns() -> Vec<TurnWork> {
    TURNS.with(|t| t.borrow_mut().as_mut().map(std::mem::take).unwrap_or_default())
}

/// The params of the launch whose turns follow, for the turn log.
pub(crate) fn turn_params(params: &[u8]) {
    let w = |i: usize| params.get(4 * i..4 * i + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().expect("four bytes")));
    PARAMS.with(|p| p.set([w(0), w(1), w(2), w(3)]));
}

/// The validation mode: whether it is on, the count its launches' state reads go into, and the ledger.
#[derive(Default)]
struct Work {
    on: Cell<bool>,
    reads: std::sync::atomic::AtomicU64,
    walked: std::sync::atomic::AtomicU64,
    unfolded: std::sync::atomic::AtomicU64,
    ledger: RefCell<Vec<PhaseWork>>,
    /// The word a device launch's kernels count their state reads into (`kind::WORK`): made when the mode is first
    /// turned on.
    word: Option<BlockId>,
}

impl Directory {
    /// A new open block of `kind` with a body of `body` bytes, and an empty reference table.
    pub fn make(&mut self, kind: u32, body: usize) -> BlockId {
        self.make_room(kind, body, 0)
    }

    /// `make`, with `room` bytes past the body for the structures its writer makes in the block's chunks (a layer's
    /// relations, `Relation::try_continue_far`).
    pub fn make_room(&mut self, kind: u32, body: usize, room: usize) -> BlockId {
        self.sweep();
        // Trimmed: its freeze gives back what lies past the body's used length (an operation's work, past the facts it
        // wrote), whole pages to the OS. No free list: an out block's claims are exact, from its top (L4), so a phase
        // writing it takes no host bookkeeping.
        let b = self.new_block(kind, BODY_AT + body + room + rerail_blocks::block::PAGE).trimmed();
        self.adopt_new(b, body, None)
    }

    /// A new block of `kind` reserving `bytes`: in the device's memory where the directory has a source of it
    /// (`with_memory`, a managed device's: AD-003's residency), else the host's.
    fn new_block(&self, kind: u32, bytes: usize) -> Block {
        if let Some(b) = self.region_block(kind, bytes) {
            return b;
        }
        self.own_block(kind, bytes)
    }

    /// A new block of `bytes` with memory of its own: the directory's memory's (`with_memory`), or the host's.
    fn own_block(&self, kind: u32, bytes: usize) -> Block {
        match self.memory.as_ref().and_then(|m| m(bytes)) {
            Some(back) => {
                self.in_memory.set(self.in_memory.get() + 1);
                Block::over(kind, back)
            }
            None => Block::anon(kind, bytes),
        }
    }

    /// A new block of `bytes` as a chunk of the directory's region (decision 0749 3'a), a new region made when it has
    /// no room: `None` for a block past a quarter of a region, and unless the directory makes regions
    /// (`with_regions`).
    fn region_block(&self, kind: u32, bytes: usize) -> Option<Block> {
        let len = bytes.max(rerail_blocks::block::PAGE).next_multiple_of(rerail_blocks::block::PAGE);
        let group = self.group.get();
        let region_bytes = if self.budget.is_some() { REGION_BYTES_COPIED } else { REGION_BYTES };
        if !self.regions || len > region_bytes / 4 {
            return None;
        }
        let mut all = self.regions_made.borrow_mut();
        all.retain(|w| w.1.strong_count() > 0);
        let found = all.iter().filter(|w| w.0 == group).filter_map(|w| w.1.upgrade()).find_map(|r| r.block.try_alloc_chunk_fresh(len, rerail_blocks::block::PAGE).map(|c| (r, c)));
        let (region, (at, fresh)) = match found {
            Some(got) => got,
            None => {
                let block = self.own_block(kind::SCRATCH, region_bytes).with_free_list();
                let r = Arc::new(DirRegion { block, copies: Default::default() });
                let c = r.block.try_alloc_chunk_fresh(len, rerail_blocks::block::PAGE)?;
                all.push((group, Arc::downgrade(&r)));
                (r, c)
            }
        };
        Some(Block::over(kind, Box::new(Chunk { region, at, len, fresh })))
    }

    /// Makes its new blocks in group `g` (`LAYERS`; 0: the others) until set again: the group before.
    pub fn set_group(&self, g: u64) -> u64 {
        self.group.replace(g)
    }

    /// Block `id`'s copy in device domain `domain`, made by `make` (a device's `replica`, of the bytes asked): a block
    /// of its own memory, a copy of its capacity; a chunk of a region (decision 0749 3'a), its range of the region's
    /// copy there, made whole once a region and domain.
    pub fn copy_for(&self, id: BlockId, domain: u32, make: &dyn Fn(usize) -> Option<Box<dyn rerail_blocks::region::Mirror>>) -> Option<Box<dyn rerail_blocks::region::Mirror>> {
        let b = self.block(id)?;
        let Some((outer, at)) = b.outer() else { return make(self.capacity(id)) };
        let region = self.region_of(outer)?;
        let mut copies = region.copies.lock().unwrap_or_else(|e| e.into_inner());
        let copy = match copies.iter().find(|c| c.0 == domain) {
            Some(c) => c.1.clone(),
            None => {
                let c: Arc<dyn rerail_blocks::region::Mirror> = Arc::from(make(region.block.reserved())?);
                copies.push((domain, c.clone()));
                c
            }
        };
        Some(Box::new(rerail_blocks::region::MirrorRange::new(copy, at, b.reserved())))
    }

    /// The region whose block is `outer`, while any of its chunks lives.
    fn region_of(&self, outer: &Block) -> Option<Arc<DirRegion>> {
        self.regions_made.borrow().iter().filter_map(|w| w.1.upgrade()).find(|r| std::ptr::eq(&r.block, outer))
    }

    /// The directory with its small blocks made as chunks of a few regions (decision 0749 3'a: a launch binds a few
    /// descriptors however many blocks it reaches): for a directory whose blocks no device copies into a domain of its
    /// own (`place`), as a chunk's descriptor is its region's.
    pub fn with_regions(self) -> Directory {
        Directory { regions: true, ..self }
    }

    /// The directory with `memory` the source of every block it makes (AD-003's residency, R5): a device's memory that
    /// the host addresses too, on a device whose driver moves its pages to where they are used.
    pub fn with_memory(self, memory: Slabs) -> Directory {
        Directory { memory: Some(memory), ..self }
    }

    /// `make`, reserving `reserve` bytes of address space (sparse: nothing is resident until written) with a capacity
    /// of `cap` of them: an operation whose phase bounds its output's capacity grows it up to the reservation.
    pub fn make_capped(&mut self, kind: u32, body: usize, cap: usize, reserve: usize) -> BlockId {
        self.sweep();
        let b = self.new_block(kind, reserve.max(BODY_AT + body + rerail_blocks::block::PAGE));
        let id = self.adopt_new(b, body, None);
        self.entries[id.0 as usize].cap.set(cap.max(BODY_AT + body.max(8)));
        id
    }

    /// Block `id`'s capacity: how far its allocations may reach.
    pub fn capacity(&self, id: BlockId) -> usize {
        let Some(e) = self.entries.get(id.0 as usize) else { return 0 };
        match e.cap.get() {
            0 => self.block(id).map_or(0, |b| b.reserved()),
            c => c,
        }
    }

    /// Grows block `id`'s capacity to at least `need`, doubling, within its reservation: the bytes stay where they lie.
    /// Refused past the reservation, naming it.
    pub fn grow(&self, id: BlockId, need: usize) -> Result<usize, String> {
        let reserved = self.block(id).ok_or_else(|| format!("{id} is held by nothing"))?.reserved();
        if need > reserved {
            return Err(format!("{id} needs a capacity of {need} bytes, past its reservation of {reserved}"));
        }
        let e = self.entry(id)?;
        let cap = (self.capacity(id).max(1) * 2).max(need).min(reserved);
        // Its copies in device domains hold its capacity: they grow with it, each on its device, within the budget.
        let placed = e.placed.borrow().clone();
        if let Some(w) = placed {
            let had = self.resident.borrow().iter().find(|r| r.0 == id).map_or(0, |r| r.1);
            if (cap as u64) > had {
                for d in w.region().copy_domains() {
                    self.reserve_room(d, cap - had as usize, &[id])?;
                }
            }
            w.region().grow_copies(cap);
            if let Some(r) = self.resident.borrow_mut().iter_mut().find(|r| r.0 == id) {
                r.1 = r.1.max(cap as u64);
            }
        }
        e.cap.set(cap);
        Ok(cap)
    }

    /// Opens an evaluation of `budget` launches (0601); while it lives every operation's launches count against it, and
    /// one past it fails. Nested, it joins the one already open.
    pub fn evaluation(&self, budget: u32) -> Evaluation<'_> {
        let l = &self.ledger;
        if l.open.get() == 0 {
            l.budget.set(budget);
            l.launches.set(0);
            l.account.borrow_mut().clear();
        }
        l.open.set(l.open.get() + 1);
        Evaluation { ledger: l }
    }

    /// Charges one launch of `op`'s phase `phase` to the open evaluation: refused, with the evaluation's account, past
    /// its budget.
    pub fn charge(&self, op: &'static str, phase: &'static str) -> Result<(), String> {
        let l = &self.ledger;
        let n = l.launches.get() + 1;
        l.launches.set(n);
        let mut account = l.account.borrow_mut();
        match account.iter_mut().find(|a| a.0 == op && a.1 == phase) {
            Some(a) => a.2 += 1,
            None => account.push((op, phase, 1)),
        }
        let budget = l.budget.get();
        if n > budget {
            let by: Vec<String> = account.iter().map(|(o, p, k)| format!("{o}.{p} {k}")).collect();
            return Err(format!("{op}: launch {n} of an evaluation whose budget is {budget} (0601): {}", by.join(", ")));
        }
        Ok(())
    }

    /// The launches the open evaluation, or the last, has made.
    pub fn launches(&self) -> u32 {
        self.ledger.launches.get()
    }

    /// Turns the validation mode on or off: while on, every operation's launch counts its items and its state reads
    /// into the work ledger (`take_work`): a twin's phase by phase, a device's kernels into one word a launch
    /// (`work_word`).
    pub fn validate(&mut self, on: bool) {
        if on && self.work.word.is_none() {
            self.work.word = Some(self.make(kind::WORK, 12));
        }
        self.work.on.set(on);
    }

    /// The validation mode's word for a device launch's state reads, set to 0 (none when the mode is off).
    pub(crate) fn work_word(&self) -> Result<Option<BlockId>, String> {
        // Zeroed by the launch's first kernel before its kernels add to it (AD-003 A4: `delta_work_reset`).
        Ok(self.work.word.filter(|_| self.validating()))
    }

    /// The state reads, the rows walked and the versions no fold had removed read (`unfolded`) a device launch's
    /// kernels counted into the validation mode's words.
    pub(crate) fn work_word_reads(&self, id: BlockId) -> Result<(u64, u64, u64), String> {
        // Its three counts' 12 bytes alone, from where the device left them.
        let r = self.read_range("the validation mode's count", id, BODY_AT, 12)?;
        let w = |k: usize| u64::from(u32::from_le_bytes(r.bytes()[4 * k..4 * k + 4].try_into().expect("4 bytes")));
        Ok((w(0), w(1), w(2)))
    }

    /// Whether the validation mode is on.
    pub fn validating(&self) -> bool {
        self.work.on.get()
    }

    /// The count a validating launch's state reads go into.
    pub(crate) fn state_reads(&self) -> &std::sync::atomic::AtomicU64 {
        &self.work.reads
    }

    /// The count a validating launch's walked rows go into (`gens::Table::walking`).
    pub(crate) fn state_walked(&self) -> &std::sync::atomic::AtomicU64 {
        &self.work.walked
    }

    /// The count a validating launch's reads of versions no fold has removed go into (`gens::Table::unfolding`).
    pub(crate) fn state_unfolded(&self) -> &std::sync::atomic::AtomicU64 {
        &self.work.unfolded
    }

    /// One turn of `op`'s phase `phase` (`Turn`).
    pub(crate) fn account(&self, op: &'static str, phase: &'static str, turn: Turn) {
        let Turn { first, items, reads, walked, stopped } = turn;
        let mut l = self.work.ledger.borrow_mut();
        let w = match l.iter().position(|w| w.op == op && w.phase == phase) {
            Some(i) => &mut l[i],
            None => {
                l.push(PhaseWork { op, phase, ..PhaseWork::default() });
                l.last_mut().expect("just pushed")
            }
        };
        w.launches += u64::from(first);
        w.turns += 1;
        w.items += items;
        w.reads += reads;
        w.walked += walked;
        w.stopped += u64::from(stopped);
        if items > 0 || walked > 0 {
            TURNS.with(|t| {
                if let Some(log) = t.borrow_mut().as_mut() {
                    log.push(TurnWork { op, phase, params: PARAMS.with(Cell::get), items, walked });
                }
            });
        }
    }

    /// The versions no fold had removed that a turn of `op`'s phase `phase` read (`PhaseWork::unfolded`).
    pub(crate) fn account_unfolded(&self, op: &'static str, phase: &'static str, unfolded: u64) {
        if unfolded == 0 {
            return;
        }
        let mut l = self.work.ledger.borrow_mut();
        match l.iter_mut().find(|w| w.op == op && w.phase == phase) {
            Some(w) => w.unfolded += unfolded,
            None => l.push(PhaseWork { op, phase, unfolded, ..PhaseWork::default() }),
        }
    }

    /// A phase's run's items, rows walked and versions unfolded moved to its stopped runs: the launch stopped at a
    /// capacity and runs again from its first phase (`op::drive`).
    pub(crate) fn stopped(&self, op: &'static str, phase: &'static str, items: u64, walked: u64, unfolded: u64) {
        if let Some(w) = self.work.ledger.borrow_mut().iter_mut().find(|w| w.op == op && w.phase == phase) {
            w.items -= items;
            w.walked -= walked;
            w.unfolded -= unfolded;
            w.stopped += 1;
        }
        TURNS.with(|t| {
            if let Some(log) = t.borrow_mut().as_mut()
                && let Some(i) = log.iter().rposition(|w| w.op == op && w.phase == phase && w.items == items && w.walked == walked)
            {
                log.remove(i);
            }
        });
    }

    /// The work ledger since it was last taken, by operation and phase in the order first run; emptied.
    pub fn take_work(&self) -> Vec<PhaseWork> {
        std::mem::take(&mut *self.work.ledger.borrow_mut())
    }

    /// The directory with its kept blocks' files in `folder` (`Placement::KeptFile`): one a block, named by its id.
    pub fn with_kept(self, folder: &Path) -> Directory {
        Directory { kept: Some(folder.to_path_buf()), ..self }
    }

    /// Where the directory keeps what lasts across processes: a kept file when it has a kept folder, else the run's
    /// memory (a test's directory, which keeps nothing).
    pub fn lasting(&self) -> u32 {
        if self.kept.is_some() { PLACE_KEPT } else { PLACE_RUN }
    }

    /// A block in the file at `path`, open and written in place across processes (a store's atoms, decision 0401):
    /// the file's block mapped as it lies when there is one (a load to its exact bytes, not a copy: 0353), else a new
    /// file of `reserve` bytes with a body of `body`. Whether it was made new.
    pub fn file_block(&mut self, path: &Path, kind: u32, body: usize, reserve: usize) -> Result<(BlockId, bool), String> {
        self.sweep();
        if path.exists() {
            let b = Block::map_file(path, kind, true).map_err(|e| format!("{}: {e}", path.display()))?;
            let b = Arc::new(b);
            let weak = Arc::downgrade(&b);
            self.entries.push(Entry { own: Own::Open(b), placed: RefCell::new(None), whole: RefCell::new(None), held: Vec::new(), sealed: Cell::new(0), used: Cell::new(None), begun: Cell::new(false), weak, body: body.max(8), file: None, cap: Cell::new(0), noted: Cell::new(0) });
            return Ok((BlockId(self.entries.len() as u32 - 1), false));
        }
        let b = Block::file(path, kind, reserve.max(BODY_AT + body + rerail_blocks::block::PAGE)).map_err(|e| format!("{}: {e}", path.display()))?;
        // Not the directory's to remove: a store's file outlives the block.
        Ok((self.adopt_new(b, body, None), true))
    }

    /// The directory with `slabs` its source of pinned slabs (`Placement::PinnedSlab`).
    pub fn with_slabs(self, slabs: Slabs) -> Directory {
        Directory { slabs: Some(slabs), ..self }
    }

    /// `make_room`, its memory where `place` says (P§12's placement): the run's own (anonymous), a kept file in the
    /// directory's folder, or a pinned slab from its source. Refused when the directory has no folder or no slab.
    pub fn make_placed(&mut self, place: u32, kind: u32, body: usize, room: usize) -> Result<BlockId, String> {
        let bytes = BODY_AT + body + room + rerail_blocks::block::PAGE;
        match place {
            PLACE_RUN => Ok(self.make_room(kind, body, room)),
            PLACE_KEPT => {
                self.sweep();
                let folder = self.kept.as_ref().ok_or("a kept file's block: the directory has no kept folder (with_kept)")?;
                let path = rerail_blocks::kept::trace_folder::block_path(folder, self.entries.len() as u32);
                let b = Block::file(&path, kind, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
                Ok(self.adopt_new(b, body, Some(path)))
            }
            PLACE_SLAB => {
                self.sweep();
                let slabs = self.slabs.as_ref().ok_or("a pinned slab's block: the directory has no slab source (with_slabs)")?;
                let backing = slabs(bytes).ok_or_else(|| format!("no pinned slab of {bytes} bytes free"))?;
                Ok(self.adopt_new(Block::over(kind, backing), body, None))
            }
            p => Err(format!("placement {p}")),
        }
    }

    /// Opens a trace's kept blocks from `folder` (`Placement::KeptFile`), each file mapped as it lies (a load to the
    /// exact bytes, not a copy: 0353), at the id its name gives, and each block's references from its own reference
    /// table. The directory keeps its blocks' files there from now on.
    pub fn open_kept(folder: &Path, kind: u32) -> Result<Directory, String> {
        const MAX_KEPT_BLOCK_ID: u32 = 1 << 20;
        let found = rerail_blocks::kept::trace_folder::blocks(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let max_id = found.iter().map(|&(id, _)| id).max();
        if let Some(id) = max_id
            && !rerail_blocks::TRUST_MAPPED
            && id >= MAX_KEPT_BLOCK_ID
        {
            return Err(format!("{}: kept block id {id} exceeds ceiling {MAX_KEPT_BLOCK_ID}", folder.display()));
        }
        let n = max_id.map_or(0, |id| id as usize + 1);
        let mut dir = Directory::default().with_kept(folder);
        dir.entries = (0..n).map(|_| Entry { own: Own::Released, placed: RefCell::new(None), whole: RefCell::new(None), held: Vec::new(), sealed: Cell::new(0), used: Cell::new(None), begun: Cell::new(false), weak: Weak::new(), body: 8, file: None, cap: Cell::new(0), noted: Cell::new(0) }).collect();
        for (id, p) in &found {
            let f = Block::open_file(p, kind)?;
            let e = &mut dir.entries[*id as usize];
            e.weak = Arc::downgrade(f.arc());
            e.own = Own::Frozen(f);
            e.file = Some(p.clone());
        }
        for (id, _) in &found {
            let Own::Frozen(f) = &dir.entries[*id as usize].own else { unreachable!("opened") };
            // Its references, A4's reference table as its writer wrote it (AD-003 A6).
            let to: Vec<BlockId> = gens::refs(f.bytes(0, f.used())).unwrap_or_default().iter().map(|r| BlockId(r.id)).collect(); // a block its writer gave no table refers to nothing
            for t in to {
                let Some(Own::Frozen(g)) = dir.entries.get(t.0 as usize).map(|e| &e.own) else {
                    return Err(format!("{}: block {id} refers to {t}, which is not kept there", folder.display()));
                };
                let g = g.clone();
                dir.entries[*id as usize].held.push((t, Held::Frozen(g)));
            }
        }
        Ok(dir)
    }

    /// The blocks the directory itself holds (not released).
    pub fn owned(&self) -> Vec<BlockId> {
        (0..self.entries.len() as u32).map(BlockId).filter(|id| !matches!(self.entries[id.0 as usize].own, Own::Released)).collect()
    }

    /// The first block `id` refers to (a delta's member below, AD-004): the directory's record, no read.
    pub fn below(&self, id: BlockId) -> Option<BlockId> {
        self.entries.get(id.0 as usize).and_then(|e| e.held.first()).map(|(b, _)| *b)
    }

    /// The frozen blocks no other block refers to: a kept trace's head among them.
    pub fn unreferred(&self) -> Vec<BlockId> {
        let referred: Vec<BlockId> = self.entries.iter().flat_map(|e| e.held.iter().map(|(r, _)| *r)).collect();
        (0..self.entries.len() as u32).map(BlockId).filter(|id| matches!(self.entries[id.0 as usize].own, Own::Frozen(_)) && !referred.contains(id)).collect()
    }

    fn adopt_new(&mut self, b: Block, body: usize, file: Option<PathBuf>) -> BlockId {
        assert_eq!(b.alloc(BODY_AT - gens::REFS_AT, 64), gens::REFS_AT, "a new block's first allocation is its reference table");
        assert_eq!(b.alloc(body.max(8), 64), BODY_AT, "and its body follows");
        // Its reference table, empty, written (explicit, never read from its memory: a chunk taken again holds an
        // earlier block's table at the same place). The operation that fills the block writes its own over it (AD-003
        // A4, `delta_refer`); its body is the filler's, handed over as it lies.
        // SAFETY: the table's bytes, just taken, the new block's alone.
        unsafe { std::ptr::copy_nonoverlapping(EMPTY_REFS.as_ptr(), b.base_ptr().add(gens::REFS_AT), EMPTY_REFS.len()) };
        let b = Arc::new(b);
        let weak = Arc::downgrade(&b);
        self.entries.push(Entry { own: Own::Open(b), placed: RefCell::new(None), whole: RefCell::new(None), held: Vec::new(), sealed: Cell::new(0), used: Cell::new(None), begun: Cell::new(false), weak, body: body.max(8), file, cap: Cell::new(0), noted: Cell::new(0) });
        BlockId(self.entries.len() as u32 - 1)
    }

    /// Adopts an existing open block (e.g., a main-engine `PlanBlock`, `LocalRel`, or `LocalOrderBlock`) into the
    /// directory with zero copies and without modifying its bytes, returning its `BlockId`.
    ///
    /// Unlike `make`, an adopted block does not reserve a `REFS_AT` table; `Directory::reach` follows only explicit
    /// `refer` edges, so operations may read and write the block's full layout in place through the descriptor table.
    pub fn adopt_open(&mut self, b: Arc<Block>) -> BlockId {
        self.sweep();
        let body = b.used().saturating_sub(BODY_AT);
        let weak = Arc::downgrade(&b);
        self.entries.push(Entry {
            own: Own::Open(b),
            placed: RefCell::new(None),
            whole: RefCell::new(None),
            held: Vec::new(),
            sealed: Cell::new(0),
            used: Cell::new(None),
            begun: Cell::new(false),
            weak,
            body,
            file: None,
            cap: Cell::new(0),
            noted: Cell::new(0),
        });
        BlockId(self.entries.len() as u32 - 1)
    }

    /// Adopts an existing frozen block (e.g., a main-engine `HeldRel` or `Slab`) into the directory with zero copies,
    /// returning its `BlockId`.
    pub fn adopt_frozen(&mut self, f: Frozen) -> BlockId {
        self.sweep();
        let body = f.arc().used().saturating_sub(BODY_AT);
        let weak = Arc::downgrade(f.arc());
        self.entries.push(Entry {
            own: Own::Frozen(f),
            placed: RefCell::new(None),
            whole: RefCell::new(None),
            held: Vec::new(),
            sealed: Cell::new(0),
            used: Cell::new(None),
            begun: Cell::new(false),
            weak,
            body,
            file: None,
            cap: Cell::new(0),
            noted: Cell::new(0),
        });
        BlockId(self.entries.len() as u32 - 1)
    }

    /// Block `id`'s body grown to `body` bytes, within its reservation, handed over as it lies: a runs block's,
    /// whose writer lays its arrays over the room the reservation gives (`runs_cap`), so that its freeze keeps them.
    pub fn grow_body(&mut self, id: BlockId, body: usize) -> Result<(), String> {
        let was = self.entry(id)?.body;
        if body > was {
            let b = self.block(id).ok_or_else(|| format!("{id} is held by nothing"))?;
            let at = b.try_alloc(body - was, 1).ok_or_else(|| format!("{id}'s body grown to {body} bytes: past its reservation"))?;
            if at != BODY_AT + was {
                return Err(format!("{id}'s body grown at {at}, not after its body"));
            }
            self.entries[id.0 as usize].body = body;
        }
        Ok(())
    }

    fn entry(&self, id: BlockId) -> Result<&Entry, String> {
        self.entries.get(id.0 as usize).ok_or_else(|| format!("no block {id}"))
    }

    /// Block `id`, while anything holds it: the directory, or a block that refers to it.
    pub fn block(&self, id: BlockId) -> Option<Arc<Block>> {
        let e = self.entries.get(id.0 as usize)?;
        match &e.own {
            Own::Open(b) => Some(b.clone()),
            Own::Frozen(f) => Some(f.arc().clone()),
            Own::Released => e.weak.upgrade(),
        }
    }

    /// Notes `v` of block `id`, the host's (`noted`).
    pub fn note(&self, id: BlockId, v: usize) {
        if let Some(e) = self.entries.get(id.0 as usize) {
            e.noted.set(v);
        }
    }

    /// Whether δ runs block `id` has been begun (by its first writer).
    pub fn begun(&self, id: BlockId) -> bool {
        self.entries.get(id.0 as usize).is_some_and(|e| e.begun.get())
    }

    /// δ runs block `id` begun by a launch this launch's params name its first writer (`op::with_begins`).
    pub(crate) fn set_begun(&self, id: BlockId) {
        if let Some(e) = self.entries.get(id.0 as usize) {
            e.begun.set(true);
        }
    }

    /// A δ runs block of rows of `shape` the host fills with its own inputs (AD-003 rule 4: the rows it originates),
    /// pinned to write: begun in that write when nothing has begun it, the host its first writer.
    pub fn runs_pin(&self, id: BlockId, shape: &rerail_blocks::layer::ShapeW, what: &'static str) -> Result<BlockPin, String> {
        let b = self.block(id).ok_or_else(|| format!("{what}: a runs block, held by nothing"))?;
        let mut w = pin_block(&b, what, true)?;
        if !self.begun(id) {
            let bytes = w.bytes_mut().expect("a write pin");
            rerail_blocks::layer::begin_runs(bytes, shape);
            // Its index cleared where its memory may hold earlier bytes (fresh memory reads zero as mapped).
            if b.holds_earlier() {
                rerail_blocks::layer::clear_runs_index(bytes);
            }
            self.set_begun(id);
        }
        Ok(w)
    }

    /// What `note` noted of block `id` (0: nothing).
    pub fn noted(&self, id: BlockId) -> usize {
        self.entries.get(id.0 as usize).map_or(0, |e| e.noted.get())
    }

    /// The blocks held now, in id order (the directory's own record, listed as it lies: nothing sorted).
    pub fn alive_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.entries.iter().enumerate().filter(|(_, e)| e.weak.strong_count() > 0).map(|(i, _)| BlockId(i as u32))
    }

    /// Whether block `id` is still held by anything.
    pub fn alive(&self, id: BlockId) -> bool {
        self.entries.get(id.0 as usize).is_some_and(|e| e.weak.strong_count() > 0)
    }

    pub fn is_frozen(&self, id: BlockId) -> bool {
        self.block(id).is_some_and(|b| !b.is_writable())
    }

    /// Whether block `id`'s bytes up to `end` are fixed: a frozen block (or one whose freeze waits for the batch's
    /// launches, AD-002: nothing writes it after them), or a slab's sealed rooms.
    pub fn is_fixed(&self, id: BlockId, end: usize) -> bool {
        self.is_frozen(id) || self.later.iter().any(|l| matches!(*l, Later::Freeze(b) if b == id)) || self.entries.get(id.0 as usize).is_some_and(|e| end <= e.sealed.get())
    }

    /// A slab with `need` bytes of room past its rooms, for a document's source and tape (the residency's slabs,
    /// `rerail_slabs`): the current one, else a new one, of `SLAB_BYTES` or the need, by the block policy
    /// (`alloc::block`, `Need::SLAB`: host memory, or a block the device reads where the run is bound to one). Many
    /// documents share a slab; each room in it is written once, then sealed (`seal`), and read in place by every
    /// reader, and by a reference, while the slab takes more.
    pub fn slab_room(&mut self, kind: u32, need: usize) -> Result<(BlockId, Arc<Block>), String> {
        if let Some(id) = self.slab {
            self.flush_for("slab_room", &[id])?;
        }
        if let Some(id) = self.slab
            && let Some(b) = self.block(id)
            && b.reserved().saturating_sub(b.used()) >= need
        {
            self.touch(id);
            return Ok((id, b));
        }
        self.sweep();
        let bytes = self.slab_room_bytes(need);
        self.residency.room_for(bytes)?;
        let need = rerail_blocks::alloc::Need { kind, bytes, writes: rerail_blocks::alloc::Writes::Once, device: rerail_blocks::alloc::Device::May, ..rerail_blocks::alloc::Need::SLAB };
        let b = rerail_blocks::alloc::block(&need)?;
        let id = self.adopt_new(b, 8, None);
        let b = self.block(id).expect("just made");
        self.entries[id.0 as usize].sealed.set(b.used());
        // The residency holds it, not the directory: retired, or dropped, it goes once no reader holds it.
        let e = &mut self.entries[id.0 as usize];
        let Own::Open(held) = std::mem::replace(&mut e.own, Own::Released) else { unreachable!("just made") };
        self.released.push(id);
        self.residency.hold(id, held);
        self.slab = Some(id);
        Ok((id, b))
    }

    /// The bytes a new slab for a room of `need` takes: `SLAB_BYTES` (or the directory's), or the need.
    pub fn slab_room_bytes(&self, need: usize) -> usize {
        let least = if self.slab_bytes == 0 { SLAB_BYTES } else { self.slab_bytes };
        least.max(BODY_AT + 8 + need + rerail_blocks::block::PAGE).next_multiple_of(rerail_blocks::block::PAGE)
    }

    /// Slab `id` used now (a document in it asked for): the last the residency retires.
    pub fn touch(&self, id: BlockId) {
        self.residency.touch(id);
    }

    /// A full execution ended: the residency drops every slab `DROP_AFTER` from now, unless another ends first.
    pub fn executed(&mut self) {
        self.residency.executed();
    }

    /// The residency's counts: slabs retired, and drops.
    pub fn residency(&self) -> (u64, u64) {
        self.residency.counts()
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// The directory with a residency of `bytes`, which drops all `after` an execution (a test's).
    pub fn with_residency(self, bytes: usize, after: std::time::Duration) -> Directory {
        Directory { residency: self.residency.limited(bytes, after), ..self }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// The directory with documents' slabs of `bytes` (a test's, to fill one in a few documents).
    pub fn with_slab_bytes(self, bytes: usize) -> Directory {
        Directory { slab_bytes: bytes, ..self }
    }

    /// The slabs alive: made by `slab_room`, and held by anything.
    pub fn slabs(&self) -> Vec<BlockId> {
        (0..self.entries.len() as u32).map(BlockId).filter(|&id| self.entries[id.0 as usize].sealed.get() > 0 && self.alive(id)).collect()
    }

    /// Seals slab `id`'s rooms written so far: fixed from now on.
    pub fn seal(&self, id: BlockId) -> Result<(), String> {
        self.flush_for("seal", &[id])?;
        let e = self.entry(id)?;
        if e.sealed.get() == 0 {
            return Err(format!("{id} is no slab"));
        }
        e.sealed.set(self.block(id).ok_or_else(|| format!("{id} is held by nothing"))?.used());
        Ok(())
    }

    /// The blocks `id` refers to.
    pub fn refs(&self, id: BlockId) -> Vec<BlockId> {
        let made = self.entries.get(id.0 as usize).map_or(Vec::new(), |e| e.held.iter().map(|(r, _)| *r).collect::<Vec<_>>());
        let later = self.later.iter().filter_map(|l| match *l {
            Later::Refer(f, t, _) | Later::Hold(f, t) if f == id => Some(t),
            _ => None,
        });
        made.into_iter().chain(later).collect()
    }

    /// Whether a host step on `ids` waits for the open batch (AD-002): one of them a queued launch uses, or a step
    /// already put off names.
    fn puts_off(&self, ids: &[BlockId]) -> bool {
        let touched = self.batch.borrow().as_ref().is_some_and(|b| !b.queued.is_empty() && ids.iter().any(|id| b.touched.contains(id)));
        touched || ids.iter().any(|&id| self.later.iter().any(|l| l.names(id)))
    }

    /// Whether a read of `ids` now would wait for the open batch: a queued launch writes one of them.
    pub fn waits(&self, ids: &[BlockId]) -> bool {
        self.puts_off(ids)
    }

    /// The bytes block `id` and every block it holds, by reference, reach: the directory's own record of what it
    /// made (a bound on the rows of a state at `id`, B2), nothing read from the blocks.
    pub fn held_bytes(&self, id: BlockId) -> usize {
        let (mut seen, mut todo, mut n) = (std::collections::HashSet::new(), vec![id], 0usize);
        while let Some(b) = todo.pop() {
            if !seen.insert(b) {
                continue;
            }
            n += self.block(b).map_or(0, |x| x.used());
            if let Some(e) = self.entries.get(b.0 as usize) {
                todo.extend(e.held.iter().map(|(r, _)| *r));
            }
        }
        n
    }

    /// The steps put off (AD-002) made, in order, once the batch is flushed: every one is made (a release among them),
    /// and the first refusal returned.
    pub fn make_put_off(&mut self) -> Result<(), String> {
        if self.later.is_empty() {
            return Ok(());
        }
        let mut err = crate::op::flush(self).err();
        for l in std::mem::take(&mut self.later) {
            let r = match l {
                Later::Freeze(id) => self.freeze(id),
                Later::Refer(from, to, at) => self.refer(from, to, at),
                Later::Hold(from, to) => self.hold(from, to),
                Later::Release(id) => {
                    self.release(id);
                    Ok(())
                }
            };
            if let Err(e) = r {
                err.get_or_insert(e);
            }
        }
        err.map_or(Ok(()), Err)
    }

    /// Block `id`'s body used `bytes` as a launch that wrote it ended (its meter's `sealed`: AD-003 A4).
    pub(crate) fn sealed_at(&self, id: BlockId, bytes: usize) {
        if let Some(e) = self.entries.get(id.0 as usize) {
            e.used.set(Some(bytes));
        }
    }

    /// Block `id`'s body bytes as its last writer's seal reported them (`sealed_at`), within its body: none before an
    /// operation wrote it.
    pub fn sealed_len(&self, id: BlockId) -> Option<usize> {
        self.entries.get(id.0 as usize).and_then(|e| e.used.get().map(|u| u.min(e.body)))
    }

    /// Block `from` refers to what lies at `at` in block `to` from now on (O§2: by block id and offset): `to` held
    /// while `from` is. Refused for a `to` whose bytes at `at` are not fixed (a block not frozen, or a slab's room not
    /// sealed), or a `from` that is frozen. The directory's side alone (AD-003 A4): `from`'s reference table is
    /// written where `from` lies, by the operation that fills it (its header phase: a `REFERS` row), or by `refs`
    /// (`Runner::refer`) for a block no operation fills.
    pub fn refer(&mut self, from: BlockId, to: BlockId, at: usize) -> Result<(), String> {
        if self.block(to).is_none() {
            return Err(format!("a reference to {to}, which nothing holds"));
        }
        // A reference from a block a queued launch writes (or a step put off names) is held once the batch is done,
        // in order (AD-002); its table names it meanwhile, written by a launch queued before, so a launch reaches the
        // block it refers to. Nothing holds `to` meanwhile: its release, a step that names it, waits too.
        if self.puts_off(&[from]) {
            self.later.push(Later::Refer(from, to, at));
            return Ok(());
        }
        if !self.is_fixed(to, at + 1) {
            return Err(format!("a reference from {from} to {to}, a block not frozen"));
        }
        let Own::Open(_) = &self.entry(from)?.own else {
            return Err(format!("a reference from {from}, a block frozen: its references are written while it is open"));
        };
        if self.entry(from)?.held.len() == gens::MAX_REFS {
            return Err(format!("{from}: a block refers to at most {} blocks", gens::MAX_REFS));
        }
        if u32::try_from(at).is_err() {
            return Err(format!("a reference from {from} to {to} at {at}, past 32 bits"));
        }
        // A `to` a queued launch writes, or whose freeze waits, is held once the batch is done (AD-002).
        if self.puts_off(&[to]) {
            self.later.push(Later::Hold(from, to));
            return Ok(());
        }
        self.hold(from, to)
    }

    /// Block `from` names block `to` (AD-003 B7): a relation in `from` names it by id, its readers resolve it through the
    /// launch's descriptor table, so a launch that reaches `from` reaches `to`, held while `from` is. The directory's
    /// own record, beyond the references a block's table holds (no bound of `MAX_REFS`, no table written): for a block
    /// never kept, whose relation's rows name the blocks a run's operations write them from.
    pub fn name(&mut self, from: BlockId, to: BlockId) -> Result<(), String> {
        if self.block(to).is_none() {
            return Err(format!("{from} names {to}, which nothing holds"));
        }
        if from == to || self.refs(from).contains(&to) {
            return Ok(());
        }
        // A `to` a queued launch writes, or whose freeze waits, is held once the batch is done (AD-002).
        if self.puts_off(&[to]) {
            self.later.push(Later::Hold(from, to));
            return Ok(());
        }
        if !self.is_fixed(to, BODY_AT + 1) {
            return Err(format!("{from} names {to}, a block not frozen"));
        }
        self.hold(from, to)
    }

    /// Block `from` holds block `to`, which it refers to, while it is held.
    fn hold(&mut self, from: BlockId, to: BlockId) -> Result<(), String> {
        let target = self.block(to).ok_or_else(|| format!("a reference to {to}, which nothing holds"))?;
        let held = match &self.entry(to)?.own {
            Own::Frozen(f) => Held::Frozen(f.clone()),
            _ if target.is_writable() => Held::Slab(target),
            _ => self.entries.iter().flat_map(|e| &e.held).find(|(r, _)| *r == to).map(|(_, f)| f.clone()).expect("a frozen block held"),
        };
        self.entries[from.0 as usize].held.push((to, held));
        Ok(())
    }

    /// Freezes block `id`: its body trimmed to the length its writer left in its first word, then read-only. Refused
    /// while anything else holds it (a pin, a region).
    pub fn freeze(&mut self, id: BlockId) -> Result<(), String> {
        // A block a queued launch writes is frozen once the batch is done (AD-002): it is read meanwhile as it lies.
        // Its own hold of a block it refers to, waiting, does not keep it open: the hold is made on it frozen.
        let waits = self.batch.borrow().as_ref().is_some_and(|b| !b.queued.is_empty() && b.touched.contains(&id))
            || self.later.iter().any(|l| l.names(id) && !matches!(*l, Later::Hold(f, _) if f == id));
        if waits {
            self.later.push(Later::Freeze(id));
            return Ok(());
        }
        self.flush_for("freeze", &[id])?;
        let body = self.entry(id)?.body;
        // The body's length its last writer reported (AD-003 A4: the launch's seal, read back with its meter); a block
        // no operation wrote keeps its body whole.
        let written = self.entry(id)?.used.get().unwrap_or(body).max(8);
        {
            let b = self.block(id).ok_or_else(|| format!("{id} is held by nothing"))?;
            if b.is_host_stale() && b.is_file() {
                // A kept block's file is the host's: its bytes come back whole.
                self.to_host("freeze", id);
            }
        }
        // Its copies in device domains are carried to the frozen block's region (0440 §7.2: a frozen version's
        // replicas are never invalidated), so a frozen layer is not brought back to be frozen, nor sent again.
        let carried = self.entries[id.0 as usize].placed.borrow_mut().take().map(|w| w.region().carry());
        let e = &mut self.entries[id.0 as usize];
        // Its open region goes: a frozen block's is its own.
        e.whole.borrow_mut().take();
        let Own::Open(b) = std::mem::replace(&mut e.own, Own::Released) else {
            return Err(format!("{id} is not open"));
        };
        let b = match Arc::try_unwrap(b) {
            Ok(b) => b,
            Err(b) => {
                e.own = Own::Open(b);
                return Err(format!("a freeze of {id} while it is in use"));
            }
        };
        let used = written.min(body);
        b.shrink_last(BODY_AT, body, used);
        let f = b.freeze();
        if let Some(c) = carried {
            let w = rerail_blocks::region::whole(f.arc());
            w.region().adopt(c);
            *e.placed.borrow_mut() = Some(w);
        }
        e.weak = Arc::downgrade(f.arc());
        e.own = Own::Frozen(f);
        Ok(())
    }

    /// Places block `id` in memory domain `domain` (a discrete GPU's, 1 and up; decision 0440 §7.2: "replicas by the
    /// directory"): `mirror` holds its copy there, brought to the latest version before a kernel there reads it, and
    /// back to the host after one writes it (`Region::sync_host`). The directory keeps the block's region, and so
    /// the replica, until the block is frozen or let go. Refused when the block has one there already.
    pub fn replicate(&mut self, id: BlockId, domain: u32, mirror: Box<dyn rerail_blocks::region::Mirror>) -> Result<(), String> {
        let b = self.block(id).ok_or_else(|| format!("a replica of {id}, which nothing holds"))?;
        if domain == 0 || rerail_blocks::region::whole(&b).region().has_copy_in(domain) {
            return Err(format!("a replica of {id} in domain {domain}: the host's, or one it has"));
        }
        self.place(id, domain, mirror)
    }

    /// Whether block `id` has a copy in memory domain `domain` (the host's, 0, always).
    pub fn has_copy_in(&self, id: BlockId, domain: u32) -> bool {
        domain == 0 || self.block(id).is_some_and(|b| rerail_blocks::region::whole(&b).region().has_copy_in(domain))
    }

    /// Places block `id` in memory domain `domain` with `mirror` its copy there, as a launch in that domain reaches it
    /// (AD-003's residency: a block a device writes is born in its memory, and one it reads is brought there once
    /// a version). The directory keeps the region, and so the copy, while it keeps the block; a freeze carries it.
    pub fn place(&self, id: BlockId, domain: u32, mirror: Box<dyn rerail_blocks::region::Mirror>) -> Result<(), String> {
        let e = self.entries.get(id.0 as usize).ok_or_else(|| format!("a replica of {id}, which the directory never made"))?;
        let b = self.block(id).ok_or_else(|| format!("a replica of {id}, which nothing holds"))?;
        let w = rerail_blocks::region::whole(&b);
        if domain == 0 {
            return Err(format!("a replica of {id} in the host's memory"));
        }
        if !w.region().has_copy_in(domain) {
            w.region().mirror_in(domain, mirror);
            let (n, bytes) = self.placings.get();
            self.placings.set((n + 1, bytes + self.capacity(id) as u64));
            self.resident.borrow_mut().push((id, self.capacity(id) as u64, 0));
            self.reached(id);
        }
        *e.placed.borrow_mut() = Some(w);
        Ok(())
    }

    /// The directory with a budget of `bytes` for the copies in a device's domain (AD-003's R6; 0440 §7.3: the least
    /// of the run's bound and the card's memory): placing one past it evicts the copies least recently reached first,
    /// and fails naming the budget when none can go.
    pub fn with_device_budget(self, bytes: u64) -> Directory {
        Directory { budget: Some(bytes), ..self }
    }

    /// The copies evicted past the budget so far, and their bytes.
    pub fn evicted(&self) -> (u64, u64) {
        self.evictions.get()
    }

    /// Block `id`'s copy marked as reached by a launch now: the last to go when room is made.
    pub fn reached(&self, id: BlockId) {
        let now = self.clock.get() + 1;
        self.clock.set(now);
        if let Some(r) = self.resident.borrow_mut().iter_mut().find(|r| r.0 == id) {
            r.2 = now;
        }
    }

    /// Room for a copy of `len` bytes in device domain `domain` within the budget: the copies least recently reached
    /// go first, none of `keep` (the launch's own blocks) and none in use. A copy that alone holds its block's latest
    /// version comes to the host first, a move counted. Fails, naming the budget, when no copy can go.
    pub fn reserve_room(&self, domain: u32, len: usize, keep: &[BlockId]) -> Result<(), String> {
        let Some(budget) = self.budget else { return Ok(()) };
        // Copies whose block is gone hold nothing now.
        self.resident.borrow_mut().retain(|r| self.entries.get(r.0.0 as usize).is_some_and(|e| e.placed.borrow().is_some()));
        loop {
            let held: u64 = self.resident.borrow().iter().map(|r| r.1).sum();
            if held + len as u64 <= budget {
                return Ok(());
            }
            // The copy reached longest ago goes first: each turn takes the oldest not tried (no sort: the host never
            // sorts), a copy still in use after its launches are done passed over.
            let mut tried: Vec<BlockId> = Vec::new();
            let mut freed = false;
            loop {
                let oldest = self.resident.borrow().iter().filter(|r| !keep.contains(&r.0) && !tried.contains(&r.0)).min_by_key(|r| r.2).map(|r| r.0);
                let Some(id) = oldest else { break };
                tried.push(id);
                let e = &self.entries[id.0 as usize];
                let Some(w) = e.placed.borrow().clone() else { continue };
                // A copy a queued launch uses goes once the batch's launches are done.
                if w.region().drop_copy_ready().is_err() {
                    self.flush_for("room in a device domain", &[id])?;
                }
                let Ok(moved) = w.region().drop_copy(domain) else { continue };
                self.count_move("eviction", moved);
                if w.region().copy_domains().is_empty() {
                    *e.placed.borrow_mut() = None;
                }
                let mut r = self.resident.borrow_mut();
                let bytes = r.iter().find(|r| r.0 == id).map_or(0, |r| r.1);
                r.retain(|r| r.0 != id);
                let (n, b) = self.evictions.get();
                self.evictions.set((n + 1, b + bytes));
                freed = true;
                break;
            }
            if !freed {
                return Err(format!("a copy of {len} bytes in device domain {domain}: past its budget of {budget} bytes ({held} held, none free to go)"));
            }
        }
    }

    /// The copies placed in device domains so far, and their bytes when placed (each its block's capacity, `place`).
    pub fn placings(&self) -> (u64, u64) {
        self.placings.get()
    }

    /// Brings block `id`'s latest bytes to the host for a host use of them (a CPU-placed launch, a host read): only a
    /// block whose host bytes are behind a device's copy moves, counted (`moved`).
    /// A block a device holds the latest of comes back whole, all its copy holds, for a read too: a block's own
    /// structures may lie past what its kernels claim (an operator's cache, its entries at its own cursor), and its
    /// host readers read them there. Until those claim their bytes, its used bytes are not all a read reads.
    fn to_host(&self, op: &'static str, id: BlockId) {
        let Some(w) = self.entries.get(id.0 as usize).and_then(|e| e.placed.borrow().clone()) else { return };
        // Nothing behind (a device's write still queued is the pin's to refuse): nothing moves.
        if w.region().owner() == 0 {
            return;
        }
        let n = w.region().sync_host();
        self.count_move(op, n);
    }

    /// A move of `bytes` to the host for host use `op`, counted in all and by the use that named it.
    fn count_move(&self, op: &'static str, bytes: usize) {
        if bytes > 0 {
            let (n, b) = self.moved.get();
            self.moved.set((n + 1, b + bytes as u64));
            let mut by = self.moves_by.borrow_mut();
            match by.iter_mut().find(|m| m.0 == op) {
                Some(m) => {
                    m.1 += 1;
                    m.2 += bytes as u64;
                }
                None => by.push((op, 1, bytes as u64)),
            }
        }
    }

    /// The moves to the host so far, and their bytes (AD-003's residency: what reads on the host still cost).
    pub fn moved(&self) -> (u64, u64) {
        self.moved.get()
    }

    /// The moves to the host so far by the host use that named them (an operation placed on the host, a read, a
    /// freeze's length word, an eviction), each its moves and bytes, in the order each first moved: the host reads the
    /// B steps of AD-003 remove, one by one.
    pub fn moves_by_use(&self) -> Vec<(&'static str, u64, u64)> {
        self.moves_by.borrow().clone()
    }

    /// The blocks made in a device's memory (`with_memory`) so far.
    pub fn made_in_memory(&self) -> u64 {
        self.in_memory.get()
    }

    /// The host's range reads of blocks so far (`read_range`), by what read them: the words a run reads back to
    /// decide (C11).
    pub fn range_reads(&self) -> Vec<(&'static str, u64)> {
        self.range_reads.borrow().clone()
    }

    /// Bytes `at..at + len` of block `id`, read on the host: only that range comes from a device that holds the
    /// block's latest version (a result code: the user, 2026-11-30, "It needs to be possible to read back only a part
    /// of a block to the host"). The rest of the block stays where it lies.
    pub fn read_range(&self, op: &'static str, id: BlockId, at: usize, len: usize) -> Result<rerail_blocks::region::RangePin, String> {
        self.flush_for(op, &[id])?;
        {
            let mut r = self.range_reads.borrow_mut();
            match r.iter_mut().find(|e| e.0 == op) {
                Some(e) => e.1 += 1,
                None => r.push((op, 1)),
            }
        }
        let b = self.block(id).ok_or_else(|| format!("{op}: {id} is held by nothing"))?;
        if b.is_host_stale() {
            let n = rerail_blocks::region::whole(&b).region().sync_host_range(at, len);
            self.count_move(op, n);
        }
        rerail_blocks::region::pin_range(&b, op, at, len).map_err(|e| format!("{op}: {e}"))
    }

    /// The `N` words at `at` of block `id`, read on the host by one range read (`read_range`): a control's or a
    /// header's words, and nothing else of the block.
    pub fn words<const N: usize>(&self, op: &'static str, id: BlockId, at: usize) -> Result<[u64; N], String> {
        let r = self.read_range(op, id, at, 8 * N)?;
        let b = r.bytes();
        Ok(std::array::from_fn(|i| u64::from_le_bytes(b[8 * i..8 * i + 8].try_into().expect("a word"))))
    }

    /// Lets the directory's own handle of `id` go: it lives on while a block refers to it, or a launch reads it.
    pub fn release(&mut self, id: BlockId) {
        if self.later.iter().any(|l| l.names(id)) {
            self.later.push(Later::Release(id));
            return;
        }
        if let Some(e) = self.entries.get_mut(id.0 as usize) {
            e.own = Own::Released;
            e.whole.borrow_mut().take();
            self.released.push(id);
        }
        // Its copies go with its last holder (`sweep`): a check or a queued launch that still holds it may read what
        // only a device's copy has (a launch's writes not yet brought to the host).
        self.sweep();
    }

    /// Lets go of the references of every block that is gone: a block's references live as long as it does, so a
    /// generation another refers to lives until its referrer is gone (rolled up, and no reader holds it). Repeated
    /// until nothing more goes: a chain goes at once.
    pub fn sweep(&mut self) {
        loop {
            let mut gone = false;
            let mut left = Vec::with_capacity(self.released.len());
            for id in std::mem::take(&mut self.released) {
                let e = &mut self.entries[id.0 as usize];
                if !matches!(e.own, Own::Released) {
                    continue;
                }
                if e.weak.strong_count() != 0 {
                    left.push(id);
                    continue;
                }
                {
                    *e.placed.borrow_mut() = None;
                    // A kept block gone: its file too (the trace's folder holds the blocks it reaches, and no others).
                    if let Some(p) = e.file.take() {
                        let _ = rerail_blocks::kept::trace_folder::remove_block(&p);
                    }
                    if !e.held.is_empty() {
                        e.held.clear();
                        gone = true;
                    }
                }
            }
            // A block whose referrer went may be gone now: those left are visited again.
            self.released = left;
            if !gone {
                return;
            }
        }
    }

    /// `ids` and every block they refer to, transitively, each once, in the order reached (the host orders nothing:
    /// a launch's descriptor table is the table's to order, `gens::write_table`).
    pub fn reach(&self, ids: &[BlockId]) -> Vec<BlockId> {
        let mut seen: Vec<BlockId> = Vec::new();
        let mut met: std::collections::HashSet<BlockId> = std::collections::HashSet::with_capacity(ids.len() * 2);
        let mut todo: Vec<BlockId> = ids.to_vec();
        while let Some(id) = todo.pop() {
            if !met.insert(id) {
                continue;
            }
            seen.push(id);
            todo.extend(self.refs(id));
        }
        seen
    }

    /// How many of a kernel's slots a launch on `ids` takes, before it is pinned: the descriptors of the blocks it
    /// reaches (`reach`), each once, as `Launch::slots_taken` counts them (decision 0749).
    pub fn slots_reached(&self, ids: &[BlockId]) -> usize {
        let mut ds: Vec<u64> = Vec::new(); // The host's count of descriptors
        for id in self.reach(ids) {
            if let Some(d) = self.block(id).and_then(|b| rerail_blocks::descriptor::of_address(b.base_ptr() as usize)).map(|r| r >> 32)
                && !ds.contains(&d)
            {
                ds.push(d);
            }
        }
        ds.len()
    }

    /// Pins a launch of `op` on `slots`, each by `(id, write)`: every slot by its mode, every block they refer to
    /// (transitively) to read, and the CPU's descriptor table of those. Refused, with nothing left pinned, on any
    /// conflict or a block nothing holds.
    pub fn launch(&self, op: &'static str, slots: &[(BlockId, bool)]) -> Result<Launch, String> {
        self.pin(op, slots, &[])
    }

    /// A launch that reads `ids` and every block they refer to, all in its descriptor table (`Launch::block`,
    /// `Launch::table`): how the host's tests and the executor's few control reads read a block, pinned like any.
    pub fn read(&self, op: &'static str, ids: &[BlockId]) -> Result<Launch, String> {
        self.pin(op, &[], ids)
    }

    /// A device launch queued in the open batch (AD-001): its slots and every block it reaches pinned as `launch`'s,
    /// behind the batch's queued GPU uses of them (`pin_block_queued`), and recorded as the batch's.
    pub(crate) fn launch_queued(&self, op: &'static str, slots: &[(BlockId, bool)]) -> Result<Launch, String> {
        let l = self.pin_as(op, slots, &[], Pins::Queued)?;
        if let Some(b) = self.batch.borrow_mut().as_mut() {
            b.touched.extend(l.ids.iter().copied());
        }
        Ok(l)
    }

    /// Opens a batch on `device` (AD-001): from now on its UKL launches are queued into one command, flushed when the
    /// host reaches a block one of them uses, and at `close_batch`.
    pub fn open_batch(&self, device: std::rc::Rc<dyn crate::op::Kernels>) {
        let mut b = self.batch.borrow_mut();
        if b.is_none() {
            *b = Some(Batch { device, queued: Vec::new(), touched: Default::default(), checks: Vec::new() });
        }
    }

    /// Flushes the open batch, makes the steps it put off (AD-002), and closes it.
    pub fn close_batch(&mut self) -> Result<(), String> {
        let r = crate::op::flush(self);
        let settled = self.make_put_off();
        *self.batch.borrow_mut() = None;
        r.and(settled)
    }

    /// `check` of what the launches queued so far wrote (AD-002): run when they are done, at the open batch's flush,
    /// or now with none queued. Its `Err` is the flush's.
    pub fn check_after(&self, check: Check) -> Result<(), String> {
        {
            let mut b = self.batch.borrow_mut();
            if let Some(b) = b.as_mut().filter(|b| !b.queued.is_empty()) {
                let at = b.queued.len();
                b.checks.push((at, check));
                return Ok(());
            }
        }
        check(self)
    }

    /// Whether a check made now waits for the open batch (`check_after`): a launch is queued.
    pub fn puts_checks_off(&self) -> bool {
        self.batch.borrow().as_ref().is_some_and(|b| !b.queued.is_empty())
    }

    /// Adds rows read and written to the late work, a check's (AD-002).
    pub fn add_late(&self, read: u64, written: u64) {
        let (r, w) = self.late.get();
        self.late.set((r + read, w + written));
    }

    /// The late work's rows read and written, taken.
    pub fn take_late(&self) -> (u64, u64) {
        self.late.replace((0, 0))
    }

    /// The open batch's checks of the launches before `done` (all, with `None`), taken in order.
    pub(crate) fn take_checks(&self, done: Option<usize>) -> Vec<Check> {
        let mut b = self.batch.borrow_mut();
        let Some(b) = b.as_mut() else { return Vec::new() };
        let n = done.map_or(b.checks.len(), |d| b.checks.iter().take_while(|c| c.0 <= d).count());
        b.checks.drain(..n).map(|c| c.1).collect()
    }

    /// The open batch's device, when one is open and the launch may queue (the validation mode runs each alone).
    pub(crate) fn batching(&self) -> Option<std::rc::Rc<dyn crate::op::Kernels>> {
        if self.validating() {
            return None;
        }
        self.batch.borrow().as_ref().map(|b| std::rc::Rc::clone(&b.device))
    }

    /// Keeps a queued launch's record in the open batch.
    /// Queues launch `q` in the open batch, which then holds the blocks it reaches (`ids`) as touched: a flush between
    /// its pins and its queueing forgot them.
    pub(crate) fn queue(&self, q: crate::op::Queued, ids: &[BlockId]) {
        let mut b = self.batch.borrow_mut();
        let b = b.as_mut().expect("a batch open");
        b.touched.extend(ids.iter().copied());
        b.queued.push(q);
    }

    /// The open batch's queued launches, taken (the batch stays open, empty), with its device.
    pub(crate) fn take_queued(&self) -> Option<(std::rc::Rc<dyn crate::op::Kernels>, Vec<crate::op::Queued>)> {
        let mut b = self.batch.borrow_mut();
        let b = b.as_mut()?;
        b.touched.clear();
        Some((std::rc::Rc::clone(&b.device), std::mem::take(&mut b.queued)))
    }

    /// The open batch flushed when a queued launch uses one of `ids`: the host reaches them after (`why`: the host
    /// operation or the launch reaching them, logged under `RERAIL_KERNEL_TIMES`: each a host point of the run).
    pub fn flush_for(&self, why: &str, ids: &[BlockId]) -> Result<(), String> {
        // A frozen block no launch writes: a queued launch that reaches it only reads it, and its bytes are read as
        // they lie with no wait (AD-002).
        let due = self.batch.borrow().as_ref().is_some_and(|b| !b.queued.is_empty() && ids.iter().any(|id| b.touched.contains(id) && !self.is_frozen(*id)));
        if !due {
            return Ok(());
        }
        if std::env::var_os("RERAIL_KERNEL_TIMES").is_some() {
            let b = self.batch.borrow();
            let names: Vec<&str> = b.as_ref().map_or(Vec::new(), |b| b.queued.iter().map(|q| q.name()).collect());
            eprintln!("delta-flush by {why}: {}", names.join(", "));
        }
        crate::op::flush(self)
    }

    fn pin(&self, op: &'static str, slots: &[(BlockId, bool)], read: &[BlockId]) -> Result<Launch, String> {
        self.pin_as(op, slots, read, Pins::Host)
    }

    /// A device launch run now, alone (not queued: the validation mode's, or with no batch open): pinned as
    /// `launch`'s, but for the device, so no block's bytes come to the host for it (AD-003's residency).
    pub(crate) fn launch_device(&self, op: &'static str, slots: &[(BlockId, bool)]) -> Result<Launch, String> {
        self.pin_as(op, slots, &[], Pins::Device)
    }

    fn pin_as(&self, op: &'static str, slots: &[(BlockId, bool)], read: &[BlockId], how: Pins) -> Result<Launch, String> {
        let queued = how == Pins::Queued;
        // Every block the launch can reach, its slots among them (O§2), each a row. A slot pinned to write is its
        // pin's row alone; every other block is pinned to read here (a slot read is pinned to read twice: a reader
        // beside a reader). The host reaching a block a queued launch uses waits for the batch (AD-001).
        let from: Vec<BlockId> = slots.iter().map(|s| s.0).chain(read.iter().copied()).collect();
        let all = self.reach(&from);
        // A slot written: its used bytes are its writer's next report (the launch's seal), none until then.
        for &(id, _) in slots.iter().filter(|s| s.1) {
            if let Some(e) = self.entries.get(id.0 as usize) {
                e.used.set(None);
            }
        }
        if !queued {
            self.flush_for(op, &all)?;
        }
        if how == Pins::Host {
            // A host use reads the host's bytes: a block a device holds the latest of comes back, counted.
            for &id in &all {
                self.to_host(op, id);
            }
        }
        // Each block's region kept from its first pin (`keep_whole`).
        for &id in &all {
            self.keep_whole(id);
        }
        // A device's pins are its uses' (`pin_block_queued`): its bytes need not be the host's.
        let pin_one = |b: &Arc<Block>, write: bool| if how == Pins::Host { pin_block(b, op, write) } else { rerail_blocks::region::pin_block_queued(b, op, write) };
        let mut pins = Vec::with_capacity(slots.len());
        for (i, &(id, write)) in slots.iter().enumerate() {
            let b = self.block(id).ok_or_else(|| format!("{op} could not start: slot {i}: {id} is held by nothing"))?;
            pins.push(pin_one(&b, write).map_err(|e| format!("{op} could not start: slot {i} ({id}): {e}"))?);
        }
        let ids = all.clone();
        let mut reach = Vec::with_capacity(all.len());
        let mut rows = Vec::with_capacity(all.len());
        let mut written = Vec::new();
        for id in all {
            let b = self.block(id).ok_or_else(|| format!("{op} could not start: {id}, referred to, is held by nothing"))?;
            if let Some(k) = slots.iter().position(|s| s.0 == id && s.1) {
                let p = &pins[k];
                rows.push(Desc { id: id.0, kind: b.header().kind, version: p.version(), addr: p.addr() as u64, len: p.len() as u64 });
                written.push(p.addr() as u64);
                continue;
            }
            let p = pin_one(&b, false).map_err(|e| format!("{op} could not start: {id}, reached: {e}"))?;
            rows.push(Desc { id: id.0, kind: b.header().kind, version: p.version(), addr: p.addr() as u64, len: p.len() as u64 });
            reach.push(p);
        }
        // The table: a block of its own (one no launch holds now, kept from an earlier launch), written, then read by
        // the launch.
        let (table, at) = self.table_block(gens::table_bytes(&rows));
        {
            let mut w = pin_block(&table, "descriptor table", true).expect("a new block is unused");
            gens::write_table(&mut w.bytes_mut().expect("a write pin")[at..], &rows);
        }
        let table_pin = pin_block(&table, op, false).expect("the table is the launch's");
        Ok(Launch { slots: pins, reach, written, table: table_pin, at, read: read.to_vec(), ids })
    }
}

impl Directory {
    /// Block `id`'s whole region kept in its entry while the directory holds the block (open or frozen), so that its
    /// pins find it (`region::whole`) and do not make it again each launch; it goes when the directory lets the block
    /// go (`release`), or freezes it.
    fn keep_whole(&self, id: BlockId) {
        let Some(e) = self.entries.get(id.0 as usize) else { return };
        if e.whole.borrow().is_some() {
            return;
        }
        let b = match &e.own {
            Own::Open(b) => Arc::clone(b),
            Own::Frozen(f) => Arc::clone(f.arc()),
            Own::Released => return,
        };
        *e.whole.borrow_mut() = Some(rerail_blocks::region::whole(&b));
    }

    /// A block for a launch's descriptor table of `bytes`, and where the table starts in it: the smallest kept one no
    /// launch holds that has room (none holds it: its only reference is the directory's), else a new one (its room
    /// `bytes` to the next power of two, kept while fewer than `TABLES` are). A table's block is made and let go once a
    /// run, not once a launch: a launch's cost is its rows, not a mapping of its own.
    fn table_block(&self, bytes: usize) -> (Arc<Block>, usize) {
        let mut kept = self.tables.borrow_mut();
        if let Some(t) = kept.iter().filter(|t| Arc::strong_count(&t.0) == 1 && t.2 >= bytes).min_by_key(|t| t.2) {
            return (Arc::clone(&t.0), t.1);
        }
        let room = bytes.next_power_of_two().max(4096);
        let table = Arc::new(Block::anon(kind::DESC, BODY_AT + room + rerail_blocks::block::PAGE));
        let at = table.alloc(room, 64);
        if kept.len() < TABLES {
            kept.push((Arc::clone(&table), at, room));
        } else if let Some(k) = kept.iter().position(|t| Arc::strong_count(&t.0) == 1 && t.2 < room) {
            kept[k] = (Arc::clone(&table), at, room);
        }
        (table, at)
    }
}

impl Launch {
    /// Every block it pins, by id: its slots and the blocks they reach.
    pub fn ids(&self) -> &[BlockId] {
        &self.ids
    }

    /// How many of a kernel's slots its blocks take on a device (`gens::slots_taken`): past
    /// `descriptor::BLOCK_SLOTS` it cannot be bound, and runs as narrower launches (`op::execute`, decision 0749).
    pub fn slots_taken(&self) -> usize {
        rerail_blocks::gens::slots_taken(self.table().rows(), &self.pins())
    }

    /// Every block the launch pins, its slots and the blocks they reach: what its descriptor table's rows name, for
    /// its table on a device (`gens::device_table`, E2), which the caller makes on the device it launches on.
    pub fn pins(&self) -> Vec<&BlockPin> {
        self.slots.iter().chain(&self.reach).collect()
    }

    /// Hands the launch to the device (E1, Operations §2: "every slot pinned from the operation's signature when it
    /// starts"; a GPU use pinned until its fence completes): each slot by its mode and each block it reaches to read
    /// become GPU uses by `op` on `fence`, in memory domain `domain` (0: the host's, read in place; 1 and up, a
    /// discrete GPU's, each block's replica there, `Directory::replicate`). Until `fence` completes no CPU use and no
    /// conflicting GPU use of them can begin, and they are not freed. Refused, the launch given back as it was, when
    /// a block has no copy in `domain`. The CPU's descriptor table goes: the device reads its own (`DeviceTable`,
    /// handed to the fence first).
    pub fn to_fence(self, fence: &Arc<Fence>, op: &'static str, domain: u32) -> Result<(), Box<(Launch, String)>> {
        if let Some(p) = self.slots.iter().chain(&self.reach).find(|p| !p.has_copy_in(domain)) {
            let e = format!("{op} on domain {domain}: a block at {:#x} it reaches has no replica there (Directory::replicate)", p.addr());
            return Err(Box::new((self, e)));
        }
        // The launch's pins exclude every conflicting use since it started (a CPU write, a GPU write of another
        // domain), and each has its copy in `domain`: no handoff can be refused now.
        for p in self.slots.into_iter().chain(self.reach) {
            p.to_fence(fence, op, domain).unwrap_or_else(|(_, e)| panic!("a launch's handoff refused after its checks: {e}"));
        }
        Ok(())
    }
}

/// A launch's pins: its slots', the blocks they refer to, and its descriptor table's. Dropping it lets every one go.
pub struct Launch {
    pub slots: Vec<BlockPin>,
    reach: Vec<BlockPin>,
    /// The addresses of its slots pinned to write: rows of its table that a host read through it does not resolve.
    written: Vec<u64>,
    table: BlockPin,
    at: usize,
    read: Vec<BlockId>,
    /// Every block it pins, by id.
    ids: Vec<BlockId>,
}

impl Launch {
    /// The launch's slots, and its descriptor table over the blocks they reach.
    pub fn parts(&mut self) -> (&mut [BlockPin], Table<'_>) {
        (&mut self.slots, Table::new(&self.table, self.at, &self.reach, &self.written))
    }

    /// Its descriptor table.
    pub fn table(&self) -> Table<'_> {
        Table::new(&self.table, self.at, &self.reach, &self.written)
    }

    /// The bytes of the `i`th block a read launch (`Directory::read`) was asked for.
    pub fn block(&self, i: usize) -> &[u8] {
        let id = self.read[i];
        let t = Table::new(&self.table, self.at, &self.reach, &self.written);
        let d = *t.row(id.0).expect("a read block is in its table");
        self.reach.iter().find(|p| p.addr() as u64 == d.addr).expect("pinned").bytes()
    }
}

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn open_kept_rejects_huge_block_id_without_oom() {
        if rerail_blocks::TRUST_MAPPED {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rerail-open-kept-dos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        rerail_blocks::mapped::make_folder(&dir).unwrap();
        // A maliciously named file `4294967295.blk` must be refused before sizing `Directory::entries`.
        std::fs::write(dir.join("4294967295.blk"), b"").unwrap();
        let res = Directory::open_kept(&dir, rerail_blocks::block::kind::FACTS);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(res.is_err(), "huge block id must be rejected instead of OOMing");
    }
}
