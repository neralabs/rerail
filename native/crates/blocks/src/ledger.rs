//! A block's ledger (decision 0487): the one place that knows which of its chunks are live, which GPU work is queued
//! on it, and when its chunks and its memory may go. Every hand-out, free, page given to the OS and release of the
//! block's memory goes through it, and what cannot work fails here, the chunk named.
//!
//! ```text
//! let f = Fence::new();            // one per command buffer
//! f.reads(&block);                 // before a kernel that reads it is encoded
//! block.free_chunk(at, n);         // retiring: its bits stay live, nothing is allocated over it
//! f.complete();                    // the command buffer's completion handler: the chunk goes on the free list
//! ```
//!
//! Bookkeeping on the CPU (the user, 2026-11-19: "Bookkeeping / scoreboards / schedules can be on the CPU"): a bit a
//! 64 bytes for what is live and one for where each live chunk starts, in a block that keeps a free list; the GPU's
//! uses by epoch. The chunks themselves stay in the block.

use crate::block::{Extent, PAGE};
use crate::free::MIN_LOG;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// How a GPU use reaches the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

/// How a freed chunk goes back.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Freeing {
    /// The pages it leaves with no live byte go to the OS (an anonymous block's, when the owner asks).
    pub pages: bool,
}

/// A chunk freed while a GPU use that began before it was queued: freed when every use of an epoch up to `epoch` is.
struct Retiring {
    at: usize,
    len: usize,
    how: Freeing,
    epoch: u64,
}

/// A GPU use of one chunk, which the CPU's own access is checked against (R4), and the fence whose work it is: what
/// a device keeping its own copy writes back (`written`, decision 0751).
struct ChunkUse {
    id: u64,
    at: usize,
    len: usize,
    access: Access,
    fence: usize,
}

#[derive(Default)]
struct State {
    /// It keeps free lists (false: a bump block, or a frozen one).
    listed: bool,
    /// Whether chunks are tracked: a bit a 64 bytes, live and start.
    tracked: bool,
    live: Vec<u64>,
    starts: Vec<u64>,
    /// The epoch new GPU uses begin in; a retiring free moves it on.
    epoch: u64,
    /// GPU uses queued, by the epoch they began in, the oldest first.
    open: Vec<(u64, u32)>,
    chunks: Vec<ChunkUse>,
    next_id: u64,
    /// Frees waiting for the GPU uses queued before them, in the order they were freed (their epochs ascending): those
    /// older than the oldest use still open finish from the front.
    retiring: std::collections::VecDeque<Retiring>,
    /// A bit a 64 bytes: where a retiring chunk starts, so a second free of it is found by its bit, not by a scan of
    /// the frees retiring (thousands at a time where a block's GPU uses overlap: 12 G entries scanned in a run on all,
    /// under the block's lock, 2026-11-29).
    retiring_at: Vec<u64>,
    /// The block's memory, handed over by its drop while a use was queued: let go when the last completes.
    gone: Option<Box<dyn FnOnce() + Send>>,
    /// The free chunks by class (decision 0342, amended by 0494 step 6): here, not in the chunks, so a free chunk's
    /// pages hold nothing and go to the OS once no live chunk shares them. Each chunk is aligned to its size, and
    /// merged with its buddy when both are free; the lowest first is taken.
    lists: Vec<std::collections::BTreeSet<usize>>,
    /// A bit a page: given to the OS, and marked in use again when a chunk handed out reaches it.
    given: Vec<u64>,
    /// The bytes of free chunks under `GIVE_MIN` freed since their pages were last given, less those taken again: about
    /// what the lists hold in memory. Past `RESIDENT_FREE_MAX` the block trims (`trim_locked`).
    resident_free: usize,
    /// A trim gives (`trim`): pages go back even where frees hold theirs (`hold_give_backs`).
    trimming: bool,
}

/// A block's ledger. The block holds it, and so does every fence with a use of the block, so its memory outlives the
/// GPU's work.
pub struct Ledger {
    state: Mutex<State>,
    /// GPU uses of chunks queued now (`State::chunks`' length): with none, a CPU access is checked without the lock
    /// (a block's arrays are read and written at every value, `cpu_read`, `cpu_write`).
    chunk_uses: std::sync::atomic::AtomicUsize,
    /// Signalled as a GPU use of it ends: what a CPU access gated on one waits for (`cpu_locked`, decision 0751).
    ended: Condvar,
    /// GPU uses queued now, of the block or a chunk (`State::open`'s counts): whether it is quiet, without the lock (a
    /// thread's stack asks at each pop, `scratch::Stack::settle`).
    uses: std::sync::atomic::AtomicUsize,
    /// The block's own region while a handle holds it (`region::whole`, decision 0491 step 3): what a kernel's bind
    /// of the block, found by address, pins (`region::bind_address`).
    pub(crate) root: Mutex<std::sync::Weak<crate::region::Region>>,
    base: std::sync::atomic::AtomicUsize,
    /// Its entry's place among the live ledgers at its base (`BLOCKS`' key): the order they were made in.
    seq: u64,
    /// Its descriptor (decision 0740): the number anything names its block by, given back when its memory goes.
    desc: u32,
    /// Its pages may go to the OS: an anonymous block's (a slab's are the device buffer's, a file's are written back).
    pages: bool,
    ext: Arc<Extent>,
    /// Kept found by its address with no holder (`Tracked::keep_ledger`: a pool's buffer between leases, decision
    /// 0745), until a holder takes it again (`Tracked::on`). Not a live block's: `placed_at` passes over it, so a
    /// stale word that points into an idle buffer is not read as the memory of one (a launch's capture).
    idle: std::sync::atomic::AtomicBool,
    /// The outermost live ledger whose memory held all of its own when it was made (a pooled lease's, a lease block's):
    /// What a reference to its memory names (`named`, decision 0749): a kernel binds the outermost memory, so a
    /// launch binds few buffers however many leases and blocks lie in them. None: it is outermost itself.
    outer: Option<Arc<Ledger>>,
}

/// CPU accesses gated on a GPU use of their bytes (`Ledger::cpu_locked`): each waited for its fence.
static GATED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// CPU accesses gated so far on a GPU use of their bytes, each waiting for its fence (decision 0751 §3).
pub fn gated() -> u64 {
    GATED.load(Relaxed)
}

