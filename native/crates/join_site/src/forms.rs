//! The forms' data and their reads (Join Class Crates §2 and §4): what a class reads, as plain data its maker fills
//! with views of what it holds (a relation's parts, an order's run, its dead rows), and this crate's reads of it. A
//! part's form is a type (`Search<KeyLed>`, `Merge<KeyLed>`, `Ranged`, `Group`, `OneRun`, `Listed`, `Bindings`), picked once by the plan; a class reads
//! the data in place, as it lies, with this crate's code alone: no maker's code is called, no row is sorted, hashed or
//! copied into another layout.

use crate::{At, CHUNK, Probed, RelRows, Sealed, ViewRead};
use core::cell::Cell;
use core::cmp::Ordering;
use core::marker::PhantomData;
use std::borrow::Cow;
use rerail_blocks::order::{FENCE, find, gallop, split_at_pos, within};
use rerail_blocks::relation::Relation;
use rerail_blocks::rows::ColRead;

/// A probe's form: the data its part reads (`Data`), and its name in a chain line.
pub trait ProbeForm: Sealed + 'static {
    type Data<'a>: Probed;
    const NAME: &'static str;
}

/// A scan's form: the rows its part reads (`Data`), and its name in a chain line.
pub trait ScanForm: Sealed + 'static {
    type Data<'a>: RelRows;
    const NAME: &'static str;
}

/// A view's form (the node forms over `DocRuns`): the reader its part reads (`Data`), and its name in a chain line.
pub trait ViewForm: Sealed + 'static {
    type Data<'a>: crate::ViewRead;
    const NAME: &'static str;
}

/// A search of each key from its order's fences (keys in any order).
pub struct Search<L>(PhantomData<L>);
/// A forward merge of keys that arrive in the order's key order: each key's search starts where the last ended.
pub struct Merge<L>(PhantomData<L>);
/// An order led by its key columns: one run of a relation's ids in that order.
pub struct KeyLed;
/// An order led by a 32-bit hash of its key columns (`WaveHashOrder`, §5.2).
pub struct HashLed;
/// Multiple key-led runs searched in turn (`Runs<KeyLed>`, §5.2).
pub struct Runs<L>(PhantomData<L>);
/// A relation's hashed index in its block (the program's, `Relation::group`): a key's bucket by its hash.
pub struct Group;
/// One run of a relation's rows: a range of them, as they lie.
pub struct OneRun;
/// A key-led order's run whose column after the keys a later comparison ranges: each key's run narrowed to the
/// range's ends, searched, not tested a row at a time.
pub struct Ranged;
/// An input's rows by its one key column's value: its value-keyed index in its block (`NodeIndex`), a key's rows'
/// ids found where they lie.
pub struct ByValue;
/// A relation's rows listed by id: those a screen kept, or a cut left (in the order it recorded).
pub struct Listed;
/// A run's bindings as its rows: each binding a row, its slots its columns (a walk for each value's, a batch's).
pub struct Bindings;

impl<L> Sealed for Search<L> {}
impl<L> Sealed for Merge<L> {}
impl<L> Sealed for Runs<L> {}
impl Sealed for Group {}
impl Sealed for OneRun {}
impl Sealed for Ranged {}
impl Sealed for Listed {}
impl Sealed for ByValue {}
impl Sealed for Bindings {}

impl ProbeForm for Search<KeyLed> {
    type Data<'a> = KeyLedSearch<'a>;
    const NAME: &'static str = "Search<KeyLed>";
}

impl ProbeForm for Merge<KeyLed> {
    type Data<'a> = KeyLedMerge<'a>;
    const NAME: &'static str = "Merge<KeyLed>";
}

impl ProbeForm for Ranged {
    type Data<'a> = KeyLedRanged<'a>;
    const NAME: &'static str = "Ranged";
}

impl ProbeForm for ByValue {
    type Data<'a> = ByValueRead<'a>;
    const NAME: &'static str = "ByValue";
}

impl ProbeForm for Group {
    type Data<'a> = GroupRead<'a>;
    const NAME: &'static str = "Group";
}

impl ProbeForm for Runs<KeyLed> {
    type Data<'a> = KeyLedRuns<'a>;
    const NAME: &'static str = "Runs<KeyLed>";
}

impl ProbeForm for Search<HashLed> {
    type Data<'a> = HashLedSearch<'a>;
    const NAME: &'static str = "Search<HashLed>";
}

impl ScanForm for OneRun {
    type Data<'a> = OneRunRows<'a>;
    const NAME: &'static str = "OneRun";
}

impl ScanForm for Ranged {
    type Data<'a> = RunRows<'a>;
    const NAME: &'static str = "Ranged";
}

impl ScanForm for Listed {
    type Data<'a> = ListedRows<'a>;
    const NAME: &'static str = "Listed";
}

impl ScanForm for Bindings {
    type Data<'a> = BindingRows;
    const NAME: &'static str = "Bindings";
}

/// A relation's rows where its parts lie: each part the first id it holds, the relation row of id 0 offset (`add`: the
/// id's row is `id + add`, wrapping), and its columns' readers, the holder's own where it keeps them. Ids ascend part
/// by part.
pub struct Segs<'a> {
    first: Vec<u32>,
    add: Vec<u32>,
    reads: Vec<Cow<'a, [ColRead]>>,
}

impl<'a> Segs<'a> {
    pub fn new() -> Self {
        Segs { first: Vec::new(), add: Vec::new(), reads: Vec::new() }
    }

    /// `rel`'s rows as ids `first..`, its row `r` the id `base + r` (`r >= first - base`), its `k` columns read.
    pub fn part(self, first: u32, base: u32, rel: &'a Relation, k: usize) -> Self {
        let reads: Vec<ColRead> = (0..k).map(|c| rel.rows.reader(c)).collect();
        self.push(first, base.wrapping_neg(), Cow::Owned(reads))
    }

    /// A part whose holder keeps its columns' readers (`cols`): ids `first..`, the id `first`'s row `row`.
    pub fn part_read(self, first: u32, row: u32, cols: &'a [ColRead]) -> Self {
        self.push(first, row.wrapping_sub(first), Cow::Borrowed(cols))
    }

    fn push(mut self, first: u32, add: u32, reads: Cow<'a, [ColRead]>) -> Self {
        debug_assert!(self.first.last().is_none_or(|&f| f < first), "a relation's parts in id order");
        self.first.push(first);
        self.add.push(add);
        self.reads.push(reads);
        self
    }

    #[inline(always)]
    fn at(&self, id: u32) -> usize {
        if self.first.len() == 1 { 0 } else { self.first.partition_point(|&f| f <= id).saturating_sub(1) }
    }

