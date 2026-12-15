//! A relation's indexes (decision 0112): sorted orders of its row ids, only for the key sets its probes bind. An
//! order sorts the rows by its columns in turn (then by id), so every prefix of its columns is a range of it: one order
//! answers each key set that is a prefix of it, in any column order. The first order holds every column, so it also
//! answers "is this row already here?" (the dedup test): no hash set is kept.
//!
//! An order is a list of runs, one a wave: a wave's new rows are one run, its delta. A run holds 4 bytes an id and,
//! every 64 ids, the leading value there (its fences), so a probe searches the fences first, then at most two blocks
//! of ids. A probe that reads more than one run counts the runs past the first (the rent); at a wave's start the runs
//! merge into one when the rent since the last merge passes what the merge costs (the rent-or-buy rule). A frozen
//! relation's runs are merged two smallest at a time down to a few (`tier`): its probes cannot merge them later.
//!
//! ```text
//! // r(a, b, c), probed by (a) and by (b, c): two orders, each answering one key set and its prefixes
//! order [a, b, c]: run (wave 1) ids [7, 2, 9, …]  fences [a of id 7, a of the 64th id, …]   // (a), and dedup
//!                  run (wave 2) ids [12, 15]
//! order [b, c, a]: run (wave 1) …                                                          // (b), (b, c)
//! ```
//!
//! Runs are shared (`Arc`): a maintained relation started from a kept one takes its runs, not a copy.
//!
//! Rows a relation's writer knows to be in an order already (`Sorted`, decision 0180: a wave's batch is written
//! sorted by the first order) make runs in place: the rows `lo..hi` themselves, no ids listed and no sort.

use rerail_blocks::relation::RelationW;
use rerail_blocks::vector::Vector;
use std::cmp::Ordering;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::Arc;

use super::rows::{Facts, Home, InRelations, Row};

/// A relation's rows, read by id: one flat vector (`[i64]`, `k` values a row), or the segments a maintained relation
/// shares with the kept one it started as (`super::Rows`, smoking gun 8). Every row lies whole in one segment.
/// Rows read by id: each read is a copy of the row's `k` values (`Row`, on the stack), never a reference into the
/// rows, so what holds them can be a block's columns (decision 0325).
pub(super) trait RowData {
    fn row(&self, id: u32, k: usize) -> Row;
    /// Row `id`'s value in column `c`: what a compare, a tag or a fence reads, not the row.
    fn value(&self, id: u32, k: usize, c: usize) -> i64;
    /// Rows `lo..lo + out.len()`'s values in column `c`, in turn: a reader of a range of rows reads each column where
    /// it lies, a chunk at a time, not a value's search each (`value`).
    fn values(&self, lo: u32, k: usize, c: usize, out: &mut [i64]) {
        for (j, o) in out.iter_mut().enumerate() {
            *o = self.value(lo + j as u32, k, c);
        }
    }
    /// Rows `ids`' values in column `c`, in turn: a reader of many ids reads each where it lies, a chunk found once
    /// for a run of them (`Rows::gather`), not a value's search each.
    fn gathered(&self, ids: &[u32], k: usize, c: usize, out: &mut [i64]) {
        for (o, &id) in out.iter_mut().zip(ids) {
            *o = self.value(id, k, c);
        }
    }
    /// Where its indexes' arrays go (decision 0384 step 4): its relation's block; `None`, a run's open block.
    fn home(&self) -> Option<Home> {
        None
    }
    /// Whether a table lying in `facts` lies in its block (`home`'s): `false` once its rows moved to another (a
    /// tail past its block's room, `Rows::grow`), so the table moves after them. Read with no reference counted.
    fn lies_in(&self, _facts: &Arc<Facts>) -> bool {
        true
    }
}

impl RowData for [i64] {
    #[inline]
    fn row(&self, id: u32, k: usize) -> Row {
        Row::of(&self[id as usize * k..][..k])
    }
    #[inline]
    fn value(&self, id: u32, k: usize, c: usize) -> i64 {
        self[id as usize * k + c]
    }
}


pub(super) use rerail_blocks::order::{FENCE, gallop, print_span, print_vals};
use rerail_blocks::order::{print_of_key, split_at_pos};

/// A probe over a run costs about this many times the merge's cost of an id (O125: ~40 ns a run's probe, ~5 ns an
/// id merged).
const PROBE_PER_MERGED_ID: u64 = 8;

/// One run: row ids sorted by the order's columns (then id), and the leading value of every `FENCE`th id. Every order
/// is by the values (decision 0187 P1: no order leads with a hash), so every prefix of the columns is a range, and
/// rows that come in a value order (a scan of a source in its order) are in the order of any prefix of it.
#[derive(Clone)]
pub(super) struct Run {
    ids: Ids,
    fences: rerail_blocks::vector::Vector<i64>,
    /// In an order probed by whole keys (`Index::printed`): each id's key print (`print`), beside it. A whole key's
    /// ids are found among the prints of its window, a word of prints at a time, and only the first and last match
    /// read (`print_span`). Empty otherwise.
    prints: rerail_blocks::vector::Vector<u8>,
}

/// A run's ids: listed, or the rows `lo..hi` themselves, known to be in the order already (decision 0180), so no
/// list is kept (4 bytes a row less) and a probe searches the rows in place.
#[derive(Clone)]
enum Ids {
    List(rerail_blocks::vector::Vector<u32>),
    Rows(u32, u32),
}

impl Ids {
    #[inline]
    fn len(&self) -> usize {
        match self {
            Ids::List(v) => v.len(),
            Ids::Rows(lo, hi) => (hi - lo) as usize,
        }
    }
    /// The id at position `i`.
    #[inline]
    fn get(&self, i: usize) -> u32 {
        match self {
            Ids::List(v) => v[i],
            Ids::Rows(lo, _) => lo + i as u32,
        }
    }
    /// Positions `s..e`.
    #[inline]
    fn part(&self, s: usize, e: usize) -> Part<'_> {
        match self {
            Ids::List(v) => Part::Ids(&v[s..e]),
            Ids::Rows(lo, _) => Part::Rows(lo + s as u32, lo + e as u32),
        }
    }
    fn iter(&self) -> PartIter<'_> {
        self.part(0, self.len()).iter()
    }
    #[cfg(test)]
    fn to_vec(&self) -> Vector<u32> {
        self.iter().collect()
    }
    fn bytes(&self) -> usize {
        match self {
            Ids::List(v) => v.capacity() * 4,
            Ids::Rows(..) => 0,
        }
    }
}

/// Some of a run's ids, in its order: listed, or the rows `lo..hi` (`Ids::Rows`).
#[derive(Clone, Copy)]
pub(super) enum Part<'a> {
    Ids(&'a [u32]),
    Rows(u32, u32),
}

impl Default for Part<'_> {
    fn default() -> Self {
        Part::Rows(0, 0)
    }
}

impl<'a> Part<'a> {
    #[inline]
    pub(super) fn len(self) -> usize {
        match self {
            Part::Ids(v) => v.len(),
            Part::Rows(lo, hi) => (hi - lo) as usize,
        }
    }
    #[inline]
    pub(super) fn is_empty(self) -> bool {
        self.len() == 0
    }
    /// Its first id (it is not empty).
    #[inline]
    pub(super) fn first(self) -> u32 {
        match self {
            Part::Ids(v) => v[0],
            Part::Rows(lo, _) => lo,
        }
    }
    #[inline]
    pub(super) fn iter(self) -> PartIter<'a> {
        match self {
            Part::Ids(v) => PartIter::Ids(v.iter()),
            Part::Rows(lo, hi) => PartIter::Rows(lo..hi),
        }
    }
}

/// One end of a range of values: the value, and whether it is in the range (`<=`, `>=`) or not (`<`, `>`).
pub(super) type End = Option<(i64, bool)>;

impl<'a> Part<'a> {
    /// Its ids whose column `c` lies between `lo` and `hi`, where they are sorted by it: a part a key found in an order
    /// whose next column is `c` (its rows equal on the key's columns are in `c`'s order). Two searches, no row walked.
    pub(super) fn within<D: RowData + ?Sized>(self, data: &D, k: usize, c: usize, lo: End, hi: End) -> Part<'a> {
        let id = |i: usize| match self {
            Part::Ids(v) => v[i],
            Part::Rows(l, _) => l + i as u32,
        };
        let v = |i: usize| data.value(id(i), k, c);
        let n = self.len();
        let s = lo.map_or(0, |(x, eq)| split_at_pos(0, n, |i| if eq { v(i) < x } else { v(i) <= x }));
        let e = hi.map_or(n, |(x, eq)| split_at_pos(s, n, |i| if eq { v(i) <= x } else { v(i) < x }));
        match self {
            Part::Ids(ids) => Part::Ids(&ids[s..e.max(s)]),
            Part::Rows(l, _) => Part::Rows(l + s as u32, l + e.max(s) as u32),
        }
    }
}

/// A part's ids in turn.
pub(super) enum PartIter<'a> {
    Ids(std::slice::Iter<'a, u32>),
    Rows(std::ops::Range<u32>),
}

impl Iterator for PartIter<'_> {
    type Item = u32;
    #[inline]
    fn next(&mut self) -> Option<u32> {
        match self {
            PartIter::Ids(it) => it.next().copied(),
            PartIter::Rows(r) => r.next(),
        }
    }
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            PartIter::Ids(it) => it.size_hint(),
            PartIter::Rows(r) => r.size_hint(),
        }
    }
}


/// A relation's row ranges known to be in an order already (decision 0180): each `lo..hi` sorted by its columns
/// (`cmp_vals`). Its writer records them: a wave's new rows are written sorted by
/// the first order (`Fresh::settle`). A relation's rows are only appended (deleted ones stay in place, marked), so a
/// range stays true. Ranges in an order on columns `c` are in the order on any prefix of `c` too.
///
/// A frozen relation's ranges are in its block (`Relation::known`, decision 0478 step 5c): `base` reads them there,
/// holding its part. `own` are the ranges noted since (a relation's waves while it is derived), after `base`'s.
///
/// It has no default (AD-015): a relation of no rows starts from `no_rows`, and every row appended is noted in an
/// order by its writer, so every row is in a range (`laid`, checked as the relation is frozen).
#[derive(Clone)]
pub(super) struct Sorted {
    base: Option<crate::code_rule_dsl::facts::rows::Part>,
    own: Vec<(u32, u32, Arc<[usize]>)>,
}

/// Whether the sorts past a run's own use what is known sorted (decision 0187: a wave's batch, a scan for the next
/// step's probes, an order sorted again). `RERAIL_KNOWN_SORTED=runs` (a measurement aid) keeps it to the runs
/// (decision 0180); `off`, to nothing.
pub(super) fn known_beyond_runs() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_KNOWN_SORTED").map_or(true, |v| v != "runs" && v != "off"))
}

/// Whether rows in the order on `have` are in the order on `want`: `want` is a prefix of `have`.
fn implies(have: &[usize], want: &[usize]) -> bool {
    want.len() <= have.len() && have[..want.len()] == *want
}

impl Sorted {
    /// The record of a relation of no rows yet: its writers note each row's range as they append it.
    pub(super) fn no_rows() -> Sorted {
        Sorted { base: None, own: Vec::new() }
    }
    /// Rows `0..n`, all in the order on `cols` (a source whose rows lie in an order, `Source::order`).
    pub(super) fn whole(n: u32, cols: &[usize]) -> Sorted {
        Sorted { base: None, own: if n > 0 && !cols.is_empty() { vec![(0, n, cols.into())] } else { Vec::new() } }
    }
    /// Rows `lo..hi` of `data` are in the order on `cols`: joined to the range before when it ends at `lo` in the
    /// same order and its last row is not past row `lo`.
    pub(super) fn note<D: RowData + ?Sized>(&mut self, data: &D, k: usize, cols: &[usize], lo: u32, hi: u32) {
        if hi <= lo {
            return;
        }
        debug_assert!((lo + 1..hi).all(|id| cmp_ids(data, k, cols, id - 1, id).is_le()), "rows {lo}..{hi} said sorted on {cols:?} are not");
        // Rows its block's record holds already in an order implying this one (a relation's rows stated as loaded,
        // then noted sorted whole): nothing to add.
        if self.own.is_empty()
            && let Some(p) = &self.base
            && p.rel().known().iter().any(|kn| kn.lo <= lo && hi <= kn.hi && implies(&kn.cols[..kn.ncols as usize].iter().map(|&c| usize::from(c)).collect::<Vec<_>>(), cols))
        {
            return;
        }
        // Rows recorded already (pushed one at a time, each in the relation's order) whose writer now says their
        // order: its record replaces theirs.
        while let Some(last) = self.own.last_mut() {
            if last.1 <= lo {
                break;
            }
            if last.0 >= lo {
                self.own.pop();
            } else {
                last.1 = lo;
                break;
            }
        }
        if let Some((_, end, c)) = self.own.last_mut()
            && *end == lo
            && **c == *cols
            && cmp_ids(data, k, cols, lo - 1, lo).is_le()
        {
            *end = hi;
            return;
        }
        self.own.push((lo, hi, cols.into()));
    }

    /// Rows `lo..hi` recorded as they lie, their writer having put them in no order (a device's lot it could not
    /// sort): a run on `cols` where a row falls below the one before it (AD-015, as `Laid::stated` records a loader's).
    /// Read, never sorted.
    pub(super) fn note_as_they_lie<D: RowData + ?Sized>(&mut self, data: &D, k: usize, cols: &[usize], lo: u32, hi: u32) {
        let mut r0 = lo;
        for id in lo + 1..hi {
            if cmp_ids(data, k, cols, id - 1, id).is_gt() {
                self.note(data, k, cols, r0, id);
                r0 = id;
            }
        }
        self.note(data, k, cols, r0, hi);
    }

    /// Every range, `base`'s then `own`'s, each given to `f` (lo, hi, its columns) until it says to stop.
    fn each(&self, f: &mut dyn FnMut(u32, u32, &[usize])) {
        if let Some(p) = &self.base {
            for kn in p.rel().known() {
                let mut c = [0usize; rerail_blocks::relation::MAX_KEY];
                let n = kn.ncols as usize;
                for (d, &s) in c.iter_mut().zip(&kn.cols[..n]) {
                    *d = s as usize;
                }
                f(kn.lo, kn.hi, &c[..n]);
            }
        }
        for (a, b, c) in &self.own {
            f(*a, *b, c);
        }
    }

    /// The ranges written in `part`'s relation's block (decision 0478 step 5c), and read there from now on: true when
    /// they are (they were already, or there are none), false when its block keeps others or has no room (they then
    /// stay as they were).
    pub(super) fn move_into_block(&mut self, part: &crate::code_rule_dsl::facts::rows::Part) -> bool {
        if self.own.is_empty() && self.base.as_ref().is_some_and(|b| std::ptr::eq(b.rel(), part.rel())) {
            return true;
        }
        if self.own.is_empty() && self.base.is_none() {
            return true;
        }
        let mut all: Vec<(u32, u32, Vector<u16>)> = Vec::new();
        let mut wide = false;
        self.each(&mut |a, b, c| {
            wide |= c.len() > rerail_blocks::relation::MAX_KEY;
            all.push((a, b, c.iter().map(|&x| x as u16).collect()));
        });
        if wide {
            return false;
        }
        let ranges: Vec<(u32, u32, &[u16])> = all.iter().map(|(a, b, c)| (*a, *b, &c[..])).collect();
        let written = {
            let _g = part.facts().ix.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: under its block's index lock, at the relation's freeze: nothing else writes its descriptor.
            unsafe { part.rel().try_set_known(&part.facts().block, &ranges) }
        };
        if written {
            self.base = Some(part.clone());
            self.own = Vec::new();
        }
        written
    }

    /// Whether every range is read in a block (none noted since).
    pub(super) fn in_block(&self) -> bool {
        self.own.is_empty()
    }
    /// The parts of rows `lo..hi` known to be in the order on `cols`, in row order.
    pub(super) fn within(&self, cols: &[usize], lo: u32, hi: u32) -> Vec<(u32, u32)> {
        // `RERAIL_KNOWN_SORTED=off` (a measurement aid): nothing known, every run sorted.
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_KNOWN_SORTED").is_ok_and(|v| v == "off")) {
            return Vec::new();
        }
        let mut out = Vec::new();
        self.each(&mut |a, b, c| if a < hi && b > lo && implies(c, cols) { out.push((a.max(lo), b.min(hi))) });
        out
    }
    /// The ranges of `lo..hi` whose rows lie in an order that leads `cols` but stops short of them (`(lo, hi, m)`: in
    /// the order on `cols[..m]`, `0 < m < cols.len()`, and not in the order on `cols`): a run of them sorts each group
    /// of ties on `cols[..m]` alone (`Index::run_led`). In row order.
    pub(super) fn led(&self, cols: &[usize], lo: u32, hi: u32) -> Vec<(u32, u32, usize)> {
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_KNOWN_SORTED").is_ok_and(|v| v == "off")) {
            return Vec::new();
        }
        let mut out = Vec::new();
        self.each(&mut |a, b, c| {
            let m = c.iter().zip(cols).take_while(|(x, y)| x == y).count();
            if a < hi && b > lo && m > 0 && m < cols.len() && !implies(c, cols) {
                out.push((a.max(lo), b.min(hi), m));
            }
        });
        out.sort_unstable();
        out
    }
    /// The order most of rows `lo..hi` are known to lie in (the columns of the most rows' ranges), if any: what an
    /// order not yet built takes its free columns from, so its runs read the rows where they lie.
    pub(super) fn lying(&self, lo: u32, hi: u32) -> Option<Vec<usize>> {
        let mut by: Vec<(Vec<usize>, u64)> = Vec::new();
        self.each(&mut |a, b, c| {
            let (a, b) = (a.max(lo), b.min(hi));
            if a < b {
                match by.iter_mut().find(|(x, _)| *x == c) {
                    Some((_, n)) => *n += u64::from(b - a),
                    None => by.push((c.to_vec(), u64::from(b - a))),
                }
            }
        });
        by.into_iter().max_by_key(|(_, n)| *n).map(|(c, _)| c)
    }
    /// The ranges of `lo..hi` known in an order, each with its columns, in row order: what a writer reading those
    /// rows in order carries to its own (`arrives::carried`).
    pub(super) fn ranges(&self, lo: u32, hi: u32) -> Vec<(u32, u32, Vec<usize>)> {
        let mut out = Vec::new();
        self.each(&mut |a, b, c| {
            let (a, b) = (a.max(lo), b.min(hi));
            if a < b {
                out.push((a, b, c.to_vec()));
            }
        });
        out.sort_unstable_by_key(|r| r.0);
        out
    }
    /// How rows `0..n` lie (the design "Planned Row Orders", step 4): its ranges back to back from row 0, each in its
    /// order, a range read where it begins past the last one's end. Every row is in one: a row in none, or a range of
    /// no columns, is a writer that recorded no order, and `Err` gives its rows. Each range a run of its own: two
    /// ranges in one order are two because the second's first row is below the first's last (`note` joins them where
    /// it is not), so they are never joined here (a recursion's rounds, each sorted, read as one run were not).
    pub(super) fn laid(&self, n: u32) -> std::result::Result<rerail_blocks::order::Laid, (u32, u32)> {
        let mut laid = rerail_blocks::order::Laid::no_rows();
        let mut at = 0;
        for (a, b, c) in self.ranges(0, n) {
            if b <= at {
                continue;
            }
            if a > at {
                return Err((at, a));
            }
            let order = rerail_blocks::order::Order::of_cols(&c).ok_or((at, b))?;
            laid.push(b - at, order);
            at = b;
        }
        if at < n {
            return Err((at, n));
        }
        Ok(laid)
    }
    /// The ranges of `laid`'s runs led by values, each on its value columns: what a query by columns reads (a hashed
    /// run's order holds of no column's values alone, and is none of them).
    pub(super) fn of_laid(laid: &rerail_blocks::order::Laid) -> Sorted {
        let own = laid.runs().filter(|(_, _, o)| o.by_values()).map(|(a, b, o)| (a, b, o.value_cols().collect::<Vec<usize>>().into())).collect();
        Sorted { base: None, own }
    }
    /// Pre-built value-ordered ranges (e.g. `stated_sorted` sharing one `Arc<[usize]>` across every run).
    pub(super) fn from_own(own: Vec<(u32, u32, Arc<[usize]>)>) -> Sorted {
        Sorted { base: None, own }
    }
    /// Rows known sorted, over every range.
    pub(super) fn rows(&self) -> u64 {
        let mut n = 0;
        self.each(&mut |a, b, _| n += u64::from(b - a));
        n
    }
}



/// A lab's counts of what probes read (`find_at`, every thread): [probes of a run, rows compared, fences read].
#[cfg(test)]
pub(super) mod probe_reads {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    static READS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
    /// Whether they count (a lab's counting rounds alone: counted, every compare writes one of three shared words).
    pub(in super::super) static ON: AtomicBool = AtomicBool::new(false);
    pub(in super::super) fn add(i: usize, n: u64) {
        if ON.load(Relaxed) {
            READS[i].fetch_add(n, Relaxed);
        }
    }
    /// The counts, zeroed.
    pub(in super::super) fn take() -> [u64; 3] {
        [0, 1, 2].map(|i| READS[i].swap(0, Relaxed))
    }
}