/// Submissions held back at their commit for a conflicting one made before them (`Fence::admit`).
static ADMITTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Submissions held back so far at their commit until a conflicting one made before them was committed (decision
/// 0751 §3).
pub fn admitted_after() -> u64 {
    ADMITTED.load(Relaxed)
}

/// What is wrong, found under the lock and reported after it is let go (a poisoned ledger would fail every later use).
type Verdict = Result<(), String>;

fn fail(v: Verdict) {
    if let Err(e) = v {
        panic!("block ledger: {e}");
    }
}

const G: usize = 1 << MIN_LOG;

/// The least free chunk, merged with its free buddies (`Ledger::put`), whose pages a free gives to the OS: a smaller
/// one stays on its list with its pages, for the next chunk of its class. A run's short-lived vectors and rows free and
/// take chunks of a few KB thousands of times a second; giving each one's pages back and faulting them in again at the
/// next take was a `madvise` a free and a page fault a page (t57 §8: about 2,000 of 163,000 working samples in
/// give-back and reuse on the M3's `all`, and the kernel's page faults 30,000). A chunk of this size or more (a dead
/// relation's chunks, which interleave with a live neighbour's and so never merge: `rows`' Q76 test), or a small one
/// whose merge reaches it, goes back at once, as before.
pub(crate) const GIVE_MIN: usize = 256 << 10;

/// The most a block's free chunks under `GIVE_MIN` hold in memory before it gives every free chunk's whole pages to
/// the OS (`trim_locked`). A run's churn of small vectors takes back what it frees, so its lists stay under it and keep
/// their pages (t57 §8); what is freed and not taken again (a dead stratum's indexes and scratch) goes once it adds up.
/// On the 300-file bench the lists held 376 MB in memory at the footprint's peak, over about 80 blocks.
pub(crate) const RESIDENT_FREE_MAX: usize = 8 << 20;

fn bits_range(bits: &[u64], from: usize, to: usize, mut each: impl FnMut(u64, u64) -> bool) -> bool {
    // Calls `each(word, mask)` over the words covering bits `from..to`; stops at the first `false`.
    let mut i = from;
    while i < to {
        let w = i / 64;
        let lo = i % 64;
        let hi = (to - w * 64).min(64);
        let mask = if hi - lo == 64 { !0 } else { ((1u64 << (hi - lo)) - 1) << lo };
        if !each(bits.get(w).copied().unwrap_or(0), mask) {
            return false;
        }
        i = w * 64 + hi;
    }
    true
}

fn any(bits: &[u64], from: usize, to: usize) -> bool {
    !bits_range(bits, from, to, |w, m| w & m == 0)
}

fn all(bits: &[u64], from: usize, to: usize) -> bool {
    bits_range(bits, from, to, |w, m| w & m == m)
}

fn set(bits: &mut Vec<u64>, from: usize, to: usize, on: bool) {
    if to.div_ceil(64) > bits.len() {
        bits.resize(to.div_ceil(64), 0);
    }
    let mut i = from;
    while i < to {
        let w = i / 64;
        let lo = i % 64;
        let hi = (to - w * 64).min(64);
        let mask = if hi - lo == 64 { !0 } else { ((1u64 << (hi - lo)) - 1) << lo };
        if on {
            bits[w] |= mask;
        } else {
            bits[w] &= !mask;
        }
        i = w * 64 + hi;
    }
}

fn bit(bits: &[u64], i: usize) -> bool {
    bits.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
}

impl Ledger {
    pub(crate) fn new(base: *mut u8, len: usize, pages: bool, ext: Arc<Extent>) -> Arc<Ledger> {
        // After any at the same address (a later `seq`): memory an outer ledger holds (a pooled lease) made a block's
        // (`Block::over`) or `Tracked`, the inner ledger is the one its address finds (`of_address`).
        let seq = SEQ.fetch_add(1, Relaxed);
        let desc = crate::descriptor::take(base as usize);
        let outer = outermost_holding(base as usize, len.max(1));
        let base_addr = base as usize;
        let l = Arc::new(Ledger { state: Mutex::default(), chunk_uses: std::sync::atomic::AtomicUsize::new(0), ended: Condvar::new(), uses: std::sync::atomic::AtomicUsize::new(0), root: Mutex::new(std::sync::Weak::new()), base: std::sync::atomic::AtomicUsize::new(base_addr), seq, desc, pages, ext, idle: std::sync::atomic::AtomicBool::new(false), outer });
        blocks_mut().insert((base_addr, seq), (base_addr + len, Arc::downgrade(&l)));
        l
    }

    /// Its descriptor (decision 0740).
    pub fn descriptor(&self) -> u32 {
        self.desc
    }

    /// The descriptor and base a reference to its memory names (decision 0749): the outermost ledger's whose memory
    /// held its own when it was made, else its own. A kernel binds that outermost memory's buffer.
    pub fn named(&self) -> (u32, usize) {
        self.outer.as_ref().map_or((self.desc, self.base()), |o| (o.desc, o.base()))
    }

    /// The ledger `named` names: the outermost one whose memory held its own when it was made, else itself.
    pub fn outermost(self: &Arc<Self>) -> Arc<Ledger> {
        self.outer.clone().unwrap_or_else(|| self.clone())
    }

    /// Its block's base: where its descriptor's references count from.
    pub fn base(&self) -> usize {
        self.base.load(Acquire)
    }

    /// Its block keeps only its first `len` bytes now (a freeze gave the rest of its reservation back).
    pub(crate) fn resized(&self, len: usize) {
        let base = self.base();
        if let Some(entry) = blocks_mut().get_mut(&(base, self.seq)) {
            entry.0 = base + len;
        }
    }

    /// Detaches this ledger's `BLOCKS` entry before Windows `Block::freeze` unmaps the writable file view, so no
    /// concurrent allocation at the old address can mistake it for an enclosing outer ledger.
    #[cfg(windows)]
    pub(crate) fn begin_relocate(&self) -> Option<std::sync::Weak<Ledger>> {
        blocks_mut().remove(&(self.base(), self.seq)).map(|(_, weak)| weak)
    }

    /// Re-attaches this ledger at `new_base` with length `new_len` after Windows `Block::freeze` remaps the
    /// truncated file read-only, updating both `BLOCKS` and the host descriptor table.
    #[cfg(windows)]
    pub(crate) fn finish_relocate(&self, new_base: usize, new_len: usize, weak: Option<std::sync::Weak<Ledger>>) {
        self.base.store(new_base, Release);
        crate::descriptor::set_base(self.desc, new_base);
        if let Some(weak) = weak {
            blocks_mut().insert((new_base, self.seq), (new_base + new_len, weak));
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts tracking its chunks: the block keeps free lists now, and `0..top` is its own (its header).
    pub(crate) fn track(&self, top: usize) {
        let mut s = self.lock();
        s.listed = true;
        s.tracked = true;
        set(&mut s.live, 0, top.div_ceil(G), true);
        set(&mut s.starts, 0, 1, true);
    }

    /// The free lists are gone (a freeze): the pages their chunks leave with no live byte go to the OS, and chunks
    /// still retiring finish with theirs given back, onto no list.
    pub(crate) fn untrack_list(&self) {
        let mut s = self.lock();
        s.listed = false;
        let lists = std::mem::take(&mut s.lists);
        if self.pages {
            for (class, l) in lists.iter().enumerate() {
                for &at in l {
                    self.give_free_pages(&mut s, at, 1 << (MIN_LOG as usize + class));
                }
            }
        }
    }

    /// `len` bytes at `at` from the block's front are handed out: past its top, so none can be live, and of any
    /// alignment (two may share 64 bytes), so not checked.
    pub(crate) fn taken_front(&self, at: usize, len: usize) {
        self.take(at, len, false);
    }

    fn take(&self, at: usize, len: usize, check: bool) {
        let v = {
            let mut s = self.lock();
            self.take_in(&mut s, at, len, check)
        };
        fail(v);
    }

    fn take_in(&self, s: &mut State, at: usize, len: usize, check: bool) -> Verdict {
        if !s.tracked || len == 0 {
            return Ok(());
        }
        let (from, to) = (at / G, (at + len).div_ceil(G));
        if check && any(&s.live, from, to) {
            return Err(format!("{len} bytes at {at} handed out over a live chunk"));
        }
        set(&mut s.live, from, to, true);
        set(&mut s.starts, from, from + 1, true);
        self.reuse_in(s, at, len);
        Ok(())
    }

    /// A chunk of `class` from the lists, handed out (`taken`): its class's lowest, else the lowest of the smallest
    /// larger class that has one, split down (each upper half onto its list). Its offset.
    pub(crate) fn pop(&self, class: usize) -> Option<usize> {
        let size = 1usize << (MIN_LOG as usize + class);
        let (at, v) = {
            let mut s = self.lock();
            let from = (class..s.lists.len()).find(|&c| !s.lists[c].is_empty())?;
            let at = s.lists[from].pop_first()?;
            for c in (class..from).rev() {
                s.lists[c].insert(at + (1usize << (MIN_LOG as usize + c)));
            }
            self.ext.free.fetch_sub(size, Relaxed);
            s.resident_free = s.resident_free.saturating_sub(size);
            (at, self.take_in(&mut s, at, size, true))
        };
        fail(v);
        Some(at)
    }

    /// A chunk of `size` bytes (a class's, aligned to it), never live (the rest of a fitted chunk, or the bytes
    /// skipped to align one), onto its list; the pages it leaves with no live byte go to the OS.
    pub(crate) fn push_never_live(&self, at: usize, size: usize) {
        let mut s = self.lock();
        if !s.listed {
            return;
        }
        let (class, size) = crate::free::class_of(size);
        let (merged, merged_size) = Self::put(&mut s, at, class);
        self.ext.free.fetch_add(size, Relaxed);
        if self.pages && merged_size >= GIVE_MIN {
            self.give_free_pages(&mut s, merged, merged_size);
            s.resident_free = s.resident_free.saturating_sub(merged_size - size);
        }
        // Never live, never written: no page of it is in memory, so it adds nothing to what the lists hold.
    }

    /// A free chunk of `class` at `at` (aligned to its size, or to `ALIGN_MAX`) onto its list, merged with its buddy
    /// while the buddy is free. The free chunk it ends in: its offset and size.
    fn put(s: &mut State, mut at: usize, mut class: usize) -> (usize, usize) {
        loop {
            if s.lists.len() <= class + 1 {
                s.lists.resize_with(class + 2, Default::default);
            }
            let size = 1usize << (MIN_LOG as usize + class);
            assert!(at.is_multiple_of(size.min(crate::free::ALIGN_MAX)), "block ledger: a free chunk of {size} bytes at {at}, misaligned");
            // One not aligned to its size (a large one, at `ALIGN_MAX`) has no buddy.
            if at.is_multiple_of(size) && class + 1 < crate::free::CLASSES && s.lists[class].remove(&(at ^ size)) {
                at &= !size;
                class += 1;
                continue;
            }
            s.lists[class].insert(at);
            return (at, size);
        }
    }

    /// The pages `len` bytes at `at` reach that were given to the OS, marked in use again.
    fn reuse_in(&self, s: &mut State, at: usize, len: usize) {
        if !self.pages || s.given.is_empty() {
            return;
        }
        let (p0, p1) = (at / PAGE, (at + len).div_ceil(PAGE));
        let mut p = p0;
        while p < p1 {
            if !bit(&s.given, p) {
                p += 1;
                continue;
            }
            let q0 = p;
            while p < p1 && bit(&s.given, p) {
                p += 1;
            }
            set(&mut s.given, q0, p, false);
            self.ext.given.fetch_sub((p - q0) * PAGE, Relaxed);
            // SAFETY: pages of the block given back earlier; their chunk is the taker's now.
            unsafe { crate::mem::reuse_pages((self.base() + q0 * PAGE) as *mut u8, (p - q0) * PAGE) };
        }
    }

    /// The pages `len` bytes at `at` reach that hold no live byte now and were not given yet, to the OS (R6: whole
    /// pages, none live). The bytes given.
    fn give_free_pages(&self, s: &mut State, at: usize, len: usize) -> usize {
        const PER: usize = PAGE / G;
        if !s.trimming && !may_give_pages() {
            return 0;
        }
        let (p0, p1) = (at / PAGE, (at + len).div_ceil(PAGE));
        let mut given = 0;
        let mut p = p0;
        while p < p1 {
            let free = |s: &State, p: usize| !bit(&s.given, p) && !any(&s.live, p * PER, (p + 1) * PER);
            if !free(s, p) {
                p += 1;
                continue;
            }
            let q0 = p;
            while p < p1 && free(s, p) {
                p += 1;
            }
            set(&mut s.given, q0, p, true);
            self.ext.given.fetch_add((p - q0) * PAGE, Relaxed);
            // SAFETY: whole pages of the block, none live (above).
            given += unsafe { crate::mem::give_back((self.base() + q0 * PAGE) as *mut u8, (p - q0) * PAGE) };
        }
        given
    }

    /// Every free chunk's whole pages with no live byte, to the OS, small ones too: what a run leaves on the lists
    /// when it ends (`trim_all`). A free keeps a chunk under `GIVE_MIN` resident for the next of its class; once the
    /// run is over no next one comes, and its fragments held 12 MB after the cost cases' run. The bytes given.
    pub fn trim(&self) -> usize {
        if !self.pages {
            return 0;
        }
        let mut s = self.lock();
        s.trimming = true;
        let given = self.trim_locked(&mut s);
        s.trimming = false;
        given
    }

    /// `trim` where the lists' small free chunks hold more than `RESIDENT_FREE_MAX` in memory. The bytes given.
    fn trim_past_max(&self, s: &mut State) -> usize {
        if s.resident_free <= RESIDENT_FREE_MAX {
            return 0;
        }
        self.trim_locked(s)
    }

    /// `trim`, under the lock.
    fn trim_locked(&self, s: &mut State) -> usize {
        if !s.listed {
            return 0;
        }
        s.resident_free = 0;
        let chunks: Vec<(usize, usize)> = s.lists.iter().enumerate().flat_map(|(c, l)| l.iter().map(move |&at| (at, 1usize << (MIN_LOG as usize + c)))).collect();
        chunks.into_iter().map(|(at, size)| self.give_free_pages(s, at, size)).sum()
    }

    /// `free_kept_split` of this block: its free chunks' bytes in pages not given back, by whether a live chunk
    /// reaches the page.
    fn free_kept_split(&self) -> (usize, usize) {
        const PER: usize = PAGE / G;
        let s = self.lock();
        if !s.listed {
            return (0, 0);
        }
        let (mut givable, mut pinned) = (0, 0);
        for (c, l) in s.lists.iter().enumerate() {
            let size = 1usize << (MIN_LOG as usize + c);
            for &at in l {
                for p in at / PAGE..(at + size).div_ceil(PAGE) {
                    if bit(&s.given, p) {
                        continue;
                    }
                    let overlap = (at + size).min((p + 1) * PAGE) - at.max(p * PAGE);
                    if any(&s.live, p * PER, (p + 1) * PER) { pinned += overlap } else { givable += overlap }
                }
            }
        }
        (givable, pinned)
    }

    /// The tail `at + keep..at + size` of a chunk just handed out is not the holder's (never written).
    pub(crate) fn untaken_tail(&self, at: usize, size: usize, keep: usize) {
        let mut s = self.lock();
        if s.tracked && size > keep {
            set(&mut s.live, (at + keep).div_ceil(G), (at + size).div_ceil(G), false);
        }
    }

    /// The chunk of `len` bytes at `at` is freed (R2: it is a live chunk, of that length). Freed now when no GPU use
    /// of the block is queued, else retiring until those queued now complete (R3). The bytes given to the OS now.
    pub(crate) fn free(&self, at: usize, len: usize, how: Freeing) -> usize {
        let v = {
            let mut s = self.lock();
            if !s.tracked {
                return 0;
            }
            let (from, to) = (at / G, (at + len).div_ceil(G));
            if !bit(&s.starts, from) {
                Err(format!("a free of {len} bytes at {at}, where no live chunk starts (freed twice, or never handed out)"))
            } else if !all(&s.live, from, to) || any(&s.starts, from + 1, to) || (bit(&s.live, to) && !bit(&s.starts, to)) {
                Err(format!("a free of {len} bytes at {at}, not the live chunk's length"))
            } else if bit(&s.retiring_at, from) {
                Err(format!("a second free of the chunk at {at}, retiring"))
            } else if !s.open.is_empty() {
                let epoch = s.epoch;
                s.retiring.push_back(Retiring { at, len, how, epoch });
                set(&mut s.retiring_at, from, from + 1, true);
                s.epoch += 1;
                return 0;
            } else {
                return self.finish(&mut s, at, len, how);
            }
        };
        fail(v);
        0
    }

    /// A free taking effect: its bits cleared, onto the free list, its pages given back.
    fn finish(&self, s: &mut State, at: usize, len: usize, how: Freeing) -> usize {
        set(&mut s.live, at / G, (at + len).div_ceil(G), false);
        set(&mut s.starts, at / G, at / G + 1, false);
        let mut given = 0;
        let mut piece_at = at;
        let mut left = len;
        // A free chunk holds no link: every page it reaches with no live byte left goes, where it is a free chunk of
        // `GIVE_MIN` or more (a listed block's: a piece merged with its buddies; pages given already are passed over),
        // or the block keeps no lists.
        let give = how.pages && self.pages;
        while left > 0 {
            // A chunk of its class whole, a fitted one in its pieces (`free::piece`).
            let piece = crate::free::piece(piece_at, left);
            if s.listed {
                let (class, size) = crate::free::class_of(piece);
                let (m, m_size) = Self::put(s, piece_at, class);
                self.ext.free.fetch_add(size, Relaxed);
                if give && m_size >= GIVE_MIN {
                    given += self.give_free_pages(s, m, m_size);
                    s.resident_free = s.resident_free.saturating_sub(m_size.saturating_sub(size));
                } else if give {
                    s.resident_free += size;
                }
            }
            piece_at += piece;
            left = left.saturating_sub(piece);
        }
        if give && !s.listed {
            given += self.give_free_pages(s, at, len);
        }
        if give {
            given += self.trim_past_max(s);
        }
        given
    }

    /// The CPU is about to write `len` bytes at `at` (R4: no GPU use of them is queued).
    #[inline]
    pub fn cpu_write(&self, at: usize, len: usize) {
        self.cpu(at, len, true);
    }

    /// The CPU is about to read `len` bytes at `at` (R4: no GPU write of them is queued).
    #[inline]
    pub fn cpu_read(&self, at: usize, len: usize) {
        self.cpu(at, len, false);
    }

    #[inline]
    fn cpu(&self, at: usize, len: usize, write: bool) {
        // Relaxed: a use begins on the thread that encodes it, before its command buffer is committed; one begun by
        // another thread meanwhile is a race the check cannot order.
        if self.chunk_uses.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            return;
        }
        self.cpu_locked(at, len, write);
    }

    /// A CPU access against the GPU uses queued (decision 0751 §3): one that conflicts with a use (overlapping bytes,
    /// a write against anything, a read against a write) is gated on it, waiting until its fence completes, not run
    /// beside it and not failed. It fails only where the wait could never end: a use of a fence its own thread has
    /// not committed yet (its command buffer still being encoded there).
    #[cold]
    fn cpu_locked(&self, at: usize, len: usize, write: bool) {
        let me = std::thread::current().id();
        let mut s = self.lock();
        let v = loop {
            let Some(u) = s.chunks.iter().find(|u| u.at < at + len && at < u.at + u.len && (write || u.access == Access::Write)) else {
                break Ok(());
            };
            // SAFETY: a use is in `chunks` until its fence completes (`Fence::complete` ends it, under this lock),
            // and a fence completes before it is dropped: it is alive while its use is listed.
            let f = unsafe { &*(u.fence as *const Fence) };
            // Its fence waiting at its commit for one this thread has not committed (`Fence::admit`): a wait for it
            // could never end either.
            let cycle = !f.is_committed() && f.admitting.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(std::sync::Weak::upgrade).is_some_and(|w| w.thread == me && !w.is_committed());
            if (f.thread == me && !f.is_committed()) || cycle {
                break Err(format!(
                    "a CPU {} of {len} bytes at {at}, with a GPU {:?} of {} bytes at {} whose fence waits for this thread's commit, or is this thread's, not committed (commit it, then wait for its fence)",
                    if write { "write" } else { "read" },
                    u.access,
                    u.len,
                    u.at
                ));
            }
            GATED.fetch_add(1, Relaxed);
            let id = u.id;
            while s.chunks.iter().any(|u| u.id == id) {
                s = self.ended.wait(s).unwrap_or_else(|e| e.into_inner());
            }
        };
        drop(s);
        fail(v);
    }

    /// `cpu_write` or `cpu_read` as a result, for a caller that refuses what it cannot start rather than failing
    /// (an operation's slots, decision 0736 B1): `Err` says which GPU use is queued over the bytes.
    pub fn try_cpu(&self, at: usize, len: usize, write: bool) -> Result<(), String> {
        if self.chunk_uses.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            return Ok(());
        }
        self.cpu_queued(at, len, write)
    }

    fn cpu_queued(&self, at: usize, len: usize, write: bool) -> Result<(), String> {
        let s = self.lock();
        match s.chunks.iter().find(|u| u.at < at + len && at < u.at + u.len && (write || u.access == Access::Write)) {
            Some(u) => Err(format!(
                "a CPU {} of {len} bytes at {at}, with a GPU {:?} of {} bytes at {} queued (wait for its fence first)",
                if write { "write" } else { "read" },
                u.access,
                u.len,
                u.at
            )),
            None => Ok(()),
        }
    }

    /// Whether no GPU use of the block is queued.
    pub fn quiet(&self) -> bool {
        self.uses.load(std::sync::atomic::Ordering::Acquire) == 0
    }

    /// Chunks freed but held by queued GPU work.
    pub fn retiring(&self) -> usize {
        self.lock().retiring.len()
    }

    /// A GPU use begins: of the whole block, or of the chunk `len` bytes at `at`. Its id, to end it.
    /// Also the fences whose uses of the chunk it conflicts with (overlapping bytes, either a write), made before the
    /// fence `fence` on another thread: what it is committed after (`Fence::admit`, decision 0751 §3).
    fn begin(&self, access: Access, chunk: Option<(usize, usize)>, fence: usize) -> (u64, u64, Vec<std::sync::Weak<Fence>>) {
        let mut s = self.lock();
        let mut after = Vec::new();
        if let Some((at, len)) = chunk {
            // SAFETY: the fence adding the use, alive across this call; and each listed use's, alive while listed
            // (`cpu_locked`'s reasoning).
            let me = unsafe { &*(fence as *const Fence) };
            for u in s.chunks.iter().filter(|u| u.fence != fence && u.at < at + len && at < u.at + u.len && (access == Access::Write || u.access == Access::Write)) {
                let f = unsafe { &*(u.fence as *const Fence) };
                if f.seq < me.seq && f.thread != me.thread && !after.iter().any(|w: &std::sync::Weak<Fence>| std::ptr::eq(w.as_ptr(), f)) {
                    after.push(f.me.clone());
                }
            }
        }
        let epoch = s.epoch;
        match s.open.last_mut() {
            Some((e, n)) if *e == epoch => *n += 1,
            _ => s.open.push((epoch, 1)),
        }
        self.uses.fetch_add(1, std::sync::atomic::Ordering::Release);
        let id = s.next_id;
        s.next_id += 1;
        if let Some((at, len)) = chunk {
            s.chunks.push(ChunkUse { id, at, len, access, fence });
            self.chunk_uses.store(s.chunks.len(), std::sync::atomic::Ordering::Release);
        }
        (id, epoch, after)
    }

    /// A GPU use ends: the frees it held finish, and the block's memory goes when it was dropped and none is left.
    fn end(&self, id: u64, epoch: u64) {
        let gone = {
            let mut s = self.lock();
            s.chunks.retain(|u| u.id != id);
            self.chunk_uses.store(s.chunks.len(), std::sync::atomic::Ordering::Release);
            self.ended.notify_all();
            if let Some(i) = s.open.iter().position(|(e, _)| *e == epoch) {
                s.open[i].1 -= 1;
                self.uses.fetch_sub(1, std::sync::atomic::Ordering::Release);
                if s.open[i].1 == 0 {
                    s.open.remove(i);
                }
            }
            let oldest = s.open.first().map(|(e, _)| *e);
            if s.gone.is_some() {
                if oldest.is_some() {
                    return;
                }
                // The block is gone: its chunks with it.
                s.retiring.clear();
                s.retiring_at.clear();
                s.gone.take()
            } else {
                // The retiring frees are in epoch order: those before the oldest open use are a prefix.
                while let Some(r) = s.retiring.front()
                    && oldest.is_none_or(|o| o > r.epoch)
                {
                    let r = s.retiring.pop_front().expect("its front");
                    set(&mut s.retiring_at, r.at / G, r.at / G + 1, false);
                    self.finish(&mut s, r.at, r.len, r.how);
                }
                None
            }
        };
        if let Some(release) = gone {
            release();
        }
    }

    /// The block is dropped: `release` lets its memory go, now when no GPU use is queued, else when the last one
    /// completes (R5).
    pub(crate) fn let_go(&self, release: Box<dyn FnOnce() + Send>) {
        self.let_go_as(release, true);
    }

    /// `let_go`; with `forget` false the ledger stays found by its address (`Tracked::keep_ledger`: memory that
    /// outlives this holder, a pool's buffer between leases).
    fn let_go_as(&self, release: Box<dyn FnOnce() + Send>, forget: bool) {
        let key = (self.base(), self.seq);
        let desc = self.desc;
        let release: Box<dyn FnOnce() + Send> = Box::new(move || {
            // No longer found by its address before another mapping can take it; an outer ledger of the same memory
            // (a lease's) stays. Found among the entries at its base (the list is in base order), not by a scan of
            // every live block: on `all` the scan was 16% of the device joins' host side. By its key, in a tree: a
            // sorted vector's insert and remove moved every later entry, a pooled lease's ledger each (`Ledger::new`'s
            // memmove, 0.2 s of the head's on-CPU 66.8 s on m3's `all`).
            if forget {
                blocks_mut().remove(&key);
            }
            release();
            // Its descriptor last: no queued work reads it now, and no address finds the ledger. A ledger kept found
            // (a pool's buffer between leases, `forget` false) keeps its descriptor with it.
            if forget {
                crate::descriptor::give(desc);
            }
        });
        let now = {
            let mut s = self.lock();
            if s.open.is_empty() {
                Some(release)
            } else {
                s.gone = Some(release);
                None
            }
        };
        if let Some(r) = now {
            r();
        }
    }
}

/// A value that owns memory a kernel may bind and that is no block's (a device pool's lease): held as a block's memory
/// is, by a ledger found at its address. A command buffer that binds its bytes holds it (`Fence::uses_address`), and
/// when dropped it goes (`T`'s drop: back to its pool) only once that work completes (R5): the next holder's host
/// writes are never ordered before a queued kernel's reads.
pub struct Tracked<T: Send + 'static> {
    value: Option<T>,
    ledger: Arc<Ledger>,
    /// Its ledger stays found by its address when it is dropped (`keep_ledger`).
    keep: bool,
}

