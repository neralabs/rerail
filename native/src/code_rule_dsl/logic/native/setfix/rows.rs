//! A relation's rows as segments (smoking gun 8, t34), each a `rerail_blocks` relation in a block the CPU and the
//! GPU read in place (decision 0325).
//!
//! A maintained stratum's relation starts as its kept one less the rows gone. The kept relation's segments are
//! shared (`Arc`), its dead rows marked beside them, and the rows a run pushes go in a tail of its own (ids from the
//! kept relation's count on). When the run's relation is closed (`InRel`), its tail is frozen into one more segment,
//! not copied, so the next run shares it in turn.
//!
//! ```text
//! kept run's rows:   [ segment 0: ids 0..9,000 ]
//! this run's start:  [ segment 0 (shared) ] + tail (ids 9,000..)        // nothing copied
//! closed:            [ segment 0 ] [ segment 1: the tail, moved ]
//! ```
//!
//! A segment and the tail are relations of `rerail_blocks` (columns in doubling chunks), read through the reads
//! written once (`rerail_clif::relation`: the host's are `rerail_blocks::generated_reads`, the kernels' the same
//! reads in MSL). They live in shared FACTS blocks (`Facts`): a block holds many relations, leased from the GPU pool
//! (pinned, a no-copy buffer of the device's), or reserved anonymously where there is none. A block never moves;
//! a tail whose block is full moves to another, one copy of its rows (as a vector's growth copies them). Every row
//! lies whole in one segment. Segments past `MAX_SEGMENTS` are merged from the newest (the small ones a session's
//! edits add), so a row's segment is found among a few.

use std::sync::{Arc, Mutex};

use rerail_blocks::block::{Block, kind};
use rerail_blocks::relation::{Relation, Spec};

use super::runs::RowData;

/// The most segments a frozen relation holds; past them its newest are merged.
const MAX_SEGMENTS: usize = 8;

/// A FACTS block's size: what relations fill before the next is leased (a relation larger takes one its size).
const FACTS_BYTES: usize = 64 << 20;

/// Room a block keeps past a new relation's: what its other relations' tails may take meanwhile.
const MARGIN: usize = 1 << 20;

/// A block of relations: shared by every segment and tail in it, given back (to the pool) with the last.
pub struct Facts {
    pub block: Block,
    /// Whether it holds one relation alone (`Part::apart`), given back when that one goes.
    apart: bool,
}

/// The block new relations go in, while it has room.
static OPEN: Mutex<Option<Arc<Facts>>> = Mutex::new(None);

/// A block of at least `bytes`: the pool's when it has room to spare (nothing evicted for it), else anonymous.
fn lease(bytes: usize) -> Block {
    let bytes = bytes.max(FACTS_BYTES);
    #[cfg(target_os = "macos")]
    if let Ok(b) = rerail_accel::gpu::shared::lease_block_spare(kind::FACTS, bytes) {
        return b;
    }
    Block::anon(kind::FACTS, bytes)
}

/// One relation of a block: a segment or a tail.
#[derive(Clone)]
pub struct Part {
    facts: Arc<Facts>,
    rel: *const Relation,
}

// SAFETY: the relation lies in `facts`' block, which the part keeps; its writer is the one `Rows` holding it.
unsafe impl Send for Part {}
unsafe impl Sync for Part {}

