//! The head's write as a class writes it (the design "Join Class Crates" §3.3, `Emit`): plain data its maker owns and
//! a class's emit reads and writes in place. `Seen`: the wave's rows a writer wrote, by their hashes.

use rerail_blocks::vector::Vector;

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
    /// Room for `rows` rows without growing (an empty table's: a wave's first offer sizes it by the last wave's).
    pub fn presize(&mut self, rows: usize) {
        if self.table.is_empty() && rows > 512 {
            self.table = rerail_blocks::vector![0u64; (rows * 2).next_power_of_two()];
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
        self.table = rerail_blocks::vector![0u64; cap];
        let mask = cap - 1;
        for e in old.into_iter().filter(|&e| e != 0) {
            let mut i = Self::place(e >> 32) & mask;
            while self.table[i] != 0 {
                i = (i + 1) & mask;
            }
            self.table[i] = e;
        }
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
