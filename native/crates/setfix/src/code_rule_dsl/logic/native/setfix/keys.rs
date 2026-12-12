//! A lattice relation's key map (decision 0384 step 5): an index of its relation, in its relation's block, from a key
//! to the key's one live row.
//!
//! A lattice relation (decision 0124) holds one live row a key: its last column is the value, the columns before it
//! the key. The map is an open-addressed table of slots, a power of two of them, each `SLOT` words:
//!
//! ```text
//! slot: [row, changes, round]   // row: the key's live row (EMPTY: no key); changes: its value's changes so far
//!                               // (its first value counts one, `widen`'s count); round: the round its row was
//!                               // written in (where the relation keeps levels)
//! ```
//!
//! A key's slot is found from the hash of its columns (`rerail_blocks::key_hash`, the device's `key_hash` too), then
//! the next slots in turn until the key's row (its key columns read in the relation's rows where they lie) or an
//! empty slot. The host's fold (`Rel::fold`) and the device's (`Batch::lattice_fold`) probe the same slots: the map the
//! device grows is the one the host's next fold probes. It grows (every key placed again) past half full.

use rerail_blocks::vector::Vector;
use super::rows::{Facts, Home, InRelations};
use super::runs::RowData;
use std::sync::Arc;

/// A slot no key holds.
pub const EMPTY: u32 = rerail_join_classes::parts::ROW_EMPTY;
/// Words a slot: the key's live row, its changes, its round.
pub const SLOT: usize = 3;
/// The fewest slots a map holds.
const LEAST: usize = 16;
/// Column places 0, 1, 2, …: a key of a relation's first columns (`find`), as one of any columns (`find_at`).
const LEADING: [usize; 64] = {
    let mut out = [0; 64];
    let mut c = 0;
    while c < 64 {
        out[c] = c;
        c += 1;
    }
    out
};

/// A lattice relation's key map: see the module's doc.
#[derive(Clone)]
pub struct KeyMap {
    slots: rerail_blocks::vector::Vector<u32>,
    /// Keys held.
    keys: usize,
    /// Words a slot: a lattice's `SLOT`; a set head's map's, its codec's (the device's `set_slot`, decision 0747), whose
    /// slots only the device reads and writes.
    slot: usize,
}

impl KeyMap {
    /// An empty map of room for `keys` keys (twice as many slots, a power of two), near `home`.
    pub fn new(home: Option<&Home>, keys: usize) -> KeyMap {
        let places = (2 * keys).next_power_of_two().max(LEAST);
        KeyMap { slots: crate::code_rule_dsl::facts::rows::collect_in(home, std::iter::repeat_n(EMPTY, places * SLOT)), keys: 0, slot: SLOT }
    }

    /// A map of the slots `slots` (another writer's to fill, `held`), holding `keys` keys.
    pub fn of(slots: rerail_blocks::vector::Vector<u32>, keys: usize) -> KeyMap {
        KeyMap::of_slots(slots, keys, SLOT)
    }

    /// A map of the slots `slots` of `slot` words each (a set head's, the device's to fill), holding `keys` keys.
    pub fn of_slots(slots: rerail_blocks::vector::Vector<u32>, keys: usize, slot: usize) -> KeyMap {
        debug_assert!((slots.len() / slot).is_power_of_two() && slots.len().is_multiple_of(slot), "a map of {} words", slots.len());
        KeyMap { slots, keys, slot }
    }

    /// Words a slot.
    pub fn slot(&self) -> usize {
        self.slot
    }

    /// Its slots.
    pub fn places(&self) -> usize {
        self.slots.len() / self.slot
    }

    /// Keys held.
    pub fn keys(&self) -> usize {
        self.keys
    }

    /// Its slots' words: where they lie, for a reader that binds the block (the device).
    pub fn words(&self) -> &rerail_blocks::vector::Vector<u32> {
        &self.slots
    }

    /// `keys` keys held: what another writer (the device) filled it with.
    pub fn held(&mut self, keys: usize) {
        debug_assert!(2 * keys <= self.places(), "{keys} keys in {} slots", self.places());
        self.keys = keys;
    }

    /// The block it lies in.
    pub fn facts(&self) -> Option<&Arc<Facts>> {
        self.slots.facts()
    }

    /// The first slot a key of hash `h` is looked for at.
    #[inline]
    fn start(&self, h: u64) -> usize {
        (h as usize) & (self.places() - 1)
    }