/// Rows `ra` and `rb` (their values) in an order on `cols`: the columns in turn.
#[inline]
pub(super) fn cmp_vals(cols: &[usize], ra: &[i64], rb: &[i64]) -> Ordering {
    cmp_with(cols, |c| ra[c], |c| rb[c])
}

/// `cmp_vals` over two rows' values as read (`a(c)`, `b(c)`): only the columns compared are read.
#[inline]
pub(super) fn cmp_with(cols: &[usize], a: impl Fn(usize) -> i64, b: impl Fn(usize) -> i64) -> Ordering {
    cols.iter().map(|&c| a(c).cmp(&b(c))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
}

/// The first position in `from..to` where `holds` stops holding (it holds before it, not from it), galloping on from
/// `from`: positions read grow with the log of the distance, not with `to - from`.
#[inline]
fn gallop_from(from: usize, to: usize, holds: impl Fn(usize) -> bool) -> usize {
    let (mut a, mut step) = (from, 1);
    while a + step <= to && holds(a + step - 1) {
        a += step;
        step *= 2;
    }
    rerail_blocks::order::split_at_pos(a, (a + step).min(to), holds)
}

/// Row `id` of `data` on `cols` against `key` (as long), each value read where it lies, until one differs.
#[inline]
fn cmp_key<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], key: &[i64], id: u32) -> Ordering {
    cols.iter().zip(key).map(|(&c, v)| data.value(id, k, c).cmp(v)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
}

/// Rows `a` and `b` of `data` compared on `cols` (`cmp_vals`), each value read where it lies.
#[inline]
pub(super) fn cmp_ids<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], a: u32, b: u32) -> Ordering {
    cmp_with(cols, |c| data.value(a, k, c), |c| data.value(b, k, c))
}


/// The rows the orders' runs were built of, every run of the process: [taken in place, known in the order; taken as
/// they lay, sorted within the ties of a known leading part (`Index::run_led`); sorted whole]. One add a run.
static BUILT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

thread_local! {
    /// The rows this thread put in an order (`ordered_here`).
    static ORDERED_HERE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The rows this thread has put in an order since it started: sorted (whole, or within the ties of a known leading
/// part) or merged from runs into one. A relation's close and a reader's open read it around their work, which must
/// put none in order (the classes order and dedup a head's rows as they make them).
pub(super) fn ordered_here() -> u64 {
    ORDERED_HERE.with(std::cell::Cell::get)
}

/// `n` rows put in an order on this thread (`ordered_here`). Profiled, by the site that put them in order (its file
/// and line): where a plan's sorts are, the settle's and the orders' builds alike, so a sort moved is seen moved.
#[track_caller]
pub(super) fn note_ordered(n: u64) {
    ORDERED_HERE.with(|c| c.set(c.get() + n));
    super::run_counts().rows_ordered.fetch_add(n, AtomicOrdering::Relaxed);
    if crate::code_rule_dsl::prof::on() {
        let at = std::panic::Location::caller();
        crate::code_rule_dsl::prof::count("rows put in order, every site", n as usize);
        crate::code_rule_dsl::prof::count_named_args(format_args!("rows put in order at {}:{}", at.file().rsplit('/').next().unwrap_or(""), at.line()), n as usize);
    }
}

/// `BUILT`'s counts, since the last take, which zeroes them.
pub fn take_built() -> [u64; 3] {
    [0, 1, 2].map(|i| BUILT[i].swap(0, AtomicOrdering::Relaxed))
}

/// An order on the columns `cols` (every key set it answers is a prefix of them).
pub(super) struct Index {
    pub(super) cols: Vector<usize>,
    /// The runs, oldest first, each with the wave whose rows it holds (0: of no wave's delta).
    runs: Vec<(Arc<Run>, u32)>,
    /// Runs read past the first by probes since the last merge.
    rent: AtomicU64,
    /// The leading columns its runs keep their ids' prints of (`Run::prints`), 0 for none: a probe whose key holds them
    /// finds its rows by their prints (`rerail_blocks::order::within`).
    printed: usize,
    /// The key columns its lead hashes (`HASH_COL`, `HashLed`), 0 for an order on its columns alone: `cols` are then
    /// `HASH_COL`, those key columns, then the rest.
    hashed: usize,
    /// A hash-led order's lead by row id (`row_hash`): each row's key hash, made once when its row is ordered
    /// (`hashes_to`), read by every sort, merge and search of it (`HashLed`). Empty for an order on its columns alone.
    hashes: Vector<u32>,
}

impl Clone for Index {
    fn clone(&self) -> Index {
        Index { cols: self.cols.clone(), runs: self.runs.clone(), rent: AtomicU64::new(0), printed: self.printed, hashed: self.hashed, hashes: self.hashes.clone() }
    }
}

/// A hash-led order's lead (`Index::hashed`): a column no row has, its value a row's key's hash (`HashLed`). Out of
/// every row's bounds, so a reader that takes it for a column of the rows fails where it reads it.
pub(super) const HASH_COL: usize = 1 << 30;

/// A key's hash as a hash-led order's lead: the high 32 bits of `sorted_hash::hash_key` (the one key hash every index
/// and kernel uses). 32 bits order the keys well enough: keys sharing them are ordered by their columns, which follow.
#[inline]
fn row_hash(key: impl IntoIterator<Item = i64>) -> u32 {
    // bits: a hash's high half
    (super::sorted_hash::hash_key(key) >> 32) as u32
}

/// Rows read with a hash-led order's lead (`HASH_COL`): the hash of their key columns `key` (`row_hash`), held a
/// row (`hashes`, by row id), every other column the row's.
struct HashLed<'a, D: ?Sized> {
    data: &'a D,
    key: &'a [usize],
    hashes: &'a [u32],
}

impl<D: RowData + ?Sized> RowData for HashLed<'_, D> {
    #[inline]
    fn row(&self, id: u32, k: usize) -> Row {
        self.data.row(id, k)
    }
    #[inline]
    fn value(&self, id: u32, k: usize, c: usize) -> i64 {
        if c == HASH_COL {
            return i64::from(match self.hashes.get(id as usize) {
                Some(&h) => h,
                None => row_hash(self.key.iter().map(|&x| self.data.value(id, k, x))),
            });
        }
        self.data.value(id, k, c)
    }
    fn home(&self) -> Option<Home> {
        self.data.home()
    }
    fn lies_in(&self, facts: &Arc<Facts>) -> bool {
        self.data.lies_in(facts)
    }
}

/// Rows `a` and `b` in the order on `cols` (`cmp_vals`), then by id (so a sort is the same whatever order it came in).
/// A merge gallops (`Run::galloped`) where one run has under 1/`GALLOP` of the other's ids.
const GALLOP: usize = 16;
/// `RERAIL_GALLOP=off`: every merge walks both runs, as before (to compare).
fn gallop_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| !matches!(std::env::var("RERAIL_GALLOP").as_deref(), Ok("off")))
}

#[inline]
fn cmp_rows<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], a: u32, b: u32) -> Ordering {
    cmp_ids(data, k, cols, a, b).then_with(|| a.cmp(&b))
}

/// A run given to its relation's block (`Relation::try_add_order`): its rows listed or a range, its fences and prints,
/// each a chunk of the block.
pub(super) struct GivenRun(pub(super) rerail_blocks::relation::GivenOrder);

impl GivenRun {
    /// The run again, its chunks its own (no directory took them).
    pub(super) fn into_run(self, facts: &std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, life: crate::code_rule_dsl::facts::rows::Life) -> Run {
        use rerail_blocks::relation::{GivenOrder, OrderRows};
        let GivenOrder { rows, fences, prints } = self.0;
        let ids = match rows {
            OrderRows::Range(lo, hi) => Ids::Rows(lo, hi),
            OrderRows::Listed(g) => Ids::List(crate::code_rule_dsl::facts::rows::from_chunk(facts, life, g)),
        };
        Run { ids, fences: crate::code_rule_dsl::facts::rows::from_chunk(facts, life, fences), prints: crate::code_rule_dsl::facts::rows::from_chunk(facts, life, prints) }
    }
}

impl Run {
    /// Its arrays handed on to `facts`' block, where they lie (decision 0478 step 5b), or itself (boxed: it is the
    /// larger) when any lies elsewhere or is not its own.
    pub(super) fn give(self, facts: &std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>) -> Result<GivenRun, Box<Run>> {
        let ids_ok = match &self.ids {
            Ids::List(v) => v.can_give(facts),
            Ids::Rows(..) => true,
        };
        if !(ids_ok && self.fences.can_give(facts) && self.prints.can_give(facts)) {
            return Err(Box::new(self));
        }
        fn take<T: rerail_blocks::Pod>(v: rerail_blocks::vector::Vector<T>, facts: &std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>) -> rerail_blocks::relation::Given {
            v.into_chunk(facts).unwrap_or_else(|_| unreachable!("checked"))
        }
        use rerail_blocks::relation::{GivenOrder, OrderRows};
        let Run { ids, fences, prints } = self;
        let rows = match ids {
            Ids::List(v) => OrderRows::Listed(take(v, facts)),
            Ids::Rows(lo, hi) => OrderRows::Range(lo, hi),
        };
        Ok(GivenRun(GivenOrder { rows, fences: take(fences, facts), prints: take(prints, facts) }))
    }

    /// The run order `i` of `owner`'s relation's directory is, read where it lies (borrowed: `rows::shared`).
    ///
    /// # Safety
    /// Order `i` is built in `owner`'s relation's directory, which `owner` keeps.
    pub(super) unsafe fn in_block(owner: &crate::code_rule_dsl::facts::rows::Part, i: usize) -> Run {
        use rerail_blocks::relation::ORDER_ROWS;
        let block = &owner.facts().block;
        let ix = owner.rel().index_at(i);
        let at = |p: *const u8| block.offset_of(p);
        // SAFETY: the caller's: each span is written in `owner`'s block, which its relation keeps.
        unsafe {
            let ids = if ix.ordered == ORDER_ROWS {
                Ids::Rows((ix.mask >> 32) as u32, (ix.mask & 0xffff_ffff) as u32) // bits: a mask's two row numbers
            } else {
                Ids::List(crate::code_rule_dsl::facts::rows::shared(owner, at(ix.rows.as_ptr().cast()), ix.rows.len()))
            };
            let span = |len: usize, p: *const u8| if len == 0 { 0 } else { at(p) };
            Run {
                ids,
                fences: crate::code_rule_dsl::facts::rows::shared(owner, span(ix.fences.len(), ix.fences.as_ptr().cast()), ix.fences.len()),
                prints: crate::code_rule_dsl::facts::rows::shared(owner, span(ix.prints.len(), ix.prints.as_ptr().cast()), ix.prints.len()),
            }
        }
    }

    /// Whether its ids are read where its relation's directory keeps them (`in_block`).
    fn in_place_of_block(&self) -> bool {
        match &self.ids {
            Ids::List(v) => v.is_shared(),
            Ids::Rows(..) => self.fences.is_shared() || self.fences.is_empty(),
        }
    }

    fn fenced<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], ids: Ids) -> Run {
        let home = data.home();
        let fences = match cols.first() {
            Some(&lead) => crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), ids.iter().step_by(FENCE).map(|id| data.value(id, k, lead))),
            None => crate::code_rule_dsl::facts::rows::vector_in(None, 0),
        };
        Run { ids, fences, prints: crate::code_rule_dsl::facts::rows::vector_in(None, 0) }
    }

    /// The rows `lo..hi`, known to be in the order on `cols` (`Sorted`): no sort and no list of ids.
    fn in_place<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], lo: u32, hi: u32) -> Run {
        Run::fenced(data, k, cols, Ids::Rows(lo, hi))
    }

    /// This run with its ids' key prints (an order probed by whole keys): one row read an id.
    fn printed<D: RowData + ?Sized>(mut self, data: &D, k: usize, cols: &[usize]) -> Run {
        self.prints = crate::code_rule_dsl::facts::rows::collect_in(data.home().as_ref(), self.ids.iter().map(|id| print_vals(cols.iter().map(|&c| data.value(id, k, c)))));
        self
    }

    /// The ids of `ids` sorted by `cols` (then id), with their first two values held beside them while they sort
    /// (`sort_keyed`).
    fn of<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], ids: impl IntoIterator<Item = u32>) -> Run {
        let home = data.home();
        let mut ids = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), ids);
        sort_keyed(&mut ids, cols.len(), |id, i| data.value(id, k, cols[i]), |a, b| cmp_rows(data, k, cols, a, b));
        Run::fenced(data, k, cols, Ids::List(ids))
    }

    /// The ids whose first `key.len()` columns of `cols` hold `key` (its prints, where it keeps them, of the first
    /// `printed`).
    #[inline]
    fn find<D: RowData + ?Sized>(&self, data: &D, k: usize, cols: &[usize], printed: usize, key: &[i64]) -> Part<'_> {
        // No columns: every row (a relation of no columns holds one row at most).
        if key.is_empty() {
            return self.ids.part(0, self.ids.len());
        }
        // The order's one search (`rerail_blocks::order::find`): the fences, then the prints or a bisection.
        let (s, e) = rerail_blocks::order::find(self.ids.len(), &self.fences, &self.prints, printed, key, |i, m| cmp_key(data, k, &cols[..m], &key[..m], self.ids.get(i)));
        self.ids.part(s, e)
    }

    /// `find`, from where the last key of a sequence was found (`hint`, a position in this run, set past this key's
    /// ids): the fences are searched galloping from there, either way, so a key near the last one (a sorted
    /// batch of keys, decision 0112) reads only what is near, and a far one costs about a search from scratch.
    #[inline]
    fn find_at<D: RowData + ?Sized>(&self, data: &D, k: usize, cols: &[usize], printed: usize, key: &[i64], hint: &mut u32) -> Part<'_> {
        let Some(&lead) = key.first() else { return self.ids.part(0, self.ids.len()) };
        let n = self.ids.len();
        let cmp = |i: usize, m: usize| -> Ordering {
            #[cfg(test)]
            probe_reads::add(1, 1);
            cmp_key(data, k, &cols[..m], &key[..m], self.ids.get(i))
        };
        #[cfg(test)]
        probe_reads::add(0, 1);
        let (lo, hi) = {
            #[cfg(test)]
            let counted = probe_reads::ON.load(AtomicOrdering::Relaxed);
            #[cfg(not(test))]
            let counted = false;
            let (a, b) = if counted {
                #[cfg(test)]
                {
                    let a = gallop(&self.fences, (*hint as usize / FENCE).min(self.fences.len()), |&f| { probe_reads::add(2, 1); f < lead });
                    let b = a + gallop(&self.fences[a..], 0, |&f| { probe_reads::add(2, 1); f == lead });
                    (a, b)
                }
                #[cfg(not(test))]
                unreachable!()
            } else {
                let a = rerail_blocks::order::gallop_i64(&self.fences, (*hint as usize / FENCE).min(self.fences.len()), lead);
                let b = if a >= self.fences.len() || self.fences[a] != lead {
                    a
                } else if a + 1 >= self.fences.len() || self.fences[a + 1] != lead {
                    a + 1
                } else {
                    a + 2 + rerail_blocks::order::upper_bound_i64(&self.fences[a + 2..], lead)
                };
                (a, b)
            };
            (a.saturating_sub(1) * FENCE, (b * FENCE).min(n))
        };
        // A leading value's span can hold thousands of ids (dead code's import_start by module), and a scan of its
        // prints reads them all. A sorted batch's key whose id before the hint is below it (one row read) gallops on
        // from the hint; the same key again (an aggregate's probe for each of its group's rows) gallops back and on
        // from it; a key of a span past `LONG` ids is bisected. Each reads rows about the log of its distance. From
        // the span's start, each key's prints were scanned past every key's before it: import_last's aggregate probe,
        // 25 G of dead code on `all`.
        const LONG: usize = 8 * FENCE;
        let (m, h) = (key.len(), *hint as usize);
        let before = if h > lo && h <= hi { Some(cmp(h - 1, m)) } else { None };
        let (s, e) = match before {
            Some(Ordering::Less) => {
                let s = gallop_from(h, hi, |i| cmp(i, m) == Ordering::Less);
                (s, gallop_from(s, hi, |i| cmp(i, m) == Ordering::Equal))
            }
            Some(Ordering::Equal) => {
                let (mut a, mut step) = (h - 1, 1);
                while a >= lo + step && cmp(a - step, m) == Ordering::Equal {
                    a -= step;
                    step *= 2;
                }
                let s = rerail_blocks::order::split_at_pos(if a >= lo + step { a - step } else { lo }, a, |i| cmp(i, m) == Ordering::Less);
                (s, gallop_from(h, hi, |i| cmp(i, m) == Ordering::Equal))
            }
            _ if hi - lo > LONG => {
                let s = rerail_blocks::order::split_at_pos(lo, hi, |i| cmp(i, m) == Ordering::Less);
                (s, gallop_from(s, hi, |i| cmp(i, m) == Ordering::Equal))
            }
            _ => rerail_blocks::order::within(lo, hi, &self.prints, printed, key, cmp),
        };
        // Past the key's ids, or where it would be: the next key of a sorted batch is after it.
        *hint = if s < e { e } else { s } as u32;
        self.ids.part(s, e)
    }

    /// Sets `held[i]` when a live id (`live`) holds row `order[i]` of `rows` (flat, `k` columns each): `order` lists
    /// distinct rows sorted as this run is (`cmp_vals`), so each row's search starts where the last one's ended. Its
    /// block is found by the fences (leading values, inline); within it the search gallops, so rows near each other in the order read few rows of `data`.
    fn held_sorted<D: RowData + ?Sized, R: RowData + ?Sized>(&self, data: &D, k: usize, cols: &[usize], rows: &R, order: &[u32], live: &impl Fn(u32) -> bool, held: &mut [bool]) {
        let n = self.ids.len();
        let Some(&lead) = cols.first() else {
            // No columns: one row at most, held when a live id is.
            if self.ids.iter().any(live) {
                held.iter_mut().for_each(|h| *h = true);
            }
            return;
        };
        let mut at = 0;
        for (i, &q) in order.iter().enumerate() {
            if at >= n {
                break;
            }
            if held[i] {
                continue;
            }
            let row = rows.row(q, k);
            let cmp = |id: u32| -> Ordering { cmp_with(cols, |c| data.value(id, k, c), |c| row[c]) };
            // The first id at or past the row is past the block before the first fence at or past its leading value.
            let v = row[lead];
            let from = at / FENCE;
            let f = from + self.fences[from..].partition_point(|&x| x < v);
            let start = at.max(f.saturating_sub(1) * FENCE);
            let mut bound = 1;
            while start + bound <= n && cmp(self.ids.get(start + bound - 1)).is_lt() {
                bound *= 2;
            }
            let lo = if bound > 1 { start + bound / 2 } else { start };
            let hi = (start + bound - 1).min(n);
            let p = split_at_pos(lo, hi, |j| cmp(self.ids.get(j)).is_lt());
            at = p;
            held[i] = (p..n).map(|j| self.ids.get(j)).take_while(|&id| cmp(id).is_eq()).any(live);
        }
    }

    /// Runs of rows in place that meet in order (`Index::joined_in_place`) as one: rows `lo..hi`, their prints joined
    /// (where each has them), its fences made once; the run `merge` makes of them two at a time.
    fn rows_joined<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], runs: &[Arc<Run>]) -> Run {
        let lo = match runs[0].ids { Ids::Rows(lo, _) => lo, Ids::List(_) => unreachable!("runs of rows in place") };
        let hi = match runs[runs.len() - 1].ids { Ids::Rows(_, hi) => hi, Ids::List(_) => unreachable!("runs of rows in place") };
        let home = data.home();
        let prints = if runs.iter().all(|r| !r.prints.is_empty()) {
            let mut v = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), runs.iter().map(|r| r.prints.len()).sum());
            for r in runs {
                // The runs' prints joined into the joined run's (an index written where it is computed)
                v.extend_from_slice(&r.prints);
            }
            v
        } else {
            crate::code_rule_dsl::facts::rows::vector_in(None, 0)
        };
        Run { prints, ..Run::fenced(data, k, cols, Ids::Rows(lo, hi)) }
    }

    /// Two runs as one. Two runs of rows in place that meet, the first's last row not past the second's first, are
    /// one run of rows in place (decision 0180): their prints joined, no ids listed.
    fn merge<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], a: &Run, b: &Run) -> Run {
        if let (Ids::Rows(_, ahi), Ids::Rows(blo, _)) = (&a.ids, &b.ids) {
            let (first, second) = if ahi == blo { (a, b) } else { (b, a) };
            if let (Ids::Rows(lo, mid), Ids::Rows(mid2, hi)) = (&first.ids, &second.ids)
                && mid == mid2
                && (lo == mid || mid2 == hi || cmp_ids(data, k, cols, mid - 1, *mid).is_le())
            {
                let home = data.home();
                let joined = |a: &[_], b: &[_]| {
                    let mut v = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), a.len() + b.len());
                    // Two runs' prints joined into the merged run's (an index written where it is computed)
                    v.extend_from_slice(a);
                    // As the line above
                    v.extend_from_slice(b);
                    v
                };
                let prints = if !first.prints.is_empty() && !second.prints.is_empty() { joined(&first.prints, &second.prints) } else { crate::code_rule_dsl::facts::rows::vector_in(None, 0) };
                let ids = Ids::Rows(*lo, *hi);
                return Run { prints, ..Run::fenced(data, k, cols, ids) };
            }
        }
        let (an, bn) = (a.ids.len(), b.ids.len());
        note_ordered((an + bn) as u64);
        // A small run into a large one (a maintained relation's few new rows into its kept ones): each small id is
        // placed by a binary search, and the large run's stretches between are copied whole. The same order as the
        // merge below (both are total, ties by id), at m log n row comparisons, not n + m.
        if gallop_on() && an.min(bn) * GALLOP < an.max(bn) {
            return if an >= bn { Run::galloped(data, k, cols, a, b) } else { Run::galloped(data, k, cols, b, a) };
        }
        Run::walked(data, k, cols, a, b)
    }

    /// `merge` by walking both runs, a row comparison per id.
    fn walked<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], a: &Run, b: &Run) -> Run {
        let (an, bn) = (a.ids.len(), b.ids.len());
        let home = data.home();
        let mut ids = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), an + bn);
        let printed = !a.prints.is_empty() && !b.prints.is_empty();
        let mut prints = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), if printed { an + bn } else { 0 });
        let (mut i, mut j) = (0, 0);
        while i < an && j < bn {
            let (x, y) = (a.ids.get(i), b.ids.get(j));
            if cmp_rows(data, k, cols, x, y).is_le() {
                ids.push(x);
                if printed { prints.push(a.prints[i]); }
                i += 1;
            } else {
                ids.push(y);
                if printed { prints.push(b.prints[j]); }
                j += 1;
            }
        }
        ids.extend((i..an).map(|p| a.ids.get(p)));
        ids.extend((j..bn).map(|p| b.ids.get(p)));
        if printed {
            prints.extend_from_slice(&a.prints[i..]);
            prints.extend_from_slice(&b.prints[j..]);
        }
        Run { prints, ..Run::fenced(data, k, cols, Ids::List(ids)) }
    }

    /// `merge` of a small run into a large one: each of `small`'s ids at the first place in `large` whose id
    /// orders after it, found by a binary search from the last place; `large`'s ids between are copied in stretches.
    fn galloped<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], large: &Run, small: &Run) -> Run {
        let (ln, sn) = (large.ids.len(), small.ids.len());
        let printed = !large.prints.is_empty() && !small.prints.is_empty();
        let home = data.home();
        let mut ids = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), ln + sn);
        let mut prints = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), if printed { ln + sn } else { 0 });
        // Whether `large`'s position `p` orders before `small`'s `q` (the merge's test).
        let before = |p: usize, q: usize| {
            cmp_rows(data, k, cols, large.ids.get(p), small.ids.get(q)).is_le()
        };
        let copy = |ids: &mut rerail_blocks::vector::Vector<u32>, prints: &mut rerail_blocks::vector::Vector<u8>, s: usize, e: usize| {
            match &large.ids {
                Ids::List(v) => ids.extend_from_slice(&v[s..e]),
                Ids::Rows(lo, _) => ids.extend(lo + s as u32..lo + e as u32),
            }
            if printed { prints.extend_from_slice(&large.prints[s..e]); }
        };
        let mut at = 0;
        for q in 0..sn {
            let (mut lo, mut hi) = (at, ln);
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if before(mid, q) { lo = mid + 1 } else { hi = mid }
            }
            copy(&mut ids, &mut prints, at, lo);
            ids.push(small.ids.get(q));
            if printed { prints.push(small.prints[q]); }
            at = lo;
        }
        copy(&mut ids, &mut prints, at, ln);
        Run { prints, ..Run::fenced(data, k, cols, Ids::List(ids)) }
    }

    /// Calls `f` on each group of ids equal on the first `m` columns of `cols`, in order. Where its prints are of
    /// those `m` columns (`printed`, its order's `Index::printed`), two ids whose prints differ differ on them: their
    /// rows are read only where the prints agree (a print is its values', so equal keys print alike). Stops where `f`
    /// answers `false`.
    fn each_group<D: RowData + ?Sized>(&self, data: &D, k: usize, cols: &[usize], m: usize, printed: usize, mut f: impl FnMut(Part<'_>) -> bool) {
        let prints = (printed == m && self.prints.len() == self.ids.len()).then_some(&self.prints[..]);
        let same = |pa: usize, pb: usize, a: u32, b: u32| prints.is_none_or(|p| p[pa] == p[pb]) && cols[..m].iter().all(|&c| data.value(a, k, c) == data.value(b, k, c));
        let (n, mut at) = (self.ids.len(), 0);
        while at < n {
            let mut end = at + 1;
            while end < n && same(at, end, self.ids.get(at), self.ids.get(end)) {
                end += 1;
            }
            if !f(self.ids.part(at, end)) {
                return;
            }
            at = end;
        }
    }
}