    /// Row `id`'s value in column `c`.
    #[inline(always)]
    pub fn get(&self, id: u32, c: usize) -> i64 {
        let p = self.at(id);
        self.reads[p][c].get(id.wrapping_add(self.add[p]))
    }

    /// Column `c` of ids `lo..lo + out.len()`, part by part via [`ColRead::read_slice`].
    pub fn read_range(&self, c: usize, lo: u32, out: &mut [i64]) {
        let mut at = 0usize;
        while at < out.len() {
            let id = lo + at as u32;
            let p = self.at(id);
            let end = self.first.get(p + 1).map_or(out.len(), |&f| ((f - lo) as usize).min(out.len()));
            let (r, add) = (&self.reads[p][c], self.add[p]);
            r.read_slice(id.wrapping_add(add), &mut out[at..end]);
            at = end;
        }
    }

    /// Column `c` at arbitrary row ids `ids`, batched through [`ColRead::gather`] so chunk & encoding
    /// lookup is amortized across contiguous runs instead of paid per row.
    #[inline]
    pub fn gather(&self, c: usize, ids: &[u32], out: &mut [i64]) {
        debug_assert_eq!(ids.len(), out.len());
        if ids.is_empty() {
            return;
        }
        if self.first.len() == 1 {
            let add = self.add[0];
            let r = &self.reads[0][c];
            if add == 0 {
                r.gather(ids, out);
            } else {
                let mut shifted = [0u32; 256];
                let mut i = 0usize;
                while i < ids.len() {
                    let m = (ids.len() - i).min(shifted.len());
                    for j in 0..m {
                        shifted[j] = ids[i + j].wrapping_add(add);
                    }
                    r.gather(&shifted[..m], &mut out[i..i + m]);
                    i += m;
                }
            }
            return;
        }
        let mut shifted = [0u32; 256];
        let mut i = 0usize;
        while i < ids.len() {
            let p = self.at(ids[i]);
            let lo = self.first[p];
            let hi = self.first.get(p + 1).copied().unwrap_or(u32::MAX);
            let add = self.add[p];
            let mut m = 0usize;
            let lim = (ids.len() - i).min(shifted.len());
            while m < lim {
                let id = ids[i + m];
                if id < lo || id >= hi {
                    break;
                }
                shifted[m] = id.wrapping_add(add);
                m += 1;
            }
            self.reads[p][c].gather(&shifted[..m], &mut out[i..i + m]);
            i += m;
        }
    }

    /// Column `c` at mapped row ids `table[ps[i]]`, batched through [`Segs::gather`].
    #[inline]
    pub fn gather_mapped(&self, c: usize, table: &[u32], ps: &[u32], out: &mut [i64]) {
        debug_assert_eq!(ps.len(), out.len());
        let mut ids = [0u32; 256];
        let mut i = 0usize;
        while i < ps.len() {
            let m = (ps.len() - i).min(ids.len());
            for j in 0..m {
                ids[j] = table[ps[i + j] as usize];
            }
            self.gather(c, &ids[..m], &mut out[i..i + m]);
            i += m;
        }
    }
}

impl Default for Segs<'_> {
    fn default() -> Self {
        Segs::new()
    }
}

/// A relation's dead rows: a bit an id, and where it keeps levels, each id's (an id whose level is `cap` or past it is
/// dead).
#[derive(Clone, Copy)]
pub struct Dead<'a> {
    bits: &'a [u64],
    levels: &'a [u32],
    cap: u32,
}

impl<'a> Dead<'a> {
    /// None dead.
    pub const NONE: Dead<'static> = Dead { bits: &[], levels: &[], cap: u32::MAX };

    pub fn bits(bits: &'a [u64]) -> Self {
        Dead { bits, levels: &[], cap: u32::MAX }
    }

    pub fn leveled(bits: &'a [u64], levels: &'a [u32], cap: u32) -> Self {
        Dead { bits, levels, cap }
    }

    /// Whether any id may be dead.
    #[inline(always)]
    pub fn any(&self) -> bool {
        self.bits.iter().any(|&w| w != 0) || self.cap != u32::MAX
    }

    #[inline(always)]
    pub fn of(&self, id: u32) -> bool {
        self.bits.get(id as usize / 64).is_some_and(|w| w >> (id % 64) & 1 != 0) || (self.cap != u32::MAX && self.levels.get(id as usize).is_some_and(|&l| l >= self.cap))
    }

    /// Ids `from + 64 w..from + 64 w + 64`, a bit each.
    #[inline(always)]
    fn word(&self, from: u32, w: usize) -> u64 {
        let at = from as usize + 64 * w;
        let (q, r) = (at / 64, at % 64);
        let lo = self.bits.get(q).copied().unwrap_or(0) >> r;
        let mut word = if r == 0 { lo } else { lo | self.bits.get(q + 1).copied().unwrap_or(0) << (64 - r) };
        if self.cap != u32::MAX {
            for b in 0..64 {
                if self.levels.get(at + b).is_some_and(|&l| l >= self.cap) {
                    word |= 1 << b;
                }
            }
        }
        word
    }
}

/// A scan's rows (`OneRun`): ids `lo..hi` of a relation's parts, as they lie.
pub struct OneRunRows<'a> {
    segs: Segs<'a>,
    lo: Cell<u32>,
    hi: Cell<u32>,
    dead: Dead<'a>,
}

impl<'a> OneRunRows<'a> {
    pub fn new(segs: Segs<'a>, lo: u32, hi: u32, dead: Dead<'a>) -> Self {
        OneRunRows { segs, lo: Cell::new(lo), hi: Cell::new(hi), dead }
    }

    /// Its rows those of ids `lo..hi` (a window of the run, a budget's), until set again.
    pub fn window(&self, lo: u32, hi: u32) {
        self.lo.set(lo);
        self.hi.set(hi);
    }
}

impl Sealed for OneRunRows<'_> {}

impl RelRows for OneRunRows<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.hi.get() - self.lo.get()) as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        self.segs.read_range(c, self.lo.get() + from, out);
    }
    #[inline(always)]
    fn dead_word(&self, w: usize) -> u64 {
        self.dead.word(self.lo.get(), w)
    }
}

/// A scan's rows (`Ranged`): an order's run (`Run`), led by the column a later comparison ranges, narrowed to the
/// range's ends by two searches; its ids at places `lo..hi`, in the order's order, read in place.
pub struct RunRows<'a> {
    segs: Segs<'a>,
    ids: Ids<'a>,
    lo: Cell<u32>,
    hi: Cell<u32>,
    dead: Dead<'a>,
    some_dead: bool,
}

