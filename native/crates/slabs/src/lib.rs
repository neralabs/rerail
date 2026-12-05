//! The slab residency (architecture §5; PIAT §20; decision 0032): stored tapes and their sources
//! resident in slabs the device reads in place. This crate holds the arena (slabs, their budget,
//! retirement and the drop) and the sources; the engine places tapes in it (its
//! `residency::slabs`: reading frames, the reader's derived parts, the checks). It was rerail-metal's
//! (`rerail_metal::slabs` re-exports it); a loaded tape's home is a room in it (lang's `tape::placed`),
//! so it sits below lang, on the pool alone, and not on the GPU's compiler (crate split 10d-4).
//!
//! - **Slabs** are chunk blocks (`rerail_blocks`, decision 0289 §4): each a block over a lease of
//!   `SLAB_BYTES` (an object larger gets its own class) from the one GPU buffer pool
//!   (`rerail_accel::gpu::shared::lease_block_within`, 0266 §16), so a retired slab's buffer is
//!   recycled whole by the next lease of its class, the residency's or any other user's. Objects are
//!   the block's allocations, at 16 bytes; a slab is append-only until it is retired whole: no
//!   compaction. A room is handed out as it lies (a recycled slab holds its last lease's bytes, a
//!   room given back its taker's): each taker writes what it reads, a source its margin too.
//! - **A batch reads its documents where they lie** (`DocTable::new`): it binds its first
//!   document's slab, makes its other slabs resident, and reaches a document in another slab by the
//!   slabs' GPU addresses (decision 0353 step 4, 0471). Nothing is copied between slabs.
//! - **A resident document** is keyed by its tape's SHA-256 (the store's canonical hash, which
//!   covers the format version). It holds, in one slab: its format 16 or 16z tape byte-identical to
//!   its frame's content, and the source's UTF-8 bytes. Nothing per node is derived beside the tape
//!   (decision 0293 §9). A document's codes are its language's: one table a slab per language, at a
//!   fixed width (`tape::resident::DeviceCode`, `Slab::table`, decision 0336 §7), which the
//!   document's view points at; its lines are its tape's newline index.
//! - **Admission** reads the misses' frames in one store read (`ContentStore::resident_frames`),
//!   decompresses each straight into its slab and checks the bytes against the tape's and the
//!   source's SHA-256 and the image's header against the source, once. A failed check is an
//!   error, never an empty document.
//! - **A resident source** is a file's bytes alone, keyed by their SHA-256: a parser's input,
//!   which has no tape yet (decision 0067). Block programs read it in place
//!   (`metal_block_program::serial`); it shares the slabs, the budget, retirement and the drop
//!   with the documents.
//! - **Leases** are the `Arc`s a batch holds: a retired slab's memory goes when the last batch
//!   reading it lets go.
//! - **Budget.** Slabs are leased within the one Metal budget, with every other GPU buffer; the
//!   residency may hold its share of it (`rerail_accel::budget::resident`), the rest being the runs' workspaces. Past either,
//!   the least recently used slabs not read by the admission are retired; a batch that still does
//!   not fit is refused (`Error::BackendCapacity`), and the wave splits it.
//! - **Eviction.** The residency is the pool's evictor (`set_evictor`, from `device`): when
//!   another user's buffer needs room that idle buffers cannot give, the least recently used slab
//!   is retired, and its buffer comes back to the pool once the last batch reading it lets go.
//! - **The drop:** two minutes after each full execution (`executed`), every resident document,
//!   slab and compiled pipeline is released (architecture §5, F4).
// Where the device layer is (decision 0440 step E), as rerail-metal.
#![cfg(any(target_os = "macos", target_os = "linux", windows))]

pub use rerail_error::Error;
pub mod placed;

use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

/// The process's device in the device layer (the pool's, `rerail_accel::gpu::shared`), or `UnsupportedBackend`
/// without one. The residency's slabs give way when the budget is short (`evict`, after the pool's idle buffers:
/// 0266 §16), from the first slab on.
pub fn device() -> Result<&'static rerail_device::device::Device, Error> {
    static EVICTOR: std::sync::Once = std::sync::Once::new();
    EVICTOR.call_once(|| rerail_accel::gpu::shared::set_evictor(evict));
    rerail_accel::gpu::shared::layer().map(|l| l.device).ok_or(Error::UnsupportedBackend)
}

/// A slab's bytes, and how long after a full execution everything resident is dropped: the budget's (one definition,
/// the delta executor's directory takes them too).
pub use rerail_accel::budget::{DROP_AFTER, SLAB_BYTES};
const ALIGN: usize = 16;

pub fn aligned(length: usize) -> usize {
    length.div_ceil(ALIGN) * ALIGN
}

/// A document as the device reads it: its first byte in the batch's chunk block (`at`, decision 0289 §4), and its
/// parts as byte offsets from there, so a copy into another block changes `at` alone. It is the view the reads
/// written once take (`rerail_clif::view::TapeView`, decision 0310), one definition for the device, the JIT and the
/// tape crate, and its UKL struct is written from it (`ukl`), with every field's offset asserted. `node_base` is the
/// document's first node in a batch's numbering, set by the batch's document table (`DocTable`). The tape is read
/// where it lies, format 16's arrays (decision 0293): nothing per node is derived beside it.
pub use rerail_clif::view::TapeView as DocView;
const _: () = assert!(std::mem::size_of::<DocView>() == 136);

/// The UKL struct of `DocView`, for the kernels that read documents in place (`device_tape.h`).
pub fn ukl() -> String {
    rerail_clif::view::ukl()
}

/// A slab: a chunk block over a lease of the pool, and its identity. Its rooms are the block's
/// allocations.
pub struct Slab {
    pub id: u64,
    block: rerail_blocks::Block,
    /// The lease's buffer, as kernels bind it (the block's backing's own): the device layer's.
    buffer: rerail_device::device::Buffer,
    /// The languages' code tables placed in it, once each (decision 0336 §7): by key (`Table`), the table's offset
    /// and length.
    tables: Mutex<HashMap<u32, (usize, usize)>>,
}