impl Part {
    /// An empty relation of `k` columns with room for `rows` rows, in the open block or a new one.
    fn new(k: usize, rows: usize) -> Part {
        let spec = Spec { widths: vec![8; k], order: Vec::new(), indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
        let need = rows * k * 8 + k * size_of::<rerail_blocks::rows::ColDir>() + 4096;
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        for fresh in [false, true] {
            let facts = match &*open {
                Some(f) if !fresh && f.block.reserved().saturating_sub(f.block.used()) >= need + MARGIN => f.clone(),
                _ => {
                    let f = Arc::new(Facts { block: lease(2 * need + MARGIN), apart: false });
                    *open = Some(f.clone());
                    f
                }
            };
            if let Some(rel) = Relation::try_create(&facts.block, &spec, None)
                && rel.rows.try_reserve(&facts.block, rows as u64)
            {
                let rel = std::ptr::from_ref(rel);
                return Part { facts, rel };
            }
        }
        unreachable!("a new block of {} bytes holds a relation of {need}", 2 * need + MARGIN)
    }

    /// A copy of `from`'s rows in a block of its own, reserved anonymously: given back as soon as the copy goes,
    /// whatever else the run put in `from`'s block (decision 0786). The block is reserved twice the rows' bytes and
    /// more as their chunks' alignment needs; pages never written are never resident.
    fn apart(from: &Part) -> Part {
        let (k, rows) = (from.rel().rows.ncols as usize, from.len());
        let spec = Spec { widths: vec![8; k], order: Vec::new(), indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
        let mut bytes = 2 * (rows as usize * k * 8) + (k + 1) * (size_of::<rerail_blocks::rows::ColDir>() + (64 << 10));
        loop {
            let facts = Arc::new(Facts { block: Block::anon(kind::FACTS, bytes), apart: true });
            let made = Relation::try_create(&facts.block, &spec, None).filter(|rel| rel.rows.try_reserve(&facts.block, u64::from(rows))).map(std::ptr::from_ref);
            if let Some(rel) = made {
                let mut part = Part { facts, rel };
                part.copy_from(from, 0, rows);
                return part;
            }
            bytes *= 2;
        }
    }

    #[inline]
    pub fn rel(&self) -> &Relation {
        // SAFETY: the part keeps its block.
        unsafe { &*self.rel }
    }

    /// The block it lies in.
    pub fn facts(&self) -> &Arc<Facts> {
        &self.facts
    }

    #[inline]
    fn len(&self) -> u32 {
        self.rel().rows.len()
    }

    /// Appends a row of `k` values, room made first: a full block moves the relation to another.
    #[inline]
    fn push(&mut self, row: &[i64]) {
        let i = self.len();
        if self.rel().rows.reserved() <= i {
            self.grow(u64::from(i) + 1);
        }
        let rows = &self.rel().rows;
        // SAFETY: row `i` is reserved, and this part is the relation's one writer.
        unsafe {
            rows.claim_reserved(1);
            for (c, &v) in row.iter().enumerate() {
                rows.put(i, c, v);
            }
        }
    }

    /// Room for `n` rows: chunks in its block, or the relation moved to a block with room for twice as many.
    fn grow(&mut self, n: u64) {
        if self.rel().rows.try_reserve(&self.facts.block, n) {
            return;
        }
        let k = self.rel().rows.ncols as usize;
        let mut moved = Part::new(k, 2 * n as usize);
        moved.copy_from(self, 0, self.len());
        *self = moved;
    }

    /// Appends rows `lo..hi` of `from` (as many columns).
    fn copy_from(&mut self, from: &Part, lo: u32, hi: u32) {
        let n = hi - lo;
        let at = self.len();
        self.grow(u64::from(at + n));
        let (src, dst) = (&from.rel().rows, &self.rel().rows);
        // SAFETY: rows `at..at + n` are reserved, and this part is the relation's one writer.
        unsafe {
            dst.claim_reserved(n);
            for c in 0..dst.ncols as usize {
                let read = src.reader(c);
                for i in 0..n {
                    dst.put(at + i, c, read.get(lo + i));
                }
            }
        }
    }

    /// The bytes its chunks hold.
    fn capacity_bytes(&self) -> usize {
        self.rel().rows.reserved() as usize * self.rel().rows.ncols as usize * 8
    }
}

#[derive(Default)]
pub struct Rows {
    /// Frozen segments, oldest first: each its first row's id and its relation.
    segs: Vec<(u32, Part)>,
    /// The first id the tail holds: every frozen segment's rows come before it.
    from: u32,
    /// The rows pushed since the last freeze (made at the first).
    tail: Option<Part>,
    /// Values a row (known once a row is pushed or a segment held).
    k: usize,
    /// Rows to make room for when the tail is made (`reserve` before the first push).
    hint: usize,
    /// Every part merged into one, made once for a reader that binds one relation (`in_block`).
    merged: std::sync::OnceLock<Part>,
}

/// Where a relation's rows lie for a reader that binds its block (the device, decision 0325): the block, kept while
/// this lives, and the relation's descriptor's offset in it.
pub struct InBlock {
    pub facts: Arc<Facts>,
    pub at: usize,
    pub rows: u32,
}

impl Clone for Rows {
    /// The segments shared; the tail copied (it is written by one `Rows`).
    fn clone(&self) -> Rows {
        let tail = self.tail.as_ref().map(|t| {
            let mut c = Part::new(self.k, t.len() as usize);
            c.copy_from(t, 0, t.len());
            c
        });
        Rows { segs: self.segs.clone(), from: self.from, tail, k: self.k, hint: self.hint, merged: Default::default() }
    }
}

impl Rows {
    /// No rows, of `k` values each.
    pub(super) fn new(k: usize) -> Rows {
        Rows { k, ..Rows::default() }
    }

    /// `n` rows of `k` values of a relation that does not grow (an `InRel` made of them): one frozen segment,
    /// shared by a relation started from it without a copy. `k` is the relation's even with no rows: a relation
    /// started from them pushes rows of `k` values.
    pub(super) fn frozen(rows: Vec<i64>, k: usize, n: usize) -> Rows {
        let mut r = Rows::new(k);
        if n > 0 && !rows.is_empty() {
            r.hint = n;
            r.extend_from_slice(&rows);
        }
        r.freeze(n)
    }

    /// The rows held.
    fn rows(&self) -> usize {
        self.segs.iter().map(|(_, p)| p.len() as usize).sum::<usize>() + self.tail.as_ref().map_or(0, |t| t.len() as usize)
    }

    /// The values held, every segment's and the tail's.
    pub(super) fn len(&self) -> usize {
        self.rows() * self.k
    }

    /// The bytes of the values held (the frozen segments counted whole, shared or not).
    pub(super) fn bytes(&self) -> usize {
        self.len() * 8
    }

    /// The bytes the chunks hold: the frozen segments' and the tail's.
    pub(super) fn capacity_bytes(&self) -> usize {
        self.segs.iter().map(|(_, p)| p.capacity_bytes()).sum::<usize>() + self.tail.as_ref().map_or(0, Part::capacity_bytes)
    }

    /// Room for `values` more values in the tail.
    pub(super) fn reserve(&mut self, values: usize) {
        if self.k == 0 {
            return;
        }
        match &mut self.tail {
            Some(t) => t.grow(u64::from(t.len()) + (values / self.k) as u64),
            None => self.tail = Some(Part::new(self.k, values / self.k)),
        }
    }

    /// Appends rows' values (`k` a row) to the tail.
    #[inline]
    pub(super) fn extend_from_slice(&mut self, rows: &[i64]) {
        if self.k == 0 {
            return;
        }
        debug_assert_eq!(rows.len() % self.k, 0, "rows of {} values", self.k);
        let n = rows.len() / self.k;
        let tail = self.tail.get_or_insert_with(|| Part::new(self.k, self.hint.max(n).max(16)));
        if n > 1 {
            tail.grow(u64::from(tail.len()) + n as u64);
        }
        for row in rows.chunks_exact(self.k) {
            tail.push(row);
        }
    }

    /// The values of rows `lo..hi`, copied into one vector.
    pub(super) fn to_vec(&self, lo: usize, hi: usize, k: usize) -> Vec<i64> {
        let mut out = Vec::with_capacity((hi - lo) * k);
        for id in lo..hi {
            out.extend_from_slice(&self.row(id as u32, k));
        }
        out
    }

    /// These `n` rows with the tail frozen into a segment of its own (moved, not copied): as a closed relation holds
    /// them, for a later run to share (`shared`).
    pub(super) fn freeze(mut self, n: usize) -> Rows {
        if let Some(tail) = self.tail.take().filter(|t| t.len() > 0) {
            self.segs.push((self.from, tail));
        }
        self.from = n as u32;
        while self.segs.len() > MAX_SEGMENTS {
            // The newest two, merged: a session's edits add small segments after one large one.
            let (_, b) = self.segs.pop().expect("two segments");
            let (first, a) = self.segs.pop().expect("two segments");
            let mut both = Part::new(self.k, (a.len() + b.len()) as usize);
            both.copy_from(&a, 0, a.len());
            both.copy_from(&b, 0, b.len());
            self.segs.push((first, both));
        }
        self
    }

    /// The `n` rows of a frozen relation, shared: its segments taken (and its tail copied, if it has one), with an
    /// empty tail from `n` on, for a relation that starts as them.
    pub(super) fn shared(&self, n: usize) -> Rows {
        let mut segs = self.segs.clone();
        if let Some(t) = self.tail.as_ref().filter(|t| t.len() > 0) {
            let mut c = Part::new(self.k, t.len() as usize);
            c.copy_from(t, 0, t.len());
            segs.push((self.from, c));
        }
        Rows { segs, from: n as u32, tail: None, k: self.k, hint: 0, merged: Default::default() }
    }

    /// Whether every part lies in a block of its own (`Part::apart`).
    pub(super) fn lies_apart(&self) -> bool {
        self.segs.iter().all(|(_, p)| p.facts.apart) && self.tail.as_ref().is_none_or(|t| t.facts.apart)
    }

    /// These rows with each part that lies in a shared block copied into a block of its own (`Part::apart`), ids as
    /// they were (an empty tail dropped): a relation a session keeps past its run holds none of the run's blocks, which
    /// hold every other relation the run made too (decision 0786). `None` when they already lie apart.
    pub(super) fn apart(&self) -> Option<Rows> {
        if self.lies_apart() {
            return None;
        }
        let moved = |p: &Part| if p.facts.apart { p.clone() } else { Part::apart(p) };
        let segs = self.segs.iter().map(|(at, p)| (*at, moved(p))).collect();
        let tail = self.tail.as_ref().filter(|t| t.len() > 0).map(moved);
        Some(Rows { segs, from: self.from, tail, k: self.k, hint: self.hint, merged: Default::default() })
    }

    /// The rows as one relation in one block, ids from 0: the one part, or every part merged into one (made once,
    /// and kept while these rows are). `None` for no rows.
    pub(super) fn in_block(&self) -> Option<InBlock> {
        let one = match (&self.segs[..], &self.tail) {
            ([], None) => return None,
            ([], Some(t)) if self.from == 0 => t,
            ([(0, p)], None) => p,
            (segs, tail) => self.merged.get_or_init(|| {
                let parts: Vec<&Part> = segs.iter().map(|(_, p)| p).chain(tail.iter()).collect();
                let mut one = Part::new(self.k, parts.iter().map(|p| p.len() as usize).sum());
                for p in &parts {
                    one.copy_from(p, 0, p.len());
                }
                // Rows kept apart are merged apart too: kept as long as they are, the merge would hold this run's block.
                if parts.iter().all(|p| p.facts.apart) { Part::apart(&one) } else { one }
            }),
        };
        Some(InBlock { facts: one.facts.clone(), at: one.facts.block.offset_of(one.rel), rows: one.len() })
    }

    /// Whether these rows share a frozen segment with `other` (a relation started from it).
    pub(super) fn shares(&self, other: &Rows) -> bool {
        self.segs.iter().any(|(_, a)| other.segs.iter().any(|(_, b)| std::ptr::eq(a.rel, b.rel)))
    }

    /// The relation holding row `id`, and the row's place in it.
    #[inline]
    fn part_of(&self, id: u32) -> (&Part, u32) {
        if id >= self.from {
            return (self.tail.as_ref().expect("a row of the tail"), id - self.from);
        }
        let (first, p) = match &self.segs[..] {
            [only] => only,
            segs => &segs[segs.partition_point(|(first, _)| *first <= id) - 1],
        };
        (p, id - first)
    }

}

impl RowData for Rows {
    #[inline]
    fn row(&self, id: u32, k: usize) -> Row {
        if k == 0 {
            return Row::of(&[]);
        }
        let (p, i) = self.part_of(id);
        let rows = &p.rel().rows;
        Row::from_fn(k, |c| rows.get(i, c))
    }
    /// Row `id`'s value in column `c`: one read where it lies.
    #[inline]
    fn value(&self, id: u32, _k: usize, c: usize) -> i64 {
        let (p, i) = self.part_of(id);
        p.rel().rows.get(i, c)
    }
}

impl RowData for Vec<i64> {
    #[inline]
    fn row(&self, id: u32, k: usize) -> Row {
        Row::of(&self[id as usize * k..][..k])
    }
    #[inline]
    fn value(&self, id: u32, k: usize, c: usize) -> i64 {
        self[id as usize * k + c]
    }
}

/// The columns a row holds on the stack; a wider row's values are on the heap.
const INLINE: usize = 16;

/// One row's values, read out of the rows that hold it: on the stack (up to `INLINE`, `k` of them written; a read
/// returns it in its caller's slot), a wider one on the heap. It reads as a slice.
#[derive(Clone)]
pub enum Row {
    Inline { k: u8, v: [std::mem::MaybeUninit<i64>; INLINE] },
    Wide(Box<[i64]>),
}

impl Row {
    /// A row of `vals`.
    #[inline]
    pub fn of(vals: &[i64]) -> Row {
        Row::from_fn(vals.len(), |c| vals[c])
    }

    /// A row of `k` values, each `value(c)`.
    #[inline]
    pub fn from_fn(k: usize, mut value: impl FnMut(usize) -> i64) -> Row {
        if k > INLINE {
            return Row::Wide((0..k).map(value).collect());
        }
        let mut v = [std::mem::MaybeUninit::uninit(); INLINE];
        for (c, d) in v.iter_mut().enumerate().take(k) {
            d.write(value(c));
        }
        Row::Inline { k: k as u8, v }
    }
}

impl std::ops::Deref for Row {
    type Target = [i64];
    #[inline]
    fn deref(&self) -> &[i64] {
        match self {
            // SAFETY: the first `k` values were written (`from_fn`).
            Row::Inline { k, v } => unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), *k as usize) },
            Row::Wide(v) => v,
        }
    }
}