impl<'a> RunRows<'a> {
    /// `ids` (an order's run narrowed to a range, `Ids::ranged`).
    pub fn new(segs: Segs<'a>, ids: Ids<'a>, dead: Dead<'a>) -> Self {
        let len = ids.len() as u32;
        RunRows { segs, ids, lo: Cell::new(0), hi: Cell::new(len), some_dead: dead.any(), dead }
    }

    /// Its rows those at places `lo..hi` of its narrowed run (a window, a budget's), until set again.
    pub fn window(&self, lo: u32, hi: u32) {
        self.lo.set(lo);
        self.hi.set(hi);
    }
}

impl Sealed for RunRows<'_> {}

impl RelRows for RunRows<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.hi.get() - self.lo.get()) as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        let at = self.lo.get() + from;
        match self.ids {
            Ids::Rows(lo, _) => self.segs.read_range(c, lo + at, out),
            Ids::List(v) => {
                for (o, &id) in out.iter_mut().zip(&v[at as usize..]) {
                    *o = self.segs.get(id, c);
                }
            }
        }
    }
    #[inline(always)]
    fn dead_word(&self, w: usize) -> u64 {
        if !self.some_dead {
            return 0;
        }
        match self.ids {
            Ids::Rows(lo, _) => self.dead.word(lo + self.lo.get(), w),
            Ids::List(v) => {
                let at = self.lo.get() as usize + 64 * w;
                let end = (at + 64).min(self.hi.get() as usize);
                let mut word = 0;
                for (b, &id) in v[at.min(end)..end].iter().enumerate() {
                    word |= u64::from(self.dead.of(id)) << b;
                }
                word
            }
        }
    }
}

/// A scan's rows (`Listed`): the ids `ids` of a relation's parts, in their list's order, read at places `lo..hi`.
pub struct ListedRows<'a> {
    segs: Segs<'a>,
    ids: Vec<u32>,
    lo: Cell<u32>,
    hi: Cell<u32>,
    dead: Dead<'a>,
    some_dead: bool,
}

impl<'a> ListedRows<'a> {
    pub fn new(segs: Segs<'a>, ids: Vec<u32>, dead: Dead<'a>) -> Self {
        let hi = ids.len() as u32;
        ListedRows { segs, ids, lo: Cell::new(0), hi: Cell::new(hi), some_dead: dead.any(), dead }
    }

    /// Its rows those at places `lo..hi` of its list (a window, a budget's), until set again.
    pub fn window(&self, lo: u32, hi: u32) {
        self.lo.set(lo);
        self.hi.set(hi);
    }

    /// Its list's ids.
    pub fn ids(&self) -> &[u32] {
        &self.ids
    }
}

impl Sealed for ListedRows<'_> {}

impl RelRows for ListedRows<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.hi.get() - self.lo.get()) as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        let at = (self.lo.get() + from) as usize;
        for (o, &id) in out.iter_mut().zip(&self.ids[at..]) {
            *o = self.segs.get(id, c);
        }
    }
    #[inline(always)]
    fn dead_word(&self, w: usize) -> u64 {
        if !self.some_dead {
            return 0;
        }
        let at = self.lo.get() as usize + 64 * w;
        let end = (at + 64).min(self.hi.get() as usize);
        let mut word = 0;
        for (b, &id) in self.ids[at.min(end)..end].iter().enumerate() {
            word |= u64::from(self.dead.of(id)) << b;
        }
        word
    }
}

/// A slot's column of a binding's row (`BindingRows`): the binding's `k`th value, a constant the run presets, or no
/// value (a slot no binding binds, which no part reads of it).
#[derive(Clone, Copy, Debug)]
pub enum BindCol {
    Value(usize),
    Const(i64),
    None,
}

/// A scan's rows (`Bindings`): `n` bindings of `width` values each (a row each, `vals`), column `c` slot `c`'s
/// (`slots`), read at places `lo..hi`. Its values are set for each run of them (`set`): a batch's all at once, a walk
/// for each value's one at a time.
pub struct BindingRows {
    vals: core::cell::RefCell<Vec<i64>>,
    width: usize,
    slots: Vec<BindCol>,
    lo: Cell<u32>,
    hi: Cell<u32>,
}

impl BindingRows {
    /// Bindings of `width` values, slot `c`'s column `slots[c]`; none yet.
    pub fn new(width: usize, slots: Vec<BindCol>) -> Self {
        BindingRows { vals: Default::default(), width, slots, lo: Cell::new(0), hi: Cell::new(0) }
    }

    /// Its rows `n` bindings, their values `vals` (`width` apiece), every one read.
    pub fn set(&self, vals: &[i64], n: u32) {
        debug_assert_eq!(vals.len(), n as usize * self.width, "a binding's values its width");
        let mut v = self.vals.borrow_mut();
        v.clear();
        v.extend_from_slice(vals);
        self.lo.set(0);
        self.hi.set(n);
    }

    /// Its rows those of bindings `lo..hi` (a window), until set again.
    pub fn window(&self, lo: u32, hi: u32) {
        self.lo.set(lo);
        self.hi.set(hi);
    }
}

impl Sealed for BindingRows {}

impl RelRows for BindingRows {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.hi.get() - self.lo.get()) as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        match self.slots[c] {
            BindCol::Value(k) => {
                let vals = self.vals.borrow();
                let at = (self.lo.get() + from) as usize;
                for (t, o) in out.iter_mut().enumerate() {
                    *o = vals[(at + t) * self.width + k];
                }
            }
            BindCol::Const(v) => out.fill(v),
            BindCol::None => unreachable!("a slot no binding binds is read of no binding's row"),
        }
    }
    #[inline(always)]
    fn dead_word(&self, _w: usize) -> u64 {
        0
    }
}

/// An order's run's ids: listed, or the rows `lo..hi` themselves (already in the order).
#[derive(Clone, Copy)]
pub enum Ids<'a> {
    List(&'a [u32]),
    Rows(u32, u32),
}