impl<T: Send + 'static> Tracked<T> {
    /// `value`, whose memory is the `len` bytes at `base`: found by any address in them while it lives.
    pub fn new(value: T, base: *mut u8, len: usize) -> Tracked<T> {
        let ext = Arc::new(crate::block::Extent::default());
        Tracked { value: Some(value), ledger: Ledger::new(base, len.max(1), false, ext), keep: false }
    }

    /// `value`, held by `ledger`: one a `Tracked` of the same memory kept (`keep_ledger`), quiet now (its holder's
    /// drop ran once its uses completed). A pool's buffer keeps one ledger from when it is made to when it is
    /// released: a lease is no new one, and the list every bind reads (`BLOCKS`) is written as buffers are made and
    /// released, not at every lease and return.
    pub fn on(value: T, ledger: Arc<Ledger>) -> Tracked<T> {
        ledger.idle.store(false, std::sync::atomic::Ordering::Release);
        Tracked { value: Some(value), ledger, keep: false }
    }

    /// Whether its ledger stays found by its address when it is dropped: the memory outlives this holder, and
    /// whoever keeps the ledger (`ledger`) forgets it (`forget`) before the memory goes.
    pub fn keep_ledger(&mut self, keep: bool) {
        self.keep = keep;
    }

    /// Its ledger: what a fence's use of its bytes holds.
    pub fn ledger(&self) -> &Arc<Ledger> {
        &self.ledger
    }
}