impl PartialEq for Row {
    #[inline]
    fn eq(&self, other: &Row) -> bool {
        **self == **other
    }
}

impl PartialEq<[i64]> for Row {
    #[inline]
    fn eq(&self, other: &[i64]) -> bool {
        **self == *other
    }
}

impl PartialEq<&[i64]> for Row {
    #[inline]
    fn eq(&self, other: &&[i64]) -> bool {
        **self == **other
    }
}

impl std::fmt::Debug for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frozen relation of no rows keeps its width: one started from it holds the rows it pushes (it took the width
    /// from its rows, so a kept relation of none started relations of width 0 that dropped every row pushed, and the
    /// first read of one panicked, "a row of the tail").
    #[test]
    fn rows_started_from_a_kept_relation_of_none_hold_their_own() {
        let kept = Rows::frozen(Vec::new(), 2, 0);
        let mut next = kept.shared(0);
        next.extend_from_slice(&[7, 8]);
        assert_eq!(next.len(), 2);
        assert_eq!(*next.row(0, 2), [7, 8]);
        assert_eq!(next.value(0, 2, 1), 8);
    }

    /// A frozen relation's rows are shared by one started from it, which pushes its own after them; freezing that
    /// one moves its tail into a segment, and both read every row by id.
    #[test]
    fn started_rows_share_the_kept_segments_and_freeze_their_own() {
        let k = 2;
        let kept = Rows::frozen((0..20).collect(), 2, 10);
        let mut next = kept.shared(10);
        assert!(next.shares(&kept));
        next.extend_from_slice(&[100, 101]);
        next.extend_from_slice(&[102, 103]);
        assert_eq!(*next.row(3, k), [6, 7]);
        assert_eq!(*next.row(11, k), [102, 103]);
        assert_eq!(next.to_vec(9, 12, k), vec![18, 19, 100, 101, 102, 103]);
        let closed = next.freeze(12);
        assert!(closed.shares(&kept), "the kept segment is not copied at close");
        assert_eq!(*closed.row(10, k), [100, 101]);
        assert_eq!(closed.to_vec(10, 12, k), [100, 101, 102, 103]);
        // Edits add small segments; past the most held, the newest are merged and every row stays where it was.
        let mut rows = closed;
        let mut n = 12;
        for e in 0..20 {
            let mut s = rows.shared(n);
            s.extend_from_slice(&[1000 + e, 2000 + e]);
            n += 1;
            rows = s.freeze(n);
        }
        assert!(rows.segs.len() <= MAX_SEGMENTS);
        assert!(rows.shares(&kept), "the first segment is kept, not merged");
        assert_eq!(*rows.row(5, k), [10, 11]);
        assert_eq!(*rows.row(12, k), [1000, 2000]);
        assert_eq!(*rows.row(31, k), [1019, 2019]);
        assert_eq!(rows.len(), n * k);
    }

    /// Rows a session keeps past its run lie apart (decision 0786): copied by id into blocks of their own, so none of
    /// the run's blocks, which hold every other relation the run made, is kept with them. A relation started from them
    /// shares them; kept in turn, only the rows it added are copied, and a merge of rows apart lies apart.
    #[test]
    fn kept_rows_lie_apart_from_the_run_s_blocks() {
        let k = 2;
        let run = Rows::frozen((0..20).collect(), k, 10).shared(10);
        let mut grown = run;
        grown.extend_from_slice(&[7, 8]);
        let closed = grown.freeze(11);
        let kept = closed.apart().expect("rows in the run's block");
        for ((_, p), (_, was)) in kept.segs.iter().zip(&closed.segs) {
            assert!(p.facts.apart, "a kept segment in a block of its own");
            assert!(!Arc::ptr_eq(p.facts(), was.facts()), "none in the run's block");
        }
        assert_eq!(kept.to_vec(0, 11, k), closed.to_vec(0, 11, k));
        assert!(kept.apart().is_none(), "kept apart once");
        let mut next = kept.shared(11);
        next.extend_from_slice(&[9, 10]);
        let next = next.freeze(12);
        let again = next.apart().expect("the rows it added lie in a run's block");
        assert!(again.shares(&kept), "the kept segments are not copied again");
        assert_eq!(*again.row(11, k), [9, 10]);
        assert_eq!(*again.row(3, k), [6, 7]);
        assert!(again.in_block().expect("rows").facts.apart, "their merge lies apart");
    }
}