/// A language's code table a format 16 document reads (decision 0336 §7): its key (the tape's tag and the table's
/// revision, `tag | revision << 8`) and its length in bytes. A slab holds it once, whatever documents read it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Table {
    pub key: u32,
    pub len: usize,
}

impl Slab {
    /// A slab of at least `bytes`, within the Metal budget.
    fn lease(id: u64, bytes: usize) -> Result<Slab, Error> {
        // The device first, whatever its backend: making it installs the one block policy (decision 0342), without
        // which no block is a device slab (`alloc::plain` refuses `Device::Must`). A process that leases a slab before
        // anything else touched the device (the parser crate's tests) had every lease refused as over capacity.
        // `RERAIL_POOL_DEBUG` prints why a lease is refused, as the pool's does.
        let said = |what: &str, e: &dyn std::fmt::Debug| {
            if std::env::var_os("RERAIL_POOL_DEBUG").is_some() {
                eprintln!("slab of {bytes} bytes: {what}: {e:?}");
            }
        };
        let device = crate::device().inspect_err(|e| said("no device", e))?;
        // From the one block policy (decision 0342): a device slab, room made within the Metal budget.
        let need = rerail_blocks::alloc::Need { kind: rerail_blocks::block::kind::CHUNK, bytes, writes: rerail_blocks::alloc::Writes::Once, device: rerail_blocks::alloc::Device::Must, ..rerail_blocks::alloc::Need::SLAB };
        let block = rerail_blocks::alloc::block(&need).map_err(|e| {
            said("block", &e);
            Error::BackendCapacity
        })?;
        let buffer = block.device_buffer(device).map_err(|e| {
            said("device buffer", &e);
            Error::BackendCapacity
        })?;
        Ok(Slab { id, block, buffer, tables: Mutex::default() })
    }

    /// Where the table `key` lies in it, if it holds it.
    pub fn table(&self, key: u32) -> Option<usize> {
        self.tables.lock().expect("a slab's tables").get(&key).map(|&(at, _)| at)
    }

    /// The bytes its tables take.
    fn table_bytes(&self) -> usize {
        self.tables.lock().expect("a slab's tables").values().map(|&(_, len)| aligned(len)).sum()
    }

    /// The table `key`, written at `at` (a room of `aligned(bytes.len())`, its own), held from now on.
    fn put_table(&self, key: u32, at: usize, bytes: &[u8]) {
        // SAFETY: `at..at + len` is a room of this slab given to the table alone.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.host().add(at), bytes.len()) };
        self.tables.lock().expect("a slab's tables").insert(key, (at, bytes.len()));
    }

    /// The bytes at `at..at + len` of the slab.
    fn bytes(&self, at: usize, len: usize) -> &[u8] {
        assert!(at + len <= self.byte_length(), "a part inside its slab");
        // SAFETY: inside the mapping; a table is written once before it is held, and never again.
        unsafe { std::slice::from_raw_parts(self.host().add(at), len) }
    }

    /// Its buffer in the device layer, as UKL kernels bind it on every backend.
    pub fn device_buffer(&self) -> &rerail_device::device::Buffer {
        &self.buffer
    }

    /// The reference of its byte `offset` (decision 0740): the block that holds it, its descriptor and the offset
    /// from its base. `None` past 4 GiB of it.
    pub fn place(&self, offset: usize) -> Option<u64> {
        rerail_blocks::descriptor::of_address(self.host() as usize + offset)
    }

    /// Its bytes as the host writes them.
    pub fn host(&self) -> *mut u8 {
        self.block.base_ptr()
    }

    pub fn byte_length(&self) -> usize {
        self.block.reserved()
    }

    /// A room of `bytes` at 16 bytes, as it lies (its taker writes what it reads), or `None` when the slab cannot hold
    /// it.
    fn room(&self, bytes: usize) -> Option<usize> {
        self.block.try_claim(bytes, ALIGN)
    }

    /// A room's (`tape_room`'s, `bytes` long at `at`) tail past its first `keep` bytes given back to the slab, where no
    /// room came after it: whether it was. Its taker reads the tail no more. It is given back as it lies, not zeroed
    /// (zeroing it touched pages nothing wrote): a slab's rooms are taken only through `room`, whose takers write
    /// what they read, so the block's next room reading zero is no promise here.
    pub fn give_back(&self, at: usize, bytes: usize, keep: usize) -> bool {
        self.block.shrink_last(at, bytes, keep)
    }
}

/// A resident document: its slab (held: a lease) and where its parts are.
pub struct Resident {
    pub digest: [u8; 32],
    pub slab: Arc<Slab>,
    /// The slab its source lies in, where it is not `slab` (a document taken where it lies, `insert_lying`): held, and
    /// made resident by a batch that reads the document (`DocTable`).
    pub source: Option<Arc<Slab>>,
    /// Its view, `at` its range's start in `slab`, `node_base` 0.
    pub view: DocView,
    /// Its range in the slab, every part inside it.
    pub at: usize,
    pub len: usize,
    /// Bytes per pool: `tape.resident`, `source.resident`, `tape.derived`.
    pub bytes: [usize; 3],
    /// The tape's length where it is placed (as stored).
    pub tape_length: usize,
    /// The language's code table its view's codes point at, held by its slab.
    pub table: Table,
}

impl Resident {
    /// Its code table's bytes: its slab's table of its language.
    pub fn code_bytes(&self) -> &[u8] {
        let len = 24 * self.view.code_count as usize;
        self.slab.bytes((self.at as u32).wrapping_add(self.view.codes) as usize, len)
    }

    /// The bytes at `offset..offset + length` of the document (an offset of its view).
    pub fn bytes_at(&self, offset: u32, length: usize) -> &[u8] {
        let slab = &self.slab;
        let offset = self.at + offset as usize;
        assert!(offset + length <= self.at + self.len && offset + length <= slab.byte_length(), "a resident part inside its range");
        // SAFETY: admission wrote these bytes before publishing the document, and nothing writes
        // them again: a slab is append-only and the document's range is its own.
        unsafe { std::slice::from_raw_parts(slab.host().add(offset), length) }
    }