impl<'a> Ids<'a> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        match *self {
            Ids::List(v) => v.len(),
            Ids::Rows(lo, hi) => (hi - lo) as usize,
        }
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[inline(always)]
    pub fn get(&self, i: usize) -> u32 {
        match *self {
            Ids::List(v) => v[i],
            Ids::Rows(lo, _) => lo + i as u32,
        }
    }
    /// Its ids (an order's run led by column `col`, the relation's, in `segs`) those whose value lies after `lo` and
    /// before `hi` (each with whether it is in the range): two searches.
    pub fn ranged(&self, segs: &Segs<'_>, col: usize, lo: Option<(i64, bool)>, hi: Option<(i64, bool)>) -> Self {
        let v = |i: usize| segs.get(self.get(i), col);
        let n = self.len();
        let s = match lo {
            Some((x, true)) => split_at_pos(0, n, |i| v(i) < x),
            Some((x, false)) => split_at_pos(0, n, |i| v(i) <= x),
            None => 0,
        };
        let e = match hi {
            Some((x, true)) => split_at_pos(s, n, |i| v(i) <= x),
            Some((x, false)) => split_at_pos(s, n, |i| v(i) < x),
            None => n,
        };
        self.slice(s, e.max(s))
    }
    /// Its ids, in order.
    pub fn iter(self) -> impl Iterator<Item = u32> + 'a {
        (0..self.len()).map(move |i| self.get(i))
    }
    /// Its ids at places `s..e`.
    pub fn slice(&self, s: usize, e: usize) -> Self {
        match *self {
            Ids::List(v) => Ids::List(&v[s..e]),
            Ids::Rows(lo, _) => Ids::Rows(lo + s as u32, lo + e as u32),
        }
    }
}

/// A key-led order's run as it lies: its ids, the leading value of every `FENCE`th, and where it keeps them, each
/// id's print of its first `printed` columns.
#[derive(Clone, Copy)]
pub struct Run<'a> {
    pub ids: Ids<'a>,
    pub fences: &'a [i64],
    pub prints: &'a [u8],
    pub printed: usize,
}

/// A repeat pass's buffers (`RepeatPass::pass`): a chunk's candidates, their keys' places, a column's values
/// at them, and which repeat their key's candidate before them.
#[derive(Default)]
struct Passing {
    ids: Vec<u32>,
    keys: Vec<u16>,
    vals: Vec<i64>,
    dup: Vec<bool>,
}

/// A probe's pass over repeats (`repeating`): the relation's columns a rule reads of a match (`cols`), a candidate
/// equal on them to its key's candidate before it making the same bindings, passed over; the pass's buffers, and the
/// candidates passed over. No columns: every candidate taken.
#[derive(Default)]
struct RepeatPass {
    cols: Vec<usize>,
    passing: core::cell::RefCell<Passing>,
    repeats: Cell<u64>,
}

impl RepeatPass {
    fn on(&self) -> bool {
        !self.cols.is_empty()
    }

    /// Passes over the candidates found from `from` on that repeat their key's candidate before them on the columns
    /// the rule reads (`cols`, of `segs`): a column at a time over them all, each compared with the one just before it
    /// (equal on every column to it, it is equal to the one kept before it); the spans made again of those kept, in
    /// order.
    #[inline(never)]
    fn pass(&self, segs: &Segs<'_>, spans: &mut Vec<(u16, u32, u32)>, from: usize) {
        let Passing { ids, keys, vals, dup } = &mut *self.passing.borrow_mut();
        ids.clear();
        keys.clear();
        for &(j, lo, hi) in &spans[from..] {
            for id in lo..hi {
                ids.push(id);
                keys.push(j);
            }
        }
        let n = ids.len();
        if n < 2 {
            return;
        }
        dup.clear();
        dup.extend((0..n).map(|t| t > 0 && keys[t] == keys[t - 1]));
        vals.resize(n, 0);
        for &c in &self.cols {
            for (v, &id) in vals.iter_mut().zip(ids.iter()) {
                *v = segs.get(id, c);
            }
            for t in 1..n {
                dup[t] &= vals[t] == vals[t - 1];
            }
        }
        let passed = dup.iter().filter(|&&d| d).count();
        if passed == 0 {
            return;
        }
        spans.truncate(from);
        for t in (0..n).filter(|&t| !dup[t]) {
            let (j, id) = (keys[t], ids[t]);
            let ours = spans.len() > from;
            match spans.last_mut() {
                Some(l) if ours && l.0 == j && l.2 == id => l.2 = id + 1,
                _ => spans.push((j, id, id + 1)),
            }
        }
        self.repeats.set(self.repeats.get() + passed as u64);
    }
}

/// A probe of a key-led order's run: its order's columns (`order`, the relation's), each of its leading columns'
/// key place among the probe's keys (`perm`), the probe's columns (`cols`, the relation's: its keys', then its
/// binds'), the relation's rows and dead rows. A candidate is a row id.
pub struct KeyLedRead<'a> {
    run: Run<'a>,
    order: Vec<usize>,
    perm: Vec<usize>,
    cols: Vec<usize>,
    segs: Segs<'a>,
    dead: Dead<'a>,
    some_dead: bool,
    /// Its pass over repeats (`repeating`).
    repeat: RepeatPass,
    /// Read as a view's reader (`ViewRead`, a witness's): the atom's tests, each two of its columns (places of `cols`)
    /// a row holds equal.
    tests: Vec<(usize, usize)>,
}

impl<'a> KeyLedRead<'a> {
    pub fn new(run: Run<'a>, order: Vec<usize>, perm: Vec<usize>, cols: Vec<usize>, segs: Segs<'a>, dead: Dead<'a>) -> Self {
        assert!(!perm.is_empty() && perm.len() <= order.len(), "a key-led probe's keys lead its order");
        let some_dead = dead.any();
        KeyLedRead { run, order, perm, cols, segs, dead, some_dead, repeat: RepeatPass::default(), tests: Vec::new() }
    }

    /// It, read as a view's reader (`ViewRead`), its rows those that hold `tests` (each two places of its columns
    /// equal).
    pub fn testing(mut self, tests: Vec<(usize, usize)>) -> Self {
        self.tests = tests;
        self
    }

    /// Whether row `id` is live and holds the tests (a view's reader's row).
    #[inline(always)]
    fn holds(&self, id: u32) -> bool {
        !(self.some_dead && self.dead.of(id)) && self.tests.iter().all(|&(a, b)| self.get(id, a) == self.get(id, b))
    }

    /// The run's places of key `key` (its first `m` values, in the order's lead): all of them where it has none.
    #[inline(always)]
    fn places(&self, key: &[i64], m: usize) -> (usize, usize) {
        let len = self.run.ids.len();
        if m == 0 {
            return (0, len);
        }
        find(len, self.run.fences, self.run.prints, self.run.printed, &key[..m], |i, q| self.cmp(i, key, q))
    }

