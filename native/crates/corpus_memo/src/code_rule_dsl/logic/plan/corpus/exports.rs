//! The exports the chunks hand to the cross-file part, held in memory and read in place.
//!
//! Each chunk adds its rows of each export once: a row another chunk added too, such as a file-local relation
//! without a location column, is kept once. The cross-file part binds each export as columns, the same as the base
//! relations held for it.
//!
//! This replaces the copy into the run's scratch database `x`: one `INSERT OR IGNORE INTO x.<rel> SELECT …` per
//! export per chunk, read back from `x` when the cross-file part started. On the Python pack that copy was 5.6 s of
//! about 89 s of CPU (166M SQLite VM steps, about 30 ns each).

use rerail_blocks::vector::Vector;
use crate::code_rule_dsl::facts::rows::{Life, Rows};
use crate::code_rule_dsl::facts::vtab::Source;
use rerail_blocks::maps::IdTable as HashTable;
use std::collections::BTreeMap;
use std::sync::Arc;

/// One export's rows: each chunk's relation's parts, gathered where they lie as segments (`Rows::append_segment`, in
/// the chunk's blocks of kept rows, `Life::Kept`), with a set of row ids, hashed by the rows' values, that keeps each
/// row once. A row another chunk gave already, or dead in the chunk's relation, is dead here (`dead`): nothing is
/// written again (decision 0353; t52 measured the second write at 2.3 GB on 3,089 files). Rows of a source that is
/// not the engine's relation, and the memo's (`append_own`), are written in a tail of the export's own. A reader that
/// binds one relation in its block (the device's) merges the parts (`Rows::in_block`, 0353 row 9's copy, which goes
/// with the slab of step 6); the CPU's read them where they lie.
struct Held {
    rows: Rows,
    /// Rows not among the export's (bit `id`): a row given again, or dead in the relation it came from.
    dead: Vector<u64>,
    /// Its rows' ids by their values' hashes, in a block (`IdTable`, decision 0353): a heap table before (14.4 MB of
    /// "hold the export" at a 300-file run's peak on the M3).
    set: HashTable<u32>,
    /// Its columns' types, as the relations it holds give them (the engine's codes).
    types: Option<Vec<u8>>,
    /// The rows as a source, made when the cross-file part first reads them. No chunk adds after that.
    source: Option<Arc<dyn Source>>,
    /// Rows appended unchecked (`append_own`), not in `set`: each a document's own, which no other file's entry
    /// holds. Their ids, the location column that names their document, and the documents.
    unset: Vector<[u32; 2]>,
    /// The rows of `unset` by their values' hashes, built when `holds` first needs them and kept up as rows are
    /// appended unchecked, until `unset` is cleared or `rows` replaced: a run that reads kept rows beside this run's
    /// (`Base`) checks each kept row of an owner it has rows of, and a scan of every unchecked row for each is
    /// quadratic.
    unset_index: std::sync::OnceLock<HashTable<u32>>,
    at: Option<usize>,
    unset_docs: rerail_blocks::maps::BlockHash<i64, ()>,
    /// Let go after its last reader (`release`).
    released: bool,
    /// Once read (`source`): its parts' relations, its rows and its dead rows, which another export holding the same
    /// is read as (decision 0611: a chunk's filter read as its relation gives two exports one chunk's parts).
    shape: Option<(Vector<usize>, usize, Vector<u64>)>,
    /// The rows the store kept for it (decision 0117 on a run that answers requests in its waves): read by owner, in
    /// place, beside this run's rows, until the kept inputs are patched at the waves' end (`install`).
    base: Option<Base>,
    /// Its ranges of ids known in an order, each `(lo, hi, cols)`, ascending: a chunk's relation's recorded runs where
    /// its segment landed (AD-008), which a load's rows keep (`rows_of`).
    runs: Vec<(u32, u32, Vec<usize>)>,
}

impl Base {
    /// Owner `o`'s kept rows, each read where it lies (`Source::row_at`).
    fn each_row_of(&self, o: i64, width: usize, f: &mut dyn FnMut(&[i64])) {
        let Some(&(first, n)) = self.ranges.get(&o) else { return };
        let all: Vector<usize> = (0..width).collect();
        let mut row = vec![0i64; width];
        for r in first..first + n {
            self.rows.row_at(r as usize, &all, &mut row);
            f(&row);
        }
    }
}

/// An export's kept rows as a run that answers requests reads them in its waves: the stored input (`rows`), each
/// owner's range in it (`ranges`, owner by column `at`), and the owners whose kept rows are not read (`gone`: a
/// changed document, one rebuilt from the entries that hold it, a value document no file holds any more). Every other
/// owner's kept rows are read with this run's rows of it, each row once.
pub struct Base {
    pub rows: Arc<dyn Source>,
    pub ranges: Arc<rustc_hash::FxHashMap<i64, (u32, u32)>>,
    pub at: usize,
    pub gone: rustc_hash::FxHashSet<i64>,
}

impl Held {
    fn new(width: usize) -> Self {
        Held { rows: Rows::living(width, Life::Kept), dead: rerail_blocks::vector::Vector::new(), set: HashTable::new(), types: None, source: None, unset: Vector::new(), unset_index: std::sync::OnceLock::new(), at: None, unset_docs: Default::default(), released: false, shape: None, base: None, runs: Vec::new() }
    }

    fn width(&self) -> usize {
        self.rows.width()
    }

    /// Row `id`'s value in column `c`, where it lies.
    #[inline]
    fn get(&self, id: u32, c: usize) -> i64 {
        self.rows.get(id, c)
    }

    fn is_dead(&self, id: u32) -> bool {
        self.dead.get(id as usize / 64).is_some_and(|w| w >> (id % 64) & 1 == 1)
    }

    fn kill(&mut self, id: u32) {
        let w = id as usize / 64;
        if self.dead.len() <= w {
            self.dead.resize(w + 1, 0);
        }
        self.dead[w] |= 1 << (id % 64);
    }

    fn row_hash(&self, id: u32) -> u64 {
        Held::hash((0..self.width()).map(|c| self.get(id, c)))
    }

    /// `row` written as the next row unless the set holds its like. Whether it was written.
    fn insert(&mut self, row: &[i64]) -> bool {
        let h = Held::hash(row.iter().copied());
        let (rows, width) = (&self.rows, self.width());
        if self.set.find(h, |&i| (0..width).all(|c| rows.get(i, c) == row[c])).is_some() {
            return false;
        }
        let id = self.len() as u32;
        self.rows.extend_from_slice(row);
        self.set.insert_unique(h, id);
        true
    }

