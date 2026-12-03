//! The head's write as a class writes it (the design "Join Class Crates" §3.3, `Emit`): plain data its maker owns and
//! a class's emit reads and writes in place. `Seen`: the wave's rows a writer wrote, by their hashes.

use rerail_blocks::vector::Vector;
use rerail_blocks::rows::RowsW;
use rerail_join_chunk::{CHUNK, Chunk};
use crate::{Sealed, Sink};

/// The slots of a wave's written rows by their values' hash, open addressing: each entry a row's hash's high 32 bits
/// (its tag, which places it) and its slot plus one (0: free). Only a shortcut: a repeat it misses is dropped by
/// the settle as before. A settle moves rows (`rows::permute`), an absorb or a change of values (`map_rows`) adds or
/// changes them: then `stale`, made again from the rows at the next offer.
#[derive(Default)]
pub struct Seen {
    table: Vector<u64>,
    /// Rows entered.
    pub n: usize,
    /// Its rows moved or changed since it was made: made again at the next offer.
    pub stale: bool,
    last: usize,
}

/// The tables a thread's `Seen`s let go, for its next waves' (`Seen::table_of`).
const SEEN_KEPT: usize = 8;
/// The largest table kept (512 KB).
const SEEN_KEPT_MAX: usize = 1 << 16;
std::thread_local! {
    static SEEN_TABLES: std::cell::RefCell<Vec<Vector<u64>>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Drop for Seen {
    fn drop(&mut self) {
        Self::let_go(std::mem::take(&mut self.table));
    }
}

impl Seen {
    /// A row's hash: the key map's (`rerail_blocks::key_hash`), so the relation's set (`keys::RowSet`) is asked
    /// with the same one.
    #[inline(always)]
    pub fn hash(vals: impl Iterator<Item = i64>) -> u64 {
        vals.fold(rerail_blocks::SEED, rerail_blocks::mix)
    }
    /// The slot of a row of hash `h` for which `same` holds, or else `q` entered as the row's (`None`).
    #[inline]
    pub fn find_or_add(&mut self, h: u64, q: u32, mut same: impl FnMut(u32) -> bool) -> Option<u32> {
        if (self.n + 1) * 2 > self.table.len() {
            self.grow();
        }
        let mask = self.table.len() - 1;
        let tag = h >> 32;
        let mut i = Self::place(tag) & mask;
        loop {
            let e = self.table[i];
            if e == 0 {
                self.table[i] = tag << 32 | u64::from(q + 1);
                self.n += 1;
                self.last = i;
                return None;
            }
            if e >> 32 == tag && same((e as u32) - 1) {
                return Some((e as u32) - 1);
            }
            i = (i + 1) & mask;
        }
    }
    /// The slot of a row of hash `h` for which `same` holds, entering nothing (another writer's rows asked of it).
    #[inline]
    pub fn find(&self, h: u64, mut same: impl FnMut(u32) -> bool) -> Option<u32> {
        if self.table.is_empty() {
            return None;
        }
        let mask = self.table.len() - 1;
        let tag = h >> 32;
        let mut i = Self::place(tag) & mask;
        loop {
            let e = self.table[i];
            if e == 0 {
                return None;
            }
            if e >> 32 == tag && same((e as u32) - 1) {
                return Some((e as u32) - 1);
            }
            i = (i + 1) & mask;
        }
    }
    /// Room for `rows` rows without growing (an empty table's: a wave's first offer sizes it by the last wave's).
    pub fn presize(&mut self, rows: usize) {
        if self.table.is_empty() && rows > 512 {
            self.table = Self::table_of((rows * 2).next_power_of_two());
        }
    }
    /// Room for `more` rows past those it holds, made at once (a chunk's head rows, `Fresh::offer_columns`): grown
    /// once to fit, not doubled and placed again as each fills it.
    pub fn reserve(&mut self, more: usize) {
        let want = ((self.n + more) * 2).next_power_of_two().max(1024);
        if want > self.table.len() {
            self.grow_to(want);
        }
    }
    /// Twice the room (at least 1024 entries), its entries placed again by their tags: no row read.
    pub fn grow(&mut self) {
        self.grow_to((self.table.len() * 2).max(1024));
    }
    /// `cap` entries (a power of two), its entries placed again by their tags.
    pub fn grow_to(&mut self, cap: usize) {
        let old = std::mem::take(&mut self.table);
        self.table = Self::table_of(cap);
        let mask = cap - 1;
        for &e in old.iter().filter(|&&e| e != 0) {
            let mut i = Self::place(e >> 32) & mask;
            while self.table[i] != 0 {
                i = (i + 1) & mask;
            }
            self.table[i] = e;
        }
        Self::let_go(old);
    }
    /// A table of `cap` free entries: one of the thread's let go (`let_go`) of that size, zeroed, or a new one. A
    /// wave's `Fresh` lives a wave: a region made and freed for each wave's table cost more than its rows (data
    /// layer, 50 files: 98 samples of `grow`, nearly all the region's making, `madvise` and its freeing).
    fn table_of(cap: usize) -> Vector<u64> {
        let kept = SEEN_TABLES.with(|t| {
            let mut t = t.try_borrow_mut().ok()?;
            let i = t.iter().position(|v| v.len() == cap)?;
            Some(t.swap_remove(i))
        });
        match kept {
            Some(mut v) => {
                v.as_mut_slice().fill(0);
                v
            }
            None => rerail_blocks::vector![0u64; cap],
        }
    }
    /// `table` kept for the thread's next `table_of` of its size, up to `SEEN_KEPT` tables of at most
    /// `SEEN_KEPT_MAX` entries; else freed.
    fn let_go(table: Vector<u64>) {
        if table.is_empty() || table.len() > SEEN_KEPT_MAX {
            return;
        }
        let _ = SEEN_TABLES.try_with(|t| {
            if let Ok(mut t) = t.try_borrow_mut()
                && t.len() < SEEN_KEPT
            {
                t.push(table);
            }
        });
    }
    /// The entry `find_or_add` reads first for hash `h`, asked of memory (`keys::prefetch`).
    #[inline(always)]
    pub fn prefetch(&self, h: u64) {
        if !self.table.is_empty() {
            prefetch(self.table.as_ptr().wrapping_add(Self::place(h >> 32) & (self.table.len() - 1)));
        }
    }
    /// An entry's place, from its tag alone: so growth places entries again without their rows.
    #[inline(always)]
    pub fn place(tag: u64) -> usize {
        (tag.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 16) as usize
    }
    /// The entry `find_or_add` added last taken out (its row was not written). The last placed, it ends its probe
    /// run: no entry placed since was placed past it.
    pub fn forget_last(&mut self) {
        self.table[self.last] = 0;
        self.n -= 1;
    }
    pub fn clear(&mut self) {
        self.table.iter_mut().for_each(|e| *e = 0);
        self.n = 0;
        self.stale = false;
    }
}

/// A hint that the cache line at `p` is read soon: nothing is read, and a stale or wild `p` does no harm.
#[inline(always)]
pub fn prefetch<T>(p: *const T) {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: a hint; `prfm` faults on no address.
    unsafe {
        core::arch::asm!("prfm pldl1keep, [{0}]", in(reg) p, options(nostack, readonly, preserves_flags));
    }
    #[cfg(target_arch = "x86_64")]
    // SAFETY: a hint; `prefetcht0` faults on no address.
    unsafe {
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(p.cast());
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    let _ = p;
}

/// A row set's free slot (`Members`).
pub const ROW_EMPTY: u32 = u32::MAX;
/// Words a row set's slot: the row's id, its hash's tag.
pub const ROW_SLOT: usize = 2;

/// A row hash's tag in a row set (`Members`): never `ROW_EMPTY`'s value.
#[inline]
pub fn row_tag(h: u64) -> u32 {
    (h >> 32) as u32 & !1 // bits: a hash's high half
}

/// A tag's first slot (of every slot, before the mask): from the tag alone, so a table grows with no row read.
#[inline]
pub fn row_home(tag: u32) -> usize {
    (u64::from(tag).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 24) as usize
}

/// A relation's set of its rows (setfix's `keys::RowSet`, in the relation's block), read in place: an open-addressed
/// table of slots, each a row's id and its hash's tag, a row read only on a tag's match.
#[derive(Clone, Copy)]
pub struct Members<'a> {
    slots: &'a [u32],
    rows: usize,
}

impl<'a> Members<'a> {
    pub fn new(slots: &'a [u32], rows: usize) -> Self {
        Members { slots, rows }
    }

    #[inline(always)]
    fn places(&self) -> usize {
        self.slots.len() / ROW_SLOT
    }

    /// The slot `holds` reads first for a row of hash `h`, asked of memory.
    #[inline(always)]
    pub fn prefetch(&self, h: u64) {
        if self.rows != 0 {
            prefetch(self.slots.as_ptr().wrapping_add((row_home(row_tag(h)) & (self.places() - 1)) * ROW_SLOT));
        }
    }

    /// Whether it holds a live row equal to `row` (of hash `h`, `rerail_blocks::key_hash`'s), its rows `segs`, its
    /// dead rows `dead`.
    #[inline]
    pub fn holds(&self, segs: &crate::Segs<'_>, dead: &crate::Dead<'_>, row: &[i64], h: u64) -> bool {
        if self.rows == 0 {
            return false;
        }
        let (mask, tag) = (self.places() - 1, row_tag(h));
        let mut s = row_home(tag) & mask;
        loop {
            let id = self.slots[s * ROW_SLOT];
            if id == ROW_EMPTY {
                return false;
            }
            if self.slots[s * ROW_SLOT + 1] == tag && !dead.of(id) && row.iter().enumerate().all(|(c, &v)| segs.get(id, c) == v) {
                return true;
            }
            s = (s + 1) & mask;
        }
    }
}

/// A head term as a class's emit writes it (`HeadOut`): a slot of the chunk's row, or a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadTerm {
    Slot(usize),
    Const(i64),
}