    /// Its source's bytes, read at its view's reference (decision 0740) through the host's table.
    pub fn source_bytes(&self) -> &[u8] {
        let (d, off) = rerail_blocks::descriptor::split(self.view.source_place());
        let at = rerail_blocks::descriptor::host_base(d) as usize + off as usize;
        // SAFETY: the reference names the source's room, which the document holds (`slab`, `source`), written before
        // the document was published and never again.
        unsafe { std::slice::from_raw_parts(at as *const u8, self.view.source_len as usize) }
    }



}

/// The view's offset of a table at `table` in the slab, for a document at `at`: modulo 2^32, as the device adds it
/// to `at` (`tape_code`), so a table before the document is reached too.
pub fn codes_offset(at: usize, table: usize) -> u32 {
    (table as u32).wrapping_sub(at as u32)
}

/// A resident source: a file's bytes at a 16-byte offset of its slab (at least 16 bytes of room,
/// so a 16-byte read of an empty file stays inside it).
pub struct ResidentSource {
    pub digest: [u8; 32],
    pub slab: Arc<Slab>,
    pub offset: usize,
    pub len: usize,
}

impl ResidentSource {
    /// Its bytes, as the device reads them.
    pub fn bytes(&self) -> &[u8] {
        assert!(self.offset + self.len <= self.slab.byte_length(), "a resident source inside its slab");
        // SAFETY: admission wrote these bytes before publishing the source, and nothing writes
        // them again: a slab is append-only and the source's range is its own.
        unsafe { std::slice::from_raw_parts(self.slab.host().add(self.offset), self.len) }
    }
}

/// The slabs a batch of sources binds, at most `MAX_SLABS`, and each source's binding; `None`
/// when they span more (the caller splits the batch).
pub fn source_slabs(sources: &[Arc<ResidentSource>]) -> Option<(Vec<Arc<Slab>>, Vec<u32>)> {
    let mut slabs: Vec<Arc<Slab>> = Vec::new();
    let mut at = Vec::with_capacity(sources.len());
    for source in sources {
        let k = match slabs.iter().position(|slab| slab.id == source.slab.id) {
            Some(k) => k,
            None if slabs.len() < MAX_SLABS => {
                slabs.push(Arc::clone(&source.slab));
                slabs.len() - 1
            }
            None => return None,
        };
        at.push(k as u32);
    }
    Some((slabs, at))
}

/// A batch's document table (`batch.doctable`): each document's view with its first node in the
/// batch's numbering, and the one block they are in (decision 0289 §4), `None` for no documents.
pub struct DocTable {
    /// How many documents (views) it has: its views lie at the start of its block (`batch`, `views`).
    pub count: usize,
    /// Its first document's slab.
    pub block: Option<Arc<Slab>>,
    /// The batch's other slabs. Its kernels make every slab resident (`use_resource`), the block's too, and read
    /// each document through its blocks (`blocks`).
    pub slabs: Vec<Arc<Slab>>,
    /// The blocks its views name (decision 0749: a document's tape and its source, each a reference), which its kernels
    /// bind where they read documents (`UKL_BLOCKS8`, `UKL_BLOCKS3`, `bind`). `None` for no documents.
    pub blocks: Option<DocBlocks>,
    pub nodes: usize,
    /// The documents, held for the batch's life.
    pub documents: Vec<Arc<Resident>>,
    /// The batch's block (decision 0749, step 3'd): its views, then its 16z documents' cache (decision 0353 step 4b,
    /// `view::cache`) at `cache_at(views.len())`, which its reads decode their blocks into. Every kernel binds it as
    /// its documents (`docs`); no view names the cache, which is a region of the block. The batch's own, for its life
    /// alone: a lease of the pool (0487), held past the batch's drop only by work still queued that binds it.
    pub batch: rerail_accel::gpu::shared::Pooled,
    /// The cache's size in the block: 0 where no tape is 16z.
    pub cache_bytes: usize,
}

impl Drop for DocTable {
    /// Its cache's counts go to the profile (`zcache.*`, `Counts::named`), its batch done.
    fn drop(&mut self) {
        if let Some(c) = self.cache_counts() {
            for (name, n) in c.named() {
                rerail_prof::count(name, n as usize);
            }
        }
    }
}

/// An iterator of a known length (`scan` keeps none).
#[derive(Clone)]
struct ExactLen<I>(I, usize);

impl<I: Iterator> Iterator for ExactLen<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.1, Some(self.1))
    }
}

impl<I: Iterator> ExactSizeIterator for ExactLen<I> {}

/// Where a batch's 16z cache lies in its block: after its `n` views, 64-aligned (`device_tape.h`'s `tape_cache_at`).
pub fn cache_at(n: usize) -> usize {
    (n * size_of::<DocView>()).next_multiple_of(64)
}

/// The batch's block for `views` (decision 0749, step 3'd), each view written where it lies: the views, then their
/// 16z documents' cache, each 16z view set to read it shared (its entry size, its reads checked). The cache's size (0
/// where no view is 16z). `None` where there is no device or the pool has no room. Its shape goes to the profile
/// (`zcache.*`). `views` is read twice: for the cache's shape, then as each view is written.
pub fn batch_block(views: impl ExactSizeIterator<Item = DocView> + Clone) -> Option<(rerail_accel::gpu::shared::Pooled, usize)> {
    use rerail_clif::view::{F16Z_BLOCK, F16Z_FORMAT};
    let n = views.len();
    let z = views.clone().filter(|view| view.format == F16Z_FORMAT);
    let blocks: usize = z.clone().map(|view| (view.nodes as usize).div_ceil(F16Z_BLOCK as usize)).sum();
    let spec = z.clone().next().is_some().then(|| {
        let entry = z.map(|view| view.columns[3] as usize).max().unwrap_or(0);
        rerail_clif::view::cache::Spec::configured(blocks, entry)
    });
    let at = cache_at(n.max(1));
    let cache_bytes = spec.as_ref().map_or(0, |s| s.bytes());
    crate::device().ok()?;
    // A lease of the pool (0487): its own ledger, so a kernel that binds it holds it. Its bytes are an earlier
    // lease's: the views' region is zeroed, then each view written, and `init` writes every word the cache reads first.
    let batch = rerail_accel::gpu::shared::lease(at + cache_bytes).ok()?;
    // SAFETY: the lease's bytes (at least `at + cache_bytes`), shared with the host, read by no kernel yet; its start
    // is aligned for a view (a pool lease is 64-aligned).
    unsafe {
        std::ptr::write_bytes(batch.host(), 0, at);
        let slots = batch.host().cast::<DocView>();
        for (i, mut view) in views.enumerate() {
            if let (Some(spec), true) = (&spec, view.format == F16Z_FORMAT) {
                (view.columns[3], view.columns[4]) = (spec.entry_bytes() as u32, 1);
            }
            slots.add(i).write(view);
        }
    }
    if cache_bytes != 0 {
        // SAFETY: the cache's region of the lease.
        spec.as_ref().expect("a cache for its 16z views").init(unsafe { std::slice::from_raw_parts_mut(batch.host().add(at), cache_bytes) }).expect("a cache's region of its size");
        let spec = spec.expect("a cache for its 16z views");
        rerail_prof::count("zcache.batches", 1);
        rerail_prof::count("zcache.blocks", blocks);
        rerail_prof::count("zcache.entries", spec.entries as usize);
        rerail_prof::count("zcache.entry_kb", spec.entry_bytes() >> 10);
    }
    Some((batch, cache_bytes))
}