    /// Whether a live row is `row`: in the set, or among the rows appended unchecked (`unset`).
    fn holds(&self, row: &[i64]) -> bool {
        let (rows, width) = (&self.rows, self.width());
        let same = |i: u32| {
            #[cfg(test)]
            tests::COMPARED.with(|n| n.set(n.get() + 1));
            (0..width).all(|c| rows.get(i, c) == row[c])
        };
        let h = Held::hash(row.iter().copied());
        if self.set.find(h, |&i| same(i)).is_some() {
            return true;
        }
        if self.unset.is_empty() {
            return false;
        }
        let index = self.unset_index.get_or_init(|| {
            let mut index = HashTable::with_capacity(self.unset.iter().map(|&[lo, hi]| (hi - lo) as usize).sum());
            for &[lo, hi] in self.unset.iter() {
                for id in lo..hi {
                    #[cfg(test)]
                    tests::INDEXED.with(|n| n.set(n.get() + 1));
                    index.insert_unique(self.row_hash(id), id);
                }
            }
            index
        });
        index.find(h, |&i| !self.is_dead(i) && same(i)).is_some()
    }

    /// A run of rows appended unchecked, added to their index if `holds` made it.
    fn push_unset(&mut self, run: [u32; 2]) {
        self.unset.push(run);
        if let Some(mut index) = self.unset_index.take() {
            for id in run[0]..run[1] {
                #[cfg(test)]
                tests::INDEXED.with(|n| n.set(n.get() + 1));
                index.insert_unique(self.row_hash(id), id);
            }
            let _ = self.unset_index.set(index);
        }
    }

    /// No rows appended unchecked any more.
    fn clear_unset(&mut self) {
        self.unset.clear();
        self.unset_index.take();
    }

    /// Row `id` kept unless the set holds its like: then it is marked dead. Whether it was kept. Its hash `h` taken
    /// where the row was read (its part's window), not by reading it again here.
    fn keep_once_hashed(&mut self, id: u32, h: u64) -> bool {
        let (rows, width) = (&self.rows, self.width());
        if self.set.find(h, |&i| (0..width).all(|c| rows.get(i, c) == rows.get(id, c))).is_some() {
            self.kill(id);
            return false;
        }
        self.set.insert_unique(h, id);
        true
    }

    /// The rows appended unchecked put in the set: a row may now come again.
    fn set_all(&mut self) {
        self.unset_index.take();
        for [lo, hi] in std::mem::take(&mut self.unset) {
            for id in lo..hi {
                let h = self.row_hash(id);
                self.set.insert_unique(h, id);
            }
        }
        self.unset_docs.clear();
    }

    /// The owners (column `at`'s documents) of its live rows: this run's, which its kept ones (`Base`) give way to.
    fn owners(&self, at: usize) -> rustc_hash::FxHashSet<i64> {
        let mut out = rustc_hash::FxHashSet::default();
        if at < self.width() {
            for id in self.live_ids() {
                out.insert(super::memo::document_of(self.get(id, at)));
            }
        }
        out
    }

    /// Rows held, dead ones too: the next row's id.
    fn len(&self) -> usize {
        self.rows.rows()
    }

    /// Rows held and not dead.
    fn live(&self) -> usize {
        self.len() - self.dead.iter().map(|w| w.count_ones() as usize).sum::<usize>()
    }

    /// Each live row's id.
    fn live_ids(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.len() as u32).filter(|&id| !self.is_dead(id))
    }

    /// A row's hash: Fx's step (`mix`) over its values in turn, with no final rotation (the set mixes the hash again
    /// for its tag, `IdTable::tag`). One definition, so a row hashed from a window of its column (`mix` a column at a
    /// time) is the row hashed from its slice.
    fn hash(row: impl Iterator<Item = i64>) -> u64 {
        row.fold(0, Held::mix)
    }

    /// `h` with value `v` taken in: Fx's step, an add and a multiply.
    #[inline(always)]
    fn mix(h: u64, v: i64) -> u64 {
        const K: u64 = 0xf135_7aea_2e62_a9c5;
        h.wrapping_add(v as u64).wrapping_mul(K)
    }
}

/// Rows an export reads from a part at once, column by column (`Exports::add_owned`): each column's window, the rows'
/// hashes and their documents, 2 KB each (`Window`).
const WINDOW: usize = 256;

/// The windows a part's rows are read through (`Exports::add_owned`): one column's values, the rows' hashes and their
/// documents, `WINDOW` each, 6 KB in all, made once for the run and reused. Every value is written before it is read
/// (a hash from its row's first column), so nothing is cleared between windows or calls.
#[derive(Default)]
struct Window {
    col: Vec<i64>,
    hashes: Vec<u64>,
    docs: Vec<i64>,
}

impl Window {
    /// The windows, made at their first use.
    fn get(&mut self) -> (&mut [i64], &mut [u64], &mut [i64]) {
        if self.col.is_empty() {
            (self.col, self.hashes, self.docs) = (vec![0; WINDOW], vec![0; WINDOW], vec![0; WINDOW]);
        }
        (&mut self.col, &mut self.hashes, &mut self.docs)
    }
}

/// Every export's rows, by relation.
#[derive(Default)]
pub struct Exports {
    rels: BTreeMap<String, Held>,
    window: Window,
    /// Per export, of the memo entries' rows added (`add_rows`): the entry's own document's, another's, and of those
    /// another entry gave already. A profile's.
    tally: BTreeMap<String, [u64; 3]>,
}

impl Exports {
    /// Adds the rows of `rows` (its first `width` columns) to export `rel`; how many were new. A relation the engine
    /// derived (`held_rows`) is read where it lies, its live rows not given before written once into the export's
    /// relation, as one batch's: nothing of the chunk's relation is kept. Other sources' rows are copied in.
    pub fn add(&mut self, rel: &str, width: usize, rows: &dyn Source) -> usize {
        self.add_owned(rel, width, rows, None)
    }