/// How a head's rows are kept distinct (decision 0747, as its maker's dedup chose): each against the lot's rows
/// (`Seen`) and the relation's (`Tabled`); against the relation's alone, each row made once (`Proven`); its first row
/// alone (`One`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadDedup {
    Tabled,
    Proven,
    One,
}

/// The relation a head's rows are kept distinct from (`HeadOut`): its set of rows (`Members`, every row of it), its
/// rows and its dead ones.
pub struct HeadHeld<'a> {
    pub members: Members<'a>,
    pub segs: crate::Segs<'a>,
    pub dead: crate::Dead<'a>,
}

/// A chunk's scratch (`HeadOut::take`'s), kept between chunks.
#[derive(Default)]
struct HeadScratch {
    at: Vec<u16>,
    hashes: Vec<u64>,
    kept: Vec<u16>,
    row: Vec<i64>,
}

/// The head's rows a class writes (the emit form `Emit<InOrder>`, the design "Join Class Crates" §3.3): into the
/// head's lot, a relation of its own in its own block (`rows` in `block`, which its maker makes the head's tail with
/// its runs once the wave ends), a chunk at a time, in the order they arrive. Each row offered is kept where it is new:
/// to the lot (`seen`, its rows by their hashes) and to the head's relation (`held`), and while the lot's rows and
/// the relation's are fewer than the width cap (`room`); past it the emit is `full` and keeps none. Its maker records
/// the runs its rows lie in (where each planned run starts in the lot, `n`). Plain data its maker owns: it calls no
/// code of its maker's.
pub struct HeadOut<'a> {
    terms: Vec<HeadTerm>,
    block: &'a rerail_blocks::block::Block,
    rows: &'a rerail_blocks::rows::Rows,
    n: core::cell::Cell<u32>,
    seen: core::cell::RefCell<&'a mut Seen>,
    held: Option<HeadHeld<'a>>,
    dedup: HeadDedup,
    one_taken: core::cell::Cell<bool>,
    room: usize,
    full: core::cell::Cell<bool>,
    made: core::cell::Cell<u64>,
    scratch: core::cell::RefCell<HeadScratch>,
}

