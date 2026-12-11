//! A block: one mapping, reserved large and sparse, bump-allocated from the front, frozen once.
//!
//! The header is at offset 0. Its state and length are written last at freeze. A block read back from a file is
//! valid only when its magic, kind and format match, its state is frozen, and its length is the file's. No checksum:
//! corruption is the storage's and ECC's to handle.

use crate::structure;
use std::fs::File;
use std::io;
use std::ops::Deref;
#[cfg(unix)]
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::*, fence};

/// Apple Silicon's page: chunks of a page or more are page-aligned, so a part never written is never resident.
pub const PAGE: usize = 16384;
pub const MAGIC: u64 = u64::from_le_bytes(*b"RRBLOCK1");
/// The layout a block's bytes are in. A block of another is not read (it is made again): 3, its references 32-bit
/// offsets and lengths (`RelSpan`, 8 bytes, 0686 flat 1), so a root of 2 (16-byte references) holds its fields where
/// no reader reads them; 2, the key hash in 32-bit multiplies (`crate::mix`), so an index or map a block of 1 holds
/// is placed by a hash no reader computes.
pub const FORMAT: u32 = 3;
pub const OPEN: u32 = 1;
pub const FROZEN: u32 = 2;

pub mod kind {
    pub const FACTS: u32 = 1;
    pub const CHUNK: u32 = 2;
    pub const PROGRAM: u32 = 3;
    pub const OUTPUTS: u32 = 4;
    pub const JOURNAL: u32 = 5;
    pub const SCRATCH: u32 = 6;
    /// The store's atoms (decision 0401): strings and their hash table.
    pub const ATOMS: u32 = 7;
    /// A space's kept facts (decision 0401 F1).
    pub const KEPT: u32 = 8;
    /// A launch's descriptor table (decision 0736, Operations §2 E2): block id → where it lies on the device.
    pub const DESC: u32 = 9;
    /// An operation's control words: work, flags, measured work, needed sizes, refusals (Operations §7).
    pub const CONTROL: u32 = 10;
    /// An operator cache's header (P§11.3): the state it describes and its open mark, mutated in place.
    pub const CACHE: u32 = 11;
    /// A document's tape, as the rr parser wrote it (decision 0736, B4): a blob, read where it lies.
    pub const TAPE: u32 = 12;
    /// A device launch's count of its state reads, in the executor's validation mode (0736): a word its kernels add
    /// to, found by the table's last row (`gens::WORK_ROW`).
    pub const WORK: u32 = 13;
    /// Not a block's kind: a slot's that takes a block of any kind (an operation over every block alike, as `refs`,
    /// which writes a block's reference table).
    pub const ANY: u32 = u32::MAX;
}

structure! {
    /// At offset 0 of every block.
    pub struct Header {
        pub magic: u64,
        pub kind: u32,
        pub format: u32,
        pub state: u32,
        /// 1 when this block is a delta of another (`base`).
        pub delta: u32,
        pub length: u64,
        pub reserved: u64,
        /// The root structure's offset from the block's start.
        pub root: u64,
        /// The full block a delta names (its identity, as the store knows it).
        pub base: u64,
        /// What carrying this delta has cost so far, in bytes (decision 0266 §6).
        pub cost: std::sync::atomic::AtomicU64,
    }
}

/// Memory a block lives in that it does not map itself: a pooled slab, pinned for the GPU and recycled (the
/// engine's pool, `rerail_accel::gpu::shared::lease_block`). It may hold an earlier block's bytes.
pub trait Backing: Send + Sync {
    fn base(&self) -> *mut u8;
    fn len(&self) -> usize;
    /// Whether it holds no bytes (a block needs at least its header, so a backing of none holds no block).
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Whether it reads zero as it is handed over (a device's memory its device zeroed): a block over it is not dirty.
    fn reads_zero(&self) -> bool {
        false
    }
    /// The device buffer over the whole of it, made once by its owner.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn buffer(&self) -> Option<rerail_device::device::Buffer> {
        None
    }
    /// The block whose memory it is a chunk of, and the chunk's offset there (a directory's region, decision 0749): a
    /// block over it is named by that block's descriptor (`Ledger::named`), and a device binds that block's one buffer
    /// at the chunk's offset, never a wrap of the chunk's own pages (on Metal two wraps of the same pages are two
    /// resources, which no hazard orders).
    fn outer(&self) -> Option<(&Block, usize)> {
        None
    }
}

/// A profiler's hook (`set_chunk_hook`): told each chunk an anonymous listed block hands out (its address and bytes)
/// and each one given back (its address, 0 bytes), so a heap profile names the span and stack that hold them.
// state: bookkeeping (a profiler's hook, set once per process, as `rerail_accel::gpu::shared`'s lease hook)
static CHUNK_HOOK: std::sync::OnceLock<fn(usize, usize)> = std::sync::OnceLock::new();

/// Sets the chunk hook (`CHUNK_HOOK`), once per process.
pub fn set_chunk_hook(hook: fn(usize, usize)) {
    let _ = CHUNK_HOOK.set(hook);
}

/// A block never zeroes what it hands out: zeroing touched every page of a chunk taken again (up to twice the bytes
/// asked, a class's), which kept them in memory where its holder wrote a part. Fresh memory (a reservation's pages
/// never handed out) reads zero as the mapping gives it; anything else holds what was there, and its holder writes
/// before it reads (`KernelField::empty` for a structure). In a debug build the bytes handed out again are filled
/// with `POISON`, so a reader that counted on zero fails its tests.
#[cfg(debug_assertions)]
const POISON: u8 = 0xA5;

/// Marks `len` bytes at `p`, handed out again, as holding what was there (`POISON`, in a debug build).
///
/// # Safety
/// `p..p + len` is writable memory of a block, its taker's alone.
#[inline]
unsafe fn handed_again(p: *mut u8, len: usize) {
    #[cfg(debug_assertions)]
    unsafe {
        std::ptr::write_bytes(p, POISON, len)
    };
    let _ = (p, len);
}

/// What a block has used, and holds free (its free list's bytes), and the bytes of its pages given back to the OS
/// (`mem::give_back`, not taken again since): shared with a ledger that counts live blocks (`meter`), which reads it
/// while the block lives. A free list's bytes are address space; the given ones are not resident.
#[derive(Default)]
pub struct Extent {
    pub top: AtomicUsize,
    pub free: AtomicUsize,
    /// The bytes of its free chunks whose pages went to the OS (`Ledger::give_free_pages`), until a chunk handed out
    /// takes them again: `free` less these is what its free lists keep resident.
    pub given: AtomicUsize,
    /// Where the block's memory starts: what `resident` reads.
    pub base: AtomicUsize,
    /// Its block's kind (`kind`), set as its header is: what a profile groups blocks' memory by.
    pub kind: std::sync::atomic::AtomicU32,
    /// The file it is mapped from (`Block::map_file`): what a join capture names in place of copying its bytes.
    pub path: std::sync::OnceLock<std::path::PathBuf>,
    /// The host's bytes are behind a device's copy of the block (its region's, 0440 §7.2): a read of them in place
    /// (`bytes`) would see an old version. Its region sets and clears it as versions move; a host read goes through
    /// the region, which brings the bytes it names (`Region::sync_host`, `sync_host_range`).
    pub host_stale: std::sync::atomic::AtomicBool,
}

impl Extent {
    /// The bytes of its used extent in memory now (`mem::resident`): a profile's measure, beside `top` and `free`.
    pub fn resident(&self) -> usize {
        crate::mem::resident(self.base.load(Relaxed), self.top.load(Relaxed))
    }
}

/// A copy of a block's bytes made a frozen block's (a join capture's `blocks/<digest>.blk`): its header's length the
/// copy's, its state `FROZEN`, so `Block::map_file` maps it. Bytes too short for a header, or not a block's, are left.
pub fn freeze_copy(bytes: &mut [u8]) {
    if bytes.len() < size_of::<Header>() || bytes[..8] != MAGIC.to_le_bytes() {
        return;
    }
    let n = bytes.len() as u64;
    let len = std::mem::offset_of!(Header, length);
    // The copy's header field, written once here
    bytes[len..len + 8].copy_from_slice(&n.to_ne_bytes());
    let state = std::mem::offset_of!(Header, state);
    // The copy's header field, written once here
    bytes[state..state + 4].copy_from_slice(&FROZEN.to_ne_bytes());
}