    /// The slot of `key` (the first `key.len()` columns of the relation `data`, `k` columns a row): `Ok`, the slot
    /// holding it; `Err`, the empty slot it would go in.
    pub(super) fn find<D: RowData + ?Sized>(&self, data: &D, k: usize, key: &[i64]) -> Result<usize, usize> {
        self.find_at(data, k, &LEADING[..key.len()], key)
    }

    /// The slot of `key`, the values of columns `cols` (in order) of the relation `data`: `find` of any columns, as a
    /// declared key's map probes them (decision 0361 step 6).
    pub(super) fn find_at<D: RowData + ?Sized>(&self, data: &D, k: usize, cols: &[usize], key: &[i64]) -> Result<usize, usize> {
        let mask = self.places() - 1;
        let mut s = self.start(rerail_blocks::key_hash(key));
        // Bounded: a map past half full grows before a key goes in, so an empty slot is always found.
        for _ in 0..self.places() {
            let row = self.slots[s * SLOT];
            if row == EMPTY {
                return Err(s);
            }
            if key.iter().zip(cols).all(|(&v, &c)| data.value(row, k, c) == v) {
                return Ok(s);
            }
            s = (s + 1) & mask;
        }
        unreachable!("a key map with no empty slot")
    }

    /// Slot `s`'s live row.
    #[inline]
    pub fn row(&self, s: usize) -> u32 {
        self.slots[s * SLOT]
    }

    /// Slot `s`'s changes.
    #[inline]
    pub fn changes(&self, s: usize) -> u32 {
        self.slots[s * SLOT + 1]
    }

    /// Slot `s`'s round.
    #[inline]
    pub fn round(&self, s: usize) -> u32 {
        self.slots[s * SLOT + 2]
    }

    /// Slot `s` (`find`'s, held or empty) holding `row`, with `changes` and its `round`; a key new to the map counted.
    pub fn set(&mut self, s: usize, row: u32, changes: u32, round: u32) {
        if self.slots[s * SLOT] == EMPTY {
            self.keys += 1;
        }
        // A key's slot written where it lies.
        self.slots[s * SLOT..s * SLOT + SLOT].copy_from_slice(&[row, changes, round]);
    }

    /// Room for one more key: past half full, every key placed again in twice the slots (its rows' keys read where
    /// they lie, `nkeys` columns of `k`), near `home`.
    pub(super) fn reserve<D: RowData + ?Sized>(&mut self, data: &D, k: usize, nkeys: usize, home: Option<&Home>) {
        self.reserve_at(data, k, &LEADING[..nkeys], home)
    }

    /// `reserve` of a map keyed by columns `cols` (`find_at`).
    pub(super) fn reserve_at<D: RowData + ?Sized>(&mut self, data: &D, k: usize, cols: &[usize], home: Option<&Home>) {
        // Its relation's rows moved to another block (their tail past its room): placed again there, at its size.
        let moved = matches!((self.slots.facts(), home), (Some(f), Some(h)) if !Arc::ptr_eq(f, h.facts()));
        let grows = 2 * (self.keys + 1) > self.places();
        if !grows && !moved {
            return;
        }
        let mut grown = KeyMap::new(home, if grows { 2 * self.places() } else { self.places() / 2 });
        // One key's values at a time, what the hash reads.
        let mut key = vec![0i64; cols.len()];
        for s in 0..self.places() {
            let row = self.row(s);
            if row == EMPTY {
                continue;
            }
            for (v, &c) in key.iter_mut().zip(cols) {
                *v = data.value(row, k, c);
            }
            let Err(at) = grown.find_at(data, k, cols, &key) else { unreachable!("a key held twice") };
            grown.set(at, row, self.changes(s), self.round(s));
        }
        *self = grown;
    }

    /// Each key's slot: (its live row, its changes, its round).
    pub fn each(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.slots.as_chunks::<SLOT>().0.iter().filter(|w| w[0] != EMPTY).map(|w| (w[0], w[1], w[2]))
    }
}

/// A relation's rows pushed since its orders last took them (`Rel::pending`, the dedup test's table until the next
/// wave sorts them in): an open-addressed table of their ids in the relation's block (decision 0384), not on the heap.
/// A slot is two words: the row's id (`EMPTY`: none) and a tag of its hash, so a probe reads a row only on a tag's
/// match. A row is hashed as a key map hashes its keys (`key_hash`), its values read where they lie. It grows (every
/// row placed again) past half full.
#[derive(Default)]
pub struct RowSet {
    slots: rerail_blocks::vector::Vector<u32>,
    rows: usize,
}