/// A key's candidate ids: its range of each run that holds it (the first few inline, so a probe allocates nothing).
#[derive(Clone, Default)]
pub(super) struct Found<'a> {
    first: [Part<'a>; 3],
    n: usize,
    rest: Vec<Part<'a>>,
    len: usize,
}

impl<'a> Found<'a> {
    pub(super) fn add(&mut self, s: Part<'a>) {
        self.len += s.len();
        if self.n < self.first.len() {
            self.first[self.n] = s;
        } else {
            self.rest.push(s);
        }
        self.n += 1;
    }
    /// Its ids, over every run.
    pub(super) fn len(&self) -> usize {
        self.len
    }
    /// Its ranges, one a run.
    pub(super) fn parts(&self) -> impl Iterator<Item = Part<'a>> + '_ {
        self.first[..self.n.min(self.first.len())].iter().copied().chain(self.rest.iter().copied())
    }
    /// Its `i`th id, over every run in order (`i` under `len`): a walk samples candidates by position (decision 0236).
    pub(super) fn nth(&self, mut i: usize) -> u32 {
        for p in self.parts() {
            if i < p.len() {
                return match p { Part::Ids(v) => v[i], Part::Rows(lo, _) => lo + i as u32 };
            }
            i -= p.len();
        }
        panic!("a position past the found ids")
    }
    /// Its ids whose column `c` lies between `lo` and `hi`, each run's part narrowed (`Part::within`): found in an
    /// order whose column after the key's is `c`.
    pub(super) fn within<D: RowData + ?Sized>(&self, data: &D, k: usize, c: usize, lo: End, hi: End) -> Found<'a> {
        let mut out = Found::default();
        for p in self.parts() {
            let q = p.within(data, k, c, lo, hi);
            if !q.is_empty() {
                out.add(q);
            }
        }
        out
    }
    /// Its ids, over every run.
    pub(super) fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.parts().flat_map(Part::iter)
    }
}