pub struct Block {
    base: *mut u8,
    reserved: usize,
    ext: Arc<Extent>,
    /// A file block's file: an open block's, for the truncation at its freeze, and closed then (Unix): a mapping needs
    /// no descriptor, so a frozen block holds none.
    file: Option<File>,
    /// Its memory is a file's mapping, not a reservation (`mem::reserve`): counted neither way. A mapping read-only
    /// holds no descriptor (`map_file`), so this is not `file.is_some()`.
    mapped: bool,
    writable: bool,
    /// A slab's owner, when the block lives in one: dropped with the block, which never unmaps it.
    backing: Option<Box<dyn Backing>>,
    /// Guarded/ASLR/huge-page OS mapping descriptor when this block owns its mapping (`backing.is_none()`).
    vm: Option<crate::mem::VmMapping>,
    /// Its memory is not fresh (a recycled slab): no allocation reads zero.
    dirty: bool,
    /// It keeps a free list (decision 0342, its lists in its ledger): false for a bump block.
    listed: bool,
    /// Its reservation past its length is released at its freeze: a block that kept a free list until then, or an
    /// operation's out block (`trimmed`), which takes exact claims from its top and keeps no list.
    trims: bool,
    /// The device buffer this block is read through, kept: a buffer's first use maps it into the GPU's address
    /// space at about 20 ms a GiB (0266 §12), so it is made once and remade only when the block outgrows it.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    gpu: std::sync::Mutex<Option<(rerail_device::device::Buffer, usize)>>,
    /// Its ledger (decision 0487): its live chunks, the GPU's queued uses, and when chunks and memory may go.
    ledger: Arc<crate::ledger::Ledger>,
    /// Windows: committed high-water mark (bytes from `base`) for an anonymous reservation, committed proactively
    /// before handing memory to callers so normal access never traps into `windows::on_fault` (`JDK-8365196`).
    #[cfg(windows)]
    committed: AtomicUsize,
}

unsafe impl Send for Block {}
unsafe impl Sync for Block {}

fn round_up(n: usize, to: usize) -> usize {
    n.div_ceil(to) * to
}


/// How a file-backed block's writes reach the disk (decision 0481).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flush {
    /// Each write-back waits until the pages are on the disk (`msync` with `MS_SYNC`, then a barrier on macOS,
    /// `fdatasync` elsewhere) before the store commits what names them: the store survives a power loss.
    Synced,
    /// The default: nothing waits, and the OS writes the pages back at its own pace. The store survives the
    /// process's end (the pages are the OS's), not a power loss or a crash of the OS before they are written.
    #[default]
    Os,
    /// Nothing is flushed, and the store's SQLite syncs nothing either: tests, whose stores are thrown away.
    None,
}

impl Flush {
    /// Whether a write-back waits for the disk.
    pub fn waits(self) -> bool {
        self == Flush::Synced
    }

    /// The mode `RERAIL_FLUSH` names (`synced`, `os`, `none`), else `default`. An unknown value is refused.
    pub fn from_env_or(default: Flush) -> Result<Flush, String> {
        match std::env::var("RERAIL_FLUSH") {
            Err(_) => Ok(default),
            Ok(v) => match v.as_str() {
                "synced" => Ok(Flush::Synced),
                "os" => Ok(Flush::Os),
                "none" => Ok(Flush::None),
                other => Err(format!("RERAIL_FLUSH={other}: not synced, os or none")),
            },
        }
    }
}

impl Block {
    /// An anonymous block of `reserved` bytes of address space: nothing is resident until written.
    /// Surrounded by leading & trailing `PROT_NONE` guard pages with ASLR and huge-page alignment.
    pub fn anon(kind: u32, reserved: usize) -> Block {
        assert!(
            reserved <= crate::MAX_BLOCK_BYTES,
            "anonymous block reservation {reserved} exceeds MAX_BLOCK_BYTES={} (BLOCKS_32BIT={})",
            crate::MAX_BLOCK_BYTES,
            crate::BLOCKS_32BIT
        );
        let unit = if reserved >= crate::HUGE_PAGE { crate::HUGE_PAGE } else { PAGE };
        let reserved = round_up(reserved.max(PAGE), unit);
        assert!(
            reserved <= crate::MAX_BLOCK_BYTES,
            "rounded anonymous block reservation {reserved} exceeds MAX_BLOCK_BYTES={} (BLOCKS_32BIT={})",
            crate::MAX_BLOCK_BYTES,
            crate::BLOCKS_32BIT
        );
        let vm = crate::mem::reserve_guarded(reserved, crate::mem::VmOptions::for_anon(reserved)).unwrap_or_else(|e| {
            panic!(
                "guarded mmap of {reserved} bytes failed ({e}): {} GiB reserved and not released",
                crate::mem::reserved() >> 30
            )
        });
        let b = Block::make(vm.base, vm.mapped_len, 0, None, true, None, Some(vm));
        b.init(kind);
        b
    }