    /// It, passing over a candidate equal to its key's candidate before it on the relation's columns `cols` (those its
    /// rule reads of a match: its keys', its binds' read later, its tests').
    pub fn repeating(mut self, cols: Vec<usize>) -> Self {
        self.repeat.cols = cols;
        self
    }

    /// The candidates it passed over as repeats.
    pub fn repeats(&self) -> u64 {
        self.repeat.repeats.get()
    }

    #[inline(always)]
    fn key_of(&self, kv: &[i64], j: usize, key: &mut [i64]) -> usize {
        let m = self.perm.len();
        for (t, &q) in self.perm.iter().enumerate() {
            key[t] = kv[q * CHUNK + j];
        }
        m
    }

    /// Position `i`'s row against `key` on the order's first `m` columns.
    #[inline(always)]
    fn cmp(&self, i: usize, key: &[i64], m: usize) -> Ordering {
        let id = self.run.ids.get(i);
        for (&col, &k) in self.order.iter().zip(key).take(m) {
            match self.segs.get(id, col).cmp(&k) {
                Ordering::Equal => {}
                o => return o,
            }
        }
        Ordering::Equal
    }

    #[inline(always)]
    fn push(&self, j: u16, s: usize, e: usize, spans: &mut Vec<(u16, u32, u32)>) {
        match self.run.ids {
            Ids::Rows(lo, _) if !self.some_dead => {
                if s < e {
                    spans.push((j, lo + s as u32, lo + e as u32));
                }
            }
            ids => {
                for i in s..e {
                    let id = ids.get(i);
                    if !(self.some_dead && self.dead.of(id)) {
                        spans.push((j, id, id + 1));
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn get(&self, id: u32, c: usize) -> i64 {
        self.segs.get(id, self.cols[c])
    }

    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.segs.gather(self.cols[c], ps, out);
    }
}

/// `Search<KeyLed>`'s data: each key searched from the run's fences.
pub struct KeyLedSearch<'a>(pub KeyLedRead<'a>);
/// `Merge<KeyLed>`'s data: each key's search from where the last key's ended (`hint`), keys arriving in key order.
pub struct KeyLedMerge<'a> {
    pub read: KeyLedRead<'a>,
    hint: Cell<u32>,
}

impl<'a> KeyLedMerge<'a> {
    pub fn new(read: KeyLedRead<'a>) -> Self {
        KeyLedMerge { read, hint: Cell::new(0) }
    }
}

impl Sealed for KeyLedSearch<'_> {}
impl Sealed for KeyLedMerge<'_> {}

impl At for KeyLedSearch<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.0.get(p, c)
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.0.gather(c, ps, out);
    }
}

impl At for KeyLedMerge<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.read.get(p, c)
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.read.gather(c, ps, out);
    }
}

impl Probed for KeyLedSearch<'_> {
    /// A key's candidates are the run's positions that hold it on the order's key columns.
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.0.run.ids.is_empty()
    }
    #[inline(never)]
    fn spans(&self, _nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let r = &self.0;
        let len = r.run.ids.len();
        let from = spans.len();
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        for j in 0..n {
            let m = r.key_of(kv, j, key);
            let (s, e) = find(len, r.run.fences, r.run.prints, r.run.printed, &key[..m], |i, q| r.cmp(i, key, q));
            r.push(j as u16, s, e, spans);
        }
        if r.repeat.on() {
            r.repeat.pass(&r.segs, spans, from);
        }
    }
}

/// `Ranged`'s data: each key searched from the run's fences, its span narrowed on the order's column after the keys
/// (`col`, the relation's) to the range's ends: each end the place of its value among the values after the keys
/// handed to the probe (`ProbeSetup::bounded`), and whether the end is in the range.
pub struct KeyLedRanged<'a> {
    read: KeyLedRead<'a>,
    col: usize,
    lo: Option<(usize, bool)>,
    hi: Option<(usize, bool)>,
}

impl<'a> KeyLedRanged<'a> {
    /// `read`'s run, its order's column after the keys `col`, ranged from `lo` to `hi`.
    pub fn new(read: KeyLedRead<'a>, col: usize, lo: Option<(usize, bool)>, hi: Option<(usize, bool)>) -> Self {
        KeyLedRanged { read, col, lo, hi }
    }
}

impl Sealed for KeyLedRanged<'_> {}

impl At for KeyLedRanged<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.read.get(p, c)
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.read.gather(c, ps, out);
    }
}

impl Probed for KeyLedRanged<'_> {
    /// A key's candidates are the run's positions that hold it on the key columns and lie in the range.
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.read.run.ids.is_empty()
    }
    #[inline(never)]
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let r = &self.read;
        let len = r.run.ids.len();
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        for j in 0..n {
            let m = r.key_of(kv, j, key);
            let (s, e) = find(len, r.run.fences, r.run.prints, r.run.printed, &key[..m], |i, q| r.cmp(i, key, q));
            let v = |i: usize| r.segs.get(r.run.ids.get(i), self.col);
            let end = |x: usize| kv[(nkeys + x) * CHUNK + j];
            let s = match self.lo {
                Some((x, true)) => split_at_pos(s, e, |i| v(i) < end(x)),
                Some((x, false)) => split_at_pos(s, e, |i| v(i) <= end(x)),
                None => s,
            };
            let e = match self.hi {
                Some((x, true)) => split_at_pos(s, e, |i| v(i) <= end(x)),
                Some((x, false)) => split_at_pos(s, e, |i| v(i) < end(x)),
                None => e,
            };
            r.push(j as u16, s, e, spans);
        }
    }
}

/// `Search<KeyLed>` read as a view's reader (a witness's first atom and probes): each key's run searched from its
/// fences, its rows those live that hold the atom's tests, read in place.
impl ViewRead for KeyLedSearch<'_> {
    unsafe fn find(&self, kv: &[i64], n: usize, first: bool, rows: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) {
        let r = &self.0;
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        rows.clear();
        from[0] = 0;
        for d in 0..n {
            let m = r.key_of(kv, d, key);
            let (s, e) = r.places(key, m);
            for i in s..e {
                let id = r.run.ids.get(i);
                if r.holds(id) {
                    rows.push(id);
                    if first {
                        break;
                    }
                }
            }
            from[d + 1] = rows.len() as u32;
        }
    }

    unsafe fn scan(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        let r = &self.0;
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        for (t, &q) in r.perm.iter().enumerate() {
            key[t] = kv[q];
        }
        let (s, e) = r.places(key, r.perm.len());
        for i in s..e {
            let id = r.run.ids.get(i);
            if r.holds(id) && !f(id) {
                return;
            }
        }
    }

    /// Row `row`'s relation column `col`.
    unsafe fn get(&self, row: u32, col: u32) -> i64 {
        self.0.segs.get(row, col as usize)
    }

    unsafe fn each_keys(&self, kvs: &[i64], _nk: usize, nd: usize, mut f: impl FnMut(usize, u32) -> bool) {
        let r = &self.0;
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        for d in 0..nd {
            let m = r.key_of(kvs, d, key);
            let (s, e) = r.places(key, m);
            for i in s..e {
                let id = r.run.ids.get(i);
                if r.holds(id) && !f(d, id) {
                    break;
                }
            }
        }
    }

    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]) {
        let r = &self.0;
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        if nk == 0 {
            let (s, e) = r.places(key, 0);
            let any = (s..e).any(|i| r.holds(r.run.ids.get(i)));
            held[..n].fill(any);
            return;
        }
        for (d, h) in held[..n].iter_mut().enumerate() {
            let m = r.key_of(kvs, d, key);
            let (s, e) = r.places(key, m);
            *h = (s..e).any(|i| r.holds(r.run.ids.get(i)));
        }
    }
}