impl<T: Send + 'static> std::ops::Deref for Tracked<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value.as_ref().expect("a tracked value lives until dropped")
    }
}

impl<T: Send + 'static> std::ops::DerefMut for Tracked<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("a tracked value lives until dropped")
    }
}

impl<T: Send + 'static> Drop for Tracked<T> {
    fn drop(&mut self) {
        let value = self.value.take();
        if !self.keep {
            return self.ledger.let_go_as(Box::new(move || drop(value)), true);
        }
        // Kept with no holder once its memory is let go: marked before the value goes back (to its pool), so a
        // holder that takes it then (`on`) marks it held after this.
        let ledger = self.ledger.clone();
        self.ledger.let_go_as(
            Box::new(move || {
                ledger.idle.store(true, std::sync::atomic::Ordering::Release);
                drop(value)
            }),
            false,
        );
    }
}

/// The live blocks' address ranges, the lowest first, each with its ledger: how a buffer bound for a kernel is found
/// to be a block's (`Fence::uses_address`), whoever made the buffer. Read by every bind of every dispatch, on every
/// thread that encodes one, and written only as a block is made, resized or let go: a reader shares it. As a mutex,
/// the CPU's join programs' binds queued on it (the data-layer rules over 50 files: 20 of 52 s of CPU in its waits
/// and wakes, 2026-11-25). Keyed by base and then the order made (`Ledger::seq`), each with its end and ledger: a
/// block made or let go is a tree's insert or remove. As a vector in base order, each moved every entry past it: a
/// chunk run a unit at a time (decision 0724 §9) holds every unit's tables at once, and the moves and the writes
/// they held the lock for were a seventh of its run's device joins (200 files, 2026-11-28). A pool's buffer is
/// listed once while it lives, not at each lease (`Tracked::on`).
// state: bookkeeping (the blocks in the process, by address: what is mapped, not what a relation has)
static BLOCKS: RwLock<Live> = RwLock::new(std::collections::BTreeMap::new());

/// Whether the process's device reads memory through the CPU's own page tables (`hold_give_backs`).
static SHARES_PAGE_TABLES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The device reads memory through the CPU's own page tables (`on`: a GB10's ATS, `rerail_device::device::populates`).
/// There each give of pages to the OS (`madvise`) flushes the device's translations of the whole process, not just
/// theirs, and splits the huge page it lies in, so the next GPU work walks the tables again, over 4 KB pages: a
/// program of seeds ×10 took 48 ms of GPU time after the 359 gives its host side's drops made between launches, 9 ms
/// with them held (decision 0731). So there a free keeps its pages, and a run's end gives them (`trim_all`). Linux
/// counts pages given by `MADV_FREE` in a process's memory until it reclaims them anyway.
pub fn hold_give_backs(on: bool) {
    SHARES_PAGE_TABLES.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether a free gives its pages to the OS (`hold_give_backs`).
pub(crate) fn may_give_pages() -> bool {
    !SHARES_PAGE_TABLES.load(std::sync::atomic::Ordering::Relaxed)
}

/// The next ledger's `seq`.
static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The live ledgers by base, then the order they were made in: each one's end and ledger.
type Live = std::collections::BTreeMap<(usize, u64), (usize, std::sync::Weak<Ledger>)>;

fn blocks() -> RwLockReadGuard<'static, Live> {
    BLOCKS.read().unwrap_or_else(|e| e.into_inner())
}

fn blocks_mut() -> RwLockWriteGuard<'static, Live> {
    BLOCKS.write().unwrap_or_else(|e| e.into_inner())
}

/// The live entries in base order (then making order), each as (start, end, ledger).
fn entries(live: &Live) -> impl DoubleEndedIterator<Item = (usize, usize, &std::sync::Weak<Ledger>)> {
    live.iter().map(|(&(start, _), (end, l))| (start, *end, l))
}

/// The live entries starting at or below `addr`, nearest first (the innermost of nested ones first).
fn below(live: &Live, addr: usize) -> impl Iterator<Item = (usize, usize, &std::sync::Weak<Ledger>)> {
    live.range(..=(addr, u64::MAX)).rev().map(|(&(start, _), (end, l))| (start, *end, l))
}

/// The free chunks' bytes the live anonymous blocks keep in memory, split: those in pages no live chunk reaches (a give
/// would take them: `GIVE_MIN`'s small chunks kept for the next of their class), and those in pages a live chunk
/// shares (no give takes them: the blocks' fragmentation). A profile's measure.
pub fn free_kept_split() -> (usize, usize) {
    let ledgers: Vec<Arc<Ledger>> = entries(&blocks()).filter_map(|(_, _, l)| l.upgrade()).collect();
    ledgers.iter().filter(|l| l.pages).map(|l| l.free_kept_split()).fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
}

/// The bytes in memory of every live ledger's memory (`mem::resident`): the anonymous blocks' by their kind
/// (`block::kind`, 0 for none set), and the rest's (pooled leases and the blocks over them, file mappings). A range
/// inside another (a block over a lease) is counted once. A profile's measure.
pub fn resident_split() -> ([usize; 9], usize) {
    // An anonymous block's memory is its used extent (`Extent::top`), not its reservation: `mincore` over every
    // block's whole reservation took the profile's memory sampler a core (8,388 of a 30 s sample's, the data layer,
    // 2026-11-28). A lease's or mapping's range is all its own.
    let ranges: Vec<(usize, usize, Option<u32>)> = entries(&blocks())
        .filter_map(|(a, b, l)| {
            l.upgrade().map(|l| {
                let kind = l.pages.then(|| l.ext.kind.load(Relaxed));
                let end = if l.pages { b.min(a.saturating_add(l.ext.top.load(Relaxed))) } else { b };
                (a, end, kind)
            })
        })
        .collect();
    let (mut anon, mut rest, mut end) = ([0; 9], 0, 0);
    for (a, b, kind) in ranges {
        if b <= end {
            continue;
        }
        let from = a.max(end);
        let r = crate::mem::resident(from, b - from);
        match kind {
            Some(k) => anon[(k as usize).min(8)] += r,
            None => rest += r,
        }
        end = b;
    }
    (anon, rest)
}

/// A ledger a `Tracked` kept (`Tracked::keep_ledger`), no longer found by its address: before its memory goes.
pub fn forget(ledger: &Arc<Ledger>) {
    blocks_mut().remove(&(ledger.base(), ledger.seq));
}

/// Every live block's free chunks' pages to the OS (`Ledger::trim`): a run's end. The bytes given.
pub fn trim_all() -> usize {
    let ledgers: Vec<Arc<Ledger>> = entries(&blocks()).filter_map(|(_, _, l)| l.upgrade()).collect();
    ledgers.iter().map(|l| l.trim()).sum()
}

/// The ledger of the live block whose memory holds `addr`: the innermost, where one ledger's memory lies in
/// another's (a block over a pooled lease: the block's, registered after the lease's).
pub fn of_address(addr: usize) -> Option<Arc<Ledger>> {
    let live = blocks();
    below(&live, addr).filter(|&(_, end, _)| addr < end).find_map(|(_, _, l)| l.upgrade())
}

/// The innermost live ledger's memory holding `addr`, in words: its range, its kind (0: a lease's), the offset.
pub fn describe(addr: usize) -> String {
    let live = blocks();
    match below(&live, addr).find(|&(_, end, _)| addr < end) {
        Some((start, end, l)) => {
            let Some(l) = l.upgrade() else { return "a ledger gone".to_string() };
            let kind = l.ext.kind.load(Relaxed);
            // The tracked chunk holding it: its start (a bit a 64 bytes) and its live bits from there.
            let st = l.lock();
            let bit = |v: &[u64], i: usize| v.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 != 0);
            let i = (addr - start) / 64;
            let chunk = (st.tracked && bit(&st.live, i)).then(|| {
                let first = (0..=i).rev().find(|&j| bit(&st.starts, j)).unwrap_or(0);
                let mut end = i + 1;
                while bit(&st.live, end) && !bit(&st.starts, end) {
                    end += 1;
                }
                (64 * first, 64 * (end - first))
            });
            format!("+{} of {} bytes, kind {kind}, chunk {chunk:?}", addr - start, end - start)
        }
        None => "no ledger's".to_string(),
    }
}

/// The outermost live ledger holding all of `[base, base + len)`, as `Ledger::named` names it: the innermost one's
/// own outermost. None where no live ledger holds it all.
fn outermost_holding(base: usize, len: usize) -> Option<Arc<Ledger>> {
    let live = blocks();
    let (_, end, l) = below(&live, base).find(|&(_, end, _)| base < end)?;
    let l = l.upgrade()?;
    (base + len <= end).then(|| l.outermost())
}

/// Where a live block's memory holding `addr` is, as a join capture reads it (`of_address`'s ledger): its range, its
/// kind (0: a lease's, no block's header), its used length, whether its pages are its own (an anonymous block's), and
/// the file it is mapped from.
#[derive(Clone, Debug)]
pub struct Placed {
    pub start: usize,
    pub end: usize,
    pub kind: u32,
    pub top: usize,
    pub anon: bool,
    pub path: Option<std::path::PathBuf>,
}

/// The memory a reference to `addr` names (`Ledger::named`, decision 0749), where it is: the outermost live block or
/// lease holding the innermost one's memory (a pooled region's lease for a lease in it).
pub fn placed_outer(addr: usize) -> Option<Placed> {
    let o = of_address(addr)?.outermost();
    let base = o.base();
    let live = blocks();
    let (end, _) = live.get(&(base, o.seq))?;
    Some(Placed { start: base, end: *end, kind: o.ext.kind.load(Relaxed), top: o.ext.top.load(Relaxed), anon: o.pages, path: o.ext.path.get().cloned() })
}