/// The slabs a batch of sources binds (PIAT §20.4.5, Q-R3): block programs take this many slab
/// buffers; a batch over more is split by the wave. A batch of documents binds one (`DocTable`).
pub const MAX_SLABS: usize = 4;

impl DocTable {
    /// Every slab its documents lie in, the first one's (`block`) first: what its kernels make resident, each read
    /// through `bases`.
    pub fn reads(&self) -> impl Iterator<Item = &Arc<Slab>> {
        self.block.iter().chain(&self.slabs)
    }

    /// The buffers a kernel of `slots` block slots binds for its documents (`blk0` ..., then `blkd`, decision 0749):
    /// its blocks, each slot past them the first again (its descriptor 0, never matched), then their row. A table of
    /// no documents binds `stand_in` in each, which no read reaches. More blocks than `slots` is refused.
    pub fn bind<'a>(&'a self, slots: usize, stand_in: &'a rerail_device::device::Buffer) -> Result<Vec<&'a rerail_device::device::Buffer>, String> {
        match &self.blocks {
            Some(b) => b.bind(slots),
            None => Ok(vec![stand_in; slots + 1]),
        }
    }

    /// Its views, where they lie: the start of its block (`batch`), in the batch's numbering.
    pub fn views(&self) -> &[DocView] {
        // SAFETY: `batch_block` wrote `count` views at the block's start, which nothing writes again; the lease lives
        // as long as the table.
        unsafe { std::slice::from_raw_parts(self.batch.host().cast::<DocView>().cast_const(), self.count) }
    }

    /// Its block (`batch`): what its kernels bind as their documents, read and written (its 16z cache).
    pub fn docs(&self) -> &rerail_device::device::Buffer {
        self.batch.device_buffer()
    }

    /// Its 16z cache's counts, the cache checked (`Spec::check`, decision 0463), once its kernels are done: none where
    /// no tape is 16z.
    pub fn cache_counts(&self) -> Option<rerail_clif::view::cache::Counts> {
        (self.cache_bytes != 0).then(|| {
            // SAFETY: the cache's region of the block, shared with the host; its kernels are done.
            let cache = unsafe { std::slice::from_raw_parts(self.batch.host().add(cache_at(self.count.max(1))), self.cache_bytes) };
            rerail_clif::view::cache::Counts::checked(cache)
        })
    }

    /// The failures its 16z cache counted (no room: a read of its dead entry), which refuse its run.
    pub fn cache_failed(&self) -> u32 {
        self.cache_counts().map_or(0, |c| c.failed)
    }

    /// The format every view is in, or `None` for an empty or mixed batch: the label kernels are specialized to it
    /// (the reads' format test made a constant, t41).
    pub fn format(&self) -> Option<u32> {
        let first = self.views().first()?.format;
        self.views().iter().all(|view| view.format == first).then_some(first)
    }

    /// The table of `documents`, in order, read where they lie, in as many slabs as they are in (0471): each view names
    /// its tape and source by reference, and the batch's table of bases (`bases`) gives each block's base on the
    /// device. Nothing is copied. Before, a batch over several slabs was copied into one (`gather`); with the
    /// residency full of tapes' homes that copy found no room, and each wave was halved until its files shared a slab
    /// (0476's small label runs). `None` for a batch past the u32 numbering.
    pub fn new(documents: Vec<Arc<Resident>>) -> Option<Self> {
        let block = documents.first().map(|document| Arc::clone(&document.slab));
        let mut slabs: Vec<Arc<Slab>> = Vec::new();
        for slab in documents.iter().flat_map(|document| std::iter::once(&document.slab).chain(&document.source)) {
            if Some(slab.id) != block.as_ref().map(|block| block.id) && !slabs.iter().any(|held| held.id == slab.id) {
                slabs.push(Arc::clone(slab));
            }
        }
        // Each view in the batch's numbering: its first node, source byte and line, the sums of those before it. The
        // sums are checked first, so every base fits.
        let total = |f: fn(&DocView) -> u32| documents.iter().map(|document| f(&document.view) as usize).sum::<usize>();
        let nodes = total(|view| view.nodes);
        u32::try_from(nodes).ok()?;
        u32::try_from(total(|view| view.source_len)).ok()?;
        u32::try_from(total(|view| view.line_count)).ok()?;
        let views = documents.iter().scan((0u32, 0u32, 0u32), |(node, source, line), document| {
            let view = DocView { node_base: *node, source_base: *source, line_base: *line, ..document.view };
            (*node, *source, *line) = (*node + view.nodes, *source + view.source_len, *line + view.line_count);
            Some(view)
        });
        let blocks = blocks_of(&documents)?;
        let count = documents.len();
        let (batch, cache_bytes) = batch_block(ExactLen(views, count))?;
        Some(Self { count, block, slabs, nodes, documents, batch, cache_bytes, blocks })
    }
}