impl<'a> HeadOut<'a> {
    /// The head's lot `rows` (in `block`), its first `from` rows written (by this writer's runs before), each by its
    /// hash in `seen`; its terms `terms`; kept distinct by `dedup` from the lot and from `held`, at most `room` rows in
    /// the lot (the width cap less the relation's and the wave's other rows).
    #[allow(clippy::too_many_arguments)]
    pub fn new(terms: Vec<HeadTerm>, block: &'a rerail_blocks::block::Block, rows: &'a rerail_blocks::rows::Rows, from: u32, seen: &'a mut Seen, held: Option<HeadHeld<'a>>, dedup: HeadDedup, one_taken: bool, room: usize) -> Self {
        HeadOut { terms, block, rows, n: core::cell::Cell::new(from), seen: core::cell::RefCell::new(seen), held, dedup, one_taken: core::cell::Cell::new(one_taken), room, full: core::cell::Cell::new(false), made: core::cell::Cell::new(0), scratch: Default::default() }
    }
    /// The lot's rows written (its own row numbers `0..n`).
    pub fn len(&self) -> u32 {
        self.n.get()
    }
    pub fn is_empty(&self) -> bool {
        self.n.get() == 0
    }
    /// The rows offered, kept or not (the walk's rows made).
    pub fn made(&self) -> u64 {
        self.made.get()
    }
    /// Whether a row was past the width cap: none kept from it on.
    pub fn full(&self) -> bool {
        self.full.get()
    }
    /// Whether a `One` head took its row.
    pub fn one_taken(&self) -> bool {
        self.one_taken.get()
    }
}