/// Words a row set's slot: the row's id, its hash's tag.
const ROW_SLOT: usize = rerail_join_classes::parts::ROW_SLOT;

/// A hint that the cache line at `p` is read soon (`join_site`'s).
pub(super) use rerail_join_classes::parts::prefetch;

impl RowSet {
    /// Its slots.
    fn places(&self) -> usize {
        self.slots.len() / ROW_SLOT
    }

    /// Rows held.
    pub fn len(&self) -> usize {
        self.rows
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// The block it lies in.
    pub fn facts(&self) -> Option<&Arc<Facts>> {
        self.slots.facts()
    }

    #[inline]
    pub(super) fn tag(h: u64) -> u32 {
        rerail_join_classes::parts::row_tag(h)
    }

    /// It read in place, as a class's emit reads it (`join_site::Members`).
    pub(super) fn members(&self) -> rerail_join_classes::parts::Members<'_> {
        rerail_join_classes::parts::Members::new(&self.slots[..], self.rows)
    }

    /// A held row equal to `row` and not `skip`'s (rows of `data`, `k` columns a row).
    pub(super) fn find<D: RowData + ?Sized>(&self, data: &D, k: usize, row: &[i64], skip: impl Fn(u32) -> bool) -> Option<u32> {
        self.find_hashed(data, k, row, rerail_blocks::key_hash(row), skip)
    }

    /// The slot `find_hashed` reads first for a row of hash `h`, asked of memory (`prefetch`).
    #[inline(always)]
    pub(super) fn prefetch(&self, h: u64) {
        if self.rows != 0 {
            prefetch(self.slots.as_ptr().wrapping_add((RowSet::home(RowSet::tag(h)) & (self.places() - 1)) * ROW_SLOT));
        }
    }

    /// `find`, of `row`'s hash `h` (`rerail_blocks::key_hash`'s) already made.
    #[inline]
    pub(super) fn find_hashed<D: RowData + ?Sized>(&self, data: &D, k: usize, row: &[i64], h: u64, skip: impl Fn(u32) -> bool) -> Option<u32> {
        if self.rows == 0 {
            return None;
        }
        debug_assert_eq!(h, rerail_blocks::key_hash(row), "a row's hash");
        let slots: &[u32] = &self.slots;
        let places = slots.len() / ROW_SLOT;
        debug_assert!(places.is_power_of_two() && slots.len() == places * ROW_SLOT);
        let (mask, tag) = (places - 1, RowSet::tag(h));
        let mut s = RowSet::home(tag) & mask;
        let ptr = slots.as_ptr();
        loop {
            // SAFETY: `s <= mask < places` and `slots.len() == places * ROW_SLOT` (ROW_SLOT == 2).
            let (id, slot_tag) = unsafe { (*ptr.add(s * ROW_SLOT), *ptr.add(s * ROW_SLOT + 1)) };
            if id == EMPTY {
                return None;
            }
            if slot_tag == tag && !skip(id) && rerail_blocks::col::reads::within(1, || *data.row(id, k) == *row) {
                return Some(id);
            }
            s = (s + 1) & mask;
        }
    }

    /// Row `id` of `data` put in: a row it does not hold.
    pub(super) fn insert<D: RowData + ?Sized>(&mut self, data: &D, k: usize, id: u32) {
        self.reserve(data, k, 1);
        self.place(RowSet::tag(rerail_blocks::key_hash(&data.row(id, k))), id);
        self.rows += 1;
    }

    /// Rows `from..from + tags.len()` put in, each by its hash's tag (`tag`), made as it was derived: none read.
    /// Uses an 8-ahead software prefetch pipeline to hide L2/L3 cache misses across large open-addressed tables.
    pub(super) fn insert_tagged<D: RowData + ?Sized>(&mut self, data: &D, k: usize, from: u32, tags: &[u32]) {
        self.reserve(data, k, tags.len());
        const PF: usize = 8;
        let slots: &mut [u32] = &mut self.slots;
        let places = slots.len() / ROW_SLOT;
        debug_assert!(places.is_power_of_two() && slots.len() == places * ROW_SLOT);
        let mask = places - 1;
        let ptr = slots.as_mut_ptr();
        let n = tags.len();
        for &tag in tags.iter().take(n.min(PF)) {
            let s = RowSet::home(tag) & mask;
            prefetch(ptr.wrapping_add(s * ROW_SLOT));
        }
        for i in 0..n {
            if i + PF < n {
                let ps = RowSet::home(tags[i + PF]) & mask;
                prefetch(ptr.wrapping_add(ps * ROW_SLOT));
            }
            // SAFETY: `mask + 1 == places` and `slots.len() == places * ROW_SLOT`.
            unsafe { Self::place_raw(ptr, mask, tags[i], from + i as u32) };
        }
        self.rows += n;
    }