/// What `fence`'s work writes of the memory `[lo, hi)`, each range as (address, length), the lowest first: what a
/// device keeping its own copy of the buffers it binds writes back at the work's end (decision 0751; OpenCL's `synced`
/// buffers on a discrete card). Each byte goes by the innermost live ledger holding it: a block's (a ledger of a
/// block's kind) bytes, the chunks the work declared it writes (`Fence::writes_chunk`), or all of the block where it
/// declared it written anywhere (`Fence::writes_all`), and nothing of a block it binds and only may write
/// (`Fence::writes`); a lease's own bytes (a pooled lease's, `Tracked`, which its holder's work alone writes), all of
/// them; and memory no ledger holds, all of it. Never a block's bytes the work did not declare: the host writes those
/// meanwhile (another relation's descriptor, rows, a reservation), and a copy written back over them whole put them
/// back to what they were when the work began (Q265 on the V100).
pub fn written(fence: &Fence, lo: usize, hi: usize) -> Vec<(usize, usize)> {
    // Every live ledger overlapping it: its range clipped, its making order, whether it is a block's.
    type LiveOverlap = (usize, usize, u64, Option<(Arc<Ledger>, usize)>);
    let ledgers: Vec<LiveOverlap> = {
        let live = blocks();
        live.iter()
            .filter(|&(&(start, _), &(end, _))| start < hi && end > lo)
            .filter_map(|(&(start, seq), (end, l))| {
                let l = l.upgrade()?;
                let block = (l.ext.kind.load(Relaxed) != 0).then(|| (l.clone(), *end));
                Some((start.max(lo), (*end).min(hi), seq, block))
            })
            .collect()
    };
    // The innermost ledger of a byte: the narrowest holding it, the later made of two the same.
    let innermost = |a: usize| ledgers.iter().filter(|(s, e, _, _)| *s <= a && a < *e).min_by_key(|(s, e, seq, _)| (e - s, u64::MAX - seq));
    // Its pieces, cut at every ledger's edges: each piece one innermost ledger's, or none's.
    let mut cuts: Vec<usize> = ledgers.iter().flat_map(|(s, e, _, _)| [*s, *e]).chain([lo, hi]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        match innermost(a) {
            Some((_, _, _, Some(_))) => {}
            _ => out.push((a, b - a)),
        }
    }
    // A block's declared writes, within its own bytes (not a lease's in it).
    for (_, _, _, block) in &ledgers {
        let Some((l, end)) = block else { continue };
        for (a, n) in fence.writes_in(l, *end) {
            let (a, b) = (a.max(lo), (a + n).min(hi));
            for w in cuts.windows(2).filter(|w| w[0] < b && w[1] > a) {
                if innermost(w[0]).is_some_and(|(_, _, _, x)| x.as_ref().is_some_and(|(m, _)| Arc::ptr_eq(m, l))) {
                    out.push((w[0].max(a), w[1].min(b) - w[0].max(a)));
                }
            }
        }
    }
    out.sort_unstable();
    // Merged where they touch or overlap.
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(out.len());
    for (a, n) in out {
        match merged.last_mut() {
            Some((pa, pn)) if a <= *pa + *pn => *pn = (*pn).max(a + n - *pa),
            _ => merged.push((a, n)),
        }
    }
    merged
}

/// The live block whose memory holds `addr` (the innermost), where it is (`Placed`).
pub fn placed_at(addr: usize) -> Option<Placed> {
    let live = blocks();
    below(&live, addr).filter(|&(_, end, _)| addr < end).find_map(|(start, end, l)| {
        let l = l.upgrade().filter(|l| !l.idle.load(std::sync::atomic::Ordering::Acquire))?;
        Some(Placed { start, end, kind: l.ext.kind.load(Relaxed), top: l.ext.top.load(Relaxed), anon: l.pages, path: l.ext.path.get().cloned() })
    })
}

/// A command buffer's uses of blocks: registered before its work is encoded, completed by its completion handler
/// (or when dropped: work never committed ran nothing).
pub struct Fence {
    uses: Mutex<Vec<(Arc<Ledger>, u64, u64)>>,
    /// What completing it lets go of, before its blocks' uses end: the pins its work holds (`region`).
    after: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    done: AtomicBool,
    /// Its command buffer is committed: a wait for it ends (`mark_committed`).
    committed: AtomicBool,
    /// The regions its binds by address pinned (`region::bind_address`), by address and access: each once.
    pinned: Mutex<Vec<(usize, bool)>>,
    /// The addresses its binds by address held already (`region::bind_address`), each with the ledger it found, or
    /// none (a buffer of no block's): a program's stack binds the same buffers at each of its thousands of
    /// dispatches (decision 0641).
    bound: Mutex<std::collections::HashMap<usize, Option<Arc<Ledger>>, rustc_hash::FxBuildHasher>>,
    /// The binds by address done already, by address and access (`region::bind_address`): each a bind that held its
    /// ledger and pinned its region, so a bind of it again does nothing more. A pass binds the same buffers at each of
    /// its launches: one lookup each, not the ledger's and the pins' (decision 0641).
    done_binds: Mutex<std::collections::HashSet<(usize, bool), rustc_hash::FxBuildHasher>>,
    /// The blocks its work writes anywhere (`writes`), by their ledgers' bases.
    whole_writes: Mutex<Vec<usize>>,
    /// The blocks its work binds read-write (`writes`), by their bases.
    held_writes: Mutex<Vec<usize>>,
    /// The thread that made it, which encodes its work: a CPU access it gates there before it is committed could
    /// never end (`Ledger::cpu_locked`).
    thread: std::thread::ThreadId,
    /// Its place in the order fences are made: a fence is committed after the conflicting ones made before it.
    seq: u64,
    /// Itself, for another fence to be committed after it.
    me: std::sync::Weak<Fence>,
    /// The fences made before it on other threads whose uses its own conflict with: its work is committed after
    /// theirs (`admit`), so it runs after them on the one queue (decision 0751 §3).
    admit_after: Mutex<Vec<std::sync::Weak<Fence>>>,
    /// The fence it waits for at its commit now (`admit`).
    admitting: Mutex<Option<std::sync::Weak<Fence>>>,
    /// The ledgers its uses hold (`uses`), by address: whether it holds one is a lookup, not a read of every use (a
    /// wave of a chunk's units holds thousands, decision 0724 §9).
    holding: Mutex<std::collections::HashSet<usize, rustc_hash::FxBuildHasher>>,
    signal: Condvar,
}