/// The slots of `<ukl/blocks.h>`'s row (`UKL_BLOCK_SLOTS`): every kernel's descriptors' row has as many, whatever
/// slots it binds.
pub const BLOCK_SLOTS: usize = 20;

/// The blocks a batch's documents lie in (decision 0749), as a kernel binds them: each one a buffer from its first
/// byte (its slab's buffer, from where the block lies in it) and its descriptor, and their row (`blkd`: two words a
/// slot, the descriptor and 0, the bound buffer's offset from the block's first byte).
pub struct DocBlocks {
    pub blocks: Vec<(rerail_device::device::Buffer, u32)>,
    /// The row: a lease of the pool (0487), held by the work that binds it and back in the pool after it.
    pub row: rerail_accel::gpu::shared::Pooled,
}

impl DocBlocks {
    /// The buffers a kernel of `slots` slots binds (`DocTable::bind`).
    pub fn bind(&self, slots: usize) -> Result<Vec<&rerail_device::device::Buffer>, String> {
        if self.blocks.len() > slots {
            return Err(format!("a batch's documents lie in {} blocks, past its kernel's {slots} (decision 0749)", self.blocks.len()));
        }
        let first = &self.blocks[0].0;
        let mut out: Vec<&rerail_device::device::Buffer> = (0..slots).map(|k| self.blocks.get(k).map_or(first, |b| &b.0)).collect();
        out.push(self.row.device_buffer());
        Ok(out)
    }
}

/// The blocks of `documents` (decision 0749): each descriptor their views name (a document's tape and its source), a
/// buffer of its slab's from where the block lies in it, and their row. `Some(None)` for no documents; `None` where
/// a block is not in its document's slab, or past the row's slots, or the pool has no room.
pub fn blocks_of(documents: &[Arc<Resident>]) -> Option<Option<DocBlocks>> {
    if documents.is_empty() {
        return Some(None);
    }
    let mut blocks: Vec<(rerail_device::device::Buffer, u32)> = Vec::new();
    for document in documents {
        let places = [(document.view.at_high, &document.slab), (document.view.source_high, document.source.as_ref().unwrap_or(&document.slab))];
        for (d, slab) in places {
            if blocks.iter().any(|b| b.1 == d) {
                continue;
            }
            let host = rerail_blocks::descriptor::host_base(d);
            let within = host.checked_sub(slab.host() as u64).filter(|&o| o < slab.byte_length() as u64)?;
            let buffer = slab.device_buffer();
            let b = if within == 0 { buffer.clone() } else { buffer.range(within, buffer.length() - within) };
            blocks.push((b, d));
        }
    }
    if blocks.len() > BLOCK_SLOTS {
        return None;
    }
    device().ok()?;
    let row = rerail_accel::gpu::shared::lease(8 * BLOCK_SLOTS).ok()?;
    let mut words = [0u32; 2 * BLOCK_SLOTS];
    for (k, b) in blocks.iter().enumerate() {
        words[2 * k] = b.1;
    }
    // SAFETY: the lease's `8 * BLOCK_SLOTS` bytes or more, shared with the host; no kernel reads it yet.
    unsafe { std::ptr::copy_nonoverlapping(words.as_ptr(), row.host().cast::<u32>(), words.len()) };
    Some(Some(DocBlocks { blocks, row }))
}

struct SlabEntry {
    slab: Arc<Slab>,
    /// The admission clock when a document of it was last asked for.
    last_use: u64,
    /// Whether it holds a loaded tape's home (`tape_room`, decision 0353 step 4a): while a tape holds the slab,
    /// retiring it would free nothing, only lose its count. Retired once only the pool holds it.
    tapes: bool,
}

#[derive(Default)]
struct State {
    slabs: Vec<SlabEntry>,
    documents: HashMap<[u8; 32], Arc<Resident>>,
    sources: HashMap<[u8; 32], Arc<ResidentSource>>,
    next_slab: u64,
    clock: u64,
    /// Bytes per pool, of the documents held.
    pools: [usize; 3],
    deadline: Option<Instant>,
}

/// The machine's residency (decision 0442): its state, the wake of its drop thread, and that thread, started once.
#[derive(Default)]
struct Residency {
    state: Mutex<State>,
    /// The slab `tape_room` places tapes in now: the residency's newest when its last tape was placed. `None` before
    /// the first and after `clear`.
    tape_slab: std::sync::RwLock<Option<Arc<Slab>>>,
    wake: Condvar,
    dropper: std::sync::OnceLock<()>,
}

fn residency() -> std::sync::Arc<Residency> {
    rerail_context::machine::<Residency>()
}

/// What the residency holds now: slabs, documents and bytes per pool.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Held {
    pub slabs: usize,
    pub documents: usize,
    pub sources: usize,
    pub pools: [usize; 3],
}

pub fn held() -> Held {
    let st_ = residency();
    let state = st_.state.lock().expect("residency poisoned");
    Held { slabs: state.slabs.len(), documents: state.documents.len(), sources: state.sources.len(), pools: state.pools }
}

/// The residency's limit: its share of the Metal buffer budget (`rerail_accel::budget::resident`).
fn limit() -> usize {
    rerail_accel::budget::resident()
}





impl State {
    /// How many holds of slab `id` its residents take: each document's, of its tape's slab and its source's.
    fn residents_of(&self, id: u64) -> usize {
        self.documents.values().map(|document| usize::from(document.slab.id == id) + usize::from(document.source.as_ref().is_some_and(|source| source.id == id))).sum()
    }