    /// A block backed by the file at `path`: sparse, and written back by the OS (no `fsync`). Unix and Windows (a
    /// shared mapping): elsewhere `Unsupported`.
    #[cfg(not(any(unix, windows)))]
    pub fn file(_path: &Path, _kind: u32, _reserved: usize) -> io::Result<Block> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "a block in a file needs a shared mapping"))
    }

    /// A block backed by the file at `path`: sparse, and written back by the OS (no `fsync`).
    #[cfg(any(unix, windows))]
    pub fn file(path: &Path, kind: u32, reserved: usize) -> io::Result<Block> {
        if reserved > crate::MAX_BLOCK_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("file block reservation {reserved} exceeds MAX_BLOCK_BYTES={}", crate::MAX_BLOCK_BYTES),
            ));
        }
        let unit = if reserved >= crate::HUGE_PAGE { crate::HUGE_PAGE } else { PAGE };
        let reserved = round_up(reserved.max(PAGE), unit);
        if reserved > crate::MAX_BLOCK_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("page-rounded file block reservation {reserved} exceeds MAX_BLOCK_BYTES={}", crate::MAX_BLOCK_BYTES),
            ));
        }
        // The user's alone (decision 0574): its folder checked, the file made `0600`.
        let f = crate::mapped::open_write(path, true, true)?;
        // NTFS allocates a file's length unless it is sparse; a Unix file system leaves a hole.
        #[cfg(windows)]
        crate::windows::sparse(&f)?;
        f.set_len(reserved as u64)?;
        let vm = crate::mem::map_file_guarded(&f, reserved, true, crate::mem::VmOptions::for_file(reserved, true))?;
        let b = Block::make(vm.base, reserved, 0, Some(f), true, None, Some(vm));
        b.init(kind);
        Ok(b)
    }

    fn make(
        base: *mut u8,
        reserved: usize,
        top: usize,
        file: Option<File>,
        writable: bool,
        backing: Option<Box<dyn Backing>>,
        vm: Option<crate::mem::VmMapping>,
    ) -> Block {
        // Its references (`Rel`, `RelSpan`) are read by address: its bytes' provenance is exposed once, here.
        let _ = base.expose_provenance();
        let dirty = backing.is_some();
        #[cfg(windows)]
        let is_anon = file.is_none() && backing.is_none();
        let ext = Arc::new(Extent { top: AtomicUsize::new(top), base: AtomicUsize::new(base as usize), ..Extent::default() });
        // Only an anonymous block's pages go to the OS: a slab's are the device buffer's, and a file's are written back.
        let ledger = crate::ledger::Ledger::new(base, reserved, file.is_none() && backing.is_none(), ext.clone());
        Block {
            base,
            reserved,
            ext,
            ledger,
            mapped: file.is_some(),
            file,
            writable,
            backing,
            vm,
            dirty,
            listed: false,
            trims: false,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            gpu: std::sync::Mutex::new(None),
            #[cfg(windows)]
            committed: AtomicUsize::new(if is_anon { 0 } else { reserved }),
        }
    }

    /// Ensures `[0, end)` of an anonymous block is committed on Windows before callers touch it, avoiding VEH
    /// demand-commit faults (`windows::commit_rw`).
    #[cfg(windows)]
    #[inline]
    pub(crate) fn ensure_committed(&self, end: usize) {
        if end <= self.committed.load(Acquire) {
            return;
        }
        self.commit_to(end);
    }

    #[cfg(windows)]
    #[cold]
    fn commit_to(&self, end: usize) {
        let end = end.min(self.reserved);
        let mut cur = self.committed.load(Acquire);
        while end > cur {
            let target = end.next_multiple_of(crate::windows::GRANULE).min(self.reserved);
            // SAFETY: `[self.base + cur, self.base + target)` lies inside this block's live writable reservation.
            crate::windows::commit_rw(unsafe { self.base.add(cur) }, target - cur)
                .unwrap_or_else(|e| panic!("VirtualAlloc(MEM_COMMIT) of {cur}..{target} in block failed: {e}"));
            cur = self.committed.fetch_max(target, AcqRel).max(target);
        }
    }

    /// Leading and trailing `PROT_NONE` guard sizes (bytes) owned by this block's mapping.
    pub fn vm_guards(&self) -> (usize, usize) {
        self.vm.map_or((0, 0), |v| (v.guard_before, v.guard_after))
    }

    /// Used length as `u32` (always `Some` in default 32-bit block mode).
    #[inline]
    pub fn used_u32(&self) -> Option<u32> {
        u32::try_from(self.used()).ok()
    }

    /// Reserved length as `u32` (always `Some` in default 32-bit block mode).
    #[inline]
    pub fn reserved_u32(&self) -> Option<u32> {
        u32::try_from(self.reserved).ok()
    }

    /// This block, keeping a free list (decision 0342): chunks given back (`free_chunk`) are taken again by the
    /// next of their size (`try_alloc_chunk`). Its lists are its ledger's: a free chunk holds nothing of them.
    pub fn with_free_list(mut self) -> Block {
        if !self.listed {
            self.listed = true;
            self.ledger.track(self.used());
        }
        self
    }

    /// This block, its reservation past its length released at its freeze, with no free list: an operation's out
    /// block (*Flat Views and Lifecycles* L4), whose claims are exact and taken from its top, so nothing in it is ever
    /// given back but the tail, and its ledger tracks nothing of its chunks (no host bookkeeping as it is written).
    pub fn trimmed(mut self) -> Block {
        self.trims = true;
        self
    }

    /// Its used bytes reach at least `end`: a block whose bytes its holder hands out itself (a thread's stack,
    /// `scratch::Stack`), so the device's wrap of it (`device_buffer`, its used bytes) covers each region it reads.
    pub(crate) fn reach(&self, end: usize) {
        #[cfg(windows)]
        self.ensure_committed(end);
        if end > self.ext.top.load(Acquire) {
            self.ext.top.fetch_max(end, AcqRel);
        }
    }

    /// Its ledger (decision 0487): what is live in it, and what the GPU has queued on it.
    pub fn ledger(&self) -> &Arc<crate::ledger::Ledger> {
        &self.ledger
    }

    /// Its extent, for a ledger of live blocks: gone once the block is.
    pub fn meter(&self) -> std::sync::Weak<Extent> {
        Arc::downgrade(&self.ext)
    }

    /// Whether it keeps a free list.
    pub fn has_free_list(&self) -> bool {
        self.listed
    }

    /// The bytes its free list holds.
    pub fn free_bytes(&self) -> usize {
        self.ext.free.load(Relaxed)
    }

    /// A chunk of `bytes` at `align`: in a block with a free list, of `bytes`' class (a power of two of at least
    /// 64), taken from the list when one is there (holding what was there); else from the front. Never zeroed.
    pub fn try_alloc_chunk(&self, bytes: usize, align: usize) -> Option<usize> {
        self.chunk(bytes, align).map(|(at, _)| at)
    }

    /// `try_alloc_chunk`, and whether the chunk is fresh (reads zero, as the mapping gave it): a holder that needs a
    /// clear state (a filter's bits, an index's counts) writes it only where it is not.
    pub fn try_alloc_chunk_fresh(&self, bytes: usize, align: usize) -> Option<(usize, bool)> {
        self.chunk(bytes, align)
    }

    /// Whether its chunks are told to a profile (`set_chunk_hook`): an anonymous block's with a free list, whose
    /// chunks no other account names (a pooled slab's are its lease's).
    fn told(&self) -> bool {
        self.listed && self.backing.is_none() && self.file.is_none() && !self.mapped
    }

    fn chunk(&self, bytes: usize, align: usize) -> Option<(usize, bool)> {
        let (at, fresh) = self.chunk_untold(bytes, align)?;
        if self.told()
            && let Some(hook) = CHUNK_HOOK.get()
        {
            hook(self.base as usize + at, crate::free::class_of(bytes).1);
        }
        Some((at, fresh))
    }

    /// A chunk (`try_alloc_chunk`'s), and whether it is fresh.
    fn chunk_untold(&self, bytes: usize, align: usize) -> Option<(usize, bool)> {
        if !self.listed {
            return self.alloc_fresh(bytes, align);
        }
        let (class, size) = crate::free::class_of(bytes);
        // The list's chunk, or a larger one split down; the pages the ledger gave back are marked in use as it hands
        // the chunk out.
        if let Some(at) = self.ledger.pop(class) {
            // SAFETY: the chunk is the taker's, `bytes` of it asked.
            unsafe { handed_again(self.base.add(at), bytes) };
            return Some((at, false));
        }
        // From the front, aligned to its size up to `ALIGN_MAX` (decision 0342 as amended by 0494 step 6): the bytes
        // skipped to align it onto the list as pieces, each aligned to its own size.
        let (at, from) = self.bump(size, align.max(size.min(crate::free::ALIGN_MAX)))?;
        if at > from.next_multiple_of(64) {
            self.free_pieces(from.next_multiple_of(64), at - from.next_multiple_of(64));
        }
        if self.dirty {
            // SAFETY: as above.
            unsafe { handed_again(self.base.add(at), bytes) };
        }
        Some((at, !self.dirty))
    }

    /// Writes `len` bytes at `at` clear where they are not fresh (`try_alloc_chunk_fresh`): a structure's clear state
    /// (counts it adds to, bits it sets) over memory it uses whole. Fresh memory reads zero already; its pages are not
    /// touched.
    ///
    /// # Safety
    /// `at..at + len` is the caller's, in this block.
    pub unsafe fn zero_where_used(&self, at: usize, len: usize, fresh: bool) {
        if !fresh {
            unsafe { std::ptr::write_bytes(self.base.add(at), 0, len) };
        }
    }

    /// Gives back a chunk `try_alloc_chunk` gave (`bytes` as asked): to the free list, when the block keeps one;
    /// else nothing. Nothing may read it after. In an anonymous block the pages it leaves with no live byte go back to
    /// the OS too (Q76: a dead relation's pages otherwise stayed in the footprint until its chunks were taken again),
    /// and are marked in use again when the list hands a chunk in them out. Returns the bytes given to the OS.
    pub fn free_chunk(&self, at: usize, bytes: usize) -> usize {
        let size = crate::free::class_of(bytes).1;
        self.release_chunk(at, size, crate::ledger::Freeing { pages: true })
    }

    /// A live chunk of `len` bytes at `at` freed through the ledger (decision 0487): at once, or when the GPU work
    /// queued on the block completes. The bytes given to the OS now.
    fn release_chunk(&self, at: usize, len: usize, how: crate::ledger::Freeing) -> usize {
        if !self.listed || !self.writable {
            return 0;
        }
        if self.told()
            && let Some(hook) = CHUNK_HOOK.get()
        {
            hook(self.base as usize + at, 0);
        }
        self.ledger.free(at, len, how)
    }

    /// A chunk of `bytes`' class at `at`, never live (the rest of a fitted chunk), onto the free list.
    fn push_free(&self, at: usize, bytes: usize) {
        if !self.listed || !self.writable {
            return;
        }
        self.ledger.push_never_live(at, bytes);
    }

    /// A chunk of at least `bytes` at `align` that keeps little more (`try_alloc_chunk`'s, never zeroed): in a block
    /// with a free list, `bytes` rounded up to an eighth of its class, the class's rest handed back to the list as
    /// smaller chunks at once (a class is up to twice what was asked). Its offset and the bytes kept, which
    /// `free_chunk_fit` takes back.
    pub fn try_alloc_chunk_fit(&self, bytes: usize, align: usize) -> Option<(usize, usize)> {
        self.try_alloc_chunk_fit_fresh(bytes, align).map(|(at, kept, _)| (at, kept))
    }

    /// `try_alloc_chunk_fit`, and whether the chunk is fresh (`try_alloc_chunk_fresh`).
    pub fn try_alloc_chunk_fit_fresh(&self, bytes: usize, align: usize) -> Option<(usize, usize, bool)> {
        let (at, fresh) = self.chunk_untold(bytes, align)?;
        if !self.listed {
            return Some((at, bytes, fresh));
        }
        let (_, size) = crate::free::class_of(bytes);
        let keep = self.fit_kept(bytes);
        if self.told()
            && let Some(hook) = CHUNK_HOOK.get()
        {
            hook(self.base as usize + at, keep);
        }
        self.ledger.untaken_tail(at, size, keep);
        // Never written: the pages they leave with no live byte go to the OS (a chunk taken again from the list may
        // have had them resident).
        self.free_pieces(at + keep, size - keep);
        Some((at, keep, fresh))
    }

    /// The bytes `try_alloc_chunk_fit` keeps of a chunk of `bytes`: what `free_chunk_fit` takes back, found again from
    /// the bytes asked by a holder that keeps no more (an index's spans).
    pub fn fit_kept(&self, bytes: usize) -> usize {
        if !self.listed {
            return bytes;
        }
        let (_, size) = crate::free::class_of(bytes);
        let step = (size / 8).max(1 << crate::free::MIN_LOG);
        bytes.next_multiple_of(step).min(size)
    }

    /// `free_chunk`, its pages left resident: for a chunk the next of its size takes soon (an index built again), or
    /// whose bytes are few beside its relation's (an index's 4 a row), where giving its pages to the OS costs calls
    /// and buys little.
    pub fn free_chunk_resident(&self, at: usize, bytes: usize) {
        self.release_chunk(at, crate::free::class_of(bytes).1, crate::ledger::Freeing { pages: false });
    }

    /// `free_chunk_fit`, its pages left resident (`free_chunk_resident`).
    pub fn free_chunk_fit_resident(&self, at: usize, kept: usize) {
        self.release_chunk(at, kept, crate::ledger::Freeing { pages: false });
    }

    /// Gives back a chunk `try_alloc_chunk_fit` gave (`kept` bytes at `at`): its pieces, each a class's chunk.
    pub fn free_chunk_fit(&self, at: usize, kept: usize) {
        self.release_chunk(at, kept, crate::ledger::Freeing { pages: true });
    }

    /// `bytes` at `at` (a multiple of the least class), never live, to the free list as chunks of classes, each the
    /// largest that fits and is aligned to its size.
    fn free_pieces(&self, mut at: usize, mut bytes: usize) {
        while bytes > 0 {
            // Each piece aligned to its size, so that it merges with its buddy.
            let piece = crate::free::piece(at, bytes);
            self.push_free(at, piece);
            at += piece;
            bytes -= piece;
        }
    }

    /// A block in memory it does not own: `backing`'s, which may be dirty. Freezing it does not protect it (a
    /// slab's pages are the pool's); its owner gets it back when the block is dropped.
    pub fn over(kind: u32, backing: Box<dyn Backing>) -> Block {
        let dirty = !backing.reads_zero();
        Block::over_with(kind, backing, dirty)
    }

    /// `over`, saying whether the backing may hold earlier bytes (`dirty`): a backing known to read zero (a new
    /// file, a new buffer) hands out fresh memory.
    pub fn over_with(kind: u32, backing: Box<dyn Backing>, dirty: bool) -> Block {
        let (base, reserved) = (backing.base(), backing.len());
        assert!(reserved >= PAGE && (base as usize).is_multiple_of(64), "a backing of at least a page, 64-byte aligned");
        // SAFETY: the backing's first bytes, its header's, are this block's alone.
        unsafe { Header::write_empty(base.cast::<Header>()) };
        let mut b = Block::make(base, reserved, 0, None, true, Some(backing), None);
        b.dirty = dirty;
        b.init(kind);
        b
    }

    /// Moves this open block into `backing`: its bytes copied whole, which is the whole move, since every
    /// reference inside it is self-relative. Nothing may hold a reference into this block, and no command read it.
    pub fn relocate(self, backing: Box<dyn Backing>) -> Block {
        assert!(self.writable, "only an open block moves");
        assert!(self.ledger.quiet(), "block ledger: a block moved with GPU work queued on it (decision 0487 R7)");
        let used = self.used();
        assert!(backing.len() >= used, "a backing of {} bytes for a block of {used}", backing.len());
        let base = backing.base();
        // An open block that outgrew its room, moved whole once (`grow_block`).
        unsafe { std::ptr::copy_nonoverlapping(self.base, base, used) };
        let b = Block::make(base, backing.len(), used, None, true, Some(backing), None);
        unsafe { b.header_mut().reserved = b.reserved as u64 };
        b
    }

    /// Lets go of the no-copy wrap `device_buffer` kept; the device must be done with it. It does not let the OS write
    /// back a file block's pages a kernel wrote: the driver holds them wired until the range is unmapped (decision
    /// 0295 §1 and §7, measured by `examples/deferrable`).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn release_device_buffer(&self) {
        self.gpu.lock().unwrap().take();
    }

    /// The wrap `device_buffer` keeps as it is now, and its length (none made yet, or a slab's block): what a program
    /// bound before the block grew, for a remap to find again (decision 0603).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn kept_device_buffer(&self, device: &rerail_device::device::Device) -> Option<(rerail_device::device::Buffer, usize)> {
        if device.is_cpu() || self.backing.as_ref().is_some_and(|b| b.buffer().is_some() || b.outer().is_some()) {
            return None;
        }
        self.gpu.lock().unwrap().clone()
    }

    /// The device buffer to bind this block with: its slab's own, or a wrap of its used extent in place
    /// (`rerail_device::device::wrap_host_memory`: no copy, decision 0353) made once and kept (remade, twice as long,
    /// only when the block has outgrown it).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn device_buffer(&self, device: &rerail_device::device::Device) -> Result<rerail_device::device::Buffer, String> {
        self.device_buffer_reaching(device, 0)
    }

    /// `device_buffer`, its wrap reaching `reach` bytes from the block's start at least (within its reservation): a
    /// launch whose kernels claim room past the used bytes, up to the capacity it gives them (decision 0736 D6).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn device_buffer_reaching(&self, device: &rerail_device::device::Device, reach: usize) -> Result<rerail_device::device::Buffer, String> {
        // A chunk of another block (a directory's region): that block's buffer, all of it, wrapped once, at the chunk's
        // offset.
        if let Some((o, at)) = self.backing.as_ref().and_then(|b| b.outer()) {
            return Ok(o.device_buffer_reaching(device, o.reserved())?.range(at as u64, self.reserved as u64));
        }
        // A CPU device's: its whole reservation by its address,
        // which it never outgrows, its used pages committed
        // (decision 0353: the block's own bytes, read in place).
        if device.is_cpu() && !self.backing.as_ref().and_then(|b| b.buffer()).is_some_and(|b| b.is_cpu()) {
            let used = (self.used().max(reach).div_ceil(1 << 20) << 20).min(self.reserved);
            crate::mem::commit(self.base, used).map_err(|e| format!("committing a block's {used} bytes for the host: {e}"))?;
            // SAFETY: the reservation outlives the wrap: a kernel's bind is held by the block's ledger (decision 0487).
            return unsafe { rerail_device::device::wrap_host_memory(device, self.base, self.reserved) };
        }
        if let Some(b) = self.backing.as_ref().and_then(|b| b.buffer()) {
            return Ok(b);
        }
        let mut kept = self.gpu.lock().unwrap();
        let used = self.used().max(reach).min(self.reserved);
        if let Some((b, len)) = kept.as_ref()
            && *len >= used
        {
            return Ok(b.clone());
        }
        let len = kept.as_ref().map_or(1 << 20, |k| k.1 * 2).max(used.div_ceil(1 << 20) << 20).min(self.reserved);
        // A measurement aid: `RERAIL_DEVICE_TRACE` prints where a block of 4 MB or more is wrapped for the device.
        if len >= 4 << 20 && std::env::var_os("RERAIL_DEVICE_TRACE").is_some() {
            eprintln!("RERAIL_DEVICE_TRACE a block wrapped, {} MB:\n{}", len >> 20, std::backtrace::Backtrace::force_capture());
        }
        // Its pages committed first, where a reservation's are committed as they are touched (Windows: a driver pins them).
        crate::mem::commit(self.base, len).map_err(|e| format!("committing a block's {len} bytes for the device: {e}"))?;
        // SAFETY: the block's pages outlive the wrap: it is kept by the block, and let go before they are unmapped.
        let b = unsafe { rerail_device::device::wrap_host_memory(device, self.base, len)? };
        *kept = Some((b.clone(), len));
        Ok(b)
    }

    /// The bytes from its start that `device_buffer`'s last buffer covers: a kernel running with it reads no further.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn device_extent(&self) -> usize {
        if self.backing.as_ref().is_some_and(|b| b.buffer().is_some() || b.outer().is_some()) {
            return self.reserved;
        }
        self.gpu.lock().unwrap().as_ref().map_or(0, |k| k.1)
    }

    fn init(&self, kind: u32) {
        #[cfg(windows)]
        self.ensure_committed(size_of::<Header>());
        self.ext.top.store(round_up(size_of::<Header>(), 64), Relaxed);
        let h = unsafe { &mut *(self.base as *mut Header) };
        h.magic = MAGIC;
        h.kind = kind;
        h.format = FORMAT;
        h.state = OPEN;
        h.reserved = self.reserved as u64;
        self.ext.kind.store(kind, Relaxed);
    }

    /// Whether its memory may hold earlier bytes (a backing that does not read zero: a pool's slab, a region's chunk
    /// taken again): a structure that needs a clear start clears it itself where this holds, and only there.
    pub fn holds_earlier(&self) -> bool {
        self.dirty
    }

    /// The block whose memory it is a chunk of, and the chunk's offset there (`Backing::outer`): none for a block of
    /// its own memory.
    pub fn outer(&self) -> Option<(&Block, usize)> {
        self.backing.as_ref().and_then(|b| b.outer())
    }

    /// Whether it lies in a slab of a pool's (`rerail_accel::gpu::shared::lease_block`), not memory of its own.
    pub fn in_slab(&self) -> bool {
        self.backing.is_some()
    }

    pub fn header(&self) -> &Header {
        unsafe { &*(self.base as *const Header) }
    }

    /// # Safety
    /// The block is open, and the caller is its one owner.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn header_mut(&self) -> &mut Header {
        assert!(self.writable);
        unsafe { &mut *(self.base as *mut Header) }
    }

    /// `size` bytes at `align`, from the front: many threads may allocate at once.
    pub fn alloc(&self, size: usize, align: usize) -> usize {
        self.try_alloc(size, align).unwrap_or_else(|| panic!("block full: {} more bytes past {} of {}", size, self.used(), self.reserved))
    }

    /// `size` bytes at `align`, or `None` when the block's reservation cannot hold them. Never zeroed: a dirty
    /// block's are what was there (`try_alloc_fresh`).
    pub fn try_alloc(&self, size: usize, align: usize) -> Option<usize> {
        self.alloc_fresh(size, align).map(|(at, _)| at)
    }

    /// `try_alloc`, and whether its bytes are fresh (read zero): false in a dirty block.
    pub fn try_alloc_fresh(&self, size: usize, align: usize) -> Option<(usize, bool)> {
        self.alloc_fresh(size, align)
    }

    fn alloc_fresh(&self, size: usize, align: usize) -> Option<(usize, bool)> {
        let (start, _) = self.bump(size, align)?;
        if self.dirty {
            // SAFETY: the bytes are the taker's.
            unsafe { handed_again(self.base.add(start), size) };
        }
        Some((start, !self.dirty))
    }

    /// `size` bytes at `align` from the front, handed out (`taken_front`): where, and the front before them.
    fn bump(&self, size: usize, align: usize) -> Option<(usize, usize)> {
        // A read-only block (a frozen file's mapping, `share`) has no room: an index a reader would add goes elsewhere.
        if !self.writable {
            return None;
        }
        let mut cur = self.ext.top.load(Relaxed);
        loop {
            let start = round_up(cur, align);
            let end = start + size;
            if end > self.reserved {
                return None;
            }
            match self.ext.top.compare_exchange_weak(cur, end, AcqRel, Relaxed) {
                Ok(_) => {
                    #[cfg(windows)]
                    self.ensure_committed(end);
                    if self.listed {
                        self.ledger.taken_front(start, size);
                    }
                    return Some((start, cur));
                }
                Err(c) => cur = c,
            }
        }
    }

    /// Gives back the tail of the last allocation (`size` bytes at `at`), keeping its first `keep` bytes. When
    /// another allocation came after it, nothing is given back. Whether it was. The tail must be unwritten: an
    /// allocation of a block that is not dirty is zero, as the mapping gave it.
    pub fn shrink_last(&self, at: usize, size: usize, keep: usize) -> bool {
        assert!(keep <= size);
        let shrunk = self.ext.top.compare_exchange(at + size, at + keep, AcqRel, Relaxed).is_ok();
        if shrunk && self.listed {
            self.ledger.untaken_tail(at, size, keep);
        }
        shrunk
    }

    /// `bytes` at `align` from the front, exact, as they lie (*Flat Views and Lifecycles* L4): an out block's claim,
    /// over which its structure writes its own state. Never zeroed as it is handed out, in a dirty block too. `None`
    /// when the block cannot hold them.
    pub fn try_claim(&self, bytes: usize, align: usize) -> Option<usize> {
        self.try_alloc(bytes, align)
    }

    /// `n` `T`s, claimed as `try_claim` claims (aligned to at least 8), as they lie.
    pub fn try_claim_t<T>(&self, n: usize) -> Option<*mut T> {
        self.try_claim(n * size_of::<T>(), align_of::<T>().max(8)).map(|at| self.ptr(at))
    }

    /// `try_claim_t` of a structure whose clear state is all zero bits (a count, an empty span), that state written
    /// over its exact room by the structure itself.
    pub fn try_claim_clear_t<T>(&self, n: usize) -> Option<*mut T> {
        let p = self.try_claim_t::<T>(n)?;
        // SAFETY: the claim just made, `n` `T`s, which nothing else holds.
        unsafe { p.cast::<u8>().write_bytes(0, n * size_of::<T>()) };
        Some(p)
    }

    /// `s`'s final form, settled into an exact claim of the block (`flat::Settle`; L4): where it lies. `None` when
    /// the block cannot hold its need.
    pub fn try_settle<S: crate::flat::Settle + ?Sized>(&self, s: &S) -> Option<&S::Final> {
        let at = self.try_claim(s.need().bytes, 8)?;
        // SAFETY: the block's memory, open and writable, lives as long as `self`; the claim is this call's alone.
        Some(unsafe { &*crate::flat::settle_into(self.base, self.reserved, at, s) })
    }

    /// Room for `n` `T`s, or `None` when the block cannot hold them: never zeroed (`try_alloc`).
    pub fn try_alloc_t<T>(&self, n: usize) -> Option<*mut T> {
        self.try_alloc(n * size_of::<T>(), align_of::<T>().max(8)).map(|at| self.ptr(at))
    }

    /// Room for `n` `T`s (`try_alloc_t`).
    pub fn alloc_t<T>(&self, n: usize) -> *mut T {
        self.ptr(self.alloc(n * size_of::<T>(), align_of::<T>().max(8)))
    }

    pub fn ptr<T>(&self, off: usize) -> *mut T {
        if !crate::TRUST_MAPPED {
            assert!(off <= self.reserved, "Block::ptr offset {off} past reserved {}", self.reserved);
        }
        unsafe { self.base.add(off) as *mut T }
    }

    /// Whether `p` lies in this block's reserved range.
    pub fn holds<T>(&self, p: *const T) -> bool {
        (p as usize).wrapping_sub(self.base as usize) < self.reserved
    }

    pub fn offset_of<T>(&self, p: *const T) -> usize {
        let o = p as usize - self.base as usize;
        assert!(o < self.reserved);
        o
    }

    pub fn base_ptr(&self) -> *mut u8 {
        self.base
    }

    /// Its reserved bytes as the flat layer's region: where a reference inside it is set (`Rel::set`).
    pub fn region(&self) -> rerail_delta_core::flat::Region<'_> {
        // SAFETY: its reserved range, mapped while it lives; reached through atomics or by its one writer.
        unsafe { rerail_delta_core::flat::Region::from_raw(self.base, self.reserved) }
    }

    /// Points the span at `s` (in this block) at the `n` `T`s from `target` (in this block). Refused (past its
    /// offset's reach, misaligned, or outside the block) is a writer's bug, and panics naming why.
    ///
    /// # Safety
    /// `s` is a span in this block that nothing else writes meanwhile.
    pub unsafe fn span<T>(&self, s: *const rerail_delta_core::flat::RelSpan<T>, target: *const T, n: usize) {
        let s = unsafe { &*s };
        s.set(&self.region(), target, n).unwrap_or_else(|e| panic!("a span in a block to {n} items at {target:p}: {e:?}"));
    }

    /// Points the reference at `r` (in this block) at `target` (in this block; null: none), as `span`.
    ///
    /// # Safety
    /// As `span`'s.
    pub unsafe fn rel<T>(&self, r: *const rerail_delta_core::flat::Rel<T>, target: *const T) {
        let r = unsafe { &*r };
        if target.is_null() {
            r.clear();
            return;
        }
        r.set(&self.region(), target).unwrap_or_else(|e| panic!("a reference in a block to {target:p}: {e:?}"));
    }

    /// Whether it may be written: an open block's, not a frozen file's mapping or a shared handle (`share`).
    pub fn is_writable(&self) -> bool {
        self.writable
    }

    pub fn reserved(&self) -> usize {
        self.reserved
    }

    /// Its front moved to `end` at least: room a device's kernels claimed past it, in the bytes the launch bound them
    /// (decision 0736 D6, `<ukl/delta/op.h>`'s `claim`), handed out as `try_claim` hands it out.
    pub fn claimed_to(&self, end: usize) {
        assert!(end <= self.reserved && self.writable, "a device's claims within a writable block's reservation");
        #[cfg(windows)]
        self.ensure_committed(end);
        let from = self.ext.top.fetch_max(end, AcqRel);
        if end > from && self.listed {
            self.ledger.taken_front(from, end - from);
        }
    }

    /// Bytes used so far (the frozen length, once frozen).
    #[inline]
    pub fn used(&self) -> usize {
        self.ext.top.load(Acquire)
    }

    pub fn set_root<T>(&self, p: *const T) {
        unsafe { self.header_mut().root = self.offset_of(p) as u64 };
    }

    pub fn root<T>(&self) -> &T {
        let off = usize::try_from(self.header().root).expect("block root offset overflows usize");
        if !crate::TRUST_MAPPED {
            let need = size_of::<T>();
            let end = off.checked_add(need).expect("block root end overflows usize");
            assert!(
                off >= size_of::<Header>()
                    && end <= self.reserved
                    && (self.base as usize).wrapping_add(off).is_multiple_of(align_of::<T>()),
                "block root at {off} ({need} bytes, align {}) out of bounds (reserved={}) or misaligned",
                align_of::<T>(),
                self.reserved
            );
        }
        // SAFETY: `off..off + size_of::<T>()` lies within `self.reserved` and is aligned for `T` (or `TRUST_MAPPED`).
        unsafe { &*(self.base.add(off) as *const T) }
    }

    /// The block's whole reserved byte extent, for bounds-checking relative pointers (`Rel::get_in`,
    /// `RelSpan::as_slice_in`) against the block's mapping between its guard pages.
    #[inline]
    pub fn extent_bytes(&self) -> &[u8] {
        // SAFETY: `self.base..self.base + self.reserved` is the block's committed/mapped extent.
        unsafe { std::slice::from_raw_parts(self.base, self.reserved) }
    }

    #[inline]
    pub fn bytes(&self, start: usize, end: usize) -> &[u8] {
        assert!(start <= end && end <= self.used());
        assert!(!self.is_host_stale(), "a read in place of a block whose host bytes are behind a device's copy: read it through its region (sync_host_range)");
        unsafe { std::slice::from_raw_parts(self.base.add(start), end - start) }
    }

    /// The start of where the next allocation at `align` would go: a range's start.
    pub fn mark(&self, align: usize) -> usize {
        self.alloc(0, align)
    }

    /// Whether its memory is a file's (a kept block, a journal's): the host's bytes are what its file holds.
    pub fn is_file(&self) -> bool {
        self.file.is_some() || self.mapped
    }

    /// Whether its host bytes are behind a device's copy (`Extent::host_stale`).
    #[inline]
    pub fn is_host_stale(&self) -> bool {
        self.ext.host_stale.load(Relaxed)
    }

    /// Marks its host bytes behind a device's copy, or current again (its region's, as versions move).
    pub fn set_host_stale(&self, stale: bool) {
        self.ext.host_stale.store(stale, Relaxed);
    }

    /// Its frozen length and state, written into its header: at its freeze, and again after a device's copy is
    /// brought into host bytes that were behind (the copy's header was the open block's).
    pub fn stamp_frozen(&self) {
        let len = self.used();
        // SAFETY: a frozen block's header is written only here, by its freeze or its region's download, under the
        // region's lock or before any reader exists; its pages are writable (a block frozen behind is not protected).
        unsafe {
            let h = &mut *(self.base as *mut Header);
            h.length = len as u64;
            fence(Release);
            std::ptr::write_volatile(&mut h.state, FROZEN);
        }
    }

    /// Freezes: the length, then the state, written last. A file block is truncated to its length. An anonymous
    /// block is made read-only, so a write after freeze faults instead of changing what readers see. A block whose
    /// host bytes are behind a device's copy (`is_host_stale`) is frozen as a record: read-only from now on, its pages
    /// left writable for the download that brings its bytes, which stamps its header (`stamp_frozen`).
    pub fn freeze(mut self) -> Frozen {
        self.drop_free_list();
        let len = self.used();
        let behind = self.is_host_stale();
        assert!(!(behind && self.file.is_some()), "a file block frozen with its bytes on a device: bring them to the host first");
        if !behind {
            self.stamp_frozen();
        }
        if let Some(f) = &self.file {
            #[cfg(windows)]
            {
                // On Windows, `set_len` fails with `ERROR_USER_MAPPED_FILE` while a view maps the file, leaving
                // every frozen file block at its full sparse reservation (tens of MiB to 16 GiB). Copying a test
                // store template (`std::fs::copy`) then materializes sparse tails as dense zeros and fills the disk
                // (`STATUS_IN_PAGE_ERROR`). Unmap the writable view first, truncate to the exact frozen `len`,
                // re-map read-only, and mark the file read-only on disk.
                let _ = crate::windows::flush_view(self.base, len);
                self.gpu.get_mut().unwrap_or_else(|e| e.into_inner()).take();
                let weak = self.ledger.begin_relocate();
                if let Some(vm) = self.vm.take() {
                    unsafe { crate::mem::release_guarded(vm) };
                } else {
                    crate::windows::unmap_view(self.base);
                }
                f.set_len(len as u64).expect("truncate a frozen file block");
                let vm = crate::mem::map_file_guarded(f, len, false, crate::mem::VmOptions::for_file(len, false))
                    .expect("re-map frozen file block read-only");
                self.base = vm.base;
                self.reserved = len;
                self.ext.base.store(vm.base as usize, Relaxed);
                self.vm = Some(vm);
                self.ledger.finish_relocate(vm.base as usize, len, weak);
                // Frozen: read-only on disk too (`mapped`, decision 0574).
                crate::mapped::mark_frozen(f).expect("mark a frozen block's file read-only");
            }
            #[cfg(not(windows))]
            {
                cut(f, len as u64).expect("truncate a journal block");
                // Frozen: read-only on disk too (`mapped`, decision 0574).
                crate::mapped::mark_frozen(f).expect("mark a frozen block's file read-only");
            }
        } else if self.backing.is_none() {
            // A free-listed block's reservation past its length goes back: nothing is written there now.
            // Whole 1 MiB below `HUGE_PAGE`, whole 2 MiB (`HUGE_PAGE`) at or above `HUGE_PAGE` so frozen
            // huge-page blocks keep a single unsplit huge-page VMA; never under a device buffer wrap.
            let trim_unit = if len >= crate::HUGE_PAGE { crate::HUGE_PAGE } else { 1 << 20 };
            #[allow(unused_mut)]
            let mut keep = round_up(len.max(1 << 20), trim_unit).min(self.reserved);
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            if let Some((_, l)) = self.gpu.lock().unwrap().as_ref() {
                keep = keep.max(*l).min(self.reserved);
            }
            if self.trims && keep < self.reserved {
                if let Some(vm) = self.vm.as_mut() {
                    unsafe { crate::mem::trim_guarded(vm, keep) };
                    self.reserved = vm.mapped_len;
                    self.ledger.resized(vm.mapped_len);
                } else {
                    unsafe { crate::mem::release(self.base.add(keep), self.reserved - keep) };
                    self.reserved = keep;
                    self.ledger.resized(keep);
                }
            }
            if !behind {
                unsafe { crate::mem::protect_read(self.base, self.reserved) };
                if self.reserved >= crate::HUGE_PAGE {
                    crate::mem::advise_huge_pages(self.base, self.reserved);
                }
            }
        }
        let mut b = self;
        // Nothing is left to truncate, and the mapping outlives the file's handle: it is closed.
        #[cfg(any(unix, windows))]
        {
            b.file = None;
        }
        b.writable = false;
        Frozen(Arc::new(b))
    }

    /// Drops the free list (a freeze's): the pages its chunks leave with no live byte go to the OS, and none is taken
    /// again.
    fn drop_free_list(&mut self) {
        if !self.listed {
            return;
        }
        // The ledger gives back the pages its free chunks leave with no live byte (R6), an anonymous block's.
        self.ledger.untrack_list();
        self.listed = false;
        self.ext.free.store(0, Relaxed);
        self.trims = true;
    }

    /// Seals a block whose state is written later, by someone else (a deferrable slab, decision 0295 §1): its length
    /// is written and it takes no more writes, but its state stays open, and nothing is truncated or protected. Its
    /// readers in the process read it as any frozen block.
    pub fn seal(self) -> Frozen {
        let len = self.used();
        unsafe {
            let h = self.header_mut();
            h.length = len as u64;
            fence(Release);
        }
        let mut b = self;
        b.writable = false;
        Frozen(Arc::new(b))
    }

    /// Maps the block in the file at `path` as it is, open or frozen (a store's block that one process appends to and
    /// others read up to an end they are told, decision 0401): its magic and kind checked, its whole file mapped,
    /// writable or not. Read-only, it keeps no descriptor: the mapping outlives it, and a store's reader holds none of
    /// its files open. Without shared mappings (WASI) the file is read into memory, and a writer writes it back itself
    /// (`bytes`). On Windows a view's length is the file's, which a frozen block's may pass (`cut`).
    pub fn map_file(path: &Path, kind: u32, writable: bool) -> io::Result<Block> {
        let invalid = |what: String| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {what}", path.display()));
        // The file and its folder the user's (`mapped`): an open block's may be its writer's to write still.
        let f = if writable { crate::mapped::open_write(path, false, false)? } else { crate::mapped::open_read(path, false)? };
        let len = f.metadata()?.len() as usize;
        if len < size_of::<Header>() {
            return Err(invalid(format!("{len} bytes, shorter than a header")));
        }
        if len > crate::MAX_BLOCK_BYTES {
            return Err(invalid(format!("{len} bytes exceeds MAX_BLOCK_BYTES={}", crate::MAX_BLOCK_BYTES)));
        }
        #[cfg(any(unix, windows))]
        let b = {
            let vm = crate::mem::map_file_guarded(&f, len, writable, crate::mem::VmOptions::for_file(len, writable))?;
            let mut b = Block::make(vm.base, len, len, Some(f), writable, None, Some(vm));
            if !writable {
                b.file = None;
            }
            b
        };
        #[cfg(not(any(unix, windows)))]
        let b = {
            let mut f = f;
            let reserved = len.div_ceil(PAGE) * PAGE;
            let p = crate::mem::reserve(reserved);
            // The kernel reads and writes a reservation's pages without faulting them in (Windows: `crate::windows`).
            crate::mem::commit(p, len)?;
            std::io::Read::read_exact(&mut f, unsafe { std::slice::from_raw_parts_mut(p, len) })?;
            Block::make(p, reserved, len, None, writable, None, None)
        };
        let _ = b.ext.path.set(path.to_path_buf());
        let h = b.header();
        if h.magic != MAGIC || h.kind != kind {
            return Err(invalid(format!("not a block of kind {kind}")));
        }
        if h.format != FORMAT {
            return Err(invalid(format!("a block of format {}, not {FORMAT}", h.format)));
        }
        if h.state != OPEN && h.state != FROZEN {
            return Err(invalid(format!("state {}", h.state)));
        }
        Ok(b)
    }

    /// What is written in a block mapped from its file on the disk, with `Flush::Synced`: its dirty pages written
    /// back, then the file flushed (a barrier on macOS, `fdatasync` elsewhere). Otherwise nothing: the OS writes the
    /// pages back at its own pace (decision 0481). Nothing to do for a block with no file.
    #[cfg(any(unix, windows))]
    pub fn sync_mapped(&self, flush: Flush) -> io::Result<()> {
        if !flush.waits() {
            return Ok(());
        }
        // The pages written: nothing past `used` is (a kept file's reservation is hundreds of MB, its facts a few;
        // asked of the whole, the kernel walked every page of it, Q361).
        let written = self.used().next_multiple_of(PAGE).min(self.reserved);
        // Windows: the view's dirty pages written, then the file's buffers flushed (`FlushViewOfFile` waits for no
        // disk).
        #[cfg(windows)]
        {
            crate::windows::flush_view(self.base, written)?;
            return match &self.file {
                Some(f) => f.sync_data(),
                None => Ok(()),
            };
        }
        #[cfg(unix)]
        {
            // SAFETY: the block's own mapping, its first `written` bytes.
            if unsafe { libc::msync(self.base.cast(), written, libc::MS_SYNC) } != 0 {
                return Err(io::Error::last_os_error());
            }
            let Some(f) = &self.file else { return Ok(()) };
            #[cfg(target_os = "macos")]
            let done = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_BARRIERFSYNC) };
            #[cfg(not(target_os = "macos"))]
            let done = unsafe { libc::fdatasync(f.as_raw_fd()) };
            if done != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
    }

    /// The file a block maps, when it maps one.
    pub fn mapped_file(&self) -> Option<&File> {
        self.file.as_ref()
    }

    /// Maps a block's file read-only, valid only if it was frozen whole: magic, kind, state, and the length its
    /// header says is the file's.
    pub fn open_file(path: &Path, kind: u32) -> Result<Frozen, String> {
        // Frozen: read-only, the user's, in a folder of the user's alone (`mapped`).
        let f = crate::mapped::open_read(path, true).map_err(|e| e.to_string())?;
        let len = f.metadata().map_err(|e| e.to_string())?.len() as usize;
        if len < size_of::<Header>() {
            return Err(format!("{}: {len} bytes, shorter than a header", path.display()));
        }
        let b = Block::map_read(f, len)?;
        b.check_frozen(len, kind).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Frozen(Arc::new(b)))
    }

    /// The whole of `f`, `len` bytes, mapped read-only. The mapping keeps the pages, so the file is closed (`f`,
    /// dropped as this returns).
    #[cfg(any(unix, windows))]
    fn map_read(f: File, len: usize) -> Result<Block, String> {
        let vm = crate::mem::map_file_guarded(&f, len, false, crate::mem::VmOptions::for_file(len, false)).map_err(|e| e.to_string())?;
        // A mapping (counted as one by `make`), its file let go.
        let mut b = Block::make(vm.base, len, len, Some(f), false, None, Some(vm));
        b.file = None;
        Ok(b)
    }

    /// No mapping (WASI): the whole of `f`, `len` bytes, read into a reservation of its own.
    #[cfg(not(any(unix, windows)))]
    fn map_read(mut f: File, len: usize) -> Result<Block, String> {
        if len > crate::MAX_BLOCK_BYTES {
            return Err(format!("{len} bytes exceeds MAX_BLOCK_BYTES={}", crate::MAX_BLOCK_BYTES));
        }
        let p = crate::mem::reserve(len.div_ceil(PAGE) * PAGE);
        // The kernel reads and writes a reservation's pages without faulting them in (Windows: `crate::windows`).
        crate::mem::commit(p, len).map_err(|e| e.to_string())?;
        std::io::Read::read_exact(&mut f, unsafe { std::slice::from_raw_parts_mut(p, len) }).map_err(|e| e.to_string())?;
        Ok(Block::make(p, len.div_ceil(PAGE) * PAGE, len, None, false, None, None))
    }

    /// Whether the block, its file's `len` bytes, was frozen whole as a block of `kind`: magic, kind, state, and the
    /// length its header says is the file's.
    fn check_frozen(&self, len: usize, kind: u32) -> Result<(), String> {
        let at = frozen_at(unsafe { std::slice::from_raw_parts(self.base, len) }, kind)?;
        // Windows cuts no file a view maps (`cut`; `deferrable`'s module doc): a frozen block's file can be longer than
        // the block it holds, its header saying the block's length.
        #[cfg(windows)]
        let len = if at.length <= len { at.length } else { len };
        if at.length != len {
            return Err(format!("header says {} bytes, the file has {len}", at.length));
        }
        Ok(())
    }
}