impl crate::ViewForm for Search<KeyLed> {
    type Data<'a> = KeyLedSearch<'a>;
    const NAME: &'static str = "Search<KeyLed>";
}

/// From `from` toward `to`, the first position where `holds` fails, galloping.
#[inline(always)]
fn gallop_from(from: usize, to: usize, holds: impl Fn(usize) -> bool) -> usize {
    let (mut lo, mut step) = (from, 1usize);
    while lo + step <= to && holds(lo + step - 1) {
        lo += step;
        step *= 2;
    }
    split_at_pos(lo, (lo + step).min(to), holds)
}

impl Probed for KeyLedMerge<'_> {
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.read.run.ids.is_empty()
    }
    #[inline(never)]
    fn spans(&self, _nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let r = &self.read;
        let len = r.run.ids.len();
        let fences = r.run.fences;
        let from = spans.len();
        let mut stack = [0i64; 16];
        let mut spill = Vec::new();
        let key: &mut [i64] = if r.perm.len() <= 16 { &mut stack } else { spill.resize(r.perm.len(), 0); &mut spill };
        let mut hint = self.hint.get() as usize;
        for j in 0..n {
            let m = r.key_of(kv, j, key);
            let lead = key[0];
            let cmp = |i: usize| r.cmp(i, key, m);
            // The key's span by the fences, galloping from the last key's place: a key after the last one (the
            // keys' order) reads only what lies between them.
            let a = gallop(fences, (hint / FENCE).min(fences.len()), |&f| f < lead);
            let b = a + gallop(&fences[a..], 0, |&f| f == lead);
            let (lo, hi) = (a.saturating_sub(1) * FENCE, (b * FENCE).min(len));
            let (s, e) = if hint > lo && hint <= hi && cmp(hint - 1) == Ordering::Less {
                let s = gallop_from(hint, hi, |i| cmp(i) == Ordering::Less);
                (s, gallop_from(s, hi, |i| cmp(i) == Ordering::Equal))
            } else {
                within(lo, hi, r.run.prints, r.run.printed, &key[..m], |i, q| r.cmp(i, key, q))
            };
            hint = if s < e { e } else { s };
            r.push(j as u16, s, e, spans);
        }
        self.hint.set(hint as u32);
        if r.repeat.on() {
            r.repeat.pass(&r.segs, spans, from);
        }
    }
}

/// `Group`'s data: a relation's hashed index in its block, a key's bucket by its hash (`Relation::group_of_tag`), its
/// columns `cols` read at a candidate's row; dead rows not candidates; its candidates and keys counted (`seen`).
pub struct GroupRead<'a> {
    rel: &'a Relation,
    index: Option<usize>,
    cols: Vec<ColRead>,
    dead: &'a [u64],
    seen: &'a Cell<[u64; 2]>,
    /// Leading key columns and intra-row equality tests checked by its `ViewRead` methods (`Witness<Group>`).
    nkeys: usize,
    tests: Vec<(usize, usize)>,
}

impl<'a> GroupRead<'a> {
    /// `rel`'s index `index` (none: every row a candidate), its columns `cols` read.
    pub fn new(rel: &'a Relation, index: Option<usize>, cols: &[usize], dead: &'a [u64], seen: &'a Cell<[u64; 2]>) -> Self {
        GroupRead { rel, index, cols: cols.iter().map(|&c| rel.rows.reader(c)).collect(), dead, seen, nkeys: 0, tests: Vec::new() }
    }

    /// It, with `nkeys` leading key columns and `tests` intra-row equality tests checked by `ViewRead`.
    pub fn keyed_testing(mut self, nkeys: usize, tests: Vec<(usize, usize)>) -> Self {
        self.nkeys = nkeys;
        self.tests = tests;
        self
    }

    #[inline(always)]
    fn dead(&self, id: u32) -> bool {
        self.dead.get(id as usize / 64).is_some_and(|w| w >> (id % 64) & 1 != 0)
    }

    #[inline(always)]
    fn holds(&self, id: u32) -> bool {
        !self.dead(id) && self.tests.iter().all(|&(a, b)| self.cols[a].get(id) == self.cols[b].get(id))
    }

    #[inline(always)]
    fn matches_key(&self, id: u32, kv: &[i64], d: usize, nk: usize) -> bool {
        self.holds(id) && (0..nk).all(|q| self.cols[q].get(id) == kv[q * CHUNK + d])
    }
}

impl Sealed for GroupRead<'_> {}

impl At for GroupRead<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.cols[c].get(p)
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.cols[c].gather(ps, out);
    }
}

impl Probed for GroupRead<'_> {
    const EXACT: bool = false;
    fn empty(&self) -> bool {
        self.rel.rows.is_empty()
    }
    #[inline(always)]
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let before = spans.len();
        let any_dead = self.dead.iter().any(|&w| w != 0);
        match self.index.filter(|_| nkeys > 0) {
            None => {
                let len = self.rel.rows.len();
                for j in 0..n as u16 {
                    if any_dead {
                        spans.extend((0..len).filter(|&id| !self.dead(id)).map(|id| (j, id, id + 1)));
                    } else {
                        spans.push((j, 0, len));
                    }
                }
            }
            Some(index) => {
                let mut hs = [rerail_blocks::SEED; CHUNK];
                for q in 0..nkeys {
                    crate::mix_lanes(&mut hs[..n], &kv[q * CHUNK..q * CHUNK + n]);
                }
                for (j, &h) in hs[..n].iter().enumerate() {
                    self.rel.group_of_tag(index, h, |id| {
                        if !(any_dead && self.dead(id)) {
                            spans.push((j as u16, id, id + 1));
                        }
                    });
                }
            }
        }
        let got: u64 = spans[before..].iter().map(|&(_, a, b)| u64::from(b - a)).sum();
        let [c, k] = self.seen.get();
        self.seen.set([c + got, k + n as u64]);
    }
}