thread_local! {
    /// How deep this thread is in builds other jobs of the pool may wait for (`inline`).
    static INLINE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Runs `f` with this thread's sorts and merges kept on it, off the pool: for a build other jobs may wait for (a
/// derived input's lazy order, `Csr::runs`, made inside its `OnceLock`). A wait for the pool's jobs runs the pool's
/// other jobs on the waiting thread (`threads::scope`); one that probes the same order then waits for the build on
/// the build's own stack, and never returns. hogql's cold runs hung so on a busy host: a join's morsel made an order
/// with a sort on the pool, and its wait ran another morsel of the join.
pub(super) fn inline<R>(f: impl FnOnce() -> R) -> R {
    struct Out;
    impl Drop for Out {
        fn drop(&mut self) {
            INLINE.with(|c| c.set(c.get() - 1));
        }
    }
    INLINE.with(|c| c.set(c.get() + 1));
    let _out = Out;
    f()
}

/// Whether a sort or merge here may go on the pool: more than one thread, and not inside an `inline` build.
fn on_pool() -> bool {
    crate::threads::max() > 1 && INLINE.with(|c| c.get() == 0)
}

/// What a sort or a merge works in: its keys and its merge's second buffer, in the run's blocks (`Vector`,
/// decision 0353: a join's scratch is the run's memory, not the heap's), or a caller's vector it sorts in place.
pub(super) trait Scratch<T: Copy>: std::ops::DerefMut<Target = [T]> + Sized {
    /// `n` items, each `v`.
    fn filled(n: usize, v: T) -> Self;
}

impl<T: Copy> Scratch<T> for Vec<T> {
    fn filled(n: usize, v: T) -> Self {
        vec![v; n]
    }
}

impl<T: rerail_blocks::Pod + Copy> Scratch<T> for Vector<T> {
    fn filled(n: usize, v: T) -> Self {
        let mut b = crate::code_rule_dsl::facts::rows::vector_in(None, n);
        b.resize(n, v);
        b
    }
}

/// `v`, sorted pieces one after another (`bounds`: each piece's start, then the end), merged into one sorted
/// sequence: adjacent pieces two at a time, a pass at a time, through one buffer of `v`'s length, `le(a, b)` saying
/// `a` may come before `b` (ties keep the left piece's first). Each item moves about log(pieces) times; one piece
/// moves nothing (decision 0187: rows known sorted are merged, not sorted again). From `PAR_ROWS` items, on the pool
/// (`merge_pieces_par`).
pub(super) fn merge_pieces<T: Copy + Send + Sync, V: Scratch<T>>(v: &mut V, bounds: Vector<usize>, le: impl Fn(T, T) -> bool + Sync) {
    let mut bounds = joined(v, bounds, &le);
    if v.len() >= PAR_ROWS && on_pool() {
        return merge_pieces_par(v, bounds, le);
    }
    if bounds.len() <= 2 || v.is_empty() {
        return;
    }
    let mut buf = V::filled(v.len(), v[0]);
    while bounds.len() > 2 {
        let mut next = rerail_blocks::vector![0];
        let mut p = 0;
        let mut o = 0;
        while p + 1 < bounds.len() {
            let (a, b) = (bounds[p], bounds[p + 1]);
            let c = if p + 2 < bounds.len() { bounds[p + 2] } else { b };
            let (mut i, mut j) = (a, b);
            while i < b && j < c {
                if le(v[i], v[j]) { buf[o] = v[i]; i += 1 } else { buf[o] = v[j]; j += 1 }
                o += 1;
            }
            buf[o..o + b - i].copy_from_slice(&v[i..b]);
            o += b - i;
            buf[o..o + c - j].copy_from_slice(&v[j..c]);
            o += c - j;
            next.push(c);
            p += 2;
        }
        std::mem::swap(v, &mut buf);
        bounds = next;
    }
}

/// `bounds` (pieces of `v`, each in order) less each piece's start where the piece before it ends at or below its first
/// item (`le`): the two are in order as they lie, one piece. A comparison a piece: pieces that come in order (a
/// document's rows after another's, AD-015) move and compare nothing in the merge.
fn joined<T: Copy, V: Scratch<T>>(v: &V, bounds: Vector<usize>, le: &impl Fn(T, T) -> bool) -> Vector<usize> {
    let n = v.len();
    let mut out = rerail_blocks::vector![];
    for (i, &b) in bounds.iter().enumerate() {
        let inner = i > 0 && i + 1 < bounds.len() && b > 0 && b < n;
        if inner && le(v[b - 1], v[b]) {
            continue;
        }
        out.push(b);
    }
    out
}

/// From this many items a sort or a merge of pieces runs on the pool (decision 0294); below it, a job costs more
/// than it saves.
pub(super) const PAR_ROWS: usize = 1 << 16;

/// The parts a level of a merge, or a sort, is cut into for each of the pool's threads.
const PARTS_PER_THREAD: usize = 4;

/// The fewest items a merge's part puts out: smaller pieces merge whole, a job each.
const PART_LEAST: usize = 1 << 13;

/// How many of `x`'s items are among the first `t` a merge of `x` and `y` puts out, where a tie takes `x`'s first
/// (merge path): the least `i` whose `x[i]` does not go before `y[t - i - 1]`.
fn co_rank<T: Copy>(x: &[T], y: &[T], t: usize, le: &impl Fn(T, T) -> bool) -> usize {
    let (mut lo, mut hi) = (t.saturating_sub(y.len()), t.min(x.len()));
    while lo < hi {
        let i = (lo + hi) / 2;
        let j = t - i;
        if j > 0 && le(x[i], y[j - 1]) { lo = i + 1 } else { hi = i }
    }
    lo
}

/// `merge_pieces` on the pool (decision 0294): each level's merges cut into parts by their outputs' places, each
/// part's inputs found by where its first and last outputs come from (`co_rank`), so a level spreads over the
/// threads whatever its pieces' sizes, its last one merge as well. The same order as one thread's.
fn merge_pieces_par<T: Copy + Send + Sync, V: Scratch<T>>(v: &mut V, mut bounds: Vector<usize>, le: impl Fn(T, T) -> bool + Sync) {
    let n = v.len();
    if bounds.len() <= 2 || n == 0 {
        return;
    }
    let all = crate::threads::max() * PARTS_PER_THREAD;
    let mut buf = V::filled(n, v[0]);
    while bounds.len() > 2 {
        // (a, b, c, t0, t1): pieces `a..b` and `b..c` merged, its outputs `t0..t1` (from `a`), in output order.
        let mut parts: Vec<(usize, usize, usize, usize, usize)> = Vec::new();
        let mut next = rerail_blocks::vector![0];
        let mut p = 0;
        while p + 1 < bounds.len() {
            let (a, b) = (bounds[p], bounds[p + 1]);
            let c = if p + 2 < bounds.len() { bounds[p + 2] } else { b };
            let k = ((c - a) * all).div_ceil(n.max(1)).min((c - a) / PART_LEAST).max(1);
            parts.extend((0..k).map(|q| (a, b, c, (c - a) * q / k, (c - a) * (q + 1) / k)));
            next.push(c);
            p += 2;
        }
        let (src, le) = (&v[..], &le);
        let mut rest: &mut [T] = &mut buf[..];
        crate::threads::scope(|jobs| {
            for &(a, b, c, t0, t1) in &parts {
                let (out, tail) = std::mem::take(&mut rest).split_at_mut(t1 - t0);
                rest = tail;
                jobs.spawn("a merge's part", move |_| {
                    let (x, y) = (&src[a..b], &src[b..c]);
                    let (mut i, i1) = (co_rank(x, y, t0, le), co_rank(x, y, t1, le));
                    let (mut j, j1) = (t0 - i, t1 - i1);
                    for o in out.iter_mut() {
                        if i < i1 && (j >= j1 || le(x[i], y[j])) { *o = x[i]; i += 1 } else { *o = y[j]; j += 1 }
                    }
                });
            }
        });
        std::mem::swap(v, &mut buf);
        bounds = next;
    }
}

/// Sort a slice of packed unsigned `u64` keys with known active bit width (`total_bits <= 64`):
/// uses `rerail_ukl_lanes::wide_ops::try_radix_sort_u64_bits` (O(n) presorted fast-exit +
/// fused-histogram 11-bit LSD radix sort) for unsorted runs ≥ 2048, falling back to `sort_unstable`
/// for short or nearly-sorted slices.
#[inline]
fn sort_u64_slice(slice: &mut [u64], total_bits: u32) {
    if slice.len() >= 2048 {
        let mut scratch: Vec<u64> = Vec::with_capacity(slice.len());
        if rerail_ukl_lanes::wide_ops::try_radix_sort_u64_bits(slice, scratch.spare_capacity_mut(), total_bits) {
            return;
        }
    }
    slice.sort_unstable();
}

/// Parallel bit-width-aware packed `u64` sort (uses radix sort on each partition, then merges).
fn sort_u64_par<V: Scratch<u64>>(v: &mut V, total_bits: u32) {
    let n = v.len();
    let threads = crate::threads::max();
    if n < PAR_ROWS || !on_pool() {
        sort_u64_slice(v, total_bits);
        return;
    }
    let size = n.div_ceil(threads * PARTS_PER_THREAD).max(PAR_ROWS / PARTS_PER_THREAD);
    crate::threads::scope(|jobs| {
        for part in v.chunks_mut(size) {
            jobs.spawn("a sort's part", move |_| sort_u64_slice(part, total_bits));
        }
    });
    let bounds: Vector<usize> = (0..n).step_by(size).chain(std::iter::once(n)).collect();
    merge_pieces(v, bounds, |a, b| a <= b);
}

/// Sort a slice of packed 128-bit keys `[hi, lo]` with known active bit width (`total_bits <= 128`).
#[inline]
fn sort_u128_slice(slice: &mut [[u64; 2]], total_bits: u32) {
    if slice.len() >= 2048 {
        let mut scratch: Vec<[u64; 2]> = Vec::with_capacity(slice.len());
        if rerail_ukl_lanes::wide_ops::try_radix_sort_u128_bits(slice, scratch.spare_capacity_mut(), total_bits) {
            return;
        }
    }
    slice.sort_unstable();
}

/// Parallel bit-width-aware packed 128-bit `[u64; 2]` sort.
fn sort_u128_par<V: Scratch<[u64; 2]>>(v: &mut V, total_bits: u32) {
    let n = v.len();
    let threads = crate::threads::max();
    if n < PAR_ROWS || !on_pool() {
        sort_u128_slice(v, total_bits);
        return;
    }
    let size = n.div_ceil(threads * PARTS_PER_THREAD).max(PAR_ROWS / PARTS_PER_THREAD);
    crate::threads::scope(|jobs| {
        for part in v.chunks_mut(size) {
            jobs.spawn("a sort's part", move |_| sort_u128_slice(part, total_bits));
        }
    });
    let bounds: Vector<usize> = (0..n).step_by(size).chain(std::iter::once(n)).collect();
    merge_pieces(v, bounds, |a, b| a <= b);
}

/// `v.sort_unstable()`, on the pool from `PAR_ROWS` items (decision 0294): parts sorted at once, then merged
/// (`merge_pieces`). Distinct keys (the packed sorts' hold their id) come out as one thread sorts them.
fn sort_unstable_par<T: Ord + Copy + Send + Sync, V: Scratch<T>>(v: &mut V) {
    let n = v.len();
    let threads = crate::threads::max();
    if n < PAR_ROWS || !on_pool() {
        v.sort_unstable();
        return;
    }
    let size = n.div_ceil(threads * PARTS_PER_THREAD).max(PAR_ROWS / PARTS_PER_THREAD);
    crate::threads::scope(|jobs| {
        for part in v.chunks_mut(size) {
            jobs.spawn("a sort's part", move |_| part.sort_unstable());
        }
    });
    let bounds: Vector<usize> = (0..n).step_by(size).chain(std::iter::once(n)).collect();
    merge_pieces(v, bounds, |a, b| a <= b);
}

/// `v` sorted, where the pieces `known` (position ranges, in order) are sorted already: the stretches between them
/// sorted by `sort` (each alone), then every piece merged (`merge_pieces`). The positions taken as known.
pub(super) fn sort_pieces<V: Scratch<u32>>(v: &mut V, known: &[(usize, usize)], mut sort: impl FnMut(&mut [u32]), le: impl Fn(u32, u32) -> bool + Sync) -> usize {
    let n = v.len();
    let mut bounds = rerail_blocks::vector![0];
    let (mut at, mut taken) = (0, 0);
    for &(a, b) in known {
        let (a, b) = (a.max(at), b.min(n));
        if a >= b {
            continue;
        }
        if at < a {
            sort(&mut v[at..a]);
            bounds.push(a);
        }
        bounds.push(b);
        taken += b - a;
        at = b;
    }
    if at < n {
        sort(&mut v[at..n]);
        bounds.push(n);
    }
    bounds.dedup();
    if bounds.last() != Some(&n) {
        bounds.push(n);
    }
    merge_pieces(v, bounds, le);
    taken
}

/// Runs an order's probes keep their place in (`Index::find_at`); past them, a run is searched from scratch.
pub(super) const HINTS: usize = 8;

/// `ids` sorted as `cmp` orders them, where `cmp` orders by the order's columns in turn, `val(id, i)` being an id's
/// value in the order's column `i` (of `ncols`): the ids are sorted with their first two values held beside them, read
/// once a row, and rows are compared (`cmp`) only within a stretch equal in both. Held beside the ids, the keys are 24
/// bytes a row sorted, for the sort only; compared through the rows instead, each comparison read two
/// scattered rows (O125: 8 G instructions of the cold run's 346 G).
///
/// Packed (decision 0186): the first two values less their least, and the id, each in as few bits as its
/// range needs, side by side in one u64 (8 bytes a row) or u128 (16) when they fit; the 24-byte tuple otherwise.
/// Each field is ordered as its value, so the packed keys sort as the tuples do. `RERAIL_SORT_PACKED=off` keeps
/// the tuple (a measurement aid).
pub(super) fn sort_keyed(ids: &mut [u32], ncols: usize, val: impl Fn(u32, usize) -> i64, cmp: impl Fn(u32, u32) -> Ordering) {
    if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SORT_PACKED").map_or(true, |v| v != "off"))
        && sort_packed(ids, ncols, &val, &cmp)
    {
        return;
    }
    sort_tupled(ids, ncols, val, cmp)
}

/// `sort_keyed` by packed keys, or `false` (nothing done) when its fields need more than 128 bits.
fn sort_packed(ids: &mut [u32], ncols: usize, val: &impl Fn(u32, usize) -> i64, cmp: &impl Fn(u32, u32) -> Ordering) -> bool {
    let nf = ncols.min(2);
    if ids.len() < 2 || nf == 0 {
        return false;
    }
    let held = Held::of(ids, nf, val);
    if nf == 1 {
        return sort_one_value(ids, held);
    }
    sort_fields(ids, held, ncols, cmp)
}

/// The bits a span of `span` needs.
fn bits(span: u64) -> u32 {
    64 - span.leading_zeros()
}

/// The held fields of each row, read once (`sort_packed`): its first two values, each
/// value's bits with the sign flipped, so the fields order as the signed values do; `nf` a row, beside ids of `wid`
/// bits.
struct Held {
    f: rerail_blocks::vector::Vector<u64>,
    nf: usize,
    wid: u32,
}

impl Held {
    fn of(ids: &[u32], nv: usize, val: &impl Fn(u32, usize) -> i64) -> Held {
        let nf = nv;
        let flip = |v: i64| (v as u64) ^ (1 << 63);
        let mut f: rerail_blocks::vector::Vector<u64> = crate::code_rule_dsl::facts::rows::vector_in(None, ids.len() * nf);
        let mut top = 0u32;
        for &id in ids {
            top = top.max(id);
            f.push(flip(val(id, 0)));
            if nv > 1 {
                f.push(flip(val(id, 1)));
            }
        }
        Held { f, nf, wid: bits(u64::from(top)) }
    }
}

/// One value (most orders): packed in place, `(v - least) << id bits | id`; `false` past 64 bits.
fn sort_one_value(ids: &mut [u32], held: Held) -> bool {
    let (mut f, wid) = (held.f, held.wid);
    let (lo, hi) = f.iter().fold((u64::MAX, 0), |(l, h), &v| (l.min(v), h.max(v)));
    let total = bits(hi - lo) + wid;
    if total > 64 {
        return false;
    }
    for (k, &id) in f.iter_mut().zip(ids.iter()) {
        *k = (*k - lo) << wid | u64::from(id);
    }
    sort_u64_par(&mut f, total);
    let mask = (1u64 << wid) - 1;
    for (slot, k) in ids.iter_mut().zip(&f) {
        *slot = (k & mask) as u32;
    }
    true
}

/// Two held fields, packed beside the id: `ids` sorted, rows equal in both ordered by `cmp` when the order has more
/// columns; `false` past 128 bits.
fn sort_fields(ids: &mut [u32], held: Held, ncols: usize, cmp: &impl Fn(u32, u32) -> Ordering) -> bool {
    let Some(layout) = Layout::of(&held) else { return false };
    let ties = ncols > 2;
    match sort_by_keys(ids, held.f, &layout, ties) {
        Keys::Narrow(keys) if ties => order_ties(ids, &keys, layout.wid, cmp),
        Keys::Wide(keys) if ties => order_ties(ids, &keys, layout.wid, cmp),
        _ => {}
    }
    true
}

/// A packed key as a sort holds it: in a u64 when its fields fit one, else a u128's high and low words (which order
/// as the u128 does), each in the run's blocks.
trait Key: Copy + Ord + Send + Sync + rerail_blocks::Pod {
    fn wide(self) -> u128;
}

impl Key for u64 {
    fn wide(self) -> u128 {
        u128::from(self)
    }
}

impl Key for [u64; 2] {
    fn wide(self) -> u128 {
        u128::from(self[0]) << 64 | u128::from(self[1])
    }
}

/// A sort's packed keys, kept for its ties (`sort_fields`).
enum Keys {
    Narrow(rerail_blocks::vector::Vector<u64>),
    Wide(rerail_blocks::vector::Vector<[u64; 2]>),
}

/// Each field's least and greatest value in `f`, rows of `nf`.
fn bounds(f: &[u64], nf: usize) -> ([u64; 3], [u64; 3]) {
    let (mut lo, mut hi) = ([u64::MAX; 3], [0u64; 3]);
    for row in f.chunks_exact(nf) {
        for (j, &v) in row.iter().enumerate() {
            lo[j] = lo[j].min(v);
            hi[j] = hi[j].max(v);
        }
    }
    (lo, hi)
}

/// Where each held field sits in a packed key: its width (`w`, the bits of its span) at `shift`, less its least
/// (`lo`); the first highest, the id lowest, in `wid` bits; `total` bits in all.
struct Layout {
    nf: usize,
    wid: u32,
    total: u32,
    lo: [u64; 3],
    w: [u32; 3],
    shift: [u32; 3],
}

impl Layout {
    /// The layout of `held`'s fields, or `None` when they need more than 128 bits.
    fn of(held: &Held) -> Option<Layout> {
        let (nf, wid) = (held.nf, held.wid);
        let (lo, hi) = bounds(&held.f, nf);
        let mut w = [0u32; 3];
        for j in 0..nf {
            w[j] = bits(hi[j] - lo[j]);
        }
        let total = w.iter().sum::<u32>() + wid;
        if total > 128 {
            return None;
        }
        let mut shift = [0u32; 3];
        let mut at = wid;
        for j in (0..nf).rev() {
            shift[j] = at;
            at += w[j];
        }
        Some(Layout { nf, wid, total, lo, w, shift })
    }

    /// The key of `row` (its held fields) and `id`. A zero-width field holds nothing: its shift may be the key's whole
    /// width.
    fn pack(&self, row: &[u64], id: u32) -> u128 {
        let mut k = u128::from(id);
        for (j, &v) in row.iter().enumerate() {
            if self.w[j] > 0 {
                k |= u128::from(v - self.lo[j]) << self.shift[j];
            }
        }
        k
    }

    /// The id's bits of a key.
    fn id_mask(&self) -> u128 {
        (1u128 << self.wid) - 1
    }
}

/// `ids` sorted by their keys (`layout`'s, of `f`'s rows in turn), each in a u64 when the fields fit one: the sorted
/// keys, kept when `keep`.
fn sort_by_keys(ids: &mut [u32], f: rerail_blocks::vector::Vector<u64>, layout: &Layout, keep: bool) -> Keys {
    if layout.total > 64 {
        return Keys::Wide(sort_wide(ids, f, layout));
    }
    let narrow = sort_narrow(ids, f, layout);
    Keys::Narrow(if keep { narrow } else { crate::code_rule_dsl::facts::rows::vector_in(None, 0) })
}

/// `sort_by_keys` with keys of at most 64 bits.
fn sort_narrow(ids: &mut [u32], f: rerail_blocks::vector::Vector<u64>, layout: &Layout) -> rerail_blocks::vector::Vector<u64> {
    let mut narrow: rerail_blocks::vector::Vector<u64> = crate::code_rule_dsl::facts::rows::collect_in(None, f.chunks_exact(layout.nf).zip(ids.iter()).map(|(row, &id)| layout.pack(row, id) as u64));
    drop(f);
    sort_u64_par(&mut narrow, layout.total);
    let mask = layout.id_mask();
    for (slot, &k) in ids.iter_mut().zip(&narrow) {
        *slot = (u128::from(k) & mask) as u32;
    }
    narrow
}

/// `sort_by_keys` with keys of more than 64 bits.
fn sort_wide(ids: &mut [u32], f: rerail_blocks::vector::Vector<u64>, layout: &Layout) -> rerail_blocks::vector::Vector<[u64; 2]> {
    let mut keys: rerail_blocks::vector::Vector<[u64; 2]> = crate::code_rule_dsl::facts::rows::collect_in(None, f.chunks_exact(layout.nf).zip(ids.iter()).map(|(row, &id)| {
        let k = layout.pack(row, id);
        [(k >> 64) as u64, k as u64]
    }));
    drop(f);
    sort_u128_par(&mut keys, layout.total);
    let mask = layout.id_mask();
    for (slot, k) in ids.iter_mut().zip(keys.iter()) {
        *slot = (k.wide() & mask) as u32;
    }
    keys
}

/// The stretches of sorted `keys` equal in every held field (all but the id's low `wid` bits): their `ids` ordered by
/// `cmp`.
fn order_ties<K: Key>(ids: &mut [u32], keys: &[K], wid: u32, cmp: &impl Fn(u32, u32) -> Ordering) {
    let mut at = 0;
    while at < keys.len() {
        let mut end = at + 1;
        while end < keys.len() && keys[end].wide() >> wid == keys[at].wide() >> wid {
            end += 1;
        }
        if end - at > 1 {
            ids[at..end].sort_unstable_by(|&a, &b| cmp(a, b));
        }
        at = end;
    }
}

/// `sort_keyed` by 24-byte tuples of the first two values and the id.
fn sort_tupled(ids: &mut [u32], ncols: usize, val: impl Fn(u32, usize) -> i64, cmp: impl Fn(u32, u32) -> Ordering) {
    // The first two values' bits with the sign flipped (so they order as the signed values do) and the id, in the
    // run's blocks.
    let flip = |v: i64| (v as u64) ^ (1 << 63);
    let mut keys: rerail_blocks::vector::Vector<[u64; 3]> = crate::code_rule_dsl::facts::rows::collect_in(None, ids.iter().map(|&id| {
        [flip(if ncols > 0 { val(id, 0) } else { 0 }), flip(if ncols > 1 { val(id, 1) } else { 0 }), u64::from(id)]
    }));
    sort_unstable_par(&mut keys);
    for (slot, key) in ids.iter_mut().zip(keys.iter()) {
        *slot = key[2] as u32;
    }
    if ncols > 2 {
        let mut at = 0;
        while at < keys.len() {
            let mut end = at + 1;
            while end < keys.len() && keys[end][..2] == keys[at][..2] {
                end += 1;
            }
            if end - at > 1 {
                ids[at..end].sort_unstable_by(|&a, &b| cmp(a, b));
            }
            at = end;
        }
    }
}

impl Index {
    pub(super) fn new(cols: Vector<usize>) -> Index {
        Index { cols, runs: Vec::new(), rent: AtomicU64::new(0), printed: 0, hashed: 0, hashes: Vector::new() }
    }

    /// An order led by the hash of its key columns `key` (`HASH_COL`), then those columns, then `rest`: a key's rows
    /// are found by its hash, each wave's rows sorted on the hash alone where their keys differ. A reader's key is
    /// given its own (`Rel::want`), which no other key reorders. Printed on its lead.
    pub(super) fn hashed(key: &[usize], rest: impl IntoIterator<Item = usize>) -> Index {
        assert!(!key.is_empty(), "a hash-led order hashes some key column");
        let cols = std::iter::once(HASH_COL).chain(key.iter().copied()).chain(rest).collect();
        Index { hashed: key.len(), ..Index::printed_on(cols, 1) }
    }

    /// The same order with no runs: its columns, prints and hash kept.
    pub(super) fn emptied(&self) -> Index {
        if self.hashed > 0 {
            return Index { cols: self.cols.clone(), runs: Vec::new(), rent: AtomicU64::new(0), printed: self.printed, hashed: self.hashed, hashes: Vector::new() };
        }
        Index::led(self.cols.clone())
    }

    /// The key columns its lead hashes (none for an order on its columns alone).
    pub(super) fn hash_key(&self) -> &[usize] {
        if self.hashed == 0 { &[] } else { &self.cols[1..=self.hashed] }
    }

    /// How many of its key columns (`key_cols`) lead with columns of a key (`has`): 0 where a hash-led order's key
    /// lacks a column it hashes.
    pub(super) fn served(&self, has: impl Fn(&usize) -> bool) -> usize {
        let m = self.key_cols().iter().take_while(|c| has(c)).count();
        if m < self.hashed { 0 } else { m }
    }

    /// Its columns as a key gives them (`find`): a hash-led order's past its lead.
    pub(super) fn key_cols(&self) -> &[usize] {
        if self.hashed > 0 { &self.cols[1..] } else { &self.cols }
    }

    /// Whether it is led by its key's hash (`hashed`).
    pub(super) fn is_hashed(&self) -> bool {
        self.hashed > 0
    }

    /// The order on every column (`0..k`) of `n` rows that lie strictly sorted on columns 0, 1, … in turn (a kept
    /// entry's canonical order, `packed::prepare_rows`, the value order an index's is): the rows themselves, so no
    /// list is kept (decision 0180) and none sorted (`Rel::based` sorted every kept recursive relation's rows in each
    /// process).
    /// A run of the rows in place as any known sorted range is (`add_run_in`), its fences made: a probe finds its
    /// block by them (`held_sorted`), and a run without them panicked at the first probe past its first block.
    pub(super) fn of_lex<D: RowData + ?Sized>(data: &D, k: usize, n: u32) -> Index {
        let mut ix = Index::new((0..k).collect());
        ix.add_run_in(data, k, 0, n as usize, 0, &[(0, n)]);
        ix
    }

    /// Its runs as one run, merged where they are several (decision 0478 step 5b: a frozen relation's order is one
    /// sorted order in its block), with its columns and whether it is printed; `None` with no runs.
    fn into_one_rows<D: RowData + ?Sized>(mut self, data: &D, k: usize) -> Option<(Vector<usize>, usize, Run)> {
        let run = match self.runs.len() {
            0 => return None,
            1 => {
                let (r, _) = self.runs.pop().expect("a run");
                Arc::try_unwrap(r).unwrap_or_else(|r| (*r).clone())
            }
            n => self.merged_of(data, k, n),
        };
        Some((self.cols, self.printed, run))
    }

    /// An order of one run, `run` (one read in its relation's block: `Run::in_block`).
    pub(super) fn of_run(cols: Vector<usize>, printed: usize, run: Run) -> Index {
        Index { cols, runs: vec![(Arc::new(run), 0)], rent: AtomicU64::new(0), printed, hashed: 0, hashes: Vector::new() }
    }

    /// Whether every run is read where its relation's directory keeps it (`Run::in_block`).
    pub(super) fn borrowed(&self) -> bool {
        self.runs.iter().all(|(r, _)| r.in_place_of_block())
    }

    /// Its first run's first id's address (none: null), to tell where its ids lie.
    #[cfg(test)]
    pub(super) fn first_ids(&self) -> *const u32 {
        match self.runs.first().map(|(r, _)| &r.ids) {
            Some(Ids::List(v)) => v.as_ptr(),
            _ => std::ptr::null(),
        }
    }

    /// An order its probes give whole keys to (a derived input's own index, decision 0112): a byte a row more, each
    /// id's key print, so a probe reads the prints of its window, not its rows (`print_span`).
    pub(super) fn printed(cols: Vector<usize>) -> Index {
        let printed = cols.len();
        Index { printed, ..Index::new(cols) }
    }

    /// An order printed on its first `printed` columns (`printed`, a probe's whole key where a range column follows).
    pub(super) fn printed_on(cols: Vector<usize>, printed: usize) -> Index {
        Index { printed: printed.min(cols.len()), ..Index::new(cols) }
    }

    /// An order printed on its lead (a byte a row): every probe of it gives its lead, so within the lead's fence span
    /// the lead's rows are found by their prints, and a longer key is bisected among them alone (t56 step 7 C). The relations' orders
    /// (`Rel::want`, the first order), which later strata probe as kept chains.
    pub(super) fn led(cols: Vector<usize>) -> Index {
        Index::printed_on(cols, 1)
    }

    /// A run of the rows `lo..hi` in this order, printed if the order is: the prints made in row order (for single-column
    /// prints, read in 2048-row stack chunks via `RowData::values` to hit SIMD `IntCol::unpack_bits` with zero extra
    /// heap allocation), then placed as the ids sort.
    fn run_of<D: RowData + ?Sized>(&self, data: &D, k: usize, lo: u32, hi: u32) -> Run {
        let n = (hi - lo) as usize;
        BUILT[2].fetch_add(n as u64, AtomicOrdering::Relaxed);
        note_ordered(n as u64);
        presorted::note(data, k, &self.cols, lo, hi, self.printed > 0);
        if self.printed == 0 {
            return Run::of(data, k, &self.cols, lo..hi);
        }
        let by_row: rerail_blocks::vector::Vector<u8> = if self.printed == 1 {
            let mut out = crate::code_rule_dsl::facts::rows::vector_in(None, n);
            let col0 = self.cols[0];
            let mut buf = [0i64; 2048];
            let mut off = 0usize;
            while off < n {
                let take = (n - off).min(buf.len());
                data.values(lo + off as u32, k, col0, &mut buf[..take]);
                out.extend(buf[..take].iter().map(|&v| print_vals(std::iter::once(v))));
                off += take;
            }
            out
        } else {
            crate::code_rule_dsl::facts::rows::collect_in(None, (lo..hi).map(|id| print_vals(self.cols[..self.printed].iter().map(|&c| data.value(id, k, c)))))
        };
        let mut run = Run::of(data, k, &self.cols, lo..hi);
        run.prints = crate::code_rule_dsl::facts::rows::collect_in(data.home().as_ref(), run.ids.iter().map(|id| by_row[(id - lo) as usize]));
        run
    }

    /// A run of the rows `lo..hi`, known to be in this order (`Sorted`): no sort, no ids (printed if the order is).
    fn run_in_place<D: RowData + ?Sized>(&self, data: &D, k: usize, lo: u32, hi: u32) -> Run {
        BUILT[0].fetch_add(u64::from(hi - lo), AtomicOrdering::Relaxed);
        presorted::known(u64::from(hi - lo), self.printed > 0);
        let run = Run::in_place(data, k, &self.cols, lo, hi);
        if self.printed > 0 { run.printed(data, k, &self.cols[..self.printed]) } else { run }
    }

    /// Whether the set `keys` is a prefix of this order's columns (in any order).
    pub(super) fn answers(&self, keys: &[usize]) -> bool {
        // A hash-led order: a key holding every column it hashes, the rest of the key following them.
        if self.hashed > 0 {
            let cols = self.key_cols();
            return keys.len() <= cols.len() && self.hash_key().iter().all(|c| keys.contains(c)) && keys.iter().all(|c| cols[..keys.len()].contains(c));
        }
        !keys.is_empty() && keys.len() <= self.cols.len() && keys.iter().all(|c| self.cols[..keys.len()].contains(c))
    }

    /// The rows `lo..hi` as a new run of wave `wave` (dead rows are indexed as any; readers skip them).
    pub(super) fn add_run<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32) {
        self.add_run_in(data, k, lo, hi, wave, &[]);
    }

    /// `add_run`, where the rows of `known` (parts of `lo..hi`, in row order) are known to be in this order already
    /// (`Sorted::within`): those are runs of rows in place, the rest sorted, and the pieces merged into one run (a
    /// single piece in place stays one: no ids listed).
    fn add_run_in_rows<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32, known: &[(u32, u32)]) {
        self.add_run_led(data, k, lo, hi, wave, known, &[]);
    }

    /// `add_run_in` of what `sorted` records of rows `lo..hi`: those in this order taken in place, those in an order
    /// that leads it (`Sorted::led`) sorted within their ties alone, the rest sorted.
    fn add_run_known_rows<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32, sorted: &Sorted) {
        let known = sorted.within(&self.cols, lo as u32, hi as u32);
        let led = sorted.led(&self.cols, lo as u32, hi as u32);
        self.add_run_led(data, k, lo, hi, wave, &known, &led);
    }

    /// `add_run_in`, where the rows of `led` (`Sorted::led`) are sorted within their ties alone.
    fn add_run_led<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32, known: &[(u32, u32)], led: &[(u32, u32, usize)]) {
        let (lo, hi) = (lo as u32, hi as u32);
        if lo >= hi {
            return;
        }
        let _t = presorted::Timed::start(self.printed > 0);
        // Every row in a known sorted range (a device fixpoint's rounds, each its own run): each range a run as it
        // lies, none merged here (a probe reads each; `settle` and `tier` merge them where probes pay for it).
        let mut ranges: Vec<(u32, u32)> = known.iter().map(|&(a, b)| (a.max(lo), b.min(hi))).filter(|(a, b)| a < b).collect();
        ranges.sort_unstable();
        let covered = ranges.first().is_some_and(|r| r.0 == lo) && ranges.last().is_some_and(|r| r.1 == hi) && ranges.windows(2).all(|w| w[0].1 == w[1].0);
        if covered && ranges.len() > 1 {
            for (a, b) in ranges {
                self.runs.push((Arc::new(self.run_in_place(data, k, a, b)), wave));
            }
            return;
        }
        let run = self.run_over(data, k, lo, hi, known, led);
        self.runs.push((Arc::new(run), wave));
    }

    /// One run of the rows `lo..hi`, those of `known` (in row order) taken in place, the rest sorted, the pieces merged.
    fn run_over<D: RowData + ?Sized>(&self, data: &D, k: usize, lo: u32, hi: u32, known: &[(u32, u32)], led: &[(u32, u32, usize)]) -> Run {
        let mut pieces: Vec<Arc<Run>> = Vec::new();
        let mut at = lo;
        for &(a, b) in known {
            let (a, b) = (a.max(at), b.min(hi));
            if a >= b {
                continue;
            }
            if at < a {
                self.gap(data, k, at, a, led, &mut pieces);
            }
            pieces.push(Arc::new(self.run_in_place(data, k, a, b)));
            at = b;
        }
        if at < hi {
            self.gap(data, k, at, hi, led, &mut pieces);
        }
        // The pieces' keys read once, by range or by gather, and merged on them (`merged_keyed`), not a row
        // comparison's reads at each step of each pairwise merge: a relation's close (its orders built whole at its
        // freeze) took 82.5 ms of flow0's, 32.7 ms so.
        if pieces.len() > 1 {
            return Self::merged_keyed(data, k, &self.cols, pieces);
        }
        Self::merged(data, k, &self.cols, pieces)
    }

    /// The pieces of rows `lo..hi`, none in this order: those of `led` sorted within their ties, the rest sorted.
    fn gap<D: RowData + ?Sized>(&self, data: &D, k: usize, lo: u32, hi: u32, led: &[(u32, u32, usize)], pieces: &mut Vec<Arc<Run>>) {
        let mut at = lo;
        for &(a, b, m) in led {
            let (a, b) = (a.max(at), b.min(hi));
            if a >= b {
                continue;
            }
            if at < a {
                pieces.push(Arc::new(self.run_of(data, k, at, a)));
            }
            pieces.push(Arc::new(self.run_led(data, k, a, b, m)));
            at = b;
        }
        if at < hi {
            pieces.push(Arc::new(self.run_of(data, k, at, hi)));
        }
    }

    /// A run of rows `lo..hi`, which lie in the order on this order's first `m` columns: the ids as they lie, each
    /// group of ties on those columns sorted on the rest (the whole order's sort, `cmp_rows`, within a group).
    fn run_led<D: RowData + ?Sized>(&self, data: &D, k: usize, lo: u32, hi: u32, m: usize) -> Run {
        BUILT[1].fetch_add(u64::from(hi - lo), AtomicOrdering::Relaxed);
        note_ordered(u64::from(hi - lo));
        presorted::led(u64::from(hi - lo), self.printed > 0);
        let home = data.home();
        let mut ids = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), lo..hi);
        let (head, rest) = self.cols.split_at(m);
        let n = (hi - lo) as usize;
        // The leading columns' values read once, a column's range at a time (`RowData::values`): the groups of ties
        // found by comparing neighbours' values, not two reads of each row by id a compare.
        let mut vals = vec![0i64; n];
        let mut tie = vec![true; n];
        let mut lead_prints: Option<rerail_blocks::vector::Vector<u8>> = None;
        for (idx_h, &c) in head.iter().enumerate() {
            data.values(lo, k, c, &mut vals);
            if idx_h == 0 && self.printed == 1 {
                lead_prints = Some(crate::code_rule_dsl::facts::rows::collect_in(None, vals.iter().map(|&v| print_vals(std::iter::once(v)))));
            }
            for j in 1..n {
                tie[j] &= vals[j] == vals[j - 1];
            }
        }
        // One column past them (most orders): each group's values read the same way, sorted with their ids as
        // pairs; more, the general sort.
        let one = (rest.len() == 1).then(|| {
            data.values(lo, k, rest[0], &mut vals);
            vals
        });
        {
            let s: &mut [u32] = &mut ids;
            let mut pairs: Vec<(i64, u32)> = Vec::new();
            let mut i = 0;
            while i < n {
                let mut j = i + 1;
                while j < n && tie[j] {
                    j += 1;
                }
                if j - i == 2 {
                    if let Some(v) = &one {
                        if v[i] > v[i + 1] {
                            s.swap(i, i + 1);
                        }
                    } else if cmp_rows(data, k, rest, s[i], s[i + 1]).is_gt() {
                        s.swap(i, i + 1);
                    }
                } else if j - i > 2 {
                    match &one {
                        Some(v) => {
                            pairs.clear();
                            pairs.extend((i..j).map(|x| (v[x], s[x])));
                            pairs.sort_unstable();
                            for (d, &(_, id)) in s[i..j].iter_mut().zip(&pairs) {
                                *d = id;
                            }
                        }
                        None => sort_keyed(&mut s[i..j], rest.len(), |id, x| data.value(id, k, rest[x]), |a, b| cmp_rows(data, k, rest, a, b)),
                    }
                }
                i = j;
            }
        }
        let mut run = Run::fenced(data, k, &self.cols, Ids::List(ids));
        if self.printed > 0 {
            let by_row = lead_prints.unwrap_or_else(|| {
                crate::code_rule_dsl::facts::rows::collect_in(None, (lo..hi).map(|id| print_vals(self.cols[..self.printed].iter().map(|&c| data.value(id, k, c)))))
            });
            run.prints = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), run.ids.iter().map(|id| by_row[(id - lo) as usize]));
        }
        run
    }

    /// At a wave's start (before its run is added): merges the runs older than wave `wave` into one when the rent
    /// probes paid since the last merge (runs read past the first) passes what the merge costs.
    fn settle_rows<D: RowData + ?Sized>(&mut self, data: &D, k: usize, wave: u32) {
        let old = self.runs.iter().take_while(|(_, w)| *w < wave).count();
        if old < 2 {
            return;
        }
        let rent = *self.rent.get_mut();
        let ids: u64 = self.runs[..old].iter().map(|(r, _)| r.ids.len() as u64).sum();
        if rent * PROBE_PER_MERGED_ID <= ids {
            return;
        }
        *self.rent.get_mut() = 0;
        let merged = self.merged_of(data, k, old);
        let rest = self.runs.split_off(old);
        self.runs = vec![(Arc::new(merged), 0)];
        self.runs.extend(rest);
    }

    /// The first `n` runs merged into one.
    fn merged_of<D: RowData + ?Sized>(&self, data: &D, k: usize, n: usize) -> Run {
        Self::merged(data, k, &self.cols, self.runs[..n].iter().map(|(r, _)| Arc::clone(r)).collect())
    }

    /// `parts` (in row order) with each chain of runs of rows in place that meet in order joined into one run of rows
    /// in place, as `Run::merge` joins two (the first's last row not past the second's first), built once: its prints
    /// joined once and its fences made once over its rows. Joined two at a time, a run a round of a device
    /// fixpoint was built again at each join, its rows' every round over.
    fn joined_in_place<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], parts: Vec<Arc<Run>>) -> Vec<Arc<Run>> {
        let meets = |a: &Run, b: &Run| match (&a.ids, &b.ids) {
            (Ids::Rows(lo, mid), Ids::Rows(mid2, hi)) => mid == mid2 && (lo == mid || mid2 == hi || cmp_ids(data, k, cols, mid - 1, *mid).is_le()),
            _ => false,
        };
        let mut out: Vec<Arc<Run>> = Vec::with_capacity(parts.len());
        let mut i = 0;
        while i < parts.len() {
            let mut j = i + 1;
            while j < parts.len() && meets(&parts[j - 1], &parts[j]) {
                j += 1;
            }
            if j == i + 1 {
                out.push(Arc::clone(&parts[i]));
            } else {
                out.push(Arc::new(Run::rows_joined(data, k, cols, &parts[i..j])));
            }
            i = j;
        }
        out
    }

    /// `parts` merged into one: pairwise, smallest first (each id is copied about log(n) times); runs of rows in
    /// place that meet in order are joined first, as they merge without listing ids.
    fn merged<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], parts: Vec<Arc<Run>>) -> Run {
        let mut parts = Self::joined_in_place(data, k, cols, parts);
        while parts.len() > 1 {
            parts.sort_by_key(|r| std::cmp::Reverse(r.ids.len()));
            let a = parts.pop().expect("a run");
            let b = parts.pop().expect("a run");
            parts.push(Arc::new(Run::merge(data, k, cols, &a, &b)));
        }
        Arc::try_unwrap(parts.pop().expect("a run")).unwrap_or_else(|r| (*r).clone())
    }

    /// `parts` merged into one, as `merged` merges them (runs of rows in place that meet joined first, then by the
    /// order on `cols`, then id), each id's key read once: its values on `cols` (an order is by value, decision
    /// 0187 P1), into arrays the merges compare, smallest runs first. No row is read while they merge.
    fn merged_keyed<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], parts: Vec<Arc<Run>>) -> Run {
        let mut joined = Self::joined_in_place(data, k, cols, parts);
        if joined.len() == 1 {
            return Arc::try_unwrap(joined.pop().expect("a run")).unwrap_or_else(|r| (*r).clone());
        }
        let printed = joined.iter().all(|r| !r.prints.is_empty());
        let n: usize = joined.iter().map(|r| r.ids.len()).sum();
        note_ordered(n as u64);
        let w = cols.len();
        // Each element (a run's place): its id, print and key, in the runs' order, each run a stretch.
        let mut id = Vec::with_capacity(n);
        let mut prints = Vec::with_capacity(if printed { n } else { 0 });
        let mut keys = vec![0i64; n * w];
        let mut stretches = Vec::with_capacity(joined.len());
        // A run's keys a column at a time: rows in place read as a range, an id list gathered.
        let mut col = Vec::new();
        for r in &joined {
            let at = id.len();
            for (p, x) in r.ids.iter().enumerate() {
                id.push(x);
                if printed {
                    prints.push(r.prints[p]);
                }
            }
            let m = id.len() - at;
            col.resize(m, 0i64);
            for (j, &c) in cols.iter().enumerate() {
                match &r.ids {
                    Ids::Rows(lo, _) => data.values(*lo, k, c, &mut col),
                    Ids::List(v) => data.gathered(v, k, c, &mut col),
                }
                for (p, &x) in col.iter().enumerate() {
                    keys[(at + p) * w + j] = x;
                }
            }
            stretches.push(at as u32..id.len() as u32);
        }
        // Element `a` before `b`: inline `(lead_key, idx)` eliminates random L3 misses into `keys`
        // during the O(n log k) merge passes; `keys` is only touched on leading-key ties.
        #[derive(Clone, Copy)]
        struct Entry {
            lead: i64,
            idx: u32,
        }
        let tie_le = |a: u32, b: u32| -> bool {
            let (au, bu) = (a as usize, b as usize);
            keys[au * w + 1..au * w + w].cmp(&keys[bu * w + 1..bu * w + w]).then_with(|| id[au].cmp(&id[bu])).is_le()
        };
        let mut cur: Vec<Entry> = Vec::with_capacity(n);
        let mut bounds: Vec<usize> = Vec::with_capacity(stretches.len() + 1);
        bounds.push(0);
        for r in stretches {
            for e in r {
                cur.push(Entry { lead: keys[e as usize * w], idx: e });
            }
            bounds.push(cur.len());
        }
        // Ping-pong adjacent 2-way merge passes in a single reused buffer (zero per-merge allocs):
        let mut next_buf: Vec<Entry> = Vec::with_capacity(n);
        let mut next_bounds: Vec<usize> = Vec::with_capacity(bounds.len());
        while bounds.len() > 2 {
            next_buf.clear();
            next_bounds.clear();
            next_bounds.push(0);
            let mut p = 0usize;
            while p + 1 < bounds.len() {
                let a0 = bounds[p];
                let mid = bounds[p + 1];
                let b1 = if p + 2 < bounds.len() { bounds[p + 2] } else { mid };
                let (mut x, mut y) = (a0, mid);
                let out_base = next_buf.len();
                let dst_ptr = next_buf.as_mut_ptr();
                let mut o = out_base;
                if w == 1 {
                    while x < mid && y < b1 {
                        let ea = unsafe { *cur.get_unchecked(x) };
                        let eb = unsafe { *cur.get_unchecked(y) };
                        let take_a = if ea.lead != eb.lead { ea.lead < eb.lead } else { id[ea.idx as usize] <= id[eb.idx as usize] };
                        unsafe { dst_ptr.add(o).write(if take_a { ea } else { eb }) };
                        x += usize::from(take_a);
                        y += usize::from(!take_a);
                        o += 1;
                    }
                } else {
                    while x < mid && y < b1 {
                        let ea = unsafe { *cur.get_unchecked(x) };
                        let eb = unsafe { *cur.get_unchecked(y) };
                        let take_a = if ea.lead != eb.lead { ea.lead < eb.lead } else { tie_le(ea.idx, eb.idx) };
                        unsafe { dst_ptr.add(o).write(if take_a { ea } else { eb }) };
                        x += usize::from(take_a);
                        y += usize::from(!take_a);
                        o += 1;
                    }
                }
                let rem_a = mid - x;
                if rem_a > 0 {
                    unsafe { core::ptr::copy_nonoverlapping(cur.as_ptr().add(x), dst_ptr.add(o), rem_a) };
                    o += rem_a;
                }
                let rem_b = b1 - y;
                if rem_b > 0 {
                    unsafe { core::ptr::copy_nonoverlapping(cur.as_ptr().add(y), dst_ptr.add(o), rem_b) };
                    o += rem_b;
                }
                // SAFETY: all `o` entries up to `b1 - a0` were just written.
                unsafe { next_buf.set_len(o) };
                next_bounds.push(o);
                p += 2;
            }
            core::mem::swap(&mut cur, &mut next_buf);
            core::mem::swap(&mut bounds, &mut next_bounds);
        }
        let home = data.home();
        let ids = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), cur.iter().map(|e| id[e.idx as usize]));
        let prints = if printed { crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), cur.iter().map(|e| prints[e.idx as usize])) } else { crate::code_rule_dsl::facts::rows::vector_in(None, 0) };
        Run { prints, ..Run::fenced(data, k, cols, Ids::List(ids)) }
    }

    /// At most `max` runs, the two smallest merged at a time (a relation's frozen order: its probes cannot merge it
    /// later, and a large run is left alone while the small ones grow to its size). To one run, every run merged at
    /// once on their keys read once (`merged_keyed`): a device fixpoint leaves a run a round, hundreds of them.
    fn tier_rows<D: RowData + ?Sized>(&mut self, data: &D, k: usize, max: usize) {
        if max <= 1 && self.runs.len() > 2 {
            let parts = std::mem::take(&mut self.runs).into_iter().map(|(r, _)| r).collect();
            self.runs = vec![(Arc::new(Self::merged_keyed(data, k, &self.cols, parts)), 0)];
            return;
        }
        while self.runs.len() > max.max(1) {
            let mut by: Vector<usize> = (0..self.runs.len()).collect();
            by.sort_by_key(|&i| self.runs[i].0.ids.len());
            let (a, b) = (by[0].min(by[1]), by[0].max(by[1]));
            let merged = Run::merge(data, k, &self.cols, &self.runs[a].0, &self.runs[b].0);
            self.runs.remove(b);
            self.runs[a] = (Arc::new(merged), 0);
        }
    }

    /// The same rows ordered by `cols` instead, each run re-sorted (its wave kept).
    pub(super) fn reorder<D: RowData + ?Sized>(&mut self, data: &D, k: usize, cols: Vector<usize>, sorted: &Sorted) {
        assert_eq!(self.hashed, 0, "a hash-led order is never reordered: another key has its own");
        if cols == self.cols {
            return;
        }
        self.cols = cols;
        let mut runs = std::mem::take(&mut self.runs);
        for (r, _) in &mut runs {
            let lo = r.ids.iter().min().unwrap_or(0);
            // A run of rows `lo..hi` (a wave's, or runs of waves merged): the parts known sorted in the new order are
            // taken in place (decision 0187), the rest sorted.
            if r.ids.iter().max().is_some_and(|hi| (hi - lo) as usize + 1 == r.ids.len()) {
                let hi = lo + r.ids.len() as u32;
                presorted::site(presorted::REORDER, r.ids.len(), |i| cmp_ids(data, k, &self.cols, lo + i as u32 - 1, lo + i as u32).is_gt());
                let (known, led) = if known_beyond_runs() { (sorted.within(&self.cols, lo, hi), sorted.led(&self.cols, lo, hi)) } else { (Vec::new(), Vec::new()) };
                presorted::site_known(presorted::REORDER, known.iter().map(|&(a, b)| u64::from(b - a)).sum());
                *r = Arc::new(self.run_over(data, k, lo, hi, &known, &led));
                continue;
            }
            let run = Run::of(data, k, &self.cols, r.ids.iter());
            *r = Arc::new(if self.printed > 0 { run.printed(data, k, &self.cols[..self.printed]) } else { run });
        }
        self.runs = runs;
    }

    /// Every row is the delta of wave `wave` (a relation started from a kept one, all its rows new to the run).
    pub(super) fn restamp(&mut self, wave: u32) {
        for r in &mut self.runs {
            r.1 = wave;
        }
    }

    /// The ids whose first `key.len()` columns of this order hold `key` (in this order's column order): over every
    /// run, or only those of wave `wave` (the delta).
    #[inline]
    fn find_rows<'a, D: RowData + ?Sized>(&'a self, data: &D, k: usize, key: &[i64], delta: Option<u32>) -> Found<'a> {
        let mut found = Found::default();
        let mut read = 0u64;
        for (run, w) in &self.runs {
            if delta.is_some_and(|d| d != *w) {
                continue;
            }
            read += 1;
            let s = run.find(data, k, &self.cols, self.printed, key);
            if !s.is_empty() {
                found.add(s);
            }
        }
        if read > 1 {
            self.rent.fetch_add(read - 1, AtomicOrdering::Relaxed);
        }
        found
    }

    /// `find`, each run searched from where this sequence of probes last was in it (`hints`, one a run, set past this
    /// key's ids): a sorted batch of keys reads each run once, in order.
    #[inline]
    fn find_at_rows<'a, D: RowData + ?Sized>(&'a self, data: &D, k: usize, key: &[i64], delta: Option<u32>, hints: &mut [u32; HINTS]) -> Found<'a> {
        let mut found = Found::default();
        let mut read = 0u64;
        for (r, (run, w)) in self.runs.iter().enumerate() {
            if delta.is_some_and(|d| d != *w) {
                continue;
            }
            read += 1;
            let s = if r < HINTS { run.find_at(data, k, &self.cols, self.printed, key, &mut hints[r]) } else { run.find(data, k, &self.cols, self.printed, key) };
            if !s.is_empty() {
                found.add(s);
            }
        }
        if read > 1 {
            self.rent.fetch_add(read - 1, AtomicOrdering::Relaxed);
        }
        found
    }

    /// Sets `held[i]` when a live id (`live`) of this order holds row `order[i]` of `rows` (flat, `k` columns each):
    /// `order` lists distinct rows sorted by this order's columns, which are every column (the first order, the dedup
    /// test). Each run is searched once, in order (decision 0112: the dedup test a wave at a time).
    pub(super) fn held_sorted<D: RowData + ?Sized, R: RowData + ?Sized>(&self, data: &D, k: usize, rows: &R, order: &[u32], live: impl Fn(u32) -> bool, held: &mut [bool]) {
        assert_eq!(self.hashed, 0, "the dedup test is the order on every column, no hash");
        debug_assert_eq!(self.cols.len(), k, "the dedup test is the order on every column");
        for (run, _) in &self.runs {
            run.held_sorted(data, k, &self.cols, rows, order, &live, held);
        }
        if self.runs.len() > 1 {
            self.rent.fetch_add((self.runs.len() as u64 - 1) * order.len() as u64, AtomicOrdering::Relaxed);
        }
    }

    /// Rows indexed.
    pub(super) fn rows(&self) -> usize {
        self.runs.iter().map(|(r, _)| r.ids.len()).sum()
    }

    /// Runs held.
    pub(super) fn runs(&self) -> usize {
        self.runs.len()
    }
    /// Runs held (`runs`), under its accessor's name for readers outside the index.
    pub(super) fn runs_held(&self) -> usize {
        self.runs.len()
    }
    /// Its one run a probe reads (`runs_of`: wave `delta`'s, or all), as a key-led order's run lies for a class's
    /// probe (`join_site::Run`): its ids, fences and prints where they lie. None where it reads several runs or none,
    /// or its order leads with a hash (a hash-led order's is no key-led one).
    pub(super) fn key_led_run(&self, delta: Option<u32>) -> Option<rerail_join_classes::parts::Run<'_>> {
        use rerail_join_classes::parts as site;
        if self.hashed > 0 {
            return None;
        }
        let mut of = self.runs.iter().filter(|(_, w)| delta.is_none_or(|d| d == *w));
        let (run, _) = of.next()?;
        if of.next().is_some() {
            return None;
        }
        let ids = match &run.ids {
            Ids::List(v) => site::Ids::List(&v[..]),
            &Ids::Rows(lo, hi) => site::Ids::Rows(lo, hi),
        };
        Some(site::Run { ids, fences: &run.fences[..], prints: &run.prints[..], printed: self.printed })
    }
    /// The key columns its prints are of (0: none).
    pub(super) fn printed_cols(&self) -> usize {
        self.printed
    }
    /// The runs a probe reads (`find_at`): those of wave `delta`, or all.
    pub(super) fn runs_of(&self, delta: Option<u32>) -> usize {
        self.runs.iter().filter(|(_, w)| delta.is_none_or(|d| d == *w)).count()
    }

    /// Calls `f` on each group of ids equal on the first `m` columns, over every run, in order (the runs merged for
    /// it when there are several; the index is not changed).
    fn each_group_rows<D: RowData + ?Sized>(&self, data: &D, k: usize, m: usize, f: impl FnMut(Part<'_>) -> bool) {
        // A hash-led order's prints are of none of the columns a group is of (its key's hash leads).
        let printed = if self.hashed > 0 { 0 } else { self.printed };
        match self.runs.as_slice() {
            [] => {}
            [(r, _)] => r.each_group(data, k, &self.cols, m, printed, f),
            _ => self.merged_of(data, k, self.runs.len()).each_group(data, k, &self.cols, m, printed, f),
        }
    }

    /// Whether every run of `self` is one of `other`'s, shared (`Arc`), not a copy.
    pub(super) fn shares(&self, other: &Index) -> bool {
        self.runs.iter().all(|(r, _)| other.runs.iter().any(|(o, _)| Arc::ptr_eq(r, o)))
    }

    /// Bytes held: an id a row, its print (a printed order), its fences, and each run's own allocation (shared runs
    /// counted by each holder).
    pub(super) fn bytes(&self) -> usize {
        self.runs.iter().map(|(r, _)| r.ids.bytes() + r.prints.capacity() + r.fences.capacity() * 8 + 64).sum::<usize>() + self.runs.capacity() * 16 + self.hashes.capacity() * 4
    }
}