impl Drop for Block {
    /// Its memory goes through its ledger: at once, or when the GPU work queued on it completes (R5).
    fn drop(&mut self) {
        let backing = self.backing.take();
        let vm = self.vm.take();
        let (base, reserved, mapped) = (self.base as usize, self.reserved, self.mapped);
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let wrap = self.gpu.get_mut().unwrap_or_else(|e| e.into_inner()).take();
        self.ledger.let_go(Box::new(move || {
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            drop(wrap);
            match backing {
                Some(slab) => drop(slab),
                None => {
                    if let Some(vm) = vm {
                        unsafe { crate::mem::release_guarded(vm) };
                    } else if mapped {
                        // A file's mapping was never `reserve`'s: it is unmapped without counting.
                        crate::mem::uncounted(reserved);
                        unsafe { crate::mem::release_mapping(base as *mut u8, reserved) };
                    } else {
                        unsafe { crate::mem::release(base as *mut u8, reserved) };
                    }
                }
            }
        }));
    }
}

/// `f` cut to `len` bytes; on Windows, where a view maps no file it may cut, only once no view maps it
/// (`windows::cut`).
pub(crate) fn cut(f: &File, len: u64) -> io::Result<()> {
    #[cfg(windows)]
    return crate::windows::cut(f, len);
    #[cfg(not(windows))]
    f.set_len(len)
}