impl Fence {
    pub fn new() -> Arc<Fence> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Arc::new_cyclic(|me| Fence {
            uses: Mutex::new(Vec::new()),
            after: Mutex::new(Vec::new()),
            done: AtomicBool::new(false),
            committed: AtomicBool::new(false),
            pinned: Mutex::new(Vec::new()),
            bound: Mutex::new(Default::default()),
            done_binds: Mutex::new(Default::default()),
            whole_writes: Mutex::new(Vec::new()),
            held_writes: Mutex::new(Vec::new()),
            thread: std::thread::current().id(),
            seq: SEQ.fetch_add(1, Relaxed),
            me: me.clone(),
            admit_after: Mutex::new(Vec::new()),
            admitting: Mutex::new(None),
            holding: Mutex::new(Default::default()),
            signal: Condvar::new(),
        })
    }

    /// Admits its work to the queue (decision 0751 §3): waits until every fence whose uses its own conflict with, made
    /// before it on another thread, is committed, so its work runs after theirs on the one queue. Before it is
    /// committed (`rerail_accel::gpu::shared::Queue::flush`).
    pub fn admit(&self) {
        let after = std::mem::take(&mut *self.admit_after.lock().unwrap_or_else(|e| e.into_inner()));
        for w in after {
            let Some(f) = w.upgrade() else { continue };
            if f.is_committed() {
                continue;
            }
            ADMITTED.fetch_add(1, Relaxed);
            *self.admitting.lock().unwrap_or_else(|e| e.into_inner()) = Some(w.clone());
            let mut g = f.uses.lock().unwrap_or_else(|e| e.into_inner());
            while !f.is_committed() {
                g = f.signal.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            drop(g);
            *self.admitting.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    fn add(&self, ledger: &Arc<Ledger>, access: Access, chunk: Option<(usize, usize)>) {
        let mut uses = self.uses.lock().unwrap_or_else(|e| e.into_inner());
        if self.done.load(Acquire) {
            drop(uses);
            panic!("block ledger: a use registered on a fence already complete");
        }
        let (id, epoch, after) = ledger.begin(access, chunk, std::ptr::from_ref(self) as usize);
        uses.push((ledger.clone(), id, epoch));
        self.holding.lock().unwrap_or_else(|e| e.into_inner()).insert(Arc::as_ptr(ledger) as usize);
        if !after.is_empty() {
            let mut a = self.admit_after.lock().unwrap_or_else(|e| e.into_inner());
            for w in after {
                if !a.iter().any(|x| x.ptr_eq(&w)) {
                    a.push(w);
                }
            }
        }
    }

    /// What its work writes of `ledger`'s block, each as (address, length): its whole memory where declared so
    /// (`writes_all`); else the chunks declared (`writes_chunk`, `writes_range`); else, where its work binds the block
    /// read-write (`writes`) and declares nothing in it, its whole memory: a job's footprint is what it binds, narrowed
    /// by what it declares (decision 0751).
    fn writes_in(&self, ledger: &Ledger, end: usize) -> Vec<(usize, usize)> {
        let base = ledger.base();
        let whole = vec![(base, end - base)];
        if self.whole_writes.lock().unwrap_or_else(|e| e.into_inner()).contains(&base) {
            return whole;
        }
        let me = std::ptr::from_ref(self) as usize;
        let chunks: Vec<(usize, usize)> =
            ledger.lock().chunks.iter().filter(|u| u.fence == me && u.access == Access::Write).map(|u| (base + u.at, u.len)).collect();
        if chunks.is_empty() && self.held_writes.lock().unwrap_or_else(|e| e.into_inner()).contains(&base) {
            return whole;
        }
        chunks
    }

    /// Its work reads or writes the block whose memory holds `addr` (a buffer bound for a kernel, by its contents),
    /// once however often it is bound. Whether a block holds it: a buffer of no block's is not the ledger's.
    pub fn uses_address(&self, addr: usize) -> bool {
        self.held_at(addr).is_some()
    }

    /// The ledger `addr` lies in, its block's use held by it (once however often it is bound, `uses_ledger`). Found
    /// once a fence and address: it holds the ledger until it completes, so nothing frees what lies there and puts
    /// another block there before. An address no ledger held at its first bind is none of a ledger's at the next:
    /// the buffer bound there, held by its submission, keeps the memory from any block for the fence's life.
    pub(crate) fn held_at(&self, addr: usize) -> Option<Arc<Ledger>> {
        if let Some(l) = self.bound.lock().unwrap_or_else(|e| e.into_inner()).get(&addr) {
            return l.clone();
        }
        let Some(l) = of_address(addr) else {
            self.bound.lock().unwrap_or_else(|e| e.into_inner()).insert(addr, None);
            return None;
        };
        self.uses_ledger(&l);
        self.bound.lock().unwrap_or_else(|e| e.into_inner()).insert(addr, Some(Arc::clone(&l)));
        Some(l)
    }

    /// Its work reads or writes the block of ledger `l` (found by an address, `of_address`), once however often.
    pub fn uses_ledger(&self, l: &Arc<Ledger>) {
        let known = self.holding.lock().unwrap_or_else(|e| e.into_inner()).contains(&(Arc::as_ptr(l) as usize));
        if !known {
            self.add(l, Access::Write, None);
        }
    }

    /// Whether a bind of `addr` for this access (`write`) was done already: its ledger held and its region pinned.
    pub(crate) fn bound_already(&self, addr: usize, write: bool) -> bool {
        self.done_binds.lock().unwrap_or_else(|e| e.into_inner()).contains(&(addr, write))
    }

    /// A bind of `addr` for this access is done: its ledger held and its region pinned (`bound_already`).
    pub(crate) fn note_bound(&self, addr: usize, write: bool) {
        self.done_binds.lock().unwrap_or_else(|e| e.into_inner()).insert((addr, write));
    }

    /// Whether `key` (a region, with its access) is pinned on it for the first time now.
    pub(crate) fn first_pin(&self, key: usize, write: bool) -> bool {
        let mut p = self.pinned.lock().unwrap_or_else(|e| e.into_inner());
        if p.contains(&(key, write)) {
            return false;
        }
        p.push((key, write));
        true
    }

    /// Runs `f` when its work completes (a pin its work holds, let go). Fails on a fence already complete.
    pub fn on_complete(&self, f: Box<dyn FnOnce() + Send>) {
        let _uses = self.uses.lock().unwrap_or_else(|e| e.into_inner());
        if self.done.load(Acquire) {
            drop(_uses);
            panic!("block ledger: a pin taken on a fence already complete");
        }
        self.after.lock().unwrap_or_else(|e| e.into_inner()).push(f);
    }

    /// Its work reads `block`, anywhere in it.
    pub fn reads(&self, block: &crate::Block) {
        self.add(block.ledger(), Access::Read, None);
    }

    /// Its work may write `block` (a kernel's bind of it, declared read-write): nothing in it is freed until the fence
    /// completes. Its footprint in the block, all of it, unless its work declares what it writes there
    /// (`writes_chunk`, `writes_range`): a device keeping its own copy writes back only that (`written`, decision 0751).
    pub fn writes(&self, block: &crate::Block) {
        self.add(block.ledger(), Access::Write, None);
        self.held_writes.lock().unwrap_or_else(|e| e.into_inner()).push(block.ledger().base());
    }

    /// Its work binds `ledger`'s memory read-write (`region::bind_address`): a block's, its footprint all of it
    /// unless its work declares what it writes there (`writes_in`). A lease's own memory is written back all of it.
    pub(crate) fn binds_writing(&self, ledger: &Ledger) {
        if ledger.ext.kind.load(Relaxed) != 0 {
            let base = ledger.base();
            let mut held = self.held_writes.lock().unwrap_or_else(|e| e.into_inner());
            if !held.contains(&base) {
                held.push(base);
            }
        }
    }

    /// Its work writes the `len` bytes at address `addr`: a chunk of the block whose memory holds them
    /// (`writes_chunk`), found by the address. Nothing where a lease's own memory holds them, or no ledger does: all
    /// of that is written back (`written`).
    pub fn writes_range(&self, addr: usize, len: usize) {
        let Some(l) = of_address(addr) else { return };
        if l.ext.kind.load(Relaxed) != 0 {
            self.add(&l, Access::Write, Some((addr - l.base(), len)));
        }
    }

    /// Its work writes `block` anywhere in it: a device keeping its own copy writes all of it back (`written`), so
    /// nothing else may write the block meanwhile.
    pub fn writes_all(&self, block: &crate::Block) {
        self.add(block.ledger(), Access::Write, None);
        self.whole_writes.lock().unwrap_or_else(|e| e.into_inner()).push(block.ledger().base());
    }

    /// Its work reads the chunk `len` bytes at `at` of `block`: the CPU may not write it until the fence completes.
    pub fn reads_chunk(&self, block: &crate::Block, at: usize, len: usize) {
        self.add(block.ledger(), Access::Read, Some((at, len)));
    }

    /// Its work writes the chunk `len` bytes at `at` of `block`: the CPU may not read or write it until the fence
    /// completes.
    pub fn writes_chunk(&self, block: &crate::Block, at: usize, len: usize) {
        self.add(block.ledger(), Access::Write, Some((at, len)));
    }

    /// Its work completed: every use it holds ends. Idempotent.
    pub fn complete(&self) {
        let uses = {
            let mut uses = self.uses.lock().unwrap_or_else(|e| e.into_inner());
            if self.done.swap(true, AcqRel) {
                return;
            }
            std::mem::take(&mut *uses)
        };
        self.bound.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.done_binds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.holding.lock().unwrap_or_else(|e| e.into_inner()).clear();
        // Pins first: a region its work held may go now, its chunk freed while the block's use still holds it.
        let after = std::mem::take(&mut *self.after.lock().unwrap_or_else(|e| e.into_inner()));
        for f in after {
            f();
        }
        for (ledger, id, epoch) in uses {
            ledger.end(id, epoch);
        }
        let _g = self.uses.lock().unwrap_or_else(|e| e.into_inner());
        self.signal.notify_all();
    }

    /// Its command buffer was committed: its work will complete, so a wait for it ends.
    pub fn mark_committed(&self) {
        self.committed.store(true, Release);
        // A fence admitted after it waits for this (`admit`).
        let _g = self.uses.lock().unwrap_or_else(|e| e.into_inner());
        self.signal.notify_all();
    }

    /// Whether a wait for it ends: committed, or already complete.
    pub fn is_committed(&self) -> bool {
        self.committed.load(Acquire) || self.is_complete()
    }

    pub fn is_complete(&self) -> bool {
        self.done.load(Acquire)
    }

    /// Waits until its work completes.
    pub fn wait(&self) {
        let mut g = self.uses.lock().unwrap_or_else(|e| e.into_inner());
        while !self.done.load(Acquire) {
            g = self.signal.wait(g).unwrap_or_else(|e| e.into_inner());
        }
    }
}

impl Drop for Fence {
    fn drop(&mut self) {
        self.complete();
    }
}

/// A block's ledger as a region's guard (`rerail_vector::Region::guarded`): a vector in the block has each CPU read and
/// write checked against the device's queued uses (R4).
impl rerail_vector::Guard for Ledger {
    #[inline]
    fn cpu_read(&self, at: usize, len: usize) {
        Ledger::cpu_read(self, at, len)
    }
    #[inline]
    fn cpu_write(&self, at: usize, len: usize) {
        Ledger::cpu_write(self, at, len)
    }
    fn queued(&self) -> &std::sync::atomic::AtomicUsize {
        &self.chunk_uses
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{Backing, Block, kind};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn listed() -> Block {
        Block::anon(kind::FACTS, 8 << 20).with_free_list()
    }

    fn fails(f: impl FnOnce()) -> bool {
        catch_unwind(AssertUnwindSafe(f)).is_err()
    }

    /// R1: nothing is handed out over a live chunk.
    #[test]
    fn allocating_over_a_live_chunk_fails() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        assert!(fails(|| b.ledger().take(at + 64, 64, true)), "inside a live chunk");
        assert!(fails(|| b.ledger().take(at - 64, 128, true)), "across a live chunk's start");
        // The ledger is not poisoned by a refusal; small allocations from the front may share 64 bytes.
        assert!(b.try_alloc_chunk(64, 64).is_some());
        let (x, y) = (b.alloc(8, 8), b.alloc(8, 8));
        assert_eq!(y, x + 8);
    }

    /// R2: a free of no live chunk, or twice, fails.
    #[test]
    fn a_second_free_of_a_chunk_fails() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        b.free_chunk(at, 4096);
        assert!(fails(|| { b.free_chunk(at, 4096); }), "freed twice");
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        assert!(fails(|| { b.free_chunk(at + 64, 64); }), "no chunk starts there");
        // Retiring, a second free fails too.
        let f = Fence::new();
        f.reads(&b);
        b.free_chunk(at, 4096);
        assert!(fails(|| { b.free_chunk(at, 4096); }), "freed twice while retiring");
    }

    /// R2: a free of the wrong length fails.
    #[test]
    fn a_free_of_the_wrong_size_fails() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        assert!(fails(|| { b.free_chunk(at, 64); }), "shorter than the chunk");
        assert!(fails(|| { b.free_chunk(at, 8192); }), "longer than the chunk");
        b.free_chunk(at, 4096);
        // A fitted chunk: freed by what it kept.
        let (at, kept) = b.try_alloc_chunk_fit(3000, 64).unwrap();
        assert!(fails(|| b.free_chunk_fit(at, kept + 512)));
        b.free_chunk_fit(at, kept);
    }

    /// R3: a chunk freed while a GPU read of its block is queued is not handed out again until the read completes; a
    /// read that began after the free does not hold it.
    #[test]
    fn a_chunk_freed_under_a_queued_gpu_read_waits_for_it() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        let before = Fence::new();
        before.reads(&b);
        b.free_chunk(at, 4096);
        assert_eq!(b.ledger().retiring(), 1);
        let other = b.try_alloc_chunk(4096, 64).unwrap();
        assert_ne!(other, at, "a retiring chunk is not handed out");
        let after = Fence::new();
        after.reads(&b);
        before.complete();
        assert_eq!(b.ledger().retiring(), 0, "the read after the free does not hold it");
        assert_eq!(b.try_alloc_chunk(4096, 64), Some(at), "free once the read before it completed");
        drop(after);
        assert!(b.ledger().quiet());
    }

    /// Decision 0751 §3: a CPU access that conflicts with a GPU use of a committed fence is gated on it: it waits
    /// until the fence completes, then runs; an access beside the use runs at once.
    #[test]
    fn a_cpu_access_under_a_committed_gpu_use_waits_for_its_fence() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        let next = b.try_alloc_chunk(4096, 64).unwrap();
        let w = Fence::new();
        w.writes_chunk(&b, at, 4096);
        w.mark_committed();
        b.ledger().cpu_write(next, 4096);
        let before = gated();
        let done = std::thread::spawn({
            let w = w.clone();
            move || {
                std::thread::sleep(std::time::Duration::from_millis(50));
                w.complete();
            }
        });
        b.ledger().cpu_read(at + 8, 8);
        assert!(w.is_complete(), "the read ran once the write's fence completed");
        assert!(gated() > before, "counted as gated");
        done.join().unwrap();
    }

    /// Decision 0751 §3: a submission whose uses conflict with one made before it on another thread is committed after
    /// it (`Fence::admit`); one whose uses do not, or one of its own thread's, is not held back.
    #[test]
    fn a_conflicting_submission_is_committed_after_the_one_made_before_it() {
        let b = Arc::new(listed());
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        let beside = b.try_alloc_chunk(4096, 64).unwrap();
        // Made first, on another thread, its work still encoded there.
        let (tx, rx) = std::sync::mpsc::channel();
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let first = std::thread::spawn({
            let b = b.clone();
            move || {
                let f = Fence::new();
                f.writes_chunk(&b, at, 4096);
                tx.send(f.clone()).unwrap();
                wait.recv().unwrap();
                std::thread::sleep(std::time::Duration::from_millis(50));
                f.mark_committed();
                f
            }
        });
        let earlier = rx.recv().unwrap();
        // Beside it: admitted at once.
        let other = Fence::new();
        other.writes_chunk(&b, beside, 4096);
        other.admit();
        // Reading what it writes: admitted once it is committed.
        let later = Fence::new();
        later.reads_chunk(&b, at + 64, 64);
        let before = admitted_after();
        go.send(()).unwrap();
        later.admit();
        assert!(earlier.is_committed(), "committed after the conflicting submission made before it");
        assert!(admitted_after() > before);
        // Its own thread's: program order, not held back.
        let mine = Fence::new();
        mine.writes_chunk(&b, beside, 4096);
        let again = Fence::new();
        again.writes_chunk(&b, beside, 64);
        again.admit();
        for f in [other, later, mine, again] {
            f.complete();
        }
        first.join().unwrap().complete();
    }

    /// A CPU access gated on a fence that waits at its commit for one this thread has not committed fails, not hangs:
    /// neither wait could end.
    #[test]
    fn a_gate_on_a_fence_admitted_after_this_threads_fails() {
        let b = Arc::new(listed());
        let x = b.try_alloc_chunk(4096, 64).unwrap();
        let y = b.try_alloc_chunk(4096, 64).unwrap();
        let mine = Fence::new();
        mine.writes_chunk(&b, x, 4096);
        let (tx, rx) = std::sync::mpsc::channel();
        let other = std::thread::spawn({
            let b = b.clone();
            move || {
                let f = Fence::new();
                f.writes_chunk(&b, y, 4096);
                f.reads_chunk(&b, x, 64);
                tx.send(f.clone()).unwrap();
                f.admit();
                f.mark_committed();
                f
            }
        });
        let theirs = rx.recv().unwrap();
        while theirs.admitting.lock().unwrap().is_none() {
            std::thread::yield_now();
        }
        assert!(fails(|| b.ledger().cpu_write(y, 8)), "a wait for its fence could never end");
        mine.mark_committed();
        other.join().unwrap().complete();
        mine.complete();
    }

    /// R4: the CPU may not write a chunk a queued GPU use reads or writes, nor read one it writes, while its own thread
    /// has not committed the use's fence (a wait that could never end); once the fence completes it may.
    #[test]
    fn a_cpu_write_under_a_queued_gpu_use_fails() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        let next = b.try_alloc_chunk(4096, 64).unwrap();
        let r = Fence::new();
        r.reads_chunk(&b, at, 4096);
        assert!(fails(|| b.ledger().cpu_write(at + 100, 8)));
        b.ledger().cpu_read(at, 4096);
        b.ledger().cpu_write(next, 4096);
        let w = Fence::new();
        w.writes_chunk(&b, next, 4096);
        assert!(fails(|| b.ledger().cpu_read(next, 8)));
        r.complete();
        w.complete();
        b.ledger().cpu_write(at, 4096);
        b.ledger().cpu_read(next, 4096);
        // A use on a complete fence fails.
        assert!(fails(|| r.reads(&b)));
    }

    /// Decision 0751: what a device keeping its own copy writes back of a block is the chunks the work declared it
    /// writes, never the bytes beside them the host writes meanwhile (Q265 on the V100: a descriptor beside an index's
    /// room); all of a block the work declared written anywhere; and nothing of one it only reaches.
    #[test]
    fn a_copy_writes_back_only_what_its_work_declared() {
        let b = listed();
        let base = b.ledger().base();
        let end = base + b.reserved();
        let room = b.try_alloc_chunk(4096, 64).unwrap();
        let beside = b.try_alloc_chunk(4096, 64).unwrap();
        let w = Fence::new();
        w.uses_ledger(b.ledger());
        w.writes_chunk(&b, room, 4096);
        assert_eq!(written(&w, base, end), vec![(base + room, 4096)], "the room alone, not the chunk beside it");
        assert!(written(&w, base + beside, base + beside + 4096).is_empty(), "nothing of the chunk beside it");
        // Another fence's declared writes are not this one's.
        let other = Fence::new();
        other.writes_chunk(&b, beside, 4096);
        assert_eq!(written(&w, base, end), vec![(base + room, 4096)]);
        // Only reached: nothing written back.
        let r = Fence::new();
        r.uses_ledger(b.ledger());
        assert!(written(&r, base, end).is_empty());
        // Bound read-write (`writes`), nothing declared: its footprint is what it binds, all of it.
        let bound = Fence::new();
        bound.writes(&b);
        assert_eq!(written(&bound, base, end), vec![(base, end - base)], "a bind read-write, nothing declared: the block");
        bound.complete();
        // Bound read-write and a chunk declared: the chunk alone.
        let narrowed = Fence::new();
        narrowed.writes(&b);
        narrowed.writes_chunk(&b, room, 4096);
        assert_eq!(written(&narrowed, base, end), vec![(base + room, 4096)], "a bind narrowed by what it declares");
        narrowed.complete();
        // Declared written anywhere: all of it.
        let whole = Fence::new();
        whole.writes_all(&b);
        assert_eq!(written(&whole, base, end), vec![(base, end - base)]);
        // Memory no block lies in: all of it.
        let mut heap = vec![0u8; 8192];
        let at = heap.as_mut_ptr() as usize;
        let f = Fence::new();
        assert_eq!(written(&f, at, at + 8192), vec![(at, 8192)]);
        // A lease in a block (a pooled lease's chunk of a scratch block): its own bytes all, the block's beside it none.
        let lease_at = b.try_alloc_chunk(8192, 64).unwrap();
        let lease = Tracked::new((), (base + lease_at) as *mut u8, 8192);
        assert_eq!(written(&f, base, end), vec![(base + lease_at, 8192)]);
        drop(lease);
        for f in [w, other, r, whole, f] {
            f.complete();
        }
    }

    /// R4 through a vector in the block (`Region::guarded`): read freely while nothing is queued on the block
    /// (`Region::device_queued`: no guard call), refused while a device write of its chunk is queued, read again once that
    /// fence completes.
    #[test]
    fn a_vector_in_a_block_is_checked_while_a_use_of_it_is_queued() {
        struct InBlock(Arc<Block>, std::sync::atomic::AtomicUsize);
        impl crate::maps::Room for InBlock {
            fn region(&self, bytes: usize, align: usize, name: &'static str) -> crate::maps::Region {
                let (at, kept) = self.0.try_alloc_chunk_fit(bytes, align).expect("room in the block");
                self.1.store(at, Relaxed);
                // SAFETY: the chunk was taken for this region, `kept` bytes at `at`.
                let m = unsafe { crate::region::Mutable::<u8>::adopt(&self.0, at, bytes, kept, name) };
                crate::maps::region_of(m, None).guarded(self.0.ledger().clone(), at)
            }
        }
        let b = Arc::new(listed());
        let room = Arc::new(InBlock(b.clone(), std::sync::atomic::AtomicUsize::new(0)));
        let mut v = crate::vector::Vector::<u64>::new_in(room.clone());
        v.extend_from_slice(&[1, 2, 3]);
        assert_eq!(v.iter().sum::<u64>(), 6, "nothing queued: read");
        let other = b.try_alloc_chunk(4096, 64).unwrap();
        let w = Fence::new();
        w.writes_chunk(&b, other, 4096);
        assert_eq!(v.iter().sum::<u64>(), 6, "a use of another chunk queued: read");
        let mine = Fence::new();
        mine.writes_chunk(&b, room.1.load(Relaxed), 64);
        assert!(fails(|| { std::hint::black_box(v.iter().sum::<u64>()); }), "its own chunk written by the device: refused");
        mine.complete();
        w.complete();
        v.push(4);
        assert_eq!(v.iter().sum::<u64>(), 10, "the fences complete: read and written");
    }

    /// A region of a block asks its guard only while the device has uses of the block queued (`device_queued`, an
    /// inline load): with none, a CPU access makes no call; with one, the guard checks it, and still refuses.
    #[test]
    fn a_guarded_region_asks_its_guard_only_while_uses_are_queued() {
        let b = listed();
        let at = b.try_alloc_chunk(4096, 64).unwrap();
        let guard: Arc<dyn rerail_vector::Guard> = b.ledger().clone();
        // SAFETY: the chunk's bytes are this test's alone while the region lives.
        let region = unsafe { rerail_vector::Region::new(b.ptr::<u8>(at), 4096, Box::new(())) }.guarded(guard, at);
        assert!(!region.device_queued());
        let r = Fence::new();
        r.reads_chunk(&b, at, 4096);
        assert!(region.device_queued());
        let (g, off) = region.guard().expect("a guard");
        assert!(fails(|| g.cpu_write(*off + 8, 8)));
        r.complete();
        assert!(!region.device_queued());
    }

    struct Watched {
        base: *mut u8,
        len: usize,
        gone: Arc<AtomicBool>,
    }
    unsafe impl Send for Watched {}
    unsafe impl Sync for Watched {}
    impl Backing for Watched {
        fn base(&self) -> *mut u8 {
            self.base
        }
        fn len(&self) -> usize {
            self.len
        }
    }
    impl Drop for Watched {
        fn drop(&mut self) {
            unsafe { crate::mem::release(self.base, self.len) };
            self.gone.store(true, SeqCst);
        }
    }
    fn watched() -> (Box<Watched>, Arc<AtomicBool>) {
        let gone = Arc::new(AtomicBool::new(false));
        let len = 4 * PAGE;
        (Box::new(Watched { base: crate::mem::reserve(len), len, gone: gone.clone() }), gone)
    }

    /// R5 for memory of no block's (a pool's lease, `Tracked`): a fence that binds its bytes, found by address, holds it;
    /// dropped meanwhile, it goes only when the fence completes. Unbound, it goes at once.
    #[test]
    fn a_tracked_lease_bound_by_address_goes_after_its_fence() {
        struct Lease(Arc<AtomicBool>);
        impl Drop for Lease {
            fn drop(&mut self) {
                self.0.store(true, SeqCst);
            }
        }
        let mem = vec![0u8; 4096];
        let base = mem.as_ptr().cast_mut();
        let gone = Arc::new(AtomicBool::new(false));
        let t = Tracked::new(Lease(gone.clone()), base, 4096);
        let f = Fence::new();
        assert!(f.uses_address(base as usize + 100), "found by an address inside it");
        drop(t);
        assert!(!gone.load(SeqCst), "held by the queued work");
        f.complete();
        assert!(gone.load(SeqCst), "gone once its work completes");
        assert!(!Fence::new().uses_address(base as usize + 100), "no longer found once gone");
        let gone = Arc::new(AtomicBool::new(false));
        drop(Tracked::new(Lease(gone.clone()), base, 4096));
        assert!(gone.load(SeqCst), "unbound: at once");
        drop(mem);
    }

    /// R9: memory one ledger holds made another's (a pooled lease made a block's, `Block::over`): its address finds the
    /// inner ledger while it lives, a bind holds the inner, and the inner gone, the outer is found again. Each goes
    /// only once the work that bound it completes, the outer after the inner.
    #[test]
    fn a_ledger_inside_another_is_the_one_its_address_finds() {
        struct Lease(Arc<AtomicBool>);
        impl Drop for Lease {
            fn drop(&mut self) {
                self.0.store(true, SeqCst);
            }
        }
        let mem = vec![0u8; 8192];
        let base = mem.as_ptr().cast_mut();
        let (outer_gone, inner_gone) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let outer = Tracked::new(Lease(outer_gone.clone()), base, 8192);
        let inner = Tracked::new(Lease(inner_gone.clone()), base, 8192);
        assert!(Arc::ptr_eq(&of_address(base as usize + 4100).expect("found"), inner.ledger()), "the inner ledger is found");
        let f = Fence::new();
        assert!(f.uses_address(base as usize + 4100));
        assert!(!inner.ledger().quiet() && outer.ledger().quiet(), "the bind holds the inner");
        drop(inner);
        assert!(!inner_gone.load(SeqCst), "held by the queued work");
        f.complete();
        assert!(inner_gone.load(SeqCst));
        assert!(Arc::ptr_eq(&of_address(base as usize + 4100).expect("found"), outer.ledger()), "the outer stays, found again");
        drop(outer);
        assert!(outer_gone.load(SeqCst) && of_address(base as usize).is_none());
        drop(mem);
    }

    /// R5: a block dropped while a GPU use of it is queued keeps its memory until the use completes.
    #[test]
    fn a_block_dropped_under_a_queued_gpu_use_keeps_its_memory() {
        let (slab, gone) = watched();
        let b = Block::over(kind::FACTS, slab);
        let f = Fence::new();
        f.reads(&b);
        drop(b);
        assert!(!gone.load(SeqCst), "the slab is held while the GPU may read it");
        f.complete();
        assert!(gone.load(SeqCst), "and let go once it completes");
        // Quiet, a block's memory goes with it.
        let (slab, gone) = watched();
        drop(Block::over(kind::FACTS, slab));
        assert!(gone.load(SeqCst));
    }

    /// R6: no page that holds a live byte goes to the OS: a chunk freed beside a live one in its page leaves the page,
    /// and a retiring chunk's pages wait for its GPU work.
    #[test]
    fn a_page_with_a_live_byte_is_never_given_back() {
        let b = listed();
        let small = b.try_alloc_chunk(64, 64).unwrap();
        let beside = b.try_alloc_chunk(4096, 64).unwrap();
        assert_eq!(small / PAGE, beside / PAGE, "one page");
        unsafe { *b.ptr::<u64>(small) = 7 };
        b.free_chunk(beside, 4096);
        assert_eq!(unsafe { *b.ptr::<u64>(small) }, 7);
        #[cfg(target_vendor = "apple")]
        assert!(crate::mem::tests::modified(b.ptr::<u8>(small)), "the live chunk's page kept");
        // A retiring chunk's pages wait too, and its neighbours' pages are not given back when it finishes. One of
        // `GIVE_MIN`: a smaller free chunk keeps its pages for the next of its class (`a_small_free_keeps_its_pages`).
        let big = b.try_alloc_chunk(GIVE_MIN, 64).unwrap();
        let after = b.try_alloc_chunk(64, 64).unwrap();
        unsafe { *b.ptr::<u64>(after) = 9 };
        unsafe { std::ptr::write_bytes(b.ptr::<u8>(big), 0xab, GIVE_MIN) };
        let f = Fence::new();
        f.reads(&b);
        b.free_chunk(big, GIVE_MIN);
        #[cfg(target_vendor = "apple")]
        assert!(crate::mem::tests::modified(b.ptr::<u8>(big)), "a retiring chunk's pages wait");
        f.complete();
        #[cfg(target_vendor = "apple")]
        assert!(!crate::mem::tests::modified(b.ptr::<u8>(big)), "and go once its GPU work completes");
        assert_eq!(unsafe { *b.ptr::<u64>(after) }, 9);
        // The page's modified bit is macOS's `mincore` alone; elsewhere the byte read back says it.
        #[cfg(target_vendor = "apple")]
        assert!(crate::mem::tests::modified(b.ptr::<u8>(after)), "its neighbour's page kept");
    }

    /// A free chunk smaller than `GIVE_MIN` keeps its pages (the next chunk of its class takes them with no fault), and
    /// gives them back once a free merges it into a free chunk of `GIVE_MIN`.
    #[test]
    #[cfg(target_vendor = "apple")]
    fn a_small_free_keeps_its_pages() {
        let b = listed();
        let size = crate::free::class_of(4 * PAGE).1;
        let per = GIVE_MIN / size;
        assert!(per >= 2);
        // Small chunks handed out in a row, past the block's front: a `GIVE_MIN`-aligned window of `per` of them.
        let chunks: Vec<usize> = (0..3 * per).map(|_| b.try_alloc_chunk(4 * PAGE, 64).unwrap()).collect();
        let w = chunks.iter().copied().find(|&c| c % GIVE_MIN == 0 && (0..per).all(|k| chunks.contains(&(c + k * size)))).expect("an aligned window");
        for k in 0..per {
            unsafe { std::ptr::write_bytes(b.ptr::<u8>(w + k * size), 0xcd, 4 * PAGE) };
        }
        // All but the last freed: their free chunks merge to less than `GIVE_MIN`, and keep their pages.
        for k in 0..per - 1 {
            b.free_chunk(w + k * size, 4 * PAGE);
            assert!(crate::mem::tests::modified(b.ptr::<u8>(w + k * size)), "a small free, under GIVE_MIN: its pages kept");
        }
        // The last one's free merges the window to `GIVE_MIN`: every page of it goes.
        b.free_chunk(w + (per - 1) * size, 4 * PAGE);
        for k in 0..per {
            assert!(!crate::mem::tests::modified(b.ptr::<u8>(w + k * size)), "merged to GIVE_MIN: given back");
        }
    }

    /// A block whose small free chunks hold more than `RESIDENT_FREE_MAX` in memory gives their pages back
    /// (`trim_past_max`): chunks freed beside live ones, which never merge to `GIVE_MIN`, keep their pages until they
    /// add up to it, and then go; a live chunk's stay. A churn that takes back what it frees never trims.
    #[test]
    #[cfg(target_vendor = "apple")]
    fn small_frees_past_the_most_held_give_their_pages_back() {
        let b = Block::anon(kind::FACTS, 4 * RESIDENT_FREE_MAX).with_free_list();
        let size = crate::free::class_of(4 * PAGE).1;
        // Pairs of a chunk and a live neighbour, so no free merges with its buddy.
        let pairs: Vec<(usize, usize)> = (0..RESIDENT_FREE_MAX / size + 2).map(|_| (b.try_alloc_chunk(4 * PAGE, 64).unwrap(), b.try_alloc_chunk(4 * PAGE, 64).unwrap())).collect();
        for &(x, y) in &pairs {
            unsafe { std::ptr::write_bytes(b.ptr::<u8>(x), 0xcd, 4 * PAGE) };
            unsafe { std::ptr::write_bytes(b.ptr::<u8>(y), 0xcd, 4 * PAGE) };
        }
        // A churn: freed and taken again, many times what the most allows. Its pages stay.
        let (c, _) = pairs[0];
        for _ in 0..4 * RESIDENT_FREE_MAX / size {
            b.free_chunk(c, 4 * PAGE);
            assert_eq!(b.try_alloc_chunk(4 * PAGE, 64), Some(c), "the freed chunk is the one taken again");
        }
        unsafe { std::ptr::write_bytes(b.ptr::<u8>(c), 0xcd, 4 * PAGE) };
        assert!(crate::mem::tests::modified(b.ptr::<u8>(c)), "a churn that takes back what it frees keeps its pages");
        let n = RESIDENT_FREE_MAX / size;
        for &(x, _) in &pairs[..n] {
            b.free_chunk(x, 4 * PAGE);
        }
        assert!(crate::mem::tests::modified(b.ptr::<u8>(pairs[0].0)), "up to the most, small frees keep their pages");
        b.free_chunk(pairs[n].0, 4 * PAGE);
        for &(x, y) in &pairs[..=n] {
            assert!(!crate::mem::tests::modified(b.ptr::<u8>(x)), "past the most, every free chunk's pages go");
            assert!(crate::mem::tests::modified(b.ptr::<u8>(y)), "a live chunk's stay");
        }
    }

    /// A run's end gives back what its frees kept (`Ledger::trim`): a small free chunk's pages go then, and a live
    /// chunk's stay.
    #[test]
    #[cfg(target_vendor = "apple")]
    fn a_trim_gives_back_the_small_free_chunks_pages() {
        let b = listed();
        let size = crate::free::class_of(4 * PAGE).1;
        let (kept, live) = (b.try_alloc_chunk(4 * PAGE, 64).unwrap(), b.try_alloc_chunk(4 * PAGE, 64).unwrap());
        for c in [kept, live] {
            unsafe { std::ptr::write_bytes(b.ptr::<u8>(c), 0xcd, 4 * PAGE) };
        }
        assert!(size < GIVE_MIN);
        b.free_chunk(kept, 4 * PAGE);
        assert!(crate::mem::tests::modified(b.ptr::<u8>(kept)), "a small free keeps its pages");
        assert!(b.ledger().trim() >= 4 * PAGE);
        assert!(!crate::mem::tests::modified(b.ptr::<u8>(kept)), "trimmed: given back");
        assert!(crate::mem::tests::modified(b.ptr::<u8>(live)), "a live chunk's pages stay");
        assert_eq!(b.ledger().trim(), 0, "pages given already are passed over");
    }

    /// A buffer bound for a kernel is found to be its block's by its address, and holds the block's memory as any
    /// use does; once the block's memory is gone, its address is no block's.
    #[test]
    fn a_bound_buffers_block_is_found_by_its_address() {
        // The slab is the first 4 pages of 16 reserved here: the pages past it are no other test's block.
        let gone = Arc::new(AtomicBool::new(false));
        let range = crate::mem::reserve(16 * PAGE);
        let slab = Box::new(Watched { base: range, len: 4 * PAGE, gone: gone.clone() });
        let b = Block::over(kind::FACTS, slab);
        let addr = b.base_ptr() as usize + 100;
        let f = Fence::new();
        assert!(f.uses_address(addr) && f.uses_address(addr + 64), "inside the block");
        assert!(!f.uses_address(addr + 8 * PAGE), "past it");
        drop(b);
        assert!(!gone.load(SeqCst));
        drop(f);
        assert!(gone.load(SeqCst));
        assert!(of_address(addr).is_none(), "gone, its address is no block's");
        // SAFETY: the reservation's pages past the slab's, which the slab's drop left.
        unsafe { crate::mem::release(range.add(4 * PAGE), 12 * PAGE) };
    }

    /// R7: a block is not moved while a GPU use of it is queued.
    #[test]
    fn moving_a_block_under_a_queued_gpu_use_fails() {
        let b = Block::anon(kind::FACTS, 1 << 20);
        let f = Fence::new();
        f.reads(&b);
        let (slab, _) = watched();
        assert!(fails(move || drop(b.relocate(slab))));
        f.complete();
        let b = Block::anon(kind::FACTS, 1 << 20);
        let (slab, _) = watched();
        drop(b.relocate(slab));
    }
}