    /// A slab with `bytes` free, as (index, offset), as it lies: the newest slab's room, else a new
    /// slab (retiring the least recently used ones not in `keep` while the budget is short).
    fn room(&mut self, bytes: usize, keep: &[u64]) -> Result<(usize, usize), Error> {
        if let Some(offset) = self.slabs.last().and_then(|last| last.slab.room(bytes)) {
            return Ok((self.slabs.len() - 1, offset));
        }
        // The block's header and alignment take a little of a slab.
        let length = (bytes + 4096).max(SLAB_BYTES);
        loop {
            let held = self.slabs.iter().map(|entry| entry.slab.byte_length()).sum::<usize>();
            if held + length <= limit() {
                // The pool's evictor is this residency, whose lock is held here: it skips, and the
                // retiring is this loop's.
                match Slab::lease(self.next_slab + 1, length) {
                    Ok(slab) => {
                        self.next_slab += 1;
                        let Some(offset) = slab.room(bytes) else {
                            return Err(refused(&format!("a new slab of {} bytes holds no room of {bytes}", slab.byte_length())));
                        };
                        self.slabs.push(SlabEntry { slab: Arc::new(slab), last_use: self.clock, tapes: false });
                        rerail_prof::count("residency.slabs", 1);
                        return Ok((self.slabs.len() - 1, offset));
                    }
                    // Over the budget: an older slab retired makes room. No device (or a failed one) is no room
                    // to make: the caller's, as it is (a block program skips a machine without one); a caller that
                    // took it for capacity split its batch down to one file before failing.
                    Err(Error::BackendCapacity) => {
                        rerail_prof::count("capacity.residency_slab", 1);
                        refused(&format!("a slab of {length} bytes refused"));
                    }
                    Err(e) => return Err(e),
                }
            }
            if !self.retire(keep) {
                refused(&format!("no room for a slab of {length} bytes: {held} held of {}, none to retire", limit()));
                return Err(Error::BackendCapacity);
            }
        }
    }

    /// Retires the least recently used slab not in `keep`: its documents are no longer resident,
    /// and its memory goes with the last batch reading it. False when there is none.
    fn retire(&mut self, keep: &[u64]) -> bool {
        let Some(at) = self
            .slabs
            .iter()
            .enumerate()
            // A tapes' slab held by none but the pool and its own residents (documents taken where they lie, whose
            // records hold it) frees its memory once retired.
            .filter(|(_, entry)| !keep.contains(&entry.slab.id) && (!entry.tapes || Arc::strong_count(&entry.slab) == 1 + self.residents_of(entry.slab.id)))
            .min_by_key(|(_, entry)| entry.last_use)
            .map(|(at, _)| at)
        else {
            return false;
        };
        let entry = self.slabs.remove(at);
        let mut pools = self.pools;
        pools[2] -= entry.slab.table_bytes();
        self.documents.retain(|_, document| {
            let gone = document.slab.id == entry.slab.id || document.source.as_ref().is_some_and(|source| source.id == entry.slab.id);
            if gone {
                for (pool, bytes) in pools.iter_mut().zip(document.bytes) {
                    *pool -= bytes;
                }
            }
            !gone
        });
        self.sources.retain(|_, source| {
            let gone = source.slab.id == entry.slab.id;
            if gone {
                pools[1] -= source_room(source.len);
            }
            !gone
        });
        self.pools = pools;
        rerail_prof::count("residency.retired", 1);
        true
    }
}



/// The room a resident source takes: its bytes and `SOURCE_MARGIN`, 16-byte aligned.
fn source_room(len: usize) -> usize {
    aligned(len.max(1) + SOURCE_MARGIN)
}

/// Zero bytes past each source in its slab, written by its admission (`zero_margin`: a room is
/// handed out as it lies): tier 2 reads its words in place, a window past the file's end reading
/// zeros, as the batch's layout (`block_native::BACK`).
pub const SOURCE_MARGIN: usize = 256;

/// A source's margin (`SOURCE_MARGIN`, to its room's end) written zero by its admission: what its readers read past
/// the file's end, over the room it takes.
///
/// # Safety
/// `p..p + n` is the source's room, inside its slab's mapping, written by no one else.
unsafe fn zero_margin(p: *mut u8, n: usize) {
    unsafe { std::ptr::write_bytes(p, 0, n) };
}

/// Files' bytes resident as sources, in order: hits by SHA-256 from the residency, misses copied
/// into slabs once (the one copy a file's bytes take on their way to the device). The slabs of
/// every source asked for are kept while the misses are placed.
pub fn admit_sources(files: &[&[u8]]) -> Result<Vec<Arc<ResidentSource>>, Error> {
    let digests: Vec<[u8; 32]> = files.iter().map(|bytes| Sha256::digest(bytes).into()).collect();
    admit_sources_digested(files, &digests)
}

/// `admit_sources` with each file's SHA-256 given: the caller's, as a document's tape digest is
/// (decision 0032 §4), so no file's bytes are hashed here. A digest must be its file's.
pub fn admit_sources_digested(files: &[&[u8]], digests: &[[u8; 32]]) -> Result<Vec<Arc<ResidentSource>>, Error> {
    let _admit = rerail_prof::Stage::start("residency.sources");
    let st_ = residency();
    let mut state = st_.state.lock().map_err(|_| Error::BackendFailure)?;
    state.clock += 1;
    let clock = state.clock;
    let mut keep = Vec::new();
    for digest in digests {
        if let Some(id) = state.sources.get(digest).map(|source| source.slab.id) {
            keep.push(id);
            if let Some(entry) = state.slabs.iter_mut().find(|entry| entry.slab.id == id) {
                entry.last_use = clock;
            }
        }
    }
    let mut misses = 0usize;
    for (digest, bytes) in digests.iter().zip(files) {
        if state.sources.contains_key(digest) {
            continue;
        }
        misses += 1;
        let room = source_room(bytes.len());
        let (at, offset) = state.room(room, &keep)?;
        let entry = &mut state.slabs[at];
        // SAFETY: `room` gave this range to this source alone, inside the slab's mapping.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), entry.slab.host().add(offset), bytes.len()) };
        // SAFETY: the rest of the source's room, its alone.
        unsafe { zero_margin(entry.slab.host().add(offset + bytes.len()), room - bytes.len()) };
        entry.last_use = clock;
        let slab = Arc::clone(&entry.slab);
        keep.push(slab.id);
        state.pools[1] += room;
        state.sources.insert(*digest, Arc::new(ResidentSource { digest: *digest, slab, offset, len: bytes.len() }));
    }
    rerail_prof::count("residency.source_hits", files.len() - misses);
    rerail_prof::count("residency.source_misses", misses);
    digests.iter().map(|digest| state.sources.get(digest).cloned().ok_or_else(|| refused("a source not resident after its admission"))).collect()
}