    /// `add`, where `own` is the export's location column and whether a document is one of the giving chunk's own:
    /// a row of such a document no other chunk gives, and the chunk's relation holds it once, so it is appended
    /// unchecked (as a memo hit's own rows are, `append_own`). Only the others are looked up in the export's set.
    pub fn add_owned(&mut self, rel: &str, width: usize, rows: &dyn Source, own: Option<(usize, &dyn Fn(i64) -> bool)>) -> usize {
        let held = self.rels.entry(rel.to_owned()).or_insert_with(|| Held::new(width));
        debug_assert!(held.source.is_none(), "export {rel} added to after the cross-file part read it");
        let start = held.len() as u32;
        let in_place = crate::code_rule_dsl::logic::native::component::held_rows(rows)
            .filter(|(r, n, ..)| r.width() == width && r.rows() == *n);
        match in_place {
            Some((r, n, dead, types)) => {
                held.types.get_or_insert_with(|| types.to_vec());
                // Each of the chunk's parts whole: taken as a segment of the export where it lies, not written again
                // (decision 0353, t52), ONLY when the part is in a `Life::Kept` (or unshared) block so adopting it
                // never pins a chunk's shared 64 MiB `Life::Run` open block for the rest of the run.
                let mut whole = true;
                r.each_run(0, n as u32, |p, lo, hi, _| {
                    whole &= lo == 0 && hi == p.len() && (p.life() == Life::Kept || !p.facts().is_shared());
                });
                if whole {
                    r.each_run(0, n as u32, |p, _, _, _| held.rows.append_segment(p));
                    // The relation's runs where its rows landed, on the columns the export keeps (AD-008).
                    for (a, b, cols) in crate::code_rule_dsl::logic::native::component::held_runs(rows) {
                        let cols: Vec<usize> = cols.into_iter().take_while(|&c| c < width).collect();
                        if !cols.is_empty() && a < b {
                            held.runs.push((start + a, start + b, cols));
                        }
                    }
                    let own = own.filter(|(at, _)| *at < width);
                    if let Some((at, _)) = own
                        && held.at.is_some_and(|a| a != at)
                    {
                        held.set_all();
                    }
                    // Each part's rows read where they lie a window at a time, column by column (`Part::fill`: its
                    // chunk found once a run, not once a value): each row's hash built across the columns, and its
                    // document's column kept, in the window's own few kilobytes. Read by id, a row of the export
                    // searched its hundreds of segments (one a memo entry) each time (the replay's `exports
                    // appended`: 82 of `keep_once`'s 97 samples in that read).
                    let doc_col = own.map(|(at, _)| at).or(held.at);
                    let (col, hashes, docs) = self.window.get();
                    // The own documents' rows, unchecked: runs of ids, and the documents they are of.
                    let mut unchecked: Option<[u32; 2]> = None;
                    let mut added = 0;
                    r.each_run(0, n as u32, |p, lo, hi, first| {
                        let mut at = lo;
                        while at < hi {
                            let m = ((hi - at) as usize).min(WINDOW);
                            if width == 0 {
                                hashes[..m].fill(Held::hash(std::iter::empty()));
                            }
                            for c in 0..width {
                                p.read_range(c, at, &mut col[..m]);
                                if c == 0 {
                                    hashes[..m].iter_mut().zip(&col[..m]).for_each(|(h, &v)| *h = Held::mix(0, v));
                                } else {
                                    hashes[..m].iter_mut().zip(&col[..m]).for_each(|(h, &v)| *h = Held::mix(*h, v));
                                }
                                if Some(c) == doc_col {
                                    // The window's document column, kept for its rows' checks.
                                    docs[..m].copy_from_slice(&col[..m]);
                                }
                            }
                            for j in 0..m {
                                let i = (first + at - lo) as usize + j;
                                let id = start + i as u32;
                                if dead.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1) {
                                    held.kill(id);
                                    continue;
                                }
                                if let Some((_, mine)) = own {
                                    let d = super::memo::document_of(docs[j]);
                                    if mine(d) {
                                        held.at = doc_col;
                                        held.unset_docs.put(d);
                                        match &mut unchecked {
                                            Some(run) if run[1] == id => run[1] = id + 1,
                                            _ => {
                                                if let Some(run) = unchecked.replace([id, id + 1]) {
                                                    held.push_unset(run);
                                                }
                                            }
                                        }
                                        added += 1;
                                        continue;
                                    }
                                }
                                // A row of a document whose own rows were appended unchecked may be one of them: they
                                // are set first.
                                if !held.unset.is_empty() && held.at.is_none_or(|_| held.unset_docs.contains_key(&super::memo::document_of(docs[j]))) {
                                    held.set_all();
                                }
                                if held.keep_once_hashed(id, hashes[j]) {
                                    added += 1;
                                }
                            }
                            at += m as u32;
                        }
                    });
                    if let Some(run) = unchecked {
                        held.push_unset(run);
                    }
                    return added;
                }
                // Room for every row at once: the tail grows once, not row by row, and pages no row reaches are
                // never touched.
                held.rows.reserve(n * width);
                let in_runs: Vec<(u32, u32, Vec<usize>)> = crate::code_rule_dsl::logic::native::component::held_runs(rows)
                    .into_iter()
                    .filter_map(|(a, b, cols)| {
                        let cols: Vec<usize> = cols.into_iter().take_while(|&c| c < width).collect();
                        (!cols.is_empty() && a < b).then_some((a, b, cols))
                    })
                    .collect();
                let mut run_idx = 0usize;
                let mut run_start: Option<u32> = None;
                let mut row = rerail_blocks::vector![0i64; width];
                let mut added = 0;
                r.each_run(0, n as u32, |p, lo, hi, first| {
                    for i in lo..hi {
                        let id = (first + i - lo) as usize;
                        let id32 = id as u32;
                        while run_idx < in_runs.len() && in_runs[run_idx].1 <= id32 {
                            if let Some(lo_dst) = run_start.take() {
                                let hi_dst = held.len() as u32;
                                if lo_dst < hi_dst {
                                    held.runs.push((lo_dst, hi_dst, in_runs[run_idx].2.clone()));
                                }
                            }
                            run_idx += 1;
                        }
                        if dead.get(id / 64).is_some_and(|w| w >> (id % 64) & 1 == 1) {
                            continue;
                        }
                        for (c, v) in row.iter_mut().enumerate() {
                            *v = p.get(i, c);
                        }
                        // A row of a document whose own rows were appended unchecked may be one of them: they are set
                        // first.
                        if !held.unset.is_empty() && held.at.is_none_or(|at| held.unset_docs.contains_key(&super::memo::document_of(row[at]))) {
                            held.set_all();
                        }
                        let dst_id = held.len() as u32;
                        if held.insert(&row) {
                            added += 1;
                            if run_idx < in_runs.len() && in_runs[run_idx].0 <= id32 && id32 < in_runs[run_idx].1 {
                                run_start.get_or_insert(dst_id);
                            }
                        }
                    }
                });
                if let Some(lo_dst) = run_start
                    && run_idx < in_runs.len()
                {
                    let hi_dst = held.len() as u32;
                    if lo_dst < hi_dst {
                        held.runs.push((lo_dst, hi_dst, in_runs[run_idx].2.clone()));
                    }
                }
                added
            }
            // Rows of another source (a memo hit's shared rows, gathered as columns): each looked up by its values
            // as they are read, and written only when new (`insert`), not written and then read back to be hashed
            // and marked dead (the replay's `exports appended`: 82 of its 97 samples in that read).
            None => {
                held.rows.reserve(rows.len() * width);
                let mut row = rerail_blocks::vector![0i64; width];
                let mut added = 0;
                for r in 0..rows.len() {
                    for (c, v) in row.iter_mut().enumerate() {
                        *v = rows.value(r, c);
                    }
                    // A row of a document whose own rows were appended unchecked may be one of them: they are set
                    // first.
                    if !held.unset.is_empty() && held.at.is_none_or(|at| held.unset_docs.contains_key(&super::memo::document_of(row[at]))) {
                        held.set_all();
                    }
                    if held.insert(&row) {
                        added += 1;
                    }
                }
                added
            }
        }
    }

    /// One memo entry's rows of export `rel` (`values`, row-major, `width` each), read where they lie: a row of the
    /// entry's own document (`own`: the location column and the document) is appended unchecked, as `append_own`'s,
    /// since no other file's rows hold it and the entry holds it once; every other row is looked up in the set by its
    /// values and written when new (`insert`), hashed from its slice. How many rows it added.
    ///
    /// This replaces gathering a batch's entries into a column vector each (8 bytes a value, twice: own rows and
    /// shared) that the export then read back a value at a time through a source and wrote row-major again.
    /// `tally`, taken.
    pub fn take_tally(&mut self) -> BTreeMap<String, [u64; 3]> {
        std::mem::take(&mut self.tally)
    }

    pub fn add_rows(&mut self, rel: &str, width: usize, values: &[i64], own: Option<(usize, i64)>) -> usize {
        let held = self.rels.entry(rel.to_owned()).or_insert_with(|| Held::new(width));
        debug_assert!(held.source.is_none(), "export {rel} added to after the cross-file part read it");
        if width == 0 || values.is_empty() {
            return 0;
        }
        let own = own.filter(|(at, _)| *at < width);
        if let Some((at, _)) = own
            && held.at.is_some_and(|a| a != at)
        {
            held.set_all();
        }
        held.rows.reserve(values.len());
        let mut run: Option<[u32; 2]> = None;
        let mut added = 0;
        for row in values.chunks_exact(width) {
            if let Some((at, d)) = own
                && super::memo::document_of(row[at]) == d
            {
                if held.at.is_none() || run.is_none() {
                    held.at = Some(at);
                    held.unset_docs.put(d);
                }
                let id = held.len() as u32;
                // The entry's row written once into the export's tail.
                held.rows.extend_from_slice(row);
                added += 1;
                self.tally.entry(rel.to_owned()).or_default()[0] += 1;
                match &mut run {
                    Some(r) if r[1] == id => r[1] = id + 1,
                    _ => {
                        if let Some(r) = run.replace([id, id + 1]) {
                            held.push_unset(r);
                        }
                    }
                }
                continue;
            }
            // A row of a document whose own rows were appended unchecked may be one of them: they are set first.
            if !held.unset.is_empty() && held.at.is_none_or(|at| held.unset_docs.contains_key(&super::memo::document_of(row[at]))) {
                held.set_all();
            }
            let t = self.tally.entry(rel.to_owned()).or_default();
            t[1] += 1;
            if held.insert(row) {
                added += 1;
            } else {
                t[2] += 1;
            }
        }
        if let Some(r) = run {
            held.push_unset(r);
        }
        added
    }

    /// How many rows export `rel` holds.
    pub fn len(&self, rel: &str) -> usize {
        self.rels.get(rel).map_or(0, |h| h.source.as_ref().map_or_else(|| h.live(), |s| s.len()))
    }

    /// Export `rel`'s rows so far, copied, as a source of columns `c0…`: for a reader that starts while chunks may
    /// still add (the cone of requests, decision 0065 §2a, whose loads go through the chunk path).
    pub fn snapshot(&self, rel: &str, width: usize) -> Arc<dyn Source> {
        self.snapshot_with(rel, width, true)
    }

    /// `snapshot` of this run's rows alone, without its kept ones (`Base`): the rows the changed files gave, which
    /// patch the kept input at the waves' end.
    pub fn snapshot_own(&self, rel: &str, width: usize) -> Arc<dyn Source> {
        self.snapshot_with(rel, width, false)
    }

    /// This run's live rows of export `rel`, flattened row-major (`width` columns per row), without its kept ones
    /// (`Base`). Walks each segment once via column windows (`Part::read_range`) instead of per-cell segment search
    /// or an intermediate column `Source`.
    pub fn flat_own(&self, rel: &str, width: usize) -> Vec<i64> {
        let Some(held) = self.rels.get(rel) else { return Vec::new() };
        if width == 0 {
            return Vec::new();
        }
        if let Some(s) = &held.source {
            let n = s.len();
            let all: Vector<usize> = (0..width).collect();
            let mut row = rerail_blocks::vector![0i64; width];
            let mut flat = Vec::with_capacity(n * width);
            for r in 0..n {
                s.row_at(r, &all, &mut row);
                flat.extend_from_slice(&row);
            }
            return flat;
        }
        if held.width() < width {
            return Vec::new();
        }
        let live = held.live();
        let mut flat = Vec::with_capacity(live * width);
        let mut cols = vec![vec![0i64; WINDOW]; width];
        held.rows.each_run(0, held.len() as u32, |part, lo, hi, first| {
            let mut at = lo;
            while at < hi {
                let m = ((hi - at) as usize).min(WINDOW);
                for (c, col) in cols.iter_mut().enumerate() {
                    part.read_range(c, at, &mut col[..m]);
                }
                let base_id = first + (at - lo);
                let any_dead = !held.dead.is_empty() && (0..m).any(|j| held.is_dead(base_id + j as u32));
                if any_dead {
                    for j in 0..m {
                        if !held.is_dead(base_id + j as u32) {
                            for col in &cols {
                                flat.push(col[j]);
                            }
                        }
                    }
                } else {
                    let start = flat.len();
                    flat.resize(start + m * width, 0);
                    let dst = &mut flat[start..];
                    for j in 0..m {
                        let row = &mut dst[j * width..(j + 1) * width];
                        for (c, col) in cols.iter().enumerate() {
                            row[c] = col[j];
                        }
                    }
                }
                at += m as u32;
            }
        });
        flat
    }

    fn snapshot_with(&self, rel: &str, width: usize, kept: bool) -> Arc<dyn Source> {
        let names = (0..width).map(|c| format!("c{c}")).collect();
        let values = match self.rels.get(rel) {
            Some(Held { source: Some(s), .. }) => return Arc::clone(s),
            Some(held) if held.width() >= width => {
                let mut cols = vec![Vector::with_capacity(held.live()); width];
                for id in held.live_ids() {
                    for (c, col) in cols.iter_mut().enumerate() {
                        col.push(held.get(id, c));
                    }
                }
                if let (true, Some(base)) = (kept, &held.base) {
                    let own = held.owners(base.at);
                    let mut owners: Vec<i64> = base.ranges.keys().copied().filter(|o| !base.gone.contains(o)).collect();
                    // In the kept rows' order, as an earlier run's rows were.
                    owners.sort_unstable_by_key(|o| base.ranges[o].0);
                    for o in owners {
                        let check = own.contains(&o);
                        base.each_row_of(o, width, &mut |row| {
                            if check && held.holds(row) {
                                return;
                            }
                            for (c, col) in cols.iter_mut().enumerate() {
                                col.push(row[c]);
                            }
                        });
                    }
                }
                cols.into_iter().map(Some).collect()
            }
            _ => vec![Some(Vector::new()); width],
        };
        crate::code_rule_dsl::logic::native::component::columns_source(names, values, rerail_blocks::order::Order::on(0, &[]))
    }

    /// Export `rel`'s kept rows, read beside this run's until the kept inputs are patched (`Base`).
    pub fn set_base(&mut self, rel: &str, width: usize, base: Base) {
        let held = self.rels.entry(rel.to_owned()).or_insert_with(|| Held::new(width));
        held.base = Some(base);
    }

    /// Documents `docs` (by column `at`) taken back from export `rel`, where it reads kept rows beside this run's
    /// (`Base`): gone from the kept rows, and this run's rows of them dead. False, and nothing done, where it has none.
    pub fn withdraw(&mut self, rel: &str, at: usize, docs: &std::collections::HashSet<i64>) -> bool {
        let Some(held) = self.rels.get_mut(rel).filter(|h| h.source.is_none() && h.base.as_ref().is_some_and(|b| b.at == at)) else { return false };
        held.base.as_mut().expect("a base").gone.extend(docs.iter().copied());
        if at < held.width() {
            let dead: Vec<u32> = held.live_ids().filter(|&id| docs.contains(&super::memo::document_of(held.get(id, at)))).collect();
            for id in dead {
                held.kill(id);
            }
        }
        true
    }

    /// Every export's kept rows let go: the kept inputs were not taken, and the run adds every hit's rows.
    pub fn clear_bases(&mut self) {
        for held in self.rels.values_mut() {
            held.base = None;
            // Only a base's rows are checked against the unchecked rows (`holds`): their index goes with the bases.
            held.unset_index.take();
        }
    }

    /// Each of export `rel`'s rows held so far, read where it is held (`width` columns).
    pub(super) fn each_row(&self, rel: &str, width: usize, mut f: impl FnMut(Vector<i64>)) {
        self.visit(rel, width, |row| f(row.iter().copied().collect::<rerail_blocks::vector::Vector<_>>()));
    }

    /// Export `rel`'s rows held so far whose column `at` is a node of one of `documents` (`memo::document_of`):
    /// a load's new documents' rows, for the cone of requests that asked for them.
    pub fn rows_of(&self, rel: &str, width: usize, at: usize, documents: &std::collections::HashSet<i64>) -> crate::code_rule_dsl::logic::native::component::Given {
        use crate::code_rule_dsl::logic::native::component::Given;
        let mut out = Given::default();
        if at < width {
            match self.rels.get(rel) {
                // Read by id where they lie, each row with the run its chunk's relation recorded it in (AD-008): the
                // rows it keeps of a run keep its order.
                Some(held) if held.source.is_none() && held.width() >= width => {
                    let mut cells = vec![0i64; width];
                    let mut cur: Vec<Vector<i64>> = Vec::new();
                    let mut cur_run: Option<usize> = None;
                    let mut r = 0usize;
                    let flush = |out: &mut Given, cur: &mut Vec<Vector<i64>>, run: Option<usize>| {
                        if !cur.is_empty() {
                            let rows = std::mem::take(cur);
                            out.append(match run { Some(k) => Given::in_order(rows, held.runs[k].2.clone()), None => Given::new(rows) });
                        }
                    };
                    held.rows.each_run(0, held.len() as u32, |part, lo, hi, first| {
                        for (i, id) in (lo..hi).zip(first..) {
                            if held.is_dead(id) {
                                continue;
                            }
                            for (c, v) in cells.iter_mut().enumerate() {
                                *v = part.get(i, c);
                            }
                            if !documents.contains(&super::memo::document_of(cells[at])) {
                                continue;
                            }
                            while r < held.runs.len() && held.runs[r].1 <= id {
                                r += 1;
                            }
                            let run = (r < held.runs.len() && held.runs[r].0 <= id).then_some(r);
                            if run != cur_run {
                                flush(&mut out, &mut cur, cur_run);
                                cur_run = run;
                            }
                            cur.push(Vector::from(&cells[..]));
                        }
                    });
                    flush(&mut out, &mut cur, cur_run);
                }
                _ => {
                    let mut rows = Vec::new();
                    self.visit(rel, width, |row| {
                        if documents.contains(&super::memo::document_of(row[at])) {
                            rows.push(Vector::from(row));
                        }
                    });
                    out.append(Given::new(rows));
                }
            }
            // The documents' kept rows (`Base`), read by their ranges: each that a row of this run's is not. In no
            // order known.
            if let Some(held) = self.rels.get(rel).filter(|h| h.source.is_none())
                && let Some(base) = held.base.as_ref().filter(|b| b.at == at)
            {
                let own = held.owners(at);
                let mut docs: Vec<i64> = documents.iter().copied().filter(|d| !base.gone.contains(d) && base.ranges.contains_key(d)).collect();
                docs.sort_unstable_by_key(|d| base.ranges[d].0);
                let mut rows = Vec::new();
                for d in docs {
                    let check = own.contains(&d);
                    base.each_row_of(d, width, &mut |row| {
                        if !(check && held.holds(row)) {
                            rows.push(Vector::from(row));
                        }
                    });
                }
                out.append(Given::new(rows));
            }
        }
        out
    }

    /// Visits held rows without a scratch SQL table or a second column store.
    pub fn visit(&self, rel: &str, width: usize, mut row: impl FnMut(&[i64])) {
        let Some(held) = self.rels.get(rel) else { return };
        let mut cells = vec![0; width];
        if let Some(source) = &held.source {
            for r in 0..source.len() {
                for (c, v) in cells.iter_mut().enumerate() {
                    *v = source.value(r, c);
                }
                row(&cells);
            }
        } else if held.width() >= width {
            // Part by part (`Rows::each_run`): a row's part is found once a run of them, not once a value.
            held.rows.each_run(0, held.len() as u32, |part, lo, hi, first| {
                for (i, id) in (lo..hi).zip(first..) {
                    if held.is_dead(id) {
                        continue;
                    }
                    for (c, v) in cells.iter_mut().enumerate() {
                        *v = part.get(i, c);
                    }
                    row(&cells);
                }
            });
        }
    }

    /// Export `rel` as a source of columns `c0…`: its rows, or none when no chunk added any. Made once. The rows
    /// move into it, where they lie, and the set that kept them distinct is dropped.
    pub fn source(&mut self, rel: &str, width: usize) -> Arc<dyn Source> {
        let held = self.rels.entry(rel.to_owned()).or_insert_with(|| Held::new(width));
        debug_assert!(!held.released, "export {rel} read after it was let go");
        if let Some(s) = &held.source {
            return Arc::clone(s);
        }
        // Another export of the same rows (decision 0611): every chunk's part of this one that one's too, in order, its
        // rows and dead rows the same. The two are one relation: this one is read as that one's, nothing made again.
        let parts: Vector<usize> = held.rows.parts().map(|p| std::ptr::from_ref(p.rel()) as usize).collect();
        let shape = (parts, held.rows.rows(), held.dead.clone());
        let types = held.types.clone();
        if shape.1 > 0
            && let Some(same) = self.rels.iter().find(|(o, h)| *o != rel && h.types == types && h.source.is_some() && h.shape.as_ref() == Some(&shape)).map(|(o, _)| o.clone())
        {
            crate::code_rule_dsl::logic::profile::decision("exports of the same rows, read as one (decision 0611)", || format!("{rel} as {same}"));
            let source = self.rels[&same].source.clone().expect("read");
            let held = self.rels.get_mut(rel).expect("held");
            held.rows = Rows::living(width, Life::Kept);
            held.dead.clear();
            held.set = HashTable::new();
            held.clear_unset();
            held.unset_docs.clear();
            held.source = Some(Arc::clone(&source));
            held.shape = Some(shape);
            return source;
        }
        let held = self.rels.get_mut(rel).expect("held");
        held.shape = Some(shape);
        let rows = std::mem::replace(&mut held.rows, Rows::living(width, Life::Kept)).sealed();
        let n = rows.rows();
        let dead = std::mem::take(&mut held.dead);
        held.set = HashTable::new();
        held.clear_unset();
        held.unset_docs.clear();
        let names: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
        let source = if n == 0 || rows.width() != width {
            crate::code_rule_dsl::logic::native::component::columns_source(names, vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[]))
        } else {
            let types = held.types.clone().unwrap_or_else(|| vec![b'i'; width]);
            crate::code_rule_dsl::logic::native::component::InRel::held(rows, n, types, dead).source(names)
        };
        held.source = Some(Arc::clone(&source));
        source
    }
}