/// `GroupRead` as a `ViewRead` (`Witness<Group>`): each key's rows found through its block hash index, verified on its
/// key columns and intra-row tests, read in place.
impl ViewRead for GroupRead<'_> {
    unsafe fn find(&self, kv: &[i64], n: usize, first: bool, rows: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) {
        rows.clear();
        from[0] = 0;
        if let Some(index) = self.index.filter(|_| self.nkeys > 0) {
            let mut hs = [rerail_blocks::SEED; CHUNK];
            for q in 0..self.nkeys {
                crate::mix_lanes(&mut hs[..n], &kv[q * CHUNK..q * CHUNK + n]);
            }
            for (d, &h) in hs[..n].iter().enumerate() {
                let mut stopped = false;
                self.rel.group_of_tag(index, h, |id| {
                    if !stopped && self.matches_key(id, kv, d, self.nkeys) {
                        rows.push(id);
                        if first {
                            stopped = true;
                        }
                    }
                });
                from[d + 1] = rows.len() as u32;
            }
        } else {
            let len = self.rel.rows.len();
            for d in 0..n {
                for id in 0..len {
                    if self.matches_key(id, kv, d, self.nkeys) {
                        rows.push(id);
                        if first {
                            break;
                        }
                    }
                }
                from[d + 1] = rows.len() as u32;
            }
        }
    }

    unsafe fn scan(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        if let Some(index) = self.index.filter(|_| self.nkeys > 0) {
            let h = (0..self.nkeys).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q]));
            let mut go = true;
            self.rel.group_of_tag(index, h, |id| {
                if go && self.holds(id) && (0..self.nkeys).all(|q| self.cols[q].get(id) == kv[q]) && !f(id) {
                    go = false;
                }
            });
        } else {
            for id in 0..self.rel.rows.len() {
                if self.holds(id) && (0..self.nkeys).all(|q| self.cols[q].get(id) == kv[q]) && !f(id) {
                    return;
                }
            }
        }
    }

    /// Row `row`'s relation column `col`.
    unsafe fn get(&self, row: u32, col: u32) -> i64 {
        self.rel.rows.get(row, col as usize)
    }

    unsafe fn each_keys(&self, kvs: &[i64], nk: usize, nd: usize, mut f: impl FnMut(usize, u32) -> bool) {
        if let Some(index) = self.index.filter(|_| nk > 0) {
            let mut hs = [rerail_blocks::SEED; CHUNK];
            for q in 0..nk {
                crate::mix_lanes(&mut hs[..nd], &kvs[q * CHUNK..q * CHUNK + nd]);
            }
            for (d, &h) in hs[..nd].iter().enumerate() {
                let mut go = true;
                self.rel.group_of_tag(index, h, |id| {
                    if go && self.matches_key(id, kvs, d, nk) && !f(d, id) {
                        go = false;
                    }
                });
            }
        } else {
            let len = self.rel.rows.len();
            for d in 0..nd {
                for id in 0..len {
                    if self.matches_key(id, kvs, d, nk) && !f(d, id) {
                        break;
                    }
                }
            }
        }
    }

    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]) {
        if nk == 0 {
            let any = (0..self.rel.rows.len()).any(|id| self.holds(id));
            held[..n].fill(any);
            return;
        }
        if let Some(index) = self.index {
            let mut hs = [rerail_blocks::SEED; CHUNK];
            for q in 0..nk {
                crate::mix_lanes(&mut hs[..n], &kvs[q * CHUNK..q * CHUNK + n]);
            }
            for (d, (&h, slot)) in hs[..n].iter().zip(&mut held[..n]).enumerate() {
                let mut found = false;
                self.rel.group_of_tag(index, h, |id| {
                    if !found && self.matches_key(id, kvs, d, nk) {
                        found = true;
                    }
                });
                *slot = found;
            }
        } else {
            let len = self.rel.rows.len();
            for (d, slot) in held[..n].iter_mut().enumerate() {
                *slot = (0..len).any(|id| self.matches_key(id, kvs, d, nk));
            }
        }
    }
}

impl crate::ViewForm for Group {
    type Data<'a> = GroupRead<'a>;
    const NAME: &'static str = "Group";
}

/// A witness whose steps mix sealed view forms (`Search<KeyLed>`, `Group`).
pub struct Mixed;
impl Sealed for Mixed {}

/// A reader of either a key-led run (`Search<KeyLed>`) or a block hash index (`Group`), for a witness whose steps
/// read different layouts.
#[allow(clippy::large_enum_variant)]
pub enum MixedRead<'a> {
    Search(KeyLedSearch<'a>),
    Group(GroupRead<'a>),
}

impl Sealed for MixedRead<'_> {}

impl ViewRead for MixedRead<'_> {
    unsafe fn find(&self, kv: &[i64], n: usize, first: bool, rows: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) {
        match self {
            MixedRead::Search(r) => unsafe { r.find(kv, n, first, rows, from) },
            MixedRead::Group(r) => unsafe { r.find(kv, n, first, rows, from) },
        }
    }

    unsafe fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        match self {
            MixedRead::Search(r) => unsafe { r.scan(kv, f) },
            MixedRead::Group(r) => unsafe { r.scan(kv, f) },
        }
    }

    unsafe fn get(&self, row: u32, col: u32) -> i64 {
        match self {
            MixedRead::Search(r) => unsafe { r.get(row, col) },
            MixedRead::Group(r) => unsafe { r.get(row, col) },
        }
    }

    unsafe fn each_keys(&self, kvs: &[i64], nk: usize, nd: usize, f: impl FnMut(usize, u32) -> bool) {
        match self {
            MixedRead::Search(r) => unsafe { r.each_keys(kvs, nk, nd, f) },
            MixedRead::Group(r) => unsafe { r.each_keys(kvs, nk, nd, f) },
        }
    }

    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]) {
        match self {
            MixedRead::Search(r) => unsafe { r.exists_keys(kvs, nk, n, held) },
            MixedRead::Group(r) => unsafe { r.exists_keys(kvs, nk, n, held) },
        }
    }
}

impl crate::ViewForm for Mixed {
    type Data<'a> = MixedRead<'a>;
    const NAME: &'static str = "Mixed";
}