impl Sealed for HeadOut<'_> {}

impl Sink for HeadOut<'_> {
    fn take<const S: usize>(&self, _slots: &[usize], c: &Chunk<S>) {
        let mut live = [0u16; CHUNK];
        let n = c.live_rows(&mut live);
        if n == 0 {
            return;
        }
        self.made.set(self.made.get() + n as u64);
        if self.full.get() {
            return;
        }
        let mut s = self.scratch.borrow_mut();
        let HeadScratch { at, hashes, kept, row } = &mut *s;
        at.clear();
        at.extend(live[..n].iter().map(|&r| r & (CHUNK as u16 - 1)));
        // The dedup's form once a chunk: its first row alone (`One`), or each row.
        let rows: &[u16] = match self.dedup {
            HeadDedup::One if self.one_taken.get() => return,
            HeadDedup::One => {
                self.one_taken.set(true);
                &at[..1]
            }
            _ => &at[..],
        };
        let m = rows.len();
        hashes.clear();
        hashes.resize(m, rerail_blocks::SEED);
        for t in &self.terms {
            match *t {
                HeadTerm::Slot(k) => crate::mix_lanes_at(&mut hashes[..m], &c.cols[k], rows),
                HeadTerm::Const(v) => crate::mix_lanes_const(&mut hashes[..m], v),
            }
        }
        debug_assert_eq!(hashes[0], Seen::hash(self.terms.iter().map(|t| match *t { HeadTerm::Slot(k) => c.cols[k][rows[0] as usize], HeadTerm::Const(v) => v })), "a chunk's hash the row's");
        let value = |t: HeadTerm, r: u16| match t {
            HeadTerm::Slot(k) => c.cols[k][r as usize],
            HeadTerm::Const(v) => v,
        };
        let tabled = self.dedup == HeadDedup::Tabled;
        let mut seen = self.seen.borrow_mut();
        if tabled {
            seen.reserve(m);
        }
        kept.clear();
        let n0 = self.n.get();
        for (i, &r) in rows.iter().enumerate() {
            if n0 as usize + kept.len() >= self.room {
                self.full.set(true);
                break;
            }
            let h = hashes[i];
            row.clear();
            row.extend(self.terms.iter().map(|&t| value(t, r)));
            if tabled {
                let q = n0 + kept.len() as u32;
                let (kept_now, terms, lot) = (&*kept, &self.terms, self.rows);
                let row = &*row;
                let same = |p: u32| {
                    if p >= n0 {
                        // A row of this chunk kept before this one: compared where both lie.
                        let j = kept_now[(p - n0) as usize];
                        return terms.iter().all(|&t| value(t, j) == value(t, r));
                    }
                    (0..row.len()).all(|col| lot.get(p, col) == row[col])
                };
                if seen.find_or_add(h, q, same).is_some() {
                    continue;
                }
            }
            if let Some(held) = &self.held
                && held.members.holds(&held.segs, &held.dead, row, h)
            {
                if tabled {
                    seen.forget_last();
                }
                continue;
            }
            kept.push(r);
        }
        if kept.is_empty() {
            return;
        }
        // The kept rows written past the lot's, a column at a time, into room reserved in its block.
        let end = n0 as u64 + kept.len() as u64;
        if !self.rows.try_reserve(self.block, end) {
            self.full.set(true);
            return;
        }
        for (col, &t) in self.terms.iter().enumerate() {
            for (o, &r) in kept.iter().enumerate() {
                // SAFETY: rows `n0..end` are reserved just above, past every row written, and only this writer
                // writes the lot while it runs.
                unsafe { self.rows.put(n0 + o as u32, col, value(t, r)) };
            }
        }
        self.n.set(end as u32);
    }
}