/// The data-reading entry points of an order: a hash-led one's rows read with their key's hash as its lead
/// (`HashLed`), a key given with its hash in front.
impl Index {
    /// The key columns its lead hashes, owned (`HashLed` borrows them while the order changes).
    fn hash_cols(&self) -> Vector<usize> {
        self.hash_key().iter().copied().collect()
    }
    /// Its rows' hashes (`hashes`) made up to row `hi`: rows are ordered in id order, each hashed once.
    fn hashes_to<D: RowData + ?Sized>(&mut self, data: &D, k: usize, hi: usize) {
        let key = self.hash_cols();
        let from = self.hashes.len();
        self.hashes.extend((from..hi).map(|id| row_hash(key.iter().map(|&c| data.value(id as u32, k, c)))));
    }
    pub(super) fn into_one<D: RowData + ?Sized>(mut self, data: &D, k: usize) -> Option<(Vector<usize>, usize, Run)> {
        if self.hashed > 0 {
            let key = self.hash_cols();
            let hashes = std::mem::take(&mut self.hashes);
            return self.into_one_rows(&HashLed { data, key: &key, hashes: &hashes }, k);
        }
        self.into_one_rows(data, k)
    }
    pub(super) fn add_run_in<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32, known: &[(u32, u32)]) {
        if self.hashed > 0 {
            let key = self.hash_cols();
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a hash-led order: a wave's rows written (add_run_in)".into());
            self.hashes_to(data, k, hi);
            let hashes = std::mem::take(&mut self.hashes);
            self.add_run_in_rows(&HashLed { data, key: &key, hashes: &hashes }, k, lo, hi, wave, known);
            self.hashes = hashes;
            return;
        }
        self.add_run_in_rows(data, k, lo, hi, wave, known)
    }
    pub(super) fn add_run_known<D: RowData + ?Sized>(&mut self, data: &D, k: usize, lo: usize, hi: usize, wave: u32, sorted: &Sorted) {
        if self.hashed > 0 {
            let key = self.hash_cols();
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a hash-led order: a wave's rows written (add_run_known)".into());
            self.hashes_to(data, k, hi);
            let hashes = std::mem::take(&mut self.hashes);
            self.add_run_known_rows(&HashLed { data, key: &key, hashes: &hashes }, k, lo, hi, wave, sorted);
            self.hashes = hashes;
            return;
        }
        self.add_run_known_rows(data, k, lo, hi, wave, sorted)
    }
    pub(super) fn settle<D: RowData + ?Sized>(&mut self, data: &D, k: usize, wave: u32) {
        if self.hashed > 0 {
            let key = self.hash_cols();
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a hash-led order: runs merged at a wave (settle)".into());
            let hashes = std::mem::take(&mut self.hashes);
            self.settle_rows(&HashLed { data, key: &key, hashes: &hashes }, k, wave);
            self.hashes = hashes;
            return;
        }
        self.settle_rows(data, k, wave)
    }
    pub(super) fn tier<D: RowData + ?Sized>(&mut self, data: &D, k: usize, max: usize) {
        if self.hashed > 0 {
            let key = self.hash_cols();
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a hash-led order: runs merged at close (tier)".into());
            let hashes = std::mem::take(&mut self.hashes);
            self.tier_rows(&HashLed { data, key: &key, hashes: &hashes }, k, max);
            // Its rows all ordered (a relation frozen): its hashes held in what they fill, not in what doubling as
            // waves came left.
            let mut held = Vector::with_capacity(hashes.len());
            // A frozen order's hashes into their exact room, once.
            held.extend_from_slice(&hashes);
            self.hashes = held;
            return;
        }
        self.tier_rows(data, k, max)
    }
    /// `find_rows`, `key` in `key_cols`' order: a hash-led order's holds every column it hashes, its hash put in front.
    #[inline]
    pub(super) fn find<'a, D: RowData + ?Sized>(&'a self, data: &D, k: usize, key: &[i64], delta: Option<u32>) -> Found<'a> {
        // No key: every row, in no order of its hash read.
        if self.hashed > 0 && !key.is_empty() {
            let (buf, n) = self.hashed_key(key);
            let cols = self.hash_cols();
            let mut hints = [0u32; HINTS];
            self.hash_guess(buf[0], &mut hints);
            return self.find_at_rows(&HashLed { data, key: &cols, hashes: &self.hashes }, k, &buf[..n], delta, &mut hints);
        }
        self.find_rows(data, k, key, delta)
    }
    /// `find_at_rows`, `key` as `find`'s.
    #[inline]
    pub(super) fn find_at<'a, D: RowData + ?Sized>(&'a self, data: &D, k: usize, key: &[i64], delta: Option<u32>, hints: &mut [u32; HINTS]) -> Found<'a> {
        if self.hashed > 0 && !key.is_empty() {
            let (buf, n) = self.hashed_key(key);
            let cols = self.hash_cols();
            self.hash_guess(buf[0], hints);
            return self.find_at_rows(&HashLed { data, key: &cols, hashes: &self.hashes }, k, &buf[..n], delta, hints);
        }
        self.find_at_rows(data, k, key, delta, hints)
    }
    /// `each_group_rows` on its first `m` key columns (`key_cols`): a hash-led order's groups, of a key holding every
    /// column it hashes, in its hashes' order, not its values'.
    pub(super) fn each_group<D: RowData + ?Sized>(&self, data: &D, k: usize, m: usize, mut f: impl FnMut(Part<'_>)) {
        self.each_group_while(data, k, m, |p| {
            f(p);
            true
        })
    }
    /// `each_group`, stopping where `f` answers `false`.
    pub(super) fn each_group_while<D: RowData + ?Sized>(&self, data: &D, k: usize, m: usize, f: impl FnMut(Part<'_>) -> bool) {
        if self.hashed > 0 {
            assert!(m >= self.hashed, "a hash-led order's groups hold every column it hashes");
            let key = self.hash_cols();
            return self.each_group_rows(&HashLed { data, key: &key, hashes: &self.hashes }, k, m + 1, f);
        }
        self.each_group_rows(data, k, m, f)
    }
    /// Whether its groups of one value of column `c` are each one stretch (`each_group` of 1): an order led by `c`, or
    /// by the hash of `c` alone.
    pub(super) fn groups_on(&self, c: usize) -> bool {
        if self.hashed > 0 { self.hash_key() == [c] } else { self.cols.first() == Some(&c) }
    }
    /// The first place a run breaks its order (`cmp_rows`: its columns, then the id), as (run, place, its runs), for
    /// a check (`order_verify`).
    pub(super) fn first_unsorted<D: RowData + ?Sized>(&self, data: &D, k: usize) -> Option<(usize, usize, usize)> {
        let key = self.hash_cols();
        let w = HashLed { data, key: &key, hashes: &self.hashes };
        let cols = &self.cols;
        self.runs.iter().enumerate().find_map(|(r, (run, _))| {
            (1..run.ids.len()).find(|&i| cmp_rows(&w, k, cols, run.ids.get(i - 1), run.ids.get(i)).is_gt()).map(|i| (r, i, self.runs.len()))
        })
    }
    /// Each run's search started where a hash `h` lies by its value (`hints`): hashes spread evenly over their range,
    /// so its place is about its share of the range, as `SortedHash::candidates` places a probe. A run's search then
    /// gallops from there, where the last key's place (a sorted batch's) says nothing of a hash's.
    #[inline]
    fn hash_guess(&self, h: i64, hints: &mut [u32; HINTS]) {
        let u = h as u64;
        for ((run, _), hint) in self.runs.iter().zip(hints.iter_mut()) {
            // bits: the hash's share of the run's length, a multiply-shift (a hash, not an id)
            *hint = ((u * run.ids.len() as u64) >> 32) as u32;
        }
    }

    /// `key` (in `key_cols`' order) with its hash in front.
    #[inline]
    fn hashed_key(&self, key: &[i64]) -> ([i64; HASHED_KEY], usize) {
        assert!(key.len() >= self.hashed && key.len() < HASHED_KEY, "a hash-led order's key holds every column it hashes");
        let mut buf = [0i64; HASHED_KEY];
        buf[0] = i64::from(row_hash(key[..self.hashed].iter().copied()));
        buf[1..=key.len()].copy_from_slice(key);
        (buf, key.len() + 1)
    }
}

/// A hash-led order's longest key with its hash.
const HASHED_KEY: usize = 64;

/// Measurement aid (`RERAIL_SPIKE_PRESORTED`): how much of each run's rows come already in the order's key order
/// (row id order), the case known-sorted ranges would skip the sort for.
pub mod presorted {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    /// [derived input orders, component orders] × [runs, rows, runs wholly in order, rows in stretches of 64 or more
    /// in order, stretches of 64 or more].
    /// And [other sorts' sites (`FRESH`, `SCAN`, `REORDER`)] × [sorts, rows, sorts wholly in order, rows in stretches
    /// of 64 or more in order, rows taken as known sorted]. The run's (decision 0442).
    #[derive(Default)]
    struct Counts {
        orders: [[AtomicU64; 8]; 2],
        sites: [[AtomicU64; 5]; 3],
        settles: [AtomicU64; SETTLE.len()],
    }
    /// What a wave's batch settle (`Fresh::settle`) did, each counted over the run: its parts, in the order `settle`
    /// takes them.
    pub const SETTLE: [&str; 9] = ["settles", "sorted whole", "rows in", "distinct", "checked one by one (rows pushed since the last wave)",
                                   "held", "settled rows merged", "rows out", "runs searched a row (beyond one)"];
    /// A settle's counts (`SETTLE`'s), when measuring.
    pub fn settled(v: [u64; SETTLE.len()]) {
        if counting() {
            let all = counts();
            for (a, x) in all.settles.iter().zip(v) {
                a.fetch_add(x, Relaxed);
            }
        }
    }
    fn counts() -> std::sync::Arc<Counts> {
        rerail_prof::code_rule_dsl::logic::profile::local::<Counts>()
    }
    /// Rows a run took in place, known sorted (decision 0180), into `orders[_][6]`, when measuring.
    pub(super) fn known(rows: u64, printed: bool) {
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_SPIKE_PRESORTED").is_some()) {
            counts().orders[usize::from(!printed)][6].fetch_add(rows, Relaxed);
        }
    }
    /// Rows a run took as they lay, sorted within the ties of a leading part of its order alone (`Index::run_led`),
    /// into `orders[_][7]`, when measuring.
    pub(super) fn led(rows: u64, printed: bool) {
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_SPIKE_PRESORTED").is_some()) {
            counts().orders[usize::from(!printed)][7].fetch_add(rows, Relaxed);
        }
    }
    /// A run's build time (ns), into `orders[_][5]`, when measuring.
    pub(super) struct Timed(Option<(std::time::Instant, bool)>);
    impl Timed {
        pub(super) fn start(printed: bool) -> Timed {
            Timed(std::env::var_os("RERAIL_SPIKE_PRESORTED").is_some().then(|| (std::time::Instant::now(), printed)))
        }
    }
    impl Drop for Timed {
        fn drop(&mut self) {
            if let Some((t, printed)) = self.0 {
                counts().orders[usize::from(!printed)][5].fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
            }
        }
    }
    pub(super) fn note<D: RowData + ?Sized>(data: &D, k: usize, cols: &[usize], lo: u32, hi: u32, printed: bool) {
        // `time`: the builds timed only, not counted (the count's pass over the rows would be timed too).
        if !rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SPIKE_PRESORTED").is_ok_and(|v| v != "time")) || hi <= lo {
            return;
        }
        let all = counts();
        let c = &all.orders[usize::from(!printed)];
        let (mut start, mut long, mut stretches, mut whole) = (lo, 0u64, 0u64, true);
        let mut close = |start: u32, end: u32| if end - start >= 64 { long += u64::from(end - start); stretches += 1; };
        for id in lo + 1..hi {
            if cmp_ids(data, k, cols, id - 1, id) == Ordering::Greater {
                close(start, id);
                start = id;
                whole = false;
            }
        }
        close(start, hi);
        for (i, v) in [1, u64::from(hi - lo), u64::from(whole), long, stretches].into_iter().enumerate() {
            c[i].fetch_add(v, Relaxed);
        }
    }
    /// Other sorts: [a wave's batch (`Fresh::settle`), a scan for the next step's probes (`scan_order`), an order
    /// sorted again on other columns (`reorder`)] × [sorts, rows, sorts wholly in order, rows in stretches of 64 or
    /// more in order, rows taken as known sorted].
    pub const FRESH: usize = 0;
    pub const SCAN: usize = 1;
    pub const REORDER: usize = 2;
    fn counting() -> bool {
        rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SPIKE_PRESORTED").is_ok_and(|v| v != "time"))
    }
    /// A sort at `site` of `n` items, `descent(i)` telling item `i` is before item `i - 1` in the wanted order.
    pub fn site(site: usize, n: usize, descent: impl Fn(usize) -> bool) {
        if !counting() || n == 0 {
            return;
        }
        let (mut start, mut long, mut whole) = (0usize, 0u64, true);
        for i in 1..n {
            if descent(i) {
                if i - start >= 64 { long += (i - start) as u64; }
                start = i;
                whole = false;
            }
        }
        if n - start >= 64 { long += (n - start) as u64; }
        let all = counts();
        for (i, v) in [1, n as u64, u64::from(whole), long].into_iter().enumerate() {
            all.sites[site][i].fetch_add(v, Relaxed);
        }
    }
    /// Rows a sort at `site` took as known sorted, not sorted.
    pub fn site_known(site: usize, rows: u64) {
        if counting() {
            counts().sites[site][4].fetch_add(rows, Relaxed);
        }
    }
    pub fn report() -> String {
        let all = counts();
        let row = |i: usize| all.orders[i].iter().map(|a| a.load(Relaxed)).collect::<Vec<_>>();
        let (d, o) = (row(0), row(1));
        let sites = ["wave batches", "scans for the next probe", "orders sorted again"].iter().enumerate().map(|(i, name)| {
            let v: Vector<u64> = all.sites[i].iter().map(|a| a.load(Relaxed)).collect();
            format!("; {name}: {} sorts ({} wholly in order), {} rows, {} in order in stretches of 64+ ({:.0}%), {} known sorted", v[0], v[2], v[1], v[3], v[3] as f64 * 100.0 / v[1].max(1) as f64, v[4])
        }).collect::<String>();
        let f = |v: &[u64]| format!("{} runs ({} wholly in order), {} rows, {} in order in {} stretches of 64+ ({:.0}%); built in {:.1} ms; {} rows taken in place, known sorted; {} sorted within the ties of a known leading part", v[0], v[2], v[1], v[3], v[4], v[3] as f64 * 100.0 / v[1].max(1) as f64, v[5] as f64 / 1e6, v[6], v[7]);
        let settles = SETTLE.iter().zip(&all.settles).map(|(name, a)| format!("{} {name}", a.load(Relaxed))).collect::<Vec<_>>().join(", ");
        format!("derived-input orders: {}; component orders: {}{sites}; wave settles: {settles}", f(&d), f(&o))
    }
}