/// `ByValue`'s data: an input's rows by its one key column's value (its value-keyed index in its block, `NodeIndex`,
/// which holds no dead row), its columns `cols` (the relation's: its key's, then its binds'), read in place. Each key's
/// rows are its index's run of ids for it, found from where the last key's ended (`hint`).
pub struct ByValueRead<'a> {
    index: rerail_blocks::relation::NodeIndex<'a>,
    cols: Vec<usize>,
    segs: Segs<'a>,
    hint: Cell<u32>,
    /// Its pass over repeats (`repeating`), a key's rows in their ids' order.
    repeat: RepeatPass,
}

impl<'a> ByValueRead<'a> {
    pub fn new(index: rerail_blocks::relation::NodeIndex<'a>, cols: Vec<usize>, segs: Segs<'a>) -> Self {
        ByValueRead { index, cols, segs, hint: Cell::new(0), repeat: RepeatPass::default() }
    }

    /// It, passing over a candidate equal to its key's candidate before it on the relation's columns `cols`, as
    /// `KeyLedRead::repeating`.
    pub fn repeating(mut self, cols: Vec<usize>) -> Self {
        self.repeat.cols = cols;
        self
    }

    /// The candidates it passed over as repeats.
    pub fn repeats(&self) -> u64 {
        self.repeat.repeats.get()
    }
}

impl Sealed for ByValueRead<'_> {}

impl At for ByValueRead<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.segs.get(p, self.cols[c])
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.segs.gather(self.cols[c], ps, out);
    }
}

impl Probed for ByValueRead<'_> {
    /// A key's candidates are the rows its index holds for it.
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.index.head.rows == 0
    }
    #[inline(never)]
    fn spans(&self, _nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let from = spans.len();
        let mut hint = self.hint.get();
        for (j, &k) in kv.iter().enumerate().take(n) {
            let ids = self.index.rows(k, &mut hint);
            let mut i = 0;
            while i < ids.len() {
                // A stretch of consecutive ids one span.
                let lo = ids[i];
                let mut hi = lo + 1;
                i += 1;
                while i < ids.len() && ids[i] == hi {
                    hi += 1;
                    i += 1;
                }
                spans.push((j as u16, lo, hi));
            }
        }
        self.hint.set(hint);
        if self.repeat.on() {
            self.repeat.pass(&self.segs, spans, from);
        }
    }
}

/// `Runs<KeyLed>`'s data (§5.2): a relation whose rows lie in multiple key-led runs searched in turn.
pub struct KeyLedRuns<'a> {
    runs: Vec<KeyLedSearch<'a>>,
    segs: Segs<'a>,
    cols: Vec<usize>,
    /// Flat row-id offsets of each run into the concatenated span space: span index `p` maps to `(run, local_p)`
    /// via `ids[p]`.
    ids: std::cell::RefCell<Vec<u32>>,
}

impl<'a> KeyLedRuns<'a> {
    pub fn new(runs: Vec<KeyLedSearch<'a>>, segs: Segs<'a>, cols: Vec<usize>) -> Self {
        KeyLedRuns { runs, segs, cols, ids: std::cell::RefCell::new(Vec::new()) }
    }
}

impl Sealed for KeyLedRuns<'_> {}

impl At for KeyLedRuns<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        let id = self.ids.borrow()[p as usize];
        self.segs.get(id, self.cols[c])
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        let ids = self.ids.borrow();
        self.segs.gather_mapped(self.cols[c], &ids, ps, out);
    }
}

impl Probed for KeyLedRuns<'_> {
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.runs.iter().all(|r| r.empty())
    }
    #[inline(never)]
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let mut ids = self.ids.borrow_mut();
        ids.clear();
        let mut tmp = Vec::new();
        for run in &self.runs {
            tmp.clear();
            run.spans(nkeys, kv, n, &mut tmp);
            for &(j, a, b) in &tmp {
                let start = ids.len() as u32;
                for p in a..b {
                    ids.push(run.0.run.ids.get(p as usize));
                }
                let end = ids.len() as u32;
                if start < end {
                    spans.push((j, start, end));
                }
            }
        }
    }
}

/// `Search<HashLed>`'s data (§5.2): a 32-bit hash-led sorted order (`WaveHashOrder`), searching by 32-bit key hash
/// then verifying exact key columns within the equal-hash range.
pub struct HashLedSearch<'a> {
    hashes: &'a [u32],
    ids: &'a [u32],
    segs: Segs<'a>,
    cols: Vec<usize>,
    key_cols: Vec<usize>,
    hashed: usize,
}

impl<'a> HashLedSearch<'a> {
    pub fn new(hashes: &'a [u32], ids: &'a [u32], segs: Segs<'a>, cols: Vec<usize>, key_cols: Vec<usize>, hashed: usize) -> Self {
        debug_assert_eq!(hashes.len(), ids.len());
        HashLedSearch { hashes, ids, segs, cols, key_cols, hashed }
    }
}

impl Sealed for HashLedSearch<'_> {}

impl At for HashLedSearch<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        let id = self.ids[p as usize];
        self.segs.get(id, self.cols[c])
    }
    #[inline]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        self.segs.gather_mapped(self.cols[c], &self.ids, ps, out);
    }
}

impl Probed for HashLedSearch<'_> {
    const EXACT: bool = true;
    fn empty(&self) -> bool {
        self.ids.is_empty()
    }
    #[inline(never)]
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        if self.ids.is_empty() || nkeys == 0 {
            return;
        }
        let hcols = self.hashed.min(nkeys);
        for j in 0..n {
            let key = &kv[j * nkeys..(j + 1) * nkeys];
            let h64 = key[..hcols].iter().copied().fold(rerail_blocks::SEED, rerail_blocks::mix);
            let h32 = (h64 ^ (h64 >> 32)) as u32;
            let lo = self.hashes.partition_point(|&h| h < h32);
            let hi = lo + self.hashes[lo..].partition_point(|&h| h == h32);
            if lo == hi {
                continue;
            }
            let sub = &self.ids[lo..hi];
            let cmp = |id: u32| {
                for (ci, &v) in key.iter().enumerate() {
                    let o = self.segs.get(id, self.key_cols[ci]).cmp(&v);
                    if o != Ordering::Equal {
                        return o;
                    }
                }
                Ordering::Equal
            };
            let a = sub.partition_point(|&id| cmp(id) == Ordering::Less);
            let b = a + sub[a..].partition_point(|&id| cmp(id) == Ordering::Equal);
            if a < b {
                spans.push((j as u16, (lo + a) as u32, (lo + b) as u32));
            }
        }
    }
}