impl Exports {
    /// Lets export `rel`'s rows go (Q74): the cross-file part read it for the last time. A later `source` is a
    /// mistake, caught in debug builds.
    pub fn release(&mut self, rel: &str) {
        if let Some(held) = self.rels.get_mut(rel) {
            let width = held.width().max(held.source.as_ref().map_or(0, |s| s.columns().len()));
            *held = Held::new(width);
            held.released = true;
        }
    }

    /// Export `rel`'s rows are `source` (the kept inputs' rows, decision 0117; the cone's rows less a load taken
    /// back): what a chunk added this run is dropped, as `source` holds it.
    pub fn install(&mut self, rel: &str, width: usize, source: Arc<dyn Source>) {
        let held = self.rels.entry(rel.to_owned()).or_insert_with(|| Held::new(width));
        held.rows = Rows::living(width, Life::Kept);
        held.dead.clear();
        held.set = HashTable::new();
        held.unset_index.take();
        held.base = None;
        held.source = Some(source);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[cfg(test)]
    thread_local! {
        /// The rows `Held::holds` compared with the row it was asked for, on this thread.
        pub static COMPARED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        /// The rows put in an index of rows appended unchecked (`Held::unset_index`), on this thread.
        pub static INDEXED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }

    /// Decision 0117 on a run that answers requests in its waves: a document's kept rows are read beside this run's
    /// (`Base`), and each kept row of a document this run has rows of is checked against them. With its rows appended
    /// unchecked (a memo hit's, `add_rows` with its own document), each kept row is compared with its like alone, by
    /// hash: a scan of every unchecked row for each was quadratic in the run's rows.
    #[test]
    fn kept_rows_are_checked_against_rows_appended_unchecked_by_hash() {
        const DOCS: i64 = 200;
        const EACH: i64 = 10;
        let node = |doc: i64, i: i64| (doc << 32) | i;
        let mut exports = Exports::default();
        let mut kept = [Vector::new(), Vector::new()];
        let mut ranges = rustc_hash::FxHashMap::default();
        let mut expected = Vec::new();
        for d in 1..=DOCS {
            // This run's rows of document `d`, from its entry; the kept rows hold them and one more, `EACH`.
            let own: Vec<i64> = (0..EACH).flat_map(|i| [node(d, i), i]).collect();
            assert_eq!(exports.add_rows("e", 2, &own, Some((0, d))), EACH as usize);
            ranges.insert(d, (kept[0].len() as u32, (EACH + 1) as u32));
            for i in 0..=EACH {
                kept[0].push(node(d, i));
                kept[1].push(i);
                expected.push(vec![node(d, i), i]);
            }
        }
        let names = vec!["c0".to_owned(), "c1".to_owned()];
        let rows = crate::code_rule_dsl::logic::native::component::columns_source(names, kept.into_iter().map(Some).collect(), rerail_blocks::order::Order::on(0, &[]));
        exports.set_base("e", 2, Base { rows, ranges: Arc::new(ranges), at: 0, gone: Default::default() });
        let docs: std::collections::HashSet<i64> = (1..=DOCS).collect();
        COMPARED.with(|n| n.set(0));
        let got = exports.rows_of("e", 2, 0, &docs);
        let mut got: Vec<Vec<i64>> = got.iter().map(|r| r.iter().copied().collect()).collect();
        got.sort();
        expected.sort();
        assert_eq!(got, expected, "this run's rows, and each kept row it does not hold, once");
        assert_eq!(COMPARED.with(std::cell::Cell::get), (DOCS * EACH) as u64, "each kept row this run holds compared with its like alone, the others with none");
    }

    /// A run that reads kept rows after each chunk indexes each row appended unchecked once, not again per read.
    #[test]
    fn rows_appended_unchecked_between_reads_are_indexed_once() {
        const DOCS: i64 = 200;
        const EACH: i64 = 10;
        let node = |doc: i64, i: i64| (doc << 32) | i;
        let mut exports = Exports::default();
        let mut kept = [Vector::new(), Vector::new()];
        let mut ranges = rustc_hash::FxHashMap::default();
        for d in 1..=DOCS {
            ranges.insert(d, (kept[0].len() as u32, (EACH + 1) as u32));
            for i in 0..=EACH {
                kept[0].push(node(d, i));
                kept[1].push(i);
            }
        }
        let names = vec!["c0".to_owned(), "c1".to_owned()];
        let rows = crate::code_rule_dsl::logic::native::component::columns_source(names, kept.into_iter().map(Some).collect(), rerail_blocks::order::Order::on(0, &[]));
        exports.set_base("e", 2, Base { rows, ranges: Arc::new(ranges), at: 0, gone: Default::default() });
        INDEXED.with(|n| n.set(0));
        for d in 1..=DOCS {
            // A chunk's rows of document `d`, then a read of the documents so far: each of `d`'s kept rows but its last
            // is held, the last read from the kept rows.
            let own: Vec<i64> = (0..EACH).flat_map(|i| [node(d, i), i]).collect();
            assert_eq!(exports.add_rows("e", 2, &own, Some((0, d))), EACH as usize);
            let docs: std::collections::HashSet<i64> = (1..=d).collect();
            assert_eq!(exports.rows_of("e", 2, 0, &docs).iter().count(), (d * (EACH + 1)) as usize);
        }
        assert_eq!(INDEXED.with(std::cell::Cell::get), (DOCS * EACH) as u64, "each row appended unchecked indexed once");
    }

    #[test]
    fn an_export_keeps_each_row_once_across_chunks() {
        let chunk = |rows: Vector<[i64; 2]>| {
            let names = vec!["c0".to_owned(), "c1".to_owned()];
            crate::code_rule_dsl::logic::native::component::columns_source(names, (0..2).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect(), rerail_blocks::order::Order::on(0, &[]))
        };
        let mut exports = Exports::default();
        assert_eq!(exports.add("e", 2, chunk(rerail_blocks::vector![[1, 2], [3, 4], [1, 2]]).as_ref()), 2);
        assert_eq!(exports.add("e", 2, chunk(rerail_blocks::vector![[3, 4], [5, 6]]).as_ref()), 1);
        let s = exports.source("e", 2);
        let rows: Vec<(i64, i64)> = (0..s.len()).map(|r| (s.value(r, 0), s.value(r, 1))).collect();
        assert_eq!(rows, vec![(1, 2), (3, 4), (5, 6)]);
        // An export no chunk had rows of is bound empty.
        assert_eq!(exports.source("none", 3).len(), 0);
    }

    /// t52 (amending decision 0384 step 1): an export holds the chunks' relations' parts where they lie, as
    /// segments; nothing is written again. A row another chunk gave first, or one dead in its relation, is dead in the
    /// export, and its readers read its live rows. Rows of a source that is no engine relation go in a tail of the
    /// export's own, never into a chunk's relation.
    #[test]
    fn an_export_reads_the_chunks_rows_where_they_lie() {
        use crate::code_rule_dsl::logic::native::component::{InRel, held_rows};
        let names = || vec!["c0".to_owned(), "c1".to_owned()];
        let a = InRel::held(Rows::frozen_living(2, Life::Kept, rerail_blocks::vector![1, 2, 3, 4, 7, 8], 3), 3, vec![b'i', b'i'], Vector::new()).source(names());
        let mut dead = rerail_blocks::vector![0u64];
        dead[0] |= 1 << 2;
        // Rows [3, 4] (given by `a` too), [5, 6], and [9, 9], dead in its relation.
        let b = InRel::held(Rows::frozen_living(2, Life::Kept, rerail_blocks::vector![3, 4, 5, 6, 9, 9], 3), 3, vec![b'i', b'i'], dead).source(names());
        // Not an engine relation: its new row is written ([11, 12]); [5, 6], given already, is not written at all.
        let c = crate::code_rule_dsl::logic::native::component::columns_source(names(), vec![Some(rerail_blocks::vector![5, 11]), Some(rerail_blocks::vector![6, 12])], rerail_blocks::order::Order::on(0, &[]));
        let mut exports = Exports::default();
        assert_eq!(exports.add("e", 2, a.as_ref()), 3);
        assert_eq!(exports.add("e", 2, b.as_ref()), 1);
        assert_eq!(exports.add("e", 2, c.as_ref()), 1);
        {
            let held = &exports.rels["e"];
            let (ra, ..) = held_rows(a.as_ref()).expect("rows");
            let (rb, ..) = held_rows(b.as_ref()).expect("rows");
            let theirs = |r: &Rows| held.rows.parts().filter(|p| r.parts().any(|q| std::ptr::eq(p.rel(), q.rel()))).count();
            assert_eq!((theirs(ra), theirs(rb)), (1, 1), "each chunk's part held where it lies");
            assert_eq!((ra.rows(), rb.rows()), (3, 3), "nothing written into a chunk's relation");
            assert_eq!(held.rows.parts().count(), 3, "the two parts and a tail of its own");
            assert_eq!((held.rows.rows(), held.live()), (7, 5), "the repeats and the dead row dead, not written; another source's repeat not written");
        }
        assert_eq!(exports.len("e"), 5);
        let s = exports.source("e", 2);
        let rows: Vec<(i64, i64)> = (0..s.len()).map(|r| (s.value(r, 0), s.value(r, 1))).collect();
        assert_eq!(rows, vec![(1, 2), (3, 4), (7, 8), (5, 6), (11, 12)]);
    }

    #[test]
    fn a_documents_own_rows_are_appended_unchecked_and_still_kept_once() {
        let chunk = |rows: Vector<[i64; 2]>| {
            let names = vec!["c0".to_owned(), "c1".to_owned()];
            crate::code_rule_dsl::logic::native::component::columns_source(names, (0..2).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect(), rerail_blocks::order::Order::on(0, &[]))
        };
        let node = |doc: i64, i: i64| (doc << 32) | i;
        let mut exports = Exports::default();
        // Document 1's entry, then document 2's: their own rows appended unchecked, read where the entries hold them.
        assert_eq!(exports.add_rows("e", 2, &[node(1, 0), 7, node(1, 1), 8], Some((0, 1))), 2);
        assert_eq!(exports.add_rows("e", 2, &[node(2, 0), 9], Some((0, 2))), 1);
        // Another document's rows are checked against the set alone; a shared row is kept once.
        assert_eq!(exports.add("e", 2, chunk(rerail_blocks::vector![[node(3, 0), 1], [node(3, 0), 1]]).as_ref()), 1);
        // A row of document 1 again: the unchecked rows are set first, so it is found.
        assert_eq!(exports.add("e", 2, chunk(rerail_blocks::vector![[node(1, 1), 8], [node(1, 2), 8]]).as_ref()), 1);
        // Document 4's entry, holding a row of document 1 (a value document's, which it asked for) and its own: the
        // first is found, the second appended.
        assert_eq!(exports.add_rows("e", 2, &[node(1, 1), 8, node(4, 0), 3], Some((0, 4))), 1);
        let s = exports.source("e", 2);
        let mut rows: Vec<(i64, i64)> = (0..s.len()).map(|r| (s.value(r, 0), s.value(r, 1))).collect();
        rows.sort();
        assert_eq!(rows, vec![(node(1, 0), 7), (node(1, 1), 8), (node(1, 2), 8), (node(2, 0), 9), (node(3, 0), 1), (node(4, 0), 3)]);
    }

    /// AD-008: a chunk's relation recorded in an order keeps it in the export: its segment's ids are a run in that
    /// order, and a load's rows of some documents (`rows_of`) come as the runs they fall in, each in its order, the
    /// rows of a source with none in no order.
    #[test]
    fn a_loads_rows_keep_the_order_their_chunks_relations_lie_in() {
        use crate::code_rule_dsl::logic::native::component::InRel;
        let names = || vec!["c0".to_owned(), "c1".to_owned()];
        let node = |doc: i64, i: i64| (doc << 32) | i;
        let flat = |rows: &[(i64, i64)]| rows.iter().flat_map(|&(a, b)| [a, b]).collect::<Vector<i64>>();
        // Two chunks' relations, each in order on `(c0, c1)`, documents 1 and 2 in the first, 3 and 1 in the second.
        let first = [(node(1, 0), 5), (node(1, 1), 4), (node(2, 0), 9)];
        let second = [(node(1, 2), 1), (node(3, 0), 2), (node(3, 1), 0)];
        let a = InRel::from_flat_in_order(flat(&first), 3, vec![b'i', b'i'], &[0, 1]).source(names());
        let b = InRel::from_flat_in_order(flat(&second), 3, vec![b'i', b'i'], &[0, 1]).source(names());
        let c = crate::code_rule_dsl::logic::native::component::columns_source(names(), vec![Some(rerail_blocks::vector![node(1, 9)]), Some(rerail_blocks::vector![3])], rerail_blocks::order::Order::on(0, &[]));
        let mut exports = Exports::default();
        exports.add("e", 2, a.as_ref());
        exports.add("e", 2, b.as_ref());
        exports.add("e", 2, c.as_ref());
        let docs: std::collections::HashSet<i64> = [1, 3].into_iter().collect();
        let got = exports.rows_of("e", 2, 0, &docs);
        assert_eq!(*got, vec![vec![node(1, 0), 5], vec![node(1, 1), 4], vec![node(1, 2), 1], vec![node(3, 0), 2], vec![node(3, 1), 0], vec![node(1, 9), 3]]);
        let runs: Vec<(usize, usize, Vec<usize>)> = got.runs().map(|(a, b, c)| (a, b, c.to_vec())).collect();
        assert_eq!(runs, vec![(0, 2, vec![0, 1]), (2, 5, vec![0, 1]), (5, 6, vec![])], "each chunk's rows a run in its order, the other source's in none");
    }

    #[test]
    fn a_documents_own_rows_and_others_given_again_are_kept_once() {
        let chunk = |rows: Vector<[i64; 2]>| {
            let names = vec!["c0".to_owned(), "c1".to_owned()];
            crate::code_rule_dsl::logic::native::component::columns_source(names, (0..2).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect(), rerail_blocks::order::Order::on(0, &[]))
        };
        let node = |doc: i64, i: i64| (doc << 32) | i;
        let mut exports = Exports::default();
        // Document 1's own rows, then document 2's.
        exports.add("e", 2, chunk(rerail_blocks::vector![[node(1, 0), 7], [node(1, 1), 8]]).as_ref());
        exports.add("e", 2, chunk(rerail_blocks::vector![[node(2, 0), 9]]).as_ref());
        // Another document's row twice, and a row of document 1 again.
        exports.add("e", 2, chunk(rerail_blocks::vector![[node(3, 0), 1], [node(3, 0), 1]]).as_ref());
        exports.add("e", 2, chunk(rerail_blocks::vector![[node(1, 1), 8], [node(1, 2), 8]]).as_ref());
        let mut docs = std::collections::HashSet::new();
        docs.insert(1);
        assert_eq!(*exports.rows_of("e", 2, 0, &docs), vec![vec![node(1, 0), 7], vec![node(1, 1), 8], vec![node(1, 2), 8]]);
        let s = exports.source("e", 2);
        let mut rows: Vec<(i64, i64)> = (0..s.len()).map(|r| (s.value(r, 0), s.value(r, 1))).collect();
        rows.sort();
        assert_eq!(rows, vec![(node(1, 0), 7), (node(1, 1), 8), (node(1, 2), 8), (node(2, 0), 9), (node(3, 0), 1)]);
    }

    #[test]
    fn flat_own_matches_snapshot_own_across_segments_and_dead_rows() {
        use crate::code_rule_dsl::logic::native::component::InRel;
        let names = || vec!["c0".to_owned(), "c1".to_owned()];
        let a = InRel::held(Rows::frozen_living(2, Life::Kept, rerail_blocks::vector![1, 2, 3, 4, 7, 8], 3), 3, vec![b'i', b'i'], Vector::new()).source(names());
        let mut dead = rerail_blocks::vector![0u64];
        dead[0] |= 1 << 2;
        let b = InRel::held(Rows::frozen_living(2, Life::Kept, rerail_blocks::vector![3, 4, 5, 6, 9, 9], 3), 3, vec![b'i', b'i'], dead).source(names());
        let c = crate::code_rule_dsl::logic::native::component::columns_source(names(), vec![Some(rerail_blocks::vector![5, 11]), Some(rerail_blocks::vector![6, 12])], rerail_blocks::order::Order::on(0, &[]));
        let mut exports = Exports::default();
        exports.add("e", 2, a.as_ref());
        exports.add("e", 2, b.as_ref());
        exports.add("e", 2, c.as_ref());
        let snap = exports.snapshot_own("e", 2);
        let mut expected = Vec::with_capacity(snap.len() * 2);
        for r in 0..snap.len() {
            expected.push(snap.value(r, 0));
            expected.push(snap.value(r, 1));
        }
        assert_eq!(exports.flat_own("e", 2), expected);
        assert_eq!(exports.flat_own("missing", 2), Vec::<i64>::new());
        // After materializing `source`, `flat_own` still returns the same flattened rows.
        let _ = exports.source("e", 2);
        assert_eq!(exports.flat_own("e", 2), expected);
    }
}