/// A frozen block: read-only, shared by any number of readers.
#[derive(Clone)]
pub struct Frozen(Arc<Block>);

impl Deref for Frozen {
    type Target = Block;
    #[inline]
    fn deref(&self) -> &Block {
        &self.0
    }
}

impl Frozen {
    /// Its block, by handle: what a region of it holds (`region::whole`).
    pub fn arc(&self) -> &Arc<Block> {
        &self.0
    }
}

/// A run of `T`s in a shared block, read as a slice by the host: an array the host builds once and the device then
/// reads in the same block (decision 0289 §3). A frozen region (decision 0491): its block lives, and its chunk stays
/// taken, as long as any of its `Cells`, or a GPU use of it, does.
pub struct Cells<T: crate::Pod>(crate::region::Frozen<T>);

impl<T: crate::Pod> Cells<T> {
    /// Up to `capacity` `T`s, as their memory held them (never zeroed), filled by `fill`, which returns how many it used: the rest is given back to the
    /// block when nothing was allocated after it (`region::Mutable::truncate`). `None` when the block cannot hold
    /// `capacity`.
    pub fn build(block: &Arc<Block>, capacity: usize, fill: impl FnOnce(&mut [T]) -> usize) -> Option<Self> {
        let mut m = crate::region::Mutable::<T>::alloc(block, capacity, "cells")?;
        let len = fill(&mut m.write());
        assert!(len <= capacity, "cells filled past their capacity");
        m.truncate(len);
        Some(Cells(m.freeze()))
    }