    /// A tag's first slot (of every slot, before the mask): from the tag alone, so a table grows with no row read.
    #[inline]
    fn home(tag: u32) -> usize {
        rerail_join_classes::parts::row_home(tag)
    }

    #[inline(always)]
    unsafe fn place_raw(ptr: *mut u32, mask: usize, tag: u32, id: u32) {
        let mut s = RowSet::home(tag) & mask;
        unsafe {
            while *ptr.add(s * ROW_SLOT) != EMPTY {
                s = (s + 1) & mask;
            }
            *ptr.add(s * ROW_SLOT) = id;
            *ptr.add(s * ROW_SLOT + 1) = tag;
        }
    }

    #[inline]
    fn place(&mut self, tag: u32, id: u32) {
        let slots: &mut [u32] = &mut self.slots;
        let places = slots.len() / ROW_SLOT;
        debug_assert!(places.is_power_of_two() && slots.len() == places * ROW_SLOT);
        // SAFETY: `places - 1` bounds every probe index inside `slots`.
        unsafe { Self::place_raw(slots.as_mut_ptr(), places - 1, tag, id) };
    }

    /// Room for `extra` more rows of `data`: past half full, every row placed again in a table of room for them, in
    /// their relation's block (`RowData::home`). Uses an 8-slot prefetch ring during rehash.
    pub(super) fn reserve<D: RowData + ?Sized>(&mut self, data: &D, k: usize, extra: usize) {
        let need = self.rows + extra;
        // Its relation's rows moved to another block (their tail past its room): placed again there.
        let moved = self.slots.facts().is_some_and(|f| !data.lies_in(f));
        if 2 * need <= self.places() && !moved {
            return;
        }
        let places = (2 * need).next_power_of_two().max(LEAST);
        let mut slots = crate::code_rule_dsl::facts::rows::vector_in(data.home().as_ref(), places * ROW_SLOT);
        slots.resize(places * ROW_SLOT, EMPTY);
        let old = std::mem::replace(&mut self.slots, slots);
        // Each placed again by its tag: no row read.
        let _ = k;
        let dst: &mut [u32] = &mut self.slots;
        let mask = places - 1;
        let ptr = dst.as_mut_ptr();
        const RING: usize = 8;
        let mut ring = [(0u32, 0u32); RING];
        let mut rlen = 0usize;
        let mut rpos = 0usize;
        for w in old.as_chunks::<ROW_SLOT>().0 {
            let id = w[0];
            if id == EMPTY {
                continue;
            }
            let tag = w[1];
            prefetch(ptr.wrapping_add((RowSet::home(tag) & mask) * ROW_SLOT));
            if rlen == RING {
                let (pid, ptag) = ring[rpos];
                // SAFETY: `mask + 1 == places` and `dst.len() == places * ROW_SLOT`.
                unsafe { Self::place_raw(ptr, mask, ptag, pid) };
                ring[rpos] = (id, tag);
                rpos = (rpos + 1) & (RING - 1);
            } else {
                ring[rlen] = (id, tag);
                rlen += 1;
            }
        }
        for i in 0..rlen {
            let (pid, ptag) = ring[(rpos + i) & (RING - 1)];
            // SAFETY: `mask + 1 == places` and `dst.len() == places * ROW_SLOT`.
            unsafe { Self::place_raw(ptr, mask, ptag, pid) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{is_dead, Rel};
    use super::*;

    /// Decision 0384 step 5 (R2): a lattice relation's key map lies in its relation's block, grows there past half
    /// full, and holds each key's live row, its changes and its round: the fold's answers, no `HashMap` beside it.
    #[test]
    fn a_lattices_key_map_lies_in_its_relations_block() {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        rel.set_lattice("min", 1, Arc::new(crate::code_rule_dsl::logic::native::Min), None).unwrap();
        // 3,000 keys a wave, each key's value lower in the next wave for every third key.
        let mut want: std::collections::HashMap<i64, (i64, u32)> = std::collections::HashMap::new();
        for wave in 0..3i64 {
            let rows: Vector<i64> = (0..3000i64).flat_map(|key| [key, if key % 3 == 0 { 100 - wave } else { 100 }]).collect();
            rel.fold(&rows);
            for key in 0..3000i64 {
                let v = if key % 3 == 0 { 100 - wave } else { 100 };
                let e = want.entry(key).or_insert((v, 1));
                if v < e.0 {
                    *e = (v, e.1 + 1);
                }
            }
        }
        let lat = rel.lat.as_ref().expect("a lattice");
        let map = &lat.map;
        assert_eq!(map.keys(), 3000);
        assert!(map.places() >= 6000, "grown past half full: {} slots", map.places());
        let home = rel.data.home().expect("a home");
        assert!(map.facts().is_some_and(|f| Arc::ptr_eq(f, home.facts())), "the map lies in its relation's block");
        for key in 0..3000i64 {
            let s = map.find(&rel.data, rel.k, &[key]).expect("each key held");
            let row = map.row(s);
            assert!(!is_dead(&rel.dead, row), "the key's live row");
            assert_eq!((rel.data.value(row, 2, 1), map.changes(s)), want[&key], "key {key}");
        }
        assert_eq!(rel.n - rel.ndead, 3000, "one live row a key");
    }

    /// A relation's tables follow its rows (decisions 0384, 0491): rows moved to another block (a tail past its
    /// block's room, `Part::grow`; here a run's rows the next run copies into its own block) take the table with them
    /// at its next placement, every row found there.
    #[test]
    fn a_moved_tail_takes_its_tables() {
        let rows = |n: i64| -> super::super::rows::Rows {
            let mut r = super::super::rows::Rows::new(2);
            // A test's rows
            r.extend_from_slice(&(0..n).flat_map(|i| [i, i * 7]).collect::<Vec<i64>>());
            r
        };
        let (mut set, mut map, old) = {
            let _run = crate::code_rule_dsl::logic::profile::test_run();
            let data = rows(3000);
            let (mut set, mut map) = (RowSet::default(), KeyMap::new(data.home().as_ref(), 0));
            for id in 0..3000 {
                set.insert(&data, 2, id);
                map.reserve(&data, 2, 1, data.home().as_ref());
                let Err(at) = map.find(&data, 2, &[i64::from(id)]) else { unreachable!("a key held twice") };
                map.set(at, id, 0, 0);
            }
            (set, map, data)
        };
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let moved = rows(3001);
        let (was, home) = (set.facts().expect("a block").clone(), moved.home().expect("a home"));
        assert!(Arc::ptr_eq(&was, old.home().expect("a home").facts()) && !Arc::ptr_eq(&was, home.facts()), "the rows moved");
        set.insert(&moved, 2, 3000);
        assert!(set.facts().is_some_and(|f| Arc::ptr_eq(f, home.facts())), "the table moved after them");
        map.reserve(&moved, 2, 1, Some(&home));
        assert!(map.facts().is_some_and(|f| Arc::ptr_eq(f, home.facts())), "the key map moved after them");
        for i in 0..3001i64 {
            assert_eq!(set.find(&moved, 2, &[i, i * 7], |_| false), Some(i as u32), "row {i}");
        }
        for i in 0..3000i64 {
            assert_eq!(map.find(&moved, 2, &[i]).map(|s| map.row(s)), Ok(i as u32), "key {i}");
        }
    }

    /// Decision 0384: the rows a relation holds past its orders (`pending`, the dedup test's until the next wave) are
    /// a table in its block, grown there: each found, a row not pushed not found, a dead one skipped.
    #[test]
    fn a_relations_pending_rows_lie_in_its_block() {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        for i in 0..5000i64 {
            assert!(rel.push(&[i, i * 7]));
        }
        assert!(!rel.push(&[42, 294]), "held: not pushed again");
        assert_eq!(rel.pending.len(), 5000);
        let home = rel.data.home().expect("a home");
        assert!(rel.pending.facts().is_some_and(|f| Arc::ptr_eq(f, home.facts())), "in the relation's block");
        for i in (0..5000i64).step_by(97) {
            assert_eq!(rel.pending.find(&rel.data, 2, &[i, i * 7], |_| false), Some(i as u32));
        }
        assert_eq!(rel.pending.find(&rel.data, 2, &[3, 22], |_| false), None);
        assert_eq!(rel.pending.find(&rel.data, 2, &[3, 21], |id| id == 3), None, "skipped");
    }
}