/// The digests the residency does not hold (each once); the hits' slabs are marked used.
pub fn misses(digests: &[[u8; 32]]) -> Result<Vec<[u8; 32]>, Error> {
    let st_ = residency();
    let mut state = st_.state.lock().map_err(|_| Error::BackendFailure)?;
    state.clock += 1;
    let clock = state.clock;
    let mut missing = Vec::new();
    for digest in digests {
        match state.documents.get(digest).map(|document| document.slab.id) {
            Some(slab) => {
                if let Some(entry) = state.slabs.iter_mut().find(|entry| entry.slab.id == slab) {
                    entry.last_use = clock;
                }
            }
            None if !missing.contains(digest) => missing.push(*digest),
            None => {}
        }
    }
    rerail_prof::count("residency.hits", digests.len() - missing.len());
    rerail_prof::count("residency.misses", missing.len());
    Ok(missing)
}


pub fn resident(digests: &[[u8; 32]]) -> Result<Vec<Arc<Resident>>, Error> {
    let st_ = residency();
    let state = st_.state.lock().map_err(|_| Error::BackendFailure)?;
    digests.iter().map(|digest| state.documents.get(digest).cloned().ok_or_else(|| refused("a document not resident"))).collect()
}

/// A refusal for room (`BackendCapacity`), which says why under `RERAIL_POOL_DEBUG` or `RERAIL_PP_WHY`.
fn refused(why: &str) -> Error {
    // The pool's switch (`RERAIL_POOL_DEBUG`, as the pool's refusals print) and the preprocessor's (`RERAIL_PP_WHY`,
    // decision 0588: every refusal of its run says why).
    if std::env::var_os("RERAIL_POOL_DEBUG").is_some() || std::env::var_os("RERAIL_PP_WHY").is_some() {
        eprintln!("residency: {why}");
    }
    Error::BackendCapacity
}

/// A document to place: its digest, the bytes it takes, the language's table it reads, and how to write it into a
/// slab at an offset (`bytes` of room there, its own). The writer is given where the table lies in that slab, and
/// whether it is new: the room after the document's, for the writer to fill (`Placed::table`).
pub type Placement<'a> = ([u8; 32], usize, Table, Box<dyn FnOnce(&Arc<Slab>, usize, TableAt) -> Result<Placed, Error> + 'a>);

/// A room of `bytes` (16-byte aligned) for a tape the store loads (decision 0353 step 4a): its slab and its offset
/// there. The tape is written there once, by its load, and read there by the host and the device; the slab lives as
/// long as a holder of it does, retired from the residency or not.
///
/// A room is a bump of the slab's block (a compare-and-swap), so a tape is placed in the slab tapes go to now
/// (`Residency::tape_slab`) under a read lock; the residency's lock is taken only to begin the next slab. Every parse
/// worker places its tapes and line tables here, and with the residency's lock each time they waited on it (0477).
pub fn tape_room(bytes: usize) -> Result<(Arc<Slab>, usize), Error> {
    let residency = residency();
    if let Some(slab) = residency.tape_slab.read().ok().and_then(|slab| slab.clone())
        && let Some(offset) = slab.room(bytes)
    {
        return Ok((slab, offset));
    }
    let mut state = residency.state.lock().map_err(|_| Error::BackendFailure)?;
    let (at, offset) = state.room(bytes, &[])?;
    let clock = state.clock;
    state.slabs[at].last_use = clock;
    state.slabs[at].tapes = true;
    let slab = Arc::clone(&state.slabs[at].slab);
    // Held here, the slab is not retired (`retire` keeps a tapes' slab another holds) while tapes go to it.
    if let Ok(mut current) = residency.tape_slab.write() {
        *current = Some(Arc::clone(&slab));
    }
    Ok((slab, offset))
}

/// Where a document's language table lies in its slab: `at`, and whether the slab holds it already (else the writer
/// writes it there).
#[derive(Clone, Copy, Debug)]
pub struct TableAt {
    pub at: usize,
    pub held: bool,
}

/// A placed document, and its language's table's bytes where the writer wrote it new.
pub struct Placed {
    pub document: Resident,
    pub table: Option<Vec<u8>>,
}

/// Places the misses, keeping the slabs of every document `digests` reads. A document reads its language's table
/// from its slab: placed with the first document of the language there, after its room. Every
/// miss is placed before any is published: a document is found only once it reads whole.
pub fn insert(digests: &[[u8; 32]], parts: Vec<Placement<'_>>) -> Result<(), Error> {
    let _admit = rerail_prof::Stage::start("residency.admit");
    let st_ = residency();
    let mut state = st_.state.lock().map_err(|_| Error::BackendFailure)?;
    let mut keep = digests.iter().filter_map(|digest| state.documents.get(digest).map(|document| document.slab.id)).collect::<Vec<_>>();
    let mut placed_all = Vec::with_capacity(parts.len());
    for (digest, bytes, table, place) in parts {
        // The newest slab or a new one takes the document (`State::room`): the table's room too, where it lacks it.
        let held = |state: &State, table: Table| state.slabs.last().and_then(|last| last.slab.table(table.key)).is_some();
        let extra = if held(&state, table) { 0 } else { aligned(table.len) };
        let (at, offset) = state.room(aligned(bytes) + extra, &keep)?;
        let slab = Arc::clone(&state.slabs[at].slab);
        let table_at = match slab.table(table.key) {
            Some(at) => TableAt { at, held: true },
            None if extra > 0 => TableAt { at: offset + aligned(bytes), held: false },
            // A new slab, though the newest held the table: a room of its own there.
            None => TableAt { at: slab.room(aligned(table.len)).ok_or(Error::BackendCapacity)?, held: false },
        };
        let placed = place(&slab, offset, table_at)?;
        if let (TableAt { at, held: false }, Some(bytes)) = (table_at, &placed.table) {
            if bytes.len() != table.len {
                return Err(Error::BackendFailure);
            }
            slab.put_table(table.key, at, bytes);
            state.pools[2] += aligned(bytes.len());
        }
        let document = placed.document;
        let clock = state.clock;
        let entry = &mut state.slabs[at];
        entry.last_use = clock;
        keep.push(entry.slab.id);
        placed_all.push((digest, document));
    }
    for (digest, document) in placed_all {
        for (pool, bytes) in state.pools.iter_mut().zip(document.bytes) {
            *pool += bytes;
        }
        state.documents.insert(digest, Arc::new(document));
    }
    Ok(())
}