    /// The block it is in.
    pub fn block(&self) -> &Arc<Block> {
        self.0.region().block()
    }

    /// Its region, as the device binds it.
    pub fn frozen(&self) -> &crate::region::Frozen<T> {
        &self.0
    }

    pub fn as_ptr(&self) -> *const T {
        self.0.as_ptr()
    }
}

impl<T: crate::Pod> Deref for Cells<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T: crate::Pod + std::fmt::Debug> std::fmt::Debug for Cells<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Where a frozen block's root lies and how long it is, as its header says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub root: usize,
    pub length: usize,
}

/// The alignment of a framed block's root and length (`frame`): a block that follows another starts aligned.
pub const FRAME_ALIGN: usize = 64;

/// Checks the frozen block of `kind` at the start of `bytes` (a file of one block, or one of several written one
/// after another): its magic and kind, its state frozen, its length within `bytes`, its root (when set) within its
/// length.
pub fn frozen_at(bytes: &[u8], kind: u32) -> Result<At, String> {
    if bytes.len() < size_of::<Header>() {
        return Err(format!("{} bytes, shorter than a header", bytes.len()));
    }
    // SAFETY: at least a header's bytes; every field is a plain integer, read unaligned.
    let h: Header = unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast::<Header>()) };
    if h.magic != MAGIC || h.kind != kind {
        return Err(format!("not a block of kind {kind}"));
    }
    if h.format != FORMAT {
        return Err(format!("a block of format {}, not {FORMAT}", h.format));
    }
    if h.state != FROZEN {
        return Err(format!("not frozen (state {})", h.state));
    }
    let (root, length) = (h.root as usize, h.length as usize);
    // A root of 0 is none set (a block whose root was never set); any other lies past the header.
    if length > bytes.len() || (root != 0 && root < size_of::<Header>()) || root > length {
        return Err(format!("header says {length} bytes from a root at {root}, of {} bytes", bytes.len()));
    }
    Ok(At { root, length })
}