// The probe structures an index could be, over a run's captured relations (t50 step 5; measurement only).
#[cfg(test)]
mod index_spike;

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Pieces that come in order (each ending at or below the next's first) are one piece as they lie: a merge of them
    /// compares once a piece and moves nothing; pieces out of order are merged as before. Ties keep the left piece's.
    #[test]
    fn pieces_in_order_are_joined_not_merged() {
        use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
        let calls = AtomicUsize::new(0);
        let le = |a: u32, b: u32| { calls.fetch_add(1, Relaxed); a / 10 <= b / 10 };
        // Four pieces in order, ties across a boundary (10, 15: one value of `le`'s).
        let mut v: Vec<u32> = vec![1, 2, 10, 15, 16, 30, 31, 50];
        merge_pieces(&mut v, rerail_blocks::vector![0, 3, 5, 7, 8], le);
        assert_eq!((v, calls.load(Relaxed)), (vec![1, 2, 10, 15, 16, 30, 31, 50], 3), "one comparison a boundary, nothing moved");
        let mut v: Vec<u32> = vec![1, 50, 10, 20, 2, 60];
        merge_pieces(&mut v, rerail_blocks::vector![0, 2, 4, 6], le);
        assert_eq!(v, vec![1, 2, 10, 20, 50, 60], "out of order: merged");
        let mut v: Vec<u32> = vec![12, 30, 11, 13];
        merge_pieces(&mut v, rerail_blocks::vector![0, 2, 4], |a: u32, b: u32| a / 10 <= b / 10);
        assert_eq!(v, vec![12, 11, 13, 30], "ties keep the left piece's first");
    }

    /// Rows noted in one order a range at a time (`Sorted::note`): a range that goes on from the one before joins it;
    /// one whose first row is below the last's is a run of its own, in `laid` too (a recursion's rounds, each sorted).
    #[test]
    fn ranges_in_one_order_are_runs_of_their_own_unless_they_go_on() {
        let data: Vec<i64> = [[1, 0], [2, 0], [3, 0], [4, 1], [1, 5], [2, 5]].into_iter().flatten().collect();
        let mut s = Sorted::no_rows();
        s.note(&data[..], 2, &[0, 1], 0, 3);
        s.note(&data[..], 2, &[0, 1], 3, 4);
        s.note(&data[..], 2, &[0, 1], 4, 6);
        let laid = s.laid(6).unwrap();
        let runs: Vec<(u32, u32)> = laid.runs().map(|(a, b, _)| (a, b)).collect();
        assert_eq!(runs, vec![(0, 4), (4, 6)], "the range that goes on joined, the one below it not");
    }

    /// Rows that lie strictly sorted on every column in turn (a kept entry's canonical order) give `Index::of_lex`,
    /// the rows as they lie, the order on every column a sort of the rows gives: the same ids in the same order.
    /// Column 0 holds node-like ids (a document in the high bits), a negative value, and values many rows share.
    #[test]
    fn an_order_of_rows_in_lex_order_is_the_sorted_order() {
        let k = 3;
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut rows: Vec<[i64; 3]> = (0..5000).map(|_| {
            let r = next();
            let lead = if r % 97 == 0 { -5 } else { ((r >> 8) % 40) as i64 * (1 << 32) + ((r >> 20) % 30) as i64 };
            [lead, ((r >> 32) % 7) as i64, ((r >> 40) % 50) as i64]
        }).collect();
        rows.sort_unstable();
        rows.dedup();
        let data: Vec<i64> = rows.iter().flatten().copied().collect();
        let n = rows.len() as u32;
        let lex = Index::of_lex(&data[..], k, n);
        let mut sorted = Index::new((0..k).collect());
        sorted.add_run(&data[..], k, 0, n as usize, 0);
        let (a, b) = (&lex.runs[0].0, &sorted.runs[0].0);
        assert_eq!(a.ids.iter().collect::<Vec<_>>(), b.ids.iter().collect::<Vec<_>>(), "the ids in the sorted order");
        assert!(matches!(a.ids, Ids::Rows(0, m) if m == n), "the rows in place, no list");
        assert_eq!(a.fences.iter().collect::<Vec<_>>(), b.fences.iter().collect::<Vec<_>>(), "fenced as the sorted order is");
        // Probed as a kept relation's rows are (`held_sorted`): every row held, past the first block too.
        let order: Vec<u32> = (0..n).step_by(7).collect();
        let mut held = vec![false; order.len()];
        lex.held_sorted(&data[..], k, &data[..], &order, |_| true, &mut held);
        assert!(held.iter().all(|&h| h), "every row held by its order");
        for r in rows.iter().step_by(13) {
            assert!(super::super::find_row(std::slice::from_ref(&lex), &data[..], k, r, |_| false).is_some(), "{r:?} found by its order");
        }
    }

    /// Rows in the order on an order's leading column (`Sorted::led`): its run takes them as they lie and sorts each
    /// group of ties alone (`Index::run_led`), one column past it as pairs, more by the general sort; the run is the
    /// order's whole sort, and its probes find each key.
    #[test]
    fn rows_in_order_on_a_leading_column_sort_their_ties_alone() {
        for k in [2usize, 3] {
            let n = 2_000u32;
            let data: Vec<i64> = (0..i64::from(n)).flat_map(|i| [(i * 7919) % 13, i / 7, (i * 31) % 5].into_iter().take(k)).collect();
            let mut sorted = Sorted::no_rows();
            sorted.note(&data[..], k, &[1], 0, n);
            let cols: Vector<usize> = [1usize, 0, 2].into_iter().take(k).collect();
            assert_eq!(sorted.led(&cols, 0, n), vec![(0, n, 1)], "known on the order's first column");
            assert_eq!(sorted.lying(0, n), Some(vec![1]));
            let mut ix = Index::led(cols.clone());
            ix.add_run_known(&data[..], k, 0, n as usize, 1, &sorted);
            assert_eq!(ix.runs(), 1);
            let got: Vec<u32> = (0..n as usize).map(|i| ix.runs[0].0.ids.get(i)).collect();
            let mut want: Vec<u32> = (0..n).collect();
            want.sort_by(|&a, &b| cmp_rows(&data[..], k, &cols, a, b));
            assert_eq!(got, want, "{k} columns: the order's whole sort");
            for id in (0..n).step_by(37) {
                let key: Vec<i64> = cols.iter().map(|&c| data[id as usize * k + c]).collect();
                let found: Vec<u32> = ix.runs[0].0.find(&data[..], k, &cols, ix.printed, &key).iter().collect();
                assert!(found.contains(&id), "{k} columns: row {id} found by its key");
            }
        }
    }

    /// Inside a build other jobs may wait for (`inline`, a lazy order's), sorts and merges stay on the thread, nested
    /// builds too, and leave it as they found it, a panic included; outside, a large one goes on the pool. The sort's
    /// result is one thread's either way.
    #[test]
    fn a_build_others_wait_for_sorts_on_its_own_thread() {
        let pool = crate::threads::max() > 1;
        assert_eq!(on_pool(), pool);
        inline(|| {
            assert!(!on_pool());
            inline(|| assert!(!on_pool()));
            assert!(!on_pool());
            let mut v: Vector<u64> = (0..PAR_ROWS as u64 * 2).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20).collect();
            let mut want = v.clone();
            want.sort_unstable();
            sort_unstable_par(&mut v);
            assert_eq!(v, want);
        });
        assert_eq!(on_pool(), pool);
        assert!(std::panic::catch_unwind(|| inline(|| panic!("a build that fails"))).is_err());
        assert_eq!(on_pool(), pool);
    }

    /// Decision 0294: a merge of pieces on the pool puts out what one thread's does, ties included (the left piece's
    /// first: items equal by `le` and told apart by their ids), whatever the pieces' sizes; and a sort on the pool is
    /// one thread's.
    #[test]
    fn merges_and_sorts_on_the_pool_are_one_threads() {
        let mut x = 0x9E37_79B9u64;
        let mut next = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        // Ids whose key (`id / 3 % 1000`) ties often; pieces of very different sizes, each sorted by key.
        for sizes in [vec![200_000, 3, 70_000, 1], vec![1 << 17; 5], vec![90_000]] {
            let mut v: Vector<u32> = rerail_blocks::vector::Vector::new();
            let mut bounds = rerail_blocks::vector![0];
            for &n in &sizes {
                let mut piece: Vector<u32> = (0..n).map(|_| (next() % 4_000_000) as u32).collect();
                piece.sort_by_key(|&id| id / 3 % 1000);
                v.extend(piece);
                bounds.push(v.len());
            }
            let le = |a: u32, b: u32| a / 3 % 1000 <= b / 3 % 1000;
            let mut serial = v.clone();
            let mut b = bounds.clone();
            // One thread's merge: the loop `merge_pieces` runs below `PAR_ROWS`.
            while b.len() > 2 {
                let mut buf = rerail_blocks::vector::Vector::new();
                let mut nb = rerail_blocks::vector![0];
                for p in (0..b.len() - 1).step_by(2) {
                    let (lo, mid) = (b[p], b[p + 1]);
                    let hi = if p + 2 < b.len() { b[p + 2] } else { mid };
                    let (mut i, mut j) = (lo, mid);
                    while i < mid && j < hi { if le(serial[i], serial[j]) { buf.push(serial[i]); i += 1 } else { buf.push(serial[j]); j += 1 } }
                    buf.extend_from_slice(&serial[i..mid]);
                    buf.extend_from_slice(&serial[j..hi]);
                    nb.push(hi);
                }
                serial = buf;
                b = nb;
            }
            merge_pieces_par(&mut v, bounds, le);
            assert_eq!(v, serial, "pieces {sizes:?}");
        }
        let mut keys: Vector<u64> = (0..300_000).map(|_| next()).collect();
        let mut one = keys.clone();
        one.sort_unstable();
        sort_unstable_par(&mut keys);
        assert_eq!(keys, one);
    }

    /// Decision 0384 step 4: an order's runs over a relation's rows keep their arrays (ids, fences, prints) in
    /// the relation's block, merged runs too, and answer as before.
    #[test]
    fn a_relations_runs_lie_in_its_block() {
        let k = 2;
        let mut rows = super::super::rows::Rows::new(k);
        let vals: Vector<i64> = (0..3000i64).flat_map(|i| [(i * 7919) % 101, i]).collect();
        // A test's rows
        rows.extend_from_slice(&vals);
        let home = rows.home().expect("a home").facts().clone();
        let block = |v: Option<&Arc<super::super::rows::Facts>>| v.is_some_and(|f| Arc::ptr_eq(f, &home));
        for (ix, printed) in [(Index::new(rerail_blocks::vector![0, 1]), false), (Index::printed(rerail_blocks::vector![0]), true)] {
            let mut ix = ix;
            ix.add_run(&rows, k, 0, 1000, 1);
            ix.add_run(&rows, k, 1000, 3000, 2);
            *ix.rent.get_mut() = u64::MAX / 16;
            ix.settle(&rows, k, 3);
            assert_eq!(ix.runs(), 1, "merged");
            let run = &ix.runs[0].0;
            let Ids::List(ids) = &run.ids else { panic!("ids listed") };
            assert!(block(ids.facts()), "ids in the relation's block");
            assert!(block(run.fences.facts()), "fences in the relation's block");
            assert!(!printed || block(run.prints.facts()), "prints in the relation's block");
            let want: Vector<u32> = (0..3000u32).filter(|&i| vals[i as usize * 2] == 5).collect();
            let mut got: Vector<u32> = ix.find(&rows, k, &[5], None).ids().collect();
            got.sort_unstable();
            assert_eq!(got, want);
        }
    }

    #[test]
    fn orders_find_prefixes_merge_and_delta() {
        let k = 3;
        // Rows (i % 10, i % 7, i) for i in 0..2000: three waves of rows.
        let rows: Vector<i64> = (0..2000i64).flat_map(|i| [i % 10, i % 7, i]).collect();
        let mut by = Index::new(rerail_blocks::vector![0, 1, 2]);
        let mut by10 = Index::new(rerail_blocks::vector![1, 0, 2]);
        for (w, (lo, hi)) in [(0, 700), (700, 1500), (1500, 2000)].into_iter().enumerate() {
            by.add_run(&rows, k, lo, hi, w as u32 + 1);
            by10.add_run(&rows, k, lo, hi, w as u32 + 1);
        }
        assert!(by.answers(&[0]) && by.answers(&[1, 0]) && !by.answers(&[1]));
        assert_eq!(by.find(&rows, k, &[3], None).len(), 200);
        assert_eq!(by.find(&rows, k, &[3, 4], None).len(), 28);
        assert_eq!(by10.find(&rows, k, &[4, 3], None).len(), 28);
        assert_eq!(by.find(&rows, k, &[3, 4, 1243], None).len(), 1);
        // The delta: the last wave's rows of key 3.
        assert_eq!(by.find(&rows, k, &[3], Some(3)).len(), 50);
        assert_eq!(by.find(&rows, k, &[11], None).len(), 0);
        // Probed often enough, the runs older than wave 4 merge; a key's rows stay the same.
        for _ in 0..1000 {
            by.find(&rows, k, &[5, 5], None);
        }
        by.settle(&rows, k, 4);
        assert_eq!(by.runs(), 1);
        assert_eq!(by.find(&rows, k, &[5, 5], None).len(), 29);
        let (mut groups, mut seen) = (0, 0);
        by.each_group(&rows, k, 1, |ids| {
            groups += 1;
            seen += ids.len();
        });
        assert_eq!((groups, seen), (10, 2000));
        // Rarely probed, they stay apart; a delta probe reads one run and pays no rent.
        for _ in 0..1000 {
            by10.find(&rows, k, &[5], Some(3));
        }
        by10.settle(&rows, k, 4);
        assert_eq!(by10.runs(), 3);
        by10.tier(&rows, k, 2);
        assert_eq!(by10.runs(), 2);
        assert_eq!(by10.find(&rows, k, &[3], None).len(), (0..2000).filter(|i| i % 7 == 3).count());
    }

    /// A key's rows in an order whose next column is `c` narrowed to a range of `c` (`Found::within`) are the rows a
    /// filter of the key's rows keeps, over several runs, each end in the range or not, one end or both.
    #[test]
    fn a_keys_rows_in_a_range_of_the_next_column_are_found_by_searching() {
        let k = 3;
        let rows: Vector<i64> = (0..2000u32).flat_map(|i| [i64::from(i % 10), i64::from((i * 7) % 300), i64::from(i)]).collect();
        let mut by = Index::new(rerail_blocks::vector![0, 1, 2]);
        for (w, (lo, hi)) in [(0, 700), (700, 1500), (1500, 2000)].into_iter().enumerate() {
            by.add_run(&rows, k, lo, hi, w as u32 + 1);
        }
        let value = |id: u32, c: usize| rows[id as usize * k + c];
        for (lo, hi) in [(Some((40, false)), Some((90, false))), (Some((40, true)), Some((90, true))), (None, Some((5, false))), (Some((295, false)), None), (Some((90, false)), Some((40, false)))] {
            let found = by.find_at(&rows, k, &[3], None, &mut [0; HINTS]);
            let mut got: Vector<u32> = found.within(&rows, k, 1, lo, hi).ids().collect();
            got.sort_unstable();
            let inside = |v: i64| lo.is_none_or(|(x, eq)| v > x || eq && v == x) && hi.is_none_or(|(x, eq)| v < x || eq && v == x);
            let mut want: Vector<u32> = found.ids().filter(|&id| inside(value(id, 1))).collect();
            want.sort_unstable();
            assert_eq!(got, want, "{lo:?} {hi:?}");
        }
    }

    /// A small run merged into a large one by binary searches (`galloped`) is the walking merge's run: the same ids,
    /// prints and fences, for full-row, prefix and printed orders, the small run on either side.
    #[test]
    fn a_galloped_merge_is_the_walking_merge() {
        let k = 3;
        let rows: Vector<i64> = (0..2100u32).flat_map(|i| [i64::from(i % 37), i64::from((i * 7) % 11), i64::from(i % 500)]).collect();
        for (cols, printed) in [(rerail_blocks::vector![0, 1, 2], false), (rerail_blocks::vector![0], false), (rerail_blocks::vector![1, 0], true), (rerail_blocks::vector![2], false)] {
            let mut ix = if printed { Index::printed(cols.clone()) } else { Index::new(cols.clone()) };
            ix.add_run_in(&rows[..], k, 0, 2000, 1, &[]);
            ix.add_run_in(&rows[..], k, 2000, 2100, 2, &[]);
            let (large, small) = (&ix.runs[0].0, &ix.runs[1].0);
            for (x, y) in [(large, small), (small, large)] {
                let walked = Run::walked(&rows[..], k, &cols, x, y);
                let galloped = if x.ids.len() > y.ids.len() { Run::galloped(&rows[..], k, &cols, x, y) } else { Run::galloped(&rows[..], k, &cols, y, x) };
                assert_eq!(walked.ids.to_vec(), galloped.ids.to_vec(), "{cols:?}");
                assert_eq!((&walked.prints, &walked.fences), (&galloped.prints, &galloped.fences), "{cols:?}");
            }
        }
    }

    /// A chain of runs of rows in place that meet in order, joined at once (`Index::joined_in_place`), is the run
    /// `Run::merge` makes of them two at a time: rows, prints and fences, for full-row, prefix and
    /// printed orders; a run whose first row orders before the last one's ends the chain there.
    #[test]
    fn runs_in_place_joined_at_once_are_the_pairwise_joins() {
        let k = 3;
        // Sorted on every column, but for one step down at row 1500 (two chains).
        let rows: Vector<i64> = (0..3000u32).flat_map(|i| { let j = if i < 1500 { i } else { i - 1500 }; [i64::from(j / 50), i64::from((j / 5) % 10), i64::from(j % 5)] }).collect();
        for (cols, printed) in [(rerail_blocks::vector![0, 1, 2], false), (rerail_blocks::vector![0], false), (rerail_blocks::vector![0, 1], true)] {
            let mut ix = if printed { Index::printed(cols.clone()) } else { Index::new(cols.clone()) };
            let mut at = 0u32;
            for len in [1u32, 300, 2, 777, 50, 1, 369, 9, 400, 3, 1000, 88] {
                ix.add_run_in(&rows[..], k, at as usize, (at + len) as usize, 1, &[(at, at + len)]);
                at += len;
            }
            let parts: Vec<Arc<Run>> = ix.runs.iter().map(|(r, _)| Arc::clone(r)).collect();
            let mut pairwise: Vec<Run> = Vec::new();
            for p in &parts {
                if let Some(last) = pairwise.last() {
                    let m = Run::merge(&rows[..], k, &cols, last, p);
                    if matches!(m.ids, Ids::Rows(..)) {
                        *pairwise.last_mut().expect("a run") = m;
                        continue;
                    }
                }
                pairwise.push((**p).clone());
            }
            let once = Index::joined_in_place(&rows[..], k, &cols, parts);
            assert_eq!(once.len(), pairwise.len(), "{cols:?}: the chains");
            assert!(once.len() >= 2, "{cols:?}: the step down ends a chain");
            for (a, b) in once.iter().zip(&pairwise) {
                assert_eq!(a.ids.to_vec(), b.ids.to_vec(), "{cols:?}");
                assert_eq!((&a.prints, &a.fences), (&b.prints, &b.fences), "{cols:?}");
            }
        }
    }

    /// Many runs merged at once on their keys (`merged_keyed`, a frozen order's `tier` to one run) are the pairwise
    /// merge's run (`merged`): ids, prints and fences, for full-row, prefix and printed orders, runs of
    /// rows in place (some meeting, some not) among sorted ones, as a device fixpoint leaves them a round each.
    #[test]
    fn many_runs_merged_on_their_keys_are_the_pairwise_merge() {
        let k = 3;
        let rows: Vector<i64> = (0..6000u32).flat_map(|i| [i64::from(i % 37), i64::from((i * 7) % 11), i64::from((i * 13) % 500)]).collect();
        for (cols, printed) in [(rerail_blocks::vector![0, 1, 2], false), (rerail_blocks::vector![0], false), (rerail_blocks::vector![1, 0], true), (rerail_blocks::vector![2], false)] {
            let mut ix = if printed { Index::printed(cols.clone()) } else { Index::new(cols.clone()) };
            // Rounds of uneven sizes, sorted each; a few laid out in place.
            let mut at = 0usize;
            let mut wave = 1;
            for len in [1usize, 300, 2, 777, 50, 1, 1200, 9, 400, 3, 1000, 600, 1657] {
                let hi = at + len;
                ix.add_run_in(&rows[..], k, at, hi, wave, &[]);
                (at, wave) = (hi, wave + 1);
            }
            assert!(ix.runs.len() > 10, "{cols:?}");
            let parts: Vec<Arc<Run>> = ix.runs.iter().map(|(r, _)| Arc::clone(r)).collect();
            let pairwise = Index::merged(&rows[..], k, &cols, parts.clone());
            let keyed = Index::merged_keyed(&rows[..], k, &cols, parts);
            assert_eq!(pairwise.ids.to_vec(), keyed.ids.to_vec(), "{cols:?}");
            assert_eq!((&pairwise.prints, &pairwise.fences), (&keyed.prints, &keyed.fences), "{cols:?}");
            let mut tiered = ix.clone();
            tiered.tier(&rows[..], k, 1);
            assert_eq!((tiered.runs.len(), tiered.runs[0].0.ids.to_vec()), (1, pairwise.ids.to_vec()), "{cols:?}: tier");
        }
    }

    /// Rows known sorted (decision 0180) make runs in place that answer as the sorted runs do: whole and partial
    /// knowledge (pieces in place merged with sorted ones), the full-row order and a prefix order implied by it,
    /// printed orders, probes by `find` and `find_at`, the dedup test, groups, and merges (runs in place that meet in
    /// order stay in place: no ids listed). A full-row range implies its prefixes.
    #[test]
    fn runs_of_rows_known_sorted_answer_as_sorted_runs() {
        let k = 3;
        let n = 3000u32;
        // Three waves, each written sorted by the full-row order, as `Fresh::settle` writes them; a fourth sorted by
        // [0, 1].
        let mut rows: Vector<i64> = rerail_blocks::vector::Vector::new();
        let mut known = Sorted::no_rows();
        let full: Vector<usize> = rerail_blocks::vector![0, 1, 2];
        let waves = [(0u32, 900u32), (900, 2000), (2000, 2600), (2600, n)];
        for (w, &(lo, hi)) in waves.iter().enumerate() {
            let mut wave: Vector<[i64; 3]> = (lo..hi).map(|i| [i64::from(i % 37), i64::from((i * 7) % 11), i64::from(i)]).collect();
            if w < 3 {
                wave.sort_by(|a, b| cmp_vals(&full, a, b));
            } else {
                wave.sort_by(|a, b| cmp_vals(&[0, 1], a, b).then(a[2].cmp(&b[2])));
            }
            rows.extend(wave.iter().flatten());
            known.note(&rows[..], k, if w < 3 { &full } else { &[0, 1, 2][..2] }, lo, hi);
        }
        assert_eq!(known.rows(), u64::from(n));
        assert_eq!(known.within(&[0], 0, n).iter().map(|&(a, b)| b - a).sum::<u32>(), n, "every range implies its lead's order");
        let ids = |f: Found| { let mut v: Vector<u32> = f.ids().collect(); v.sort_unstable(); v };
        for (cols, printed) in [(rerail_blocks::vector![0, 1, 2], false), (rerail_blocks::vector![0], false), (rerail_blocks::vector![0, 1], true), (rerail_blocks::vector![0], true)] {
            let make = |use_known: bool| {
                let mut ix = if printed { Index::printed(cols.clone()) } else { Index::new(cols.clone()) };
                for (w, &(lo, hi)) in waves.iter().enumerate() {
                    // Partial knowledge too: the second wave's range told only for its first half.
                    let mut kn = if use_known { known.within(&cols, lo, hi) } else { Vec::new() };
                    if w == 1 { kn.iter_mut().for_each(|r| r.1 = r.1.min(1450)); }
                    ix.add_run_in(&rows[..], k, lo as usize, hi as usize, w as u32 + 1, &kn);
                }
                ix
            };
            let (plain, placed) = (make(false), make(true));
            for (a, b) in plain.runs.iter().zip(&placed.runs) {
                assert_eq!(a.0.ids.to_vec(), b.0.ids.to_vec(), "{cols:?}: the same order");
                assert_eq!((&a.0.prints, &a.0.fences), (&b.0.prints, &b.0.fences), "{cols:?}");
            }
            if cols != [0] || printed {
                assert!(placed.bytes() < plain.bytes(), "{cols:?}: runs in place list no ids");
            }
            let check = |ix_a: &Index, ix_b: &Index| {
                let (mut ha, mut hb) = ([0u32; HINTS], [0u32; HINTS]);
                for a in 0..40i64 {
                    for b in [None, Some(3i64), Some(12)] {
                        let key: Vector<i64> = std::iter::once(a).chain(b).take(cols.len()).collect();
                        for delta in [None, Some(2), Some(4)] {
                            assert_eq!(ids(ix_a.find(&rows[..], k, &key, delta)), ids(ix_b.find(&rows[..], k, &key, delta)), "{cols:?} {key:?} {delta:?}");
                        }
                        assert_eq!(ids(ix_a.find_at(&rows[..], k, &key, None, &mut ha)), ids(ix_b.find_at(&rows[..], k, &key, None, &mut hb)), "{cols:?} {key:?}");
                    }
                }
                let groups = |ix: &Index| { let mut g: Vec<Vector<u32>> = Vec::new(); ix.each_group(&rows[..], k, 1, |p| g.push(p.iter().collect())); g };
                assert_eq!(groups(ix_a), groups(ix_b), "{cols:?}: groups");
            };
            check(&plain, &placed);
            if cols.len() == k {
                // The dedup test, over rows held and not.
                let probe: Vector<i64> = (0..200i64).flat_map(|i| [i % 40, (i * 7) % 12, i * 15]).collect();
                let mut order: Vector<u32> = (0..200).collect();
                order.sort_by(|&a, &b| cmp_vals(&cols, &probe[a as usize * k..][..k], &probe[b as usize * k..][..k]));
                let (mut ha, mut hb) = (vec![false; 200], vec![false; 200]);
                plain.held_sorted(&rows[..], k, &probe[..], &order, |_| true, &mut ha);
                placed.held_sorted(&rows[..], k, &probe[..], &order, |_| true, &mut hb);
                assert_eq!(ha, hb);
                assert!(ha.iter().any(|&h| h) && ha.iter().any(|&h| !h));
            }
            // Merged (a frozen order's one run): the same rows, and the same answers.
            let (mut pm, mut qm) = (plain.clone(), placed.clone());
            pm.tier(&rows[..], k, 1);
            qm.tier(&rows[..], k, 1);
            assert_eq!(pm.runs[0].0.ids.to_vec(), qm.runs[0].0.ids.to_vec(), "{cols:?}: merged");
            check(&pm, &qm);
        }
        // Runs in place that meet in order merge in place.
        let mut one = Index::new(rerail_blocks::vector![0, 1]);
        one.add_run_in(&rows[..], k, 2600, 2800, 1, &[(2600, 2800)]);
        one.add_run_in(&rows[..], k, 2800, n as usize, 1, &[(2800, n)]);
        one.tier(&rows[..], k, 1);
        assert!(matches!(one.runs[0].0.ids, Ids::Rows(2600, 3000)), "joined in place");
    }

    /// Pieces known sorted, merged with the sorted stretches between them (`sort_pieces`), give the full sort's
    /// order: no pieces, one piece covering all, pieces at either end, many short ones, ties between pieces (kept
    /// left first), and stretches between them in any order.
    #[test]
    fn pieces_known_sorted_merge_into_the_sort() {
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rand = move |m: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x % m };
        for case in 0..40 {
            let n = [0usize, 1, 7, 300, 2000][case % 5];
            let vals: Vector<u64> = (0..n).map(|_| rand(50)).collect();
            // Pieces: ranges sorted in place in `v` (positions), with unsorted stretches between.
            let mut v: Vector<u32> = (0..n as u32).collect();
            let mut known = Vec::new();
            let mut at = 0;
            while at < n {
                let len = (1 + rand(if case % 3 == 0 { 400 } else { 40 }) as usize).min(n - at);
                if rand(3) > 0 {
                    v[at..at + len].sort_by_key(|&i| vals[i as usize]);
                    known.push((at, at + len));
                }
                at += len;
            }
            if case == 4 {
                v.sort_by_key(|&i| vals[i as usize]);
                known = vec![(0, n)];
            }
            let mut want = v.clone();
            want.sort_by_key(|&i| vals[i as usize]);
            let taken = sort_pieces(&mut v, &known, |s| s.sort_by_key(|&i| vals[i as usize]), |a, b| vals[a as usize] <= vals[b as usize]);
            assert_eq!(v.iter().map(|&i| vals[i as usize]).collect::<Vec<_>>(), want.iter().map(|&i| vals[i as usize]).collect::<Vec<_>>(), "case {case}");
            let mut same = v.clone();
            same.sort_unstable();
            assert_eq!(same, (0..n as u32).collect::<Vec<_>>(), "case {case}: each item once");
            assert_eq!(taken, known.iter().map(|&(a, b)| b - a).sum::<usize>());
        }
    }

    /// Packed keys (decision 0186) sort as the 24-byte tuples do, ids and tags alike: values narrow (a u64), wide or
    /// negative (a u128), node ids (`d << 32 | x`), and too wide to pack (the tuples); one, two and three columns,
    /// keys equal in their first two values (left to `cmp`) and repeated rows (by id).
    #[test]
    fn packed_keys_sort_as_the_tuples_do() {
        let k = 3;
        let n = 3000i64;
        let shapes: [(&str, fn(i64) -> i64); 5] = [
            ("narrow", |i| i % 37),
            ("negative", |i| (i % 211) - 105),
            ("node", |i| ((i % 9) << 32) | ((i * 7) % 4001)),
            ("wide", |i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64)),
            ("extremes", |i| [i64::MIN, -1, 0, 1, i64::MAX][i as usize % 5]),
        ];
        let mut packed_seen = [false; 2];
        for (name, f) in shapes {
            let rows: Vector<i64> = (0..n).flat_map(|i| [f(i), f(i / 3), i % 5]).collect();
            for cols in [rerail_blocks::vector![0], rerail_blocks::vector![0, 1], rerail_blocks::vector![1, 0], rerail_blocks::vector![0, 1, 2]] {
                let val = |id: u32, i: usize| rows[id as usize * k + cols[i]];
                let cmp = |a: u32, b: u32| cmp_rows(&rows[..], k, &cols, a, b);
                let start: Vector<u32> = (0..n as u32).rev().collect();
                let (mut a, mut b) = (start.clone(), start);
                let packed = sort_packed(&mut a, cols.len(), &val, &cmp);
                sort_tupled(&mut b, cols.len(), val, cmp);
                packed_seen[usize::from(name == "wide")] |= packed;
                if !packed { continue }
                assert_eq!(a, b, "{name} {cols:?}");
            }
        }
        assert!(packed_seen[0], "the narrow shapes pack");
    }

    /// Values and ids that fill all 128 bits of a packed key (62 + 64 + 2) pack, and sort as the tuples do.
    #[test]
    fn keys_that_fill_128_bits_pack_and_sort_as_the_tuples_do() {
        let lead = [-9_217_541_510_037_437_257, -9_204_588_067_223_325_516, -9_196_900_843_560_476_845, -6_910_328_919_769_916_054i64];
        let rows: Vec<i64> = lead.iter().zip([i64::MIN, i64::MAX, 0, -1]).flat_map(|(&a, b)| [a, b]).collect();
        let cols = [0, 1];
        let val = |id: u32, i: usize| rows[id as usize * 2 + cols[i]];
        let cmp = |a: u32, b: u32| cmp_rows(&rows[..], 2, &cols, a, b);
        let (mut a, mut b) = (vec![3, 2, 1, 0], vec![3, 2, 1, 0]);
        assert!(sort_packed(&mut a, 2, &val, &cmp), "128 bits pack");
        sort_tupled(&mut b, 2, val, cmp);
        assert_eq!(a, b);
    }

    /// Measurement aid (decision 0186): instructions and cycles a row of the packed and tupled sorts, over orders of
    /// one and two columns shaped as the O125 replay's large derived-input builds (node ids, `file << 32 | at`).
    #[test]
    #[ignore]
    fn sort_keyed_costs() {
        let n = 50_000u32;
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rand = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        for shape in ["clustered", "shuffled", "small"] {
            let rows: Vector<i64> = (0..n as i64).flat_map(|i| {
                let node = match shape { "clustered" => ((i / 600) << 32) | ((i % 600) * 3), "shuffled" => (((rand() % 9000) as i64) << 32) | (rand() % 4000) as i64, _ => (rand() % 40_000) as i64 };
                [node, (rand() % 5000) as i64]
            }).collect();
            for cols in [vec![0usize], vec![0, 1]] {
                let k = 2;
                let val = |id: u32, i: usize| rows[id as usize * k + cols[i]];
                let cmp = |a: u32, b: u32| cmp_rows(&rows[..], k, &cols, a, b);
                let cost = |packed: bool| {
                    let (mut ins, mut cyc) = (u64::MAX, u64::MAX);
                    for _ in 0..5 {
                        let mut ids: Vector<u32> = (0..n).collect();
                        let (i0, c0) = rerail_compiler::native_cpu_codegen::retired();
                        if packed { std::hint::black_box(sort_packed(&mut ids, cols.len(), &val, &cmp)); } else { sort_tupled(&mut ids, cols.len(), val, cmp); std::hint::black_box(&ids); }
                        let (i1, c1) = rerail_compiler::native_cpu_codegen::retired();
                        ins = ins.min(i1 - i0);
                        cyc = cyc.min(c1 - c0);
                    }
                    (ins as f64 / f64::from(n), cyc as f64 / f64::from(n))
                };
                let (t, p) = (cost(false), cost(true));
                println!("sort {shape} cols {cols:?}: tupled {:.0} ins {:.0} cyc a row; packed {:.0} ins {:.0} cyc a row", t.0, t.1, p.0, p.1);
            }
        }
    }

    /// Measurement aid (AD-015, a producer's hash-led orders): CPU a row to write a relation of node-like rows in 64
    /// waves, each wave's run sorted (`add_run`), the runs merged at its close (`tier`), then a probe a row by its
    /// key, for the order led by the key's columns and the one led by their hash. Shaped as `rf_expr_rr_dk`'s.
    #[test]
    #[ignore]
    fn hash_led_order_costs() {
        let (k, n, waves) = (4usize, 1_300_000usize, 64usize);
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rand = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        // Column 0 a node (file << 32 | at), 1 a small kind, 2 a node near it, 3 an id; rows come by file.
        let rows: Vector<i64> = (0..n as i64).flat_map(|i| {
            let node = ((i / 2000) << 32) | (rand() % 6000) as i64;
            [node, (rand() % 40) as i64, node + (rand() % 50) as i64, (rand() % 100_000) as i64]
        }).collect();
        let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
        for (name, mut ix) in [("led", Index::led(rerail_blocks::vector![0, 2, 1, 3])), ("hashed", Index::hashed(&[0, 2], [1, 3]))] {
            let t0 = cpu();
            for w in 0..waves {
                let (lo, hi) = (n * w / waves, n * (w + 1) / waves);
                ix.settle(&rows, k, w as u32 + 1);
                ix.add_run(&rows, k, lo, hi, w as u32 + 1);
            }
            let t1 = cpu();
            ix.tier(&rows, k, 1);
            let t2 = cpu();
            let mut found = 0usize;
            let mut hints = [0u32; HINTS];
            for r in (0..n).step_by(7) {
                let key = [rows[r * k], rows[r * k + 2]];
                found += ix.find_at(&rows, k, &key, None, &mut hints).len();
            }
            let t3 = cpu();
            let probes = n.div_ceil(7) as f64;
            println!("{name}: runs written {:.0} ns a row, merged {:.0} ns a row, probe {:.0} ns ({found} found)", (t1 - t0) / n as f64, (t2 - t1) / n as f64, (t3 - t2) / probes);
        }
    }

    /// A printed order (a derived input's own index) finds what the plain order finds, key for key: whole keys
    /// present and absent, by `find` and by `find_at` (a sorted batch and a shuffled one), over several runs and after
    /// they merge; with one leading value spanning many fences, the order on every column, and prints equal by chance
    /// (thousands of keys over 256 prints).
    #[test]
    fn a_printed_order_finds_what_the_rows_find() {
        let k = 3;
        // Half the rows lead with 0..3 (each value over many fences), half with a wide range; keys repeat.
        let n = 6000i64;
        let rows: Vector<i64> = (0..n).flat_map(|i| [if i % 2 == 0 { i % 3 } else { (i * 7919) % 2003 }, (i * 31) % 97, i % 1009]).collect();
        let ids = |f: Found| { let mut v: Vector<u32> = f.ids().collect(); v.sort_unstable(); v };
        for cols in [rerail_blocks::vector![0], rerail_blocks::vector![0, 1], rerail_blocks::vector![0, 1, 2]] {
            let (mut plain, mut printed) = (Index::new(cols.clone()), Index::printed(cols.clone()));
            for (w, (lo, hi)) in [(0, 2500), (2500, 4000), (4000, 6000)].into_iter().enumerate() {
                plain.add_run(&rows, k, lo, hi, w as u32 + 1);
                printed.add_run(&rows, k, lo, hi, w as u32 + 1);
            }
            // Keys: every row's, and as many absent (values no row holds in some column).
            let mut keys: Vec<Vector<i64>> = (0..n as usize).map(|r| cols.iter().map(|&c| rows[r * k + c]).collect()).collect();
            keys.extend((0..n).map(|i| cols.iter().enumerate().map(|(j, _)| if j + 1 == cols.len() { 5000 + i } else { i % 3 }).collect()));
            let check = |plain: &Index, printed: &Index, keys: &[Vector<i64>]| {
                let (mut h0, mut h1) = ([0u32; HINTS], [0u32; HINTS]);
                for key in keys {
                    let want = ids(plain.find(&rows, k, key, None));
                    assert_eq!(ids(printed.find(&rows, k, key, None)), want, "{cols:?} {key:?}");
                    assert_eq!(ids(printed.find_at(&rows, k, key, None, &mut h1)), ids(plain.find_at(&rows, k, key, None, &mut h0)), "{cols:?} {key:?} (find_at)");
                    assert_eq!(ids(printed.find(&rows, k, key, Some(2))), ids(plain.find(&rows, k, key, Some(2))), "{cols:?} {key:?} (delta)");
                }
            };
            // Shuffled, then sorted as the order is (a sorted batch of probes).
            let mut shuffled = keys.clone();
            shuffled.sort_by_key(|key| key.iter().fold(0u64, |h, &v| (h ^ v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
            check(&plain, &printed, &shuffled);
            keys.sort_by(|a, b| cmp_vals(&(0..cols.len()).collect::<Vec<_>>(), a, b));
            check(&plain, &printed, &keys);
            // Merged: prints carried through, the same finds.
            plain.tier(&rows, k, 1);
            printed.tier(&rows, k, 1);
            assert_eq!(printed.runs(), 1);
            check(&plain, &printed, &shuffled);
            // A byte a row more, its chunk kept to an eighth of its class past it (`Block::try_alloc_chunk_fit`).
            let more = printed.bytes() - plain.bytes();
            assert!(more >= printed.rows() && more <= printed.rows() * 9 / 8 + 64, "a byte a row more: {more} for {}", printed.rows());
        }
    }

    /// The order on every column (the dedup test's, decision 0112): keys are found by the fences, long spans of one
    /// leading value included, and every prefix is a range.
    /// A hash-led order (`Index::hashed`): written a wave at a time and merged, a key's rows are found by its hash,
    /// every one and no other, over every run or the delta's alone; within a key its rows are in the order of the
    /// columns after it.
    #[test]
    fn a_hash_led_order_finds_each_keys_rows_by_its_hash() {
        let k = 3;
        let rows: Vec<i64> = (0..3000i64).flat_map(|i| [(i * 7) % 41, (i * 13) % 17, i]).collect();
        let mut ix = Index::hashed(&[1, 0], [2]);
        assert_eq!(ix.key_cols(), [1, 0, 2]);
        for (w, (lo, hi)) in [(0, 1000), (1000, 1700), (1700, 3000)].into_iter().enumerate() {
            ix.add_run(&rows[..], k, lo, hi, w as u32 + 1);
        }
        let check = |ix: &Index, waves: usize| {
            for a in 0..17 {
                for b in 0..41 {
                    let mut got: Vec<u32> = ix.find(&rows[..], k, &[a, b], None).ids().collect();
                    let want: Vec<u32> = (0..3000u32).filter(|&id| rows[id as usize * k + 1] == a && rows[id as usize * k] == b).collect();
                    let parts: Vec<Vec<u32>> = ix.find(&rows[..], k, &[a, b], None).parts().map(|p| p.iter().collect()).collect();
                    for p in &parts {
                        assert!(p.windows(2).all(|w| rows[w[0] as usize * k + 2] <= rows[w[1] as usize * k + 2]), "a key's rows in the order after it");
                    }
                    got.sort_unstable();
                    assert_eq!(got, want, "key ({a}, {b}), {waves} runs");
                    let delta: Vec<u32> = ix.find(&rows[..], k, &[a, b], Some(3)).ids().collect();
                    if waves == 3 {
                        assert!(delta.iter().all(|&id| id >= 1700), "the delta's rows alone");
                        assert_eq!(delta.len(), want.iter().filter(|&&id| id >= 1700).count());
                    }
                }
            }
        };
        check(&ix, 3);
        ix.tier(&rows[..], k, 1);
        assert_eq!(ix.runs(), 1);
        check(&ix, 1);
    }

    #[test]
    fn the_full_row_order_finds_keys_in_long_spans_of_one_leading_value() {
        let k = 3;
        let rows: Vector<i64> = (0..20_000i64).flat_map(|i| [i % 3, (i * 7919) % 500, i]).collect();
        let mut ix = Index::new(rerail_blocks::vector![0, 1, 2]);
        ix.add_run(&rows, k, 0, 12_000, 1);
        ix.add_run(&rows, k, 12_000, 20_000, 2);
        let want = |a: i64, b: Option<i64>| (0..20_000i64).filter(|i| i % 3 == a && b.is_none_or(|b| (i * 7919) % 500 == b)).count();
        for a in 0..4 {
            assert_eq!(ix.find(&rows, k, &[a], None).len(), want(a, None));
            for b in [0, 7, 251, 499, 500] {
                assert_eq!(ix.find(&rows, k, &[a, b], None).len(), want(a, Some(b)), "({a}, {b})");
            }
        }
        assert_eq!(ix.find(&rows, k, &[1, (4 * 7919) % 500, 4], None).len(), 1);
        assert_eq!(ix.find(&rows, k, &[1, (4 * 7919) % 500, 5], None).len(), 0);
        // The dedup test, a sorted batch: rows held and not, sorted as the order sorts them.
        let probe: Vector<i64> = [[1, (4 * 7919) % 500, 4], [1, (4 * 7919) % 500, 5], [2, (5 * 7919) % 500, 5], [0, 3, 20_001]].concat().into_iter().collect();
        let mut order: Vector<u32> = (0..4).collect();
        order.sort_by(|&a, &b| cmp_vals(&ix.cols, &probe[a as usize * k..][..k], &probe[b as usize * k..][..k]));
        let mut held = vec![false; 4];
        ix.held_sorted(&rows, k, &probe[..], &order, |_| true, &mut held);
        let by: Vec<bool> = (0..4u32).map(|q| held[order.iter().position(|&o| o == q).unwrap()]).collect();
        assert_eq!(by, [true, false, true, false]);
        let (mut groups, mut seen) = (0, 0);
        ix.each_group(&rows, k, 2, |ids| {
            groups += 1;
            seen += ids.len();
        });
        assert_eq!((groups, seen), (1500, 20_000), "each (a, b) one group");
    }

    /// An order printed on its whole key finds its groups of that key by its prints, rows read only where two prints
    /// agree: the same groups as an order printed on none, over keys enough that prints collide (about 26,000 keys, a
    /// byte each), one run and several; groups of fewer columns than it prints are found by the rows alone.
    #[test]
    fn an_orders_groups_by_its_prints_are_its_groups_by_its_rows() {
        let k = 3;
        let rows: Vector<i64> = (0..30_000i64).flat_map(|i| [(i * 7919) % 1000, (i * 104_729) % 97, i]).collect();
        let keys = |m: usize| (0..30_000usize).map(|i| rows[i * k..][..m].to_vec()).collect::<std::collections::BTreeSet<_>>().len();
        for runs in [1usize, 3] {
            let (mut printed, mut plain) = (Index::printed_on(rerail_blocks::vector![0, 1], 2), Index::printed_on(rerail_blocks::vector![0, 1], 0));
            for r in 0..runs {
                printed.add_run(&rows, k, 30_000 * r / runs, 30_000 * (r + 1) / runs, r as u32 + 1);
                plain.add_run(&rows, k, 30_000 * r / runs, 30_000 * (r + 1) / runs, r as u32 + 1);
            }
            for m in [2usize, 1] {
                let groups = |ix: &Index| {
                    let mut g: Vec<Vec<u32>> = Vec::new();
                    ix.each_group(&rows, k, m, |p| g.push(p.iter().collect()));
                    g
                };
                let want = groups(&plain);
                assert_eq!(groups(&printed), want, "{runs} runs, {m} columns");
                assert_eq!(want.len(), keys(m), "{runs} runs: every key one group");
                assert!(m == 1 || want.len() > 20_000, "keys enough that prints collide");
                let mut seen = 0;
                printed.each_group_while(&rows, k, m, |_| {
                    seen += 1;
                    seen < 3
                });
                assert_eq!(seen, 3, "{runs} runs, {m} columns: stopped at the third group");
            }
        }
    }

    /// A sequence of probes by their hints (`find_at`) finds what a search from scratch (`find`) finds: a sorted batch
    /// of one leading value's keys, each key repeated (an aggregate's probe a group's row), keys held and not, then a
    /// key behind the last (a next chunk).
    #[test]
    fn probes_from_their_hints_find_what_a_search_finds() {
        let k = 3;
        let rows: Vector<i64> = (0..20_000i64).flat_map(|i| [i % 3, (i * 7919) % 500, i]).collect();
        let mut ix = Index::new(rerail_blocks::vector![0, 1, 2]);
        ix.add_run(&rows, k, 0, 12_000, 1);
        ix.add_run(&rows, k, 12_000, 20_000, 2);
        let ids = |f: &Found<'_>| {
            let mut v = Vec::new();
            for part in f.parts() {
                match part {
                    Part::Rows(lo, hi) => v.extend(lo..hi),
                    Part::Ids(ids) => v.extend_from_slice(ids),
                }
            }
            v.sort_unstable();
            v
        };
        let mut keys: Vec<[i64; 2]> = Vec::new();
        for b in [0, 3, 3, 3, 7, 7, 250, 251, 251, 499, 499, 500] {
            keys.push([1, b]);
        }
        keys.extend([[1, 7], [0, 499], [0, 499], [2, 0], [1, 251], [1, 251]]);
        let mut hints = [0u32; HINTS];
        for key in &keys {
            let at = ids(&ix.find_at(&rows, k, key, None, &mut hints));
            assert_eq!(at, ids(&ix.find(&rows, k, key, None)), "{key:?}");
        }
    }
}