/// A document to take where it lies (decision 0353 step 7, row 13): its digest, the slab its tape is in, the
/// language's table it reads (format 16), and how to describe it there, given where the table lies in that slab (and
/// whether it is new, for the writer to fill, `Placed::table`).
pub type Lying<'a> = ([u8; 32], Arc<Slab>, Table, Box<dyn FnOnce(TableAt) -> Result<Placed, Error> + 'a>);

/// Publishes documents taken where they lie (`Lying`): nothing of theirs is placed, only a language's table their
/// slab does not hold yet, in a room of that slab. Every one is described before any is published.
pub fn insert_lying(parts: Vec<Lying<'_>>) -> Result<(), Error> {
    let _admit = rerail_prof::Stage::start("residency.admit");
    let st_ = residency();
    let mut state = st_.state.lock().map_err(|_| Error::BackendFailure)?;
    let mut placed_all = Vec::with_capacity(parts.len());
    for (digest, slab, table, place) in parts {
        let table_at = match slab.table(table.key) {
            Some(at) => TableAt { at, held: true },
            None => TableAt { at: slab.room(aligned(table.len)).ok_or(Error::BackendCapacity)?, held: false },
        };
        let placed = place(table_at)?;
        if let (TableAt { at, held: false }, Some(bytes)) = (table_at, &placed.table) {
            if bytes.len() != table.len {
                return Err(Error::BackendFailure);
            }
            slab.put_table(table.key, at, bytes);
            state.pools[2] += aligned(bytes.len());
        }
        let clock = state.clock;
        // Its slab is the pool's (a tapes' slab, `tape_room`): used now. One the pool retired is no device's to read.
        let entry = state.slabs.iter_mut().find(|entry| entry.slab.id == slab.id).ok_or(Error::BackendCapacity)?;
        entry.last_use = clock;
        placed_all.push((digest, placed.document));
    }
    for (digest, document) in placed_all {
        for (pool, bytes) in state.pools.iter_mut().zip(document.bytes) {
            *pool += bytes;
        }
        state.documents.insert(digest, Arc::new(document));
    }
    Ok(())
}

/// The pool's evictor (`rerail_accel::gpu::shared::set_evictor`): retires the least recently used
/// slab, whatever reads it, when the residency's lock is free now; whether it did. A batch holding
/// the slab keeps its memory until it ends; the documents in it are admitted again when next asked.
pub fn evict() -> bool {
    let st_ = residency();
    let Ok(mut state) = st_.state.try_lock() else { return false };
    state.retire(&[])
}

/// Forgets everything resident: documents, sources and slabs (each slab's memory goes as its last
/// batch lets go). The engine's drop releases its pipelines and pools with it.
pub fn clear() {
    let st_ = residency();
    if let Ok(mut state) = st_.state.lock() {
        state.documents.clear();
        state.sources.clear();
        state.slabs.clear();
        if let Ok(mut current) = st_.tape_slab.write() {
            *current = None;
        }
        state.pools = [0; 3];
        state.deadline = None;
    }
}

/// A full execution ended: `drop_all` runs `DROP_AFTER` from now, unless another ends first
/// (which moves the deadline). The first call's `drop_all` is the one kept.
pub fn executed(drop_all: fn()) {
    let r = residency();
    let (lock, wake) = (&r.state, &r.wake);
    if let Ok(mut state) = lock.lock() {
        state.deadline = Some(Instant::now() + DROP_AFTER);
    }
    wake.notify_all();
    r.dropper.get_or_init(|| {
        let r = std::sync::Arc::clone(&r);
        rerail_accel::exec::service("rerail-residency-drop", None, move || {
                let (lock, wake) = (&r.state, &r.wake);
                let Ok(mut state) = lock.lock() else { return };
                loop {
                    match state.deadline {
                        None => state = wake.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner()),
                        Some(deadline) if Instant::now() < deadline => {
                            let wait = deadline.saturating_duration_since(Instant::now());
                            state = wake.wait_timeout(state, wait).unwrap_or_else(|poisoned| poisoned.into_inner()).0;
                        }
                        Some(_) => {
                            drop(state);
                            drop_all();
                            state = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                        }
                    }
                }
            })
            .expect("the residency's drop thread");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The residency's slabs are the pool's: one evicted goes back to it whole, and the next slab leased of its class is
    /// that buffer. Its rooms are handed out as they lie, the last lease's bytes in them: a source's margin reads zero,
    /// written by its admission.
    #[test]
    fn an_evicted_slab_is_recycled_and_a_sources_margin_reads_zero() {
        if crate::device().is_err() {
            return;
        }
        // The residency is the process's; other tests of this crate admit sources into it too.
        static ONE: Mutex<()> = Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
        clear();
        // An object past `SLAB_BYTES` gets a class of its own: 64 MiB + 1 MiB is in the 80 MiB class.
        let big = vec![0xA5_u8; SLAB_BYTES + (1 << 20)];
        let first = admit_sources(&[&big]).unwrap();
        let buffer = first[0].slab.device_buffer().whole();
        assert_eq!(first[0].bytes(), &big[..]);
        drop(first);
        assert!(evict(), "the residency's slab retired");
        assert_eq!(held().sources, 0);
        // A smaller source, of the same class: the buffer comes back, dirty, and its margin past the bytes is written
        // zero with them.
        let small = vec![0x11_u8; SLAB_BYTES + (1 << 19)];
        let again = admit_sources(&[&small]).unwrap();
        assert!(again[0].slab.device_buffer().whole().same(&buffer), "the evicted slab's buffer served the next lease");
        assert_eq!(again[0].bytes(), &small[..]);
        // SAFETY: the room's margin, inside the slab, written by no one but its admission (`zero_margin`).
        let margin = unsafe { std::slice::from_raw_parts(again[0].slab.host().add(again[0].offset + small.len()), SOURCE_MARGIN) };
        assert!(margin.iter().all(|&b| b == 0), "a source's margin in a recycled slab is zero");
        drop(again);
        clear();
    }
}