/// The header of a frozen block of `kind` whose root is `root_len` bytes, framed to be written with them: the
/// header's bytes, padded to where the root starts (`FRAME_ALIGN`), and the zeros that pad the root to the block's
/// length. A block made whole elsewhere (a file written by `write`, not mapped) reads as any frozen block.
pub fn frame(kind: u32, root_len: usize) -> (Vec<u8>, Vec<u8>) {
    let root = round_up(size_of::<Header>(), FRAME_ALIGN);
    let length = root + round_up(root_len, FRAME_ALIGN);
    let h = Header {
        magic: MAGIC,
        kind,
        format: FORMAT,
        state: FROZEN,
        delta: 0,
        length: length as u64,
        reserved: length as u64,
        root: root as u64,
        base: 0,
        cost: std::sync::atomic::AtomicU64::new(0),
    };
    let mut head = vec![0u8; root];
    // SAFETY: `head` holds at least a header; every field is a plain integer.
    unsafe { std::ptr::write_unaligned(head.as_mut_ptr().cast::<Header>(), h) };
    (head, vec![0u8; length - root - root_len])
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A join capture's view of blocks (`ledger::placed_at`, `freeze_copy`): an anonymous block found by an address
    /// inside it, its used bytes copied and frozen, mapped back from the copy's file, which the mapping names.
    #[test]
    fn a_captured_blocks_copy_maps_and_names_its_file() {
        let b = Block::anon(kind::SCRATCH, 1 << 20);
        let at = b.alloc(4096, 8);
        let base = b.bytes(0, b.used()).as_ptr() as usize;
        let p = crate::ledger::placed_at(base + at + 100).expect("the block is found by an address inside it");
        assert_eq!((p.start, p.kind, p.top, p.anon, p.path.is_none()), (base, kind::SCRATCH, b.used(), true, true));
        let mut copy = b.bytes(0, b.used()).to_vec();
        freeze_copy(&mut copy);
        let dir = std::env::temp_dir().join(format!("rerail-block-capture-{}", std::process::id()));
        crate::mapped::make_folder(&dir).unwrap();
        let path = dir.join("copy.blk");
        std::fs::write(&path, &copy).unwrap();
        let m = Block::map_file(&path, kind::SCRATCH, false).expect("the copy maps as a block");
        assert_eq!(m.header().state, FROZEN);
        assert_eq!(m.header().length as usize, copy.len());
        let mbase = m.bytes(0, 8).as_ptr() as usize;
        let q = crate::ledger::placed_at(mbase + 16).expect("the mapped copy is found");
        assert_eq!((q.start, q.anon, q.path.as_deref()), (mbase, false, Some(path.as_path())));
        drop(m);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Memory that held earlier bytes (a recycled slab's): every byte `0xab`.
    struct Dirty(*mut u8, std::alloc::Layout);

    // SAFETY: its memory is its own.
    unsafe impl Send for Dirty {}
    // SAFETY: as above.
    unsafe impl Sync for Dirty {}

    impl Backing for Dirty {
        fn base(&self) -> *mut u8 {
            self.0
        }
        fn len(&self) -> usize {
            self.1.size()
        }
    }

    impl Drop for Dirty {
        fn drop(&mut self) {
            // SAFETY: allocated with this layout.
            unsafe { std::alloc::dealloc(self.0, self.1) };
        }
    }

    /// *Flat Views and Lifecycles* L4: an out block's claims are exact and handed out as they lie, in a dirty block
    /// too (nothing zeroes them, nor counts a zeroing); a structure whose clear state is zero writes it over its exact
    /// room; a final form settles into a claim of its need exactly.
    #[test]
    fn an_out_blocks_claims_are_exact_and_never_zeroed() {
        use rerail_delta_core::sketch::{SketchW, WORK_BYTES, reading};
        let layout = std::alloc::Layout::from_size_align(1 << 20, PAGE).unwrap();
        // SAFETY: a non-zero size.
        let base = unsafe { std::alloc::alloc(layout) };
        unsafe { base.write_bytes(0xab, 1 << 20) };
        let b = Block::over(kind::FACTS, Box::new(Dirty(base, layout))).trimmed();
        let p: *mut u64 = b.try_claim_t(100).unwrap();
        // As it lies: the dirty block's earlier bytes (in a debug build, `POISON` over them), never zero.
        assert!((0..100).all(|i| unsafe { *p.add(i) } != 0), "a claim is handed out as it lies, not zeroed");
        let q: *mut u32 = b.try_claim_clear_t(100).unwrap();
        assert!((0..100).all(|i| unsafe { *q.add(i) } == 0), "a clear claim's structure wrote its zero state");
        assert_ne!(unsafe { *q.add(100).cast::<u8>() }, 0, "and nothing past it");
        let mut work = vec![0u64; WORK_BYTES / 8 + 1];
        let bytes = unsafe { std::slice::from_raw_parts_mut(work.as_mut_ptr().cast::<u8>(), WORK_BYTES) };
        let mut s = SketchW::over(bytes).unwrap();
        for v in 0..1000 {
            s.add(v % 37);
        }
        let used = b.used();
        let kept = b.try_settle(&s).unwrap();
        assert_eq!(b.used() - used.next_multiple_of(8), s.encoded_len().next_multiple_of(8), "a settle claims its need exactly");
        assert_eq!(kept.len(), s.encoded_len());
        let r = reading(kept).expect("its kept bytes read");
        assert_eq!((r.rows, r.ndv), (1000, 37));
    }

    /// The descriptors this process has open.
    fn open_descriptors() -> usize {
        std::fs::read_dir("/dev/fd").expect("/dev/fd").count()
    }

    /// Frozen file blocks hold no descriptor: a store keeps many segments mapped at once (its caches hold them), and
    /// a descriptor each reached the default limit of 1,024 (`unable to open database file` from SQLite after).
    #[test]
    fn frozen_file_blocks_hold_no_descriptor() {
        const N: usize = 256;
        let dir = std::env::temp_dir().join(format!("rerail-block-descriptors-{}", std::process::id()));
        crate::mapped::make_folder(&dir).unwrap();
        let before = open_descriptors();
        let mut held = Vec::new();
        for i in 0..N {
            let path = dir.join(format!("{i}.block"));
            let block = Block::file(&path, kind::JOURNAL, PAGE).unwrap();
            block.alloc(64, 64);
            held.push(block.freeze());
            held.push(Block::open_file(&path, kind::JOURNAL).unwrap());
        }
        let grown = open_descriptors().saturating_sub(before);
        assert_eq!(held.iter().map(|b| b.used()).min(), held.iter().map(|b| b.used()).max(), "every block read back whole");
        drop(held);
        std::fs::remove_dir_all(&dir).unwrap();
        // Other tests of this binary open files meanwhile: a bound well under the blocks' count, not an exact one.
        assert!(grown < N / 4, "{} frozen file blocks held {grown} more descriptors open", 2 * N);
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn block_root_and_ptr_reject_corrupt_offsets_without_segfault() {
        let b = Block::anon(kind::JOURNAL, PAGE);
        let reserved = b.reserved;
        let hdr_mut = b.base.cast::<Header>();

        for bad_root in [
            0u64,
            (size_of::<Header>() - 8) as u64,
            (size_of::<Header>() + 1) as u64, // misaligned for u64
            (reserved - 4) as u64,            // overflows reserved for 8-byte T
            reserved as u64,                  // points into trailing PROT_NONE guard page
            u64::MAX,
        ] {
            // SAFETY: exclusive ownership of anonymous test block `b`; simulating post-load corruption.
            unsafe { (*hdr_mut).root = bad_root };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = b.root::<u64>();
            }));
            assert!(r.is_err(), "corrupt header.root={bad_root:#x} must panic cleanly");
        }

        // `Block::ptr` past reserved must panic cleanly instead of returning a guard-page pointer.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = b.ptr::<u64>(reserved + 8);
        }));
        assert!(r.is_err(), "Block::ptr past reserved must panic cleanly");
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn journal_entries_clamps_corrupt_count_and_rejects_oob_span() {
        let b = Block::anon(kind::JOURNAL, PAGE);
        crate::journal::init(&b, 2);
        let root_ptr = b.root::<crate::journal::JournalRoot>() as *const _ as *mut crate::journal::JournalRoot;
        // Corrupt count `n` past `entries.len()`: `journal::entries` must clamp to 2.
        unsafe { (*root_ptr).n.store(999_999, Relaxed) };
        assert_eq!(crate::journal::entries(&b).len(), 2);

        // Corrupt `entries` span length past block extent: must panic cleanly via `as_slice_in`.
        unsafe {
            let len_ptr = (&raw mut (*root_ptr).entries).cast::<u32>().add(1);
            *len_ptr = 999_999;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = crate::journal::entries(&b);
        }));
        assert!(r.is_err(), "journal::entries with OOB RelSpan must panic cleanly");
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn chunk_far_rejects_overflow_and_oob() {
        let b = Block::anon(kind::SCRATCH, PAGE);
        b.alloc(64, 64);
        let frozen = b.freeze();
        let bad_doc = crate::chunk::Doc {
            key: 1,
            nodes: u32::MAX,
            kind: crate::chunk::Far { block: 0, at: u32::MAX - 2 },
            parent: crate::chunk::Far { block: 0, at: 0 },
            name: crate::chunk::Far { block: 0, at: 0 },
        };
        let bound = [frozen];
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = bad_doc.kind(&bound);
        }));
        assert!(r.is_err(), "Doc::kind with overflowing Far offset/nodes must panic cleanly");
    }
}
