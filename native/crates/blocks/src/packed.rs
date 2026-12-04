//! A packed relation: a frozen relation written again, exactly sized, in the fewest bits.
//!
//! Its rows are its live rows in the order `prepare` was asked for (`Order`), so a row's position is its place in
//! that order: sorted on the spec's one sort column (a relation's, and a kept relation's: decision 0678 step 8), or
//! on every row (the store's own tables, which it merges and probes on leading columns), or as given.
//!
//! - no order array, no dead bits and no duplicates: they were the in-place form's;
//! - each column a `PCol`: one `IntCol`, or a node id's two parts (split at `ID_SPLIT`), each its own `IntCol`, and
//!   each part optionally less column 0's same part at the row; the form and the encodings chosen by exact size;
//! - a key that is a prefix of the order key needs no index: its rows are one range, found by binary search
//!   on the leading columns;
//! - any other key gets a permutation index: its distinct values (sorted), where each value's positions start,
//!   and the positions, each packed in the bits it needs.
//!
//! It is the form of a block that leaves its run (kept, journaled, or put in a pinned slab for the GPU), and of
//! a roll-up: `pack` reads any view, so a base and its delta pack into one full relation.

use rerail_context::CarriedExt;
use crate::block::Block;
use crate::col::{Choice, IntCol, IntColW, choose};
use crate::relation::{Spec, View};
use crate::scratch::Scratch;
use rayon::prelude::*;

/// Values (rows times columns) a relation holds before its columns are read, chosen and packed in parallel: under
/// it, handing work to other threads costs more than the work.
const PAR_MIN: usize = 1 << 16;

/// `f` for each of `0..k`, in parallel when `par`.
fn each<T: Send>(par: bool, k: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    if par { rerail_context::on_cores(|| (0..k).into_par_iter().carried().map(f).collect()) } else { (0..k).map(f).collect() }
}

/// `v`'s encoding, its pieces in parallel when `par`.
fn choose_on(v: &[i64], par: bool) -> Choice {
    if par { choose(v) } else { crate::col::choose_serial(v) }
}

// The format and its reads: the floor's one definition (`rerail_delta_core::packed`).
pub use rerail_delta_core::packed::{Col, ColDec, ColForm, FILL, ID_SPLIT, Levels, PCol, PIndex, Packed, PackedRows, Probe};

/// What packing wrote: its bytes, and each column's encoding and bytes.
#[derive(Debug)]
pub struct PackStats {
    pub rows: usize,
    pub bytes: usize,
    pub cols: Vec<(&'static str, u32, usize)>,
    pub index_bytes: usize,
}

/// The canonical order's columns: the sort column, then the rest in order (all in order with none).
pub(crate) fn canonical(spec: &Spec, a: usize) -> Vec<usize> {
    let s = spec.sort.map(|c| c as usize);
    s.into_iter().chain((0..a).filter(|&c| Some(c) != s)).collect()
}

/// The order a packed relation records (`Packed::okey`) in `Order::Rows`: the canonical order's first `MAX_KEY`
/// columns; none as given, or with no sort column. (`Order::Column` records the column its rows lie sorted on,
/// `prepare_column`.)
fn recorded(spec: &Spec, a: usize, kind: Order) -> Vec<u16> {
    match (kind, spec.sort) {
        (Order::AsGiven, _) | (_, None) => Vec::new(),
        (Order::Column | Order::Set | Order::Declared, Some(c)) => vec![c],
        (Order::Rows, Some(_)) => canonical(spec, a).into_iter().take(crate::relation::MAX_KEY).map(|c| c as u16).collect(),
    }
}

/// Whether index `cols` is answered by the order recorded (`lead`): its columns are its first ones, in any order.
fn on_order(lead: &[u16], cols: &[u16]) -> bool {
    cols.len() <= lead.len() && cols.iter().all(|c| lead[..cols.len()].contains(c))
}

/// A permutation index planned: its column, and its keys, starts and positions with their encodings.
struct IxPlan<'s> {
    col: u32,
    parts: [(&'s [i64], Choice); 3],
}

/// Everything chosen before it is placed, so the block is made exactly its size: the columns (each read where its
/// values lie, in canonical order) and their encodings, and the indexes.
struct Plan<'s> {
    arity: usize,
    n: usize,
    choices: Vec<ColPlan<'s>>,
    indexes: Vec<IxPlan<'s>>,
    /// The rows' levels, in their order, and their encoding.
    levels: Option<(&'s [i64], Choice)>,
    /// Whether its planning and placing spread over the host's cores past `PAR_MIN` (`prepare`'s `par`).
    par: bool,
}

impl Plan<'_> {
    fn bytes(&self) -> usize {
        let descr = size_of::<Packed>() + self.arity * size_of::<PCol>() + self.indexes.len() * size_of::<PIndex>();
        let cols: usize = self.choices.iter().flat_map(|c| c.parts.iter()).map(|(_, c)| c.bytes() + 2 * 64).sum();
        let ix: usize = self.indexes.iter().flat_map(|x| x.parts.iter()).map(|(_, c)| c.bytes() + 2 * 64).sum();
        let levels = self.levels.as_ref().map_or(0, |(_, c)| c.bytes() + 2 * 64);
        descr + cols + ix + levels + 512
    }
}

/// Rows the packer reads where they lie (decision 0353 step 8): `n` rows of `arity` columns, row `r`'s value in
/// column `c`. A kept relation's live rows, an input's granule read through its source, or column-major values.
pub trait RowsIn: Sync {
    fn n(&self) -> usize;
    fn arity(&self) -> usize;
    fn get(&self, r: usize, c: usize) -> i64;
    /// Column `c`'s values at the rows `at` names, into `out` (one a row, `out.len()` of them): the packer's passes
    /// read a chunk in one call, not a call a value. By default each through `get`, which this body calls directly.
    #[inline]
    fn read(&self, c: usize, at: At<'_>, out: &mut [i64]) {
        match at {
            At::From(r) => {
                for (j, o) in out.iter_mut().enumerate() {
                    *o = self.get(r + j, c);
                }
            }
            At::Rows(rows) => {
                for (o, &r) in out.iter_mut().zip(rows) {
                    *o = self.get(r as usize, c);
                }
            }
        }
    }
    /// Whether the source decodes a row whole for less than its values one at a time (a view of the tape walks its
    /// documents once, where a value read alone finds its row's document and node again): a put then has every row
    /// decoded once into its scratch (`columns_into`), and packs from there, where its passes (the order check, the
    /// range, the hashes, the plan, the placing) each read every value.
    fn decodes_whole(&self) -> bool {
        false
    }
    /// Every row's values into `out` (`n() * arity()` of them, column-major: column `c`'s at `c * n()`), each row
    /// decoded once. Called only where `decodes_whole`.
    fn columns_into(&self, out: &mut [i64]) {
        let n = self.n();
        for c in 0..self.arity() {
            self.read(c, At::From(0), &mut out[c * n..(c + 1) * n]);
        }
    }
    /// `columns_into`, saying as it goes how far it has written: `done(out, r)` once every column's rows `..r` are
    /// in `out`, `r` rising to `n()`. A put reads each chunk then, while it is in cache (`decode_stated`). By default
    /// once, at the end.
    fn columns_into_telling(&self, out: &mut [i64], done: &mut dyn FnMut(&[i64], usize)) {
        self.columns_into(out);
        done(out, self.n());
    }
}

/// `rows` decoded whole into `out` (`RowsIn::columns_into`), with each column's whole form's statistics (`Stats`,
/// `plan_col`'s first pass) gathered a chunk at a time as the decode writes it, while it is in cache: rows that
/// stay as they lie (`order_stated`) are planned with no pass over their columns for them. The statistics gathered
/// are those `sorted_columns` gathers as it lays columns out (its sample's wants, `sampled_want`). `None` (and the
/// rows decoded alone) for a few rows (`PLAN_FEW`), planned directly.
pub fn decode_stated(rows: &dyn RowsIn, out: &mut [i64]) -> Option<Vec<crate::col::Stats>> {
    let (n, a) = (rows.n(), rows.arity());
    if n <= PLAN_FEW {
        rows.columns_into(out);
        return None;
    }
    let mut st: Vec<crate::col::Stats> = (0..a)
        .map(|c| {
            let (first, last) = (rows.get(0, c), rows.get(n - 1, c));
            crate::col::Stats::piece(first, last, n, None).wanting(sampled_want(n, first, last, |i, o| rows.read(c, At::From(i), o)))
        })
        .collect();
    // The rows whose statistics are gathered: a chunk's once it is written (the last, short, at the end).
    let mut pushed = 0;
    rows.columns_into_telling(out, &mut |out, r| {
        while pushed < r && (r - pushed >= crate::col::CHUNK || r == n) {
            let e = (pushed + crate::col::CHUNK).min(r);
            for (c, st) in st.iter_mut().enumerate() {
                st.push_chunk(pushed, &out[c * n + pushed..c * n + e]);
            }
            pushed = e;
        }
    });
    assert_eq!(pushed, n, "a decode says it wrote every row");
    Some(st)
}

/// The rows a chunked read reads (`RowsIn::read`): those from a position on, or those at the positions given (rows
/// read in canonical order, a sort's).
#[derive(Clone, Copy)]
pub enum At<'a> {
    From(usize),
    Rows(&'a [u32]),
}

/// Where a part's values are read: column-major values (`n` rows, column `c` at `raw[c * n..]`), or rows read where
/// they lie.
#[derive(Clone, Copy)]
enum Src<'s> {
    Cols { raw: &'s [i64], n: usize },
    Rows(&'s dyn RowsIn),
}

impl Src<'_> {
    #[inline]
    fn get(&self, r: usize, c: usize) -> i64 {
        match self {
            Src::Cols { raw, n } => raw[c * n + r],
            Src::Rows(rows) => rows.get(r, c),
        }
    }

    /// Column `c` at `at`, into `out` (`RowsIn::read`).
    #[inline]
    fn read(&self, c: usize, at: At<'_>, out: &mut [i64]) {
        match (self, at) {
            (Src::Cols { raw, n }, At::From(r)) => {
                // A pass's chunk of values into its registers' buffer.
                out.copy_from_slice(&raw[c * n + r..c * n + r + out.len()])
            }
            (Src::Cols { raw, n }, At::Rows(rows)) => {
                for (o, &r) in out.iter_mut().zip(rows) {
                    *o = raw[c * n + r as usize];
                }
            }
            (Src::Rows(rows), at) => rows.read(c, at, out),
        }
    }

    /// Column `c`'s `k` values from row `from` where they lie as a slice (columns read in their order): nothing to
    /// copy before a pass reads them. `None` for rows in another order or read through a reader.
    #[inline]
    fn lies(&self, c: usize, order: Option<&[u32]>, from: usize, k: usize) -> Option<&[i64]> {
        match (self, order) {
            (Src::Cols { raw, n }, None) => Some(&raw[c * n + from..c * n + from + k]),
            _ => None,
        }
    }

    /// Column `c` at the rows `order` holds from `from` (all from `from` with none), into `out`.
    #[inline]
    fn read_in(&self, c: usize, order: Option<&[u32]>, from: usize, out: &mut [i64]) {
        let at = order.map_or(At::From(from), |o| At::Rows(&o[from..from + out.len()]));
        self.read(c, at, out)
    }
}

/// How a part reads its column (`PCol`'s `split` and `rel`): whole, the high or low part of a split value, and each
/// less column 0's same part at the row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Whole,
    Hi,
    Lo,
    RelWhole,
    RelHi,
    RelLo,
}

/// A column's values as a part packs them, read in place (decision 0353 step 8): column `c` of `src`, its rows in
/// `order` (positions in `src`) or as they lie, read as `form` says. Nothing is made of them first.
#[derive(Clone, Copy)]
struct Part<'s> {
    src: Src<'s>,
    order: Option<&'s [u32]>,
    n: usize,
    c: usize,
    form: Form,
}

impl crate::col::Vals for Part<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.n
    }
    #[inline]
    fn at(&self, i: usize) -> i64 {
        let r = self.order.map_or(i, |o| o[i] as usize);
        let x = self.src.get(r, self.c);
        let b = if self.relative() { self.src.get(r, 0) } else { 0 };
        form_of(self.form, x, b)
    }
    /// A chunk read where it lies (`Src::read`), column 0's beside it for a relative form, then each made its form.
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        self.src.read_in(self.c, self.order, from, out);
        if self.form == Form::Whole {
            return;
        }
        // Column 0's chunk's buffer cleared as far as the values reach (`buf_of`: a few rows' put cleared 2 KB a
        // call).
        let mut raw = rerail_delta_core::flat::encode::buf();
        let b = rerail_delta_core::flat::encode::buf_of(&mut raw, out.len().min(crate::col::CHUNK));
        for (k, o) in out.chunks_mut(crate::col::CHUNK).enumerate() {
            let b = &mut b[..o.len()];
            if self.relative() {
                self.src.read_in(0, self.order, from + k * crate::col::CHUNK, b);
            }
            for (x, &b) in o.iter_mut().zip(b.iter()) {
                *x = form_of(self.form, *x, b);
            }
        }
    }
    /// A whole form's values where they lie, columns read in their order (`Src::lies`).
    #[inline]
    fn lies(&self, from: usize, k: usize) -> Option<&[i64]> {
        if self.form == Form::Whole { self.src.lies(self.c, self.order, from, k) } else { None }
    }
}

impl Part<'_> {
    /// Whether its form is less column 0's value at the row.
    #[inline]
    fn relative(&self) -> bool {
        matches!(self.form, Form::RelWhole | Form::RelHi | Form::RelLo)
    }
}

/// What a column's job reads: a part of a column, or values derived from them (an index's, the levels), made once.
#[derive(Clone, Copy)]
enum JobVals<'s> {
    Part(Part<'s>),
    Made(&'s [i64]),
}

impl crate::col::Vals for JobVals<'_> {
    #[inline]
    fn len(&self) -> usize {
        match self {
            JobVals::Part(p) => p.n,
            JobVals::Made(v) => v.len(),
        }
    }
    #[inline]
    fn at(&self, i: usize) -> i64 {
        match self {
            JobVals::Part(p) => crate::col::Vals::at(p, i),
            JobVals::Made(v) => v[i],
        }
    }
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        match self {
            JobVals::Part(p) => crate::col::Vals::read(p, from, out),
            JobVals::Made(v) => {
                // A pass's chunk of values into its registers' buffer.
                out.copy_from_slice(&v[from..from + out.len()])
            }
        }
    }
    #[inline]
    fn lies(&self, from: usize, k: usize) -> Option<&[i64]> {
        match self {
            JobVals::Part(p) => crate::col::Vals::lies(p, from, k),
            JobVals::Made(v) => Some(&v[from..from + k]),
        }
    }
}

/// A column's parts with their encodings: one, or two when split. Held inline (a twin's phase plans a column without
/// the heap).
#[derive(Clone, Copy)]
struct Parts<'s> {
    at: [(Part<'s>, Choice); 2],
    n: usize,
}

impl<'s> Parts<'s> {
    fn one(p: (Part<'s>, Choice)) -> Parts<'s> {
        Parts { at: [p, p], n: 1 }
    }

    fn two(a: (Part<'s>, Choice), b: (Part<'s>, Choice)) -> Parts<'s> {
        Parts { at: [a, b], n: 2 }
    }
}

impl<'s> std::ops::Deref for Parts<'s> {
    type Target = [(Part<'s>, Choice)];

    fn deref(&self) -> &[(Part<'s>, Choice)] {
        &self.at[..self.n]
    }
}

/// A column planned: its form (`PCol`'s `split` and `rel`) and its parts with their encodings (one, or two when split).
struct ColPlan<'s> {
    split: u32,
    rel: bool,
    parts: Parts<'s>,
    /// Its greatest value, `None` with no rows: found as its form is chosen, so a kept entry records its atoms'
    /// greatest without reading them again (`Prepared::col_max`).
    max: Option<i64>,
}

impl ColPlan<'_> {
    /// What it takes in a block: each part's words, and the alignment a part's placement may cost.
    fn cost(parts: &[(Part<'_>, Choice)]) -> usize {
        parts.iter().map(|(_, c)| c.bytes() + 2 * 64).sum()
    }
}

/// Column `c`'s value read as `form`, from its value `x` and column 0's `b` at the row.
#[inline]
fn form_of(form: Form, x: i64, b: i64) -> i64 {
    let (s, m) = (ID_SPLIT, (1i64 << ID_SPLIT) - 1);
    match form {
        Form::Whole => x,
        Form::Hi => x >> s,
        Form::Lo => x & m,
        Form::RelWhole => x.wrapping_sub(b),
        Form::RelHi => (x >> s).wrapping_sub(b >> s),
        Form::RelLo => (x & m) - (b & m),
    }
}

/// What `plan_col` gathered, in test builds (the kept lab's `kept_lab_replay` prints them): columns, their values,
/// values of the whole form's pass, values of columns under the split (whole alone), the sample's values by form, the
/// exact candidate's values by form, candidates gathered exactly (split, less column 0's, both), and whole kept on the
/// sample.
#[cfg(test)]
pub(crate) static PLAN_COUNTS: [std::sync::atomic::AtomicU64; 12] = [const { std::sync::atomic::AtomicU64::new(0) }; 12];
#[cfg(test)]
fn plan_count(k: usize, d: usize) {
    PLAN_COUNTS[k].fetch_add(d as u64, std::sync::atomic::Ordering::Relaxed);
}
#[cfg(not(test))]
fn plan_count(_: usize, _: usize) {}

/// Rows a column holds at most to be kept whole by `plan_col` without its forms' statistics.
const PLAN_FEW: usize = 16;

/// A column's sample (`plan_col`'s, `sampled_want`'s): `SAMPLE` rows from each `sample_stride` rows, each start a
/// group's. A column of at most `SAMPLE` rows is its own sample. The stride is a quarter of the column, from 2,048
/// rows to 8,192: a column of up to 32K rows has four samples or more, a longer one a 32nd of its rows (an eighth
/// was a third of a run's statistics' work, kept_lab_replay, for 0.04% of its bytes).
const SAMPLE: usize = 256;

fn sample_stride(n: usize) -> usize {
    (n / 4).clamp(2048, 8192) & !(rerail_delta_core::col::GROUP - 1)
}

/// The statistics a column's exact pass gathers besides its range (`Stats::wanting`): those of the encoding its
/// sample takes (`Stats::wants`), all of them where the column is its own sample. `fill(i, o)` reads its rows
/// `i..i + o.len()`; `first` and `last` are its first and last values. An encoding the sample does not take is not
/// sized (kept_lab_spike_sample_choice, m3: the statistics' pass 0.51 -> 0.22 ns a value, 0.55% more bytes).
fn sampled_want(n: usize, first: i64, last: i64, fill: impl Fn(usize, &mut [i64])) -> u8 {
    use crate::col::Stats;
    if n <= SAMPLE {
        return Stats::ALL;
    }
    let mut buf = [0i64; SAMPLE + 1];
    let (mut st, mut m): (Option<Stats>, usize) = (None, 0);
    for a in (0..n).step_by(sample_stride(n)) {
        let (from, e) = (a.saturating_sub(1), (a + SAMPLE).min(n));
        let v = &mut buf[..e - from];
        fill(from, v);
        let (before, xs) = if a > 0 { (Some(v[0]), &v[1..]) } else { (None, &v[..]) };
        let mut p = Stats::piece(first, last, n, before);
        p.push_chunk(a, xs);
        st = Some(st.map_or(p, |s| s.join(p)));
        m += e - a;
    }
    Stats::wants(st.expect("a column of rows has a sample").choice(m).tag)
}

/// `sampled_want` of a column as it lies.
#[cfg(test)]
pub fn sampled_want_of(col: &[i64]) -> u8 {
    sampled_want(col.len(), col[0], col[col.len() - 1], |i, o| o.copy_from_slice(&col[i..i + o.len()]))
}

std::thread_local! {
    /// `plan_col`'s chunk buffers for a pass's piece (the column's values, column 0's, a form's), a thread's own.
    static CHUNK_BUFS: std::cell::RefCell<[[i64; crate::col::CHUNK]; 3]> = const { std::cell::RefCell::new([[0; crate::col::CHUNK]; 3]) };
}

/// Column `c`'s form and encodings, the smallest of: whole; split at `ID_SPLIT`; and, where `rel` may be (`Rel`),
/// each of those less column 0's. Only a column whose values span past `2^ID_SPLIT` is tried split or relative:
/// below it its high part is constant. Every form's statistics come from one pass over the rows, each row's value
/// and column 0's read once where they lie (decision 0353 step 8; `col::Stats` is `choose`'s).
/// `whole`: its whole form's statistics, gathered already (`sorted_columns`), so its first pass is not made.
fn plan_col<'s>(src: Src<'s>, order: Option<&'s [u32]>, n: usize, c: usize, may_rel: Rel, par: bool, whole: Option<crate::col::Stats>) -> ColPlan<'s> {
    use crate::col::{Stats, Vals};
    use rerail_delta_core::flat::encode::{Pieces, Serial};
    const FORMS: [Form; 6] = [Form::Whole, Form::Hi, Form::Lo, Form::RelWhole, Form::RelHi, Form::RelLo];
    let rel = may_rel != Rel::Never && c > 0;
    let x = Part { src, order, n, c, form: Form::Whole };
    if n == 0 {
        let pick = if par { choose(&x) } else { crate::col::choose_serial(&x) };
        return ColPlan { split: 0, rel: false, parts: Parts::one((x, pick)), max: None };
    }
    // A few rows: kept whole, their encoding chosen directly. Their bytes are their descriptors', nearly all; the
    // forms' statistics cost more than any form saves. Chosen by the one-pass statistics (`Stats`, whose choice is
    // `choose`'s: col's `one_pass_statistics_choose_as_choose_does`), not `choose_serial`'s scan in pieces with its
    // sample and line fit (a sixth of a small put, kept_lab_replay).
    if n <= PLAN_FEW {
        let mut v = [0i64; PLAN_FEW];
        src.read_in(c, order, 0, &mut v[..n]);
        let max = v[..n].iter().copied().max();
        let mut st = Stats::piece(v[0], v[n - 1], n, None);
        st.push_chunk(0, &v[..n]);
        return ColPlan { split: 0, rel: false, parts: Parts::one((x, st.choice(n))), max };
    }
    // Column 0 read beside it only where a relative form's statistics are gathered.
    let b = Part { src, order, n, c: 0, form: Form::Whole };
    let read = |i: usize| (x.at(i), if rel { b.at(i) } else { 0 });
    let ((x0, b0), (x1, b1)) = (read(0), read(n - 1));
    let ends = FORMS.map(|f| (form_of(f, x0, b0), form_of(f, x1, b1)));
    // Each piece: the statistics of forms `fs` (each a chunk at a time, `Stats::push_chunk`), and whether a
    // difference from column 0 wraps where a relative form is among them; the pieces joined in order.
    // `piece` with its chunk buffers (`xs`, `bs`, `fx`: the column's, column 0's and a form's values), each as
    // long as a chunk it reads: a few values' piece clears a few, not three of `CHUNK`.
    // `want`: each form's statistics gathered besides its range (`Stats::wanting`).
    let piece_in = |fs: std::ops::Range<usize>, want: [u8; 6], r: std::ops::Range<usize>, xs: &mut [i64], bs: &mut [i64], fx: &mut [i64]| {
        let before = (r.start > 0).then(|| read(r.start - 1));
        // The statistics of the forms gathered (`fs`); the others' stay empty (one value's line, no division).
        let mut st = [Stats::piece(0, 0, 1, None); 6];
        for j in fs.clone() {
            let (first, last) = ends[j];
            st[j] = Stats::piece(first, last, n, before.map(|(x, b)| form_of(FORMS[j], x, b))).wanting(want[j]);
        }
        let rel_read = fs.end > 3;
        let mut wraps = false;
        // A chunk of the column, and of column 0 beside it where a relative form is tried, read where they lie.
        let mut i = r.start;
        while i < r.end {
            let k = (r.end - i).min(xs.len());
            // The chunk where it lies when the columns are read in their order, else read into the buffers.
            let x_now: &[i64] = match src.lies(c, order, i, k) {
                Some(x) => x,
                None => {
                    src.read_in(c, order, i, &mut xs[..k]);
                    &xs[..k]
                }
            };
            let b_now: &[i64] = match (rel_read, src.lies(0, order, i, k)) {
                (false, _) => &bs[..k],
                (true, Some(b)) => b,
                (true, None) => {
                    src.read_in(0, order, i, &mut bs[..k]);
                    &bs[..k]
                }
            };
            for j in fs.clone() {
                if j == 0 {
                    st[0].push_chunk(i, x_now);
                    continue;
                }
                // The form's values of the chunk made (a loop of one form, vectorized).
                let f = FORMS[j];
                for ((o, &x), &b) in fx[..k].iter_mut().zip(x_now).zip(b_now) {
                    *o = form_of(f, x, b);
                }
                st[j].push_chunk(i, &fx[..k]);
            }
            if rel_read {
                // `x - b` overflows where x and b differ in sign and the difference's sign is not x's.
                wraps |= x_now.iter().zip(b_now).fold(false, |w, (&x, &b)| w | ((x ^ b) & (x ^ x.wrapping_sub(b)) < 0));
            }
            i += k;
        }
        (st, wraps)
    };
    // The thread's chunk buffers (`CHUNK_BUFS`), set once a thread and reused by every piece: a piece's own were
    // cleared each time, 6 KB a sample's piece of 256 values. A piece run while they are held on its thread (a pool
    // job taken while a reader waited) has its own.
    let piece_wanting = |fs: std::ops::Range<usize>, want: [u8; 6], r: std::ops::Range<usize>| {
        CHUNK_BUFS.with(|cell| match cell.try_borrow_mut() {
            Ok(mut b) => {
                let [xs, bs, fx] = &mut *b;
                piece_in(fs, want, r, xs, bs, fx)
            }
            Err(_) => {
                let mut b = [[0i64; crate::col::CHUNK]; 3];
                let [xs, bs, fx] = &mut b;
                piece_in(fs, want, r, xs, bs, fx)
            }
        })
    };
    let piece = |fs: std::ops::Range<usize>, r: std::ops::Range<usize>| piece_wanting(fs, [Stats::ALL; 6], r);
    let join = |(a, wa): ([Stats; 6], bool), (b, wb): ([Stats; 6], bool)| {
        let mut k = 0;
        let j = a.map(|s| {
            k += 1;
            s.join(b[k - 1])
        });
        (j, wa | wb)
    };
    let fold = |fs: std::ops::Range<usize>, want: [u8; 6]| {
        let p = |r: std::ops::Range<usize>| piece_wanting(fs.clone(), want, r);
        if par { crate::col::Par.fold(n, p, join) } else { Serial.fold(n, p, join) }
    };
    // The sample's statistics of forms `fs` (each in full), and the sample's rows.
    let sample_of = |fs: std::ops::Range<usize>| {
        let starts = (0..n).step_by(sample_stride(n));
        let m: usize = starts.clone().map(|a| (a + SAMPLE).min(n) - a).sum();
        (starts.map(|a| piece(fs.clone(), a..(a + SAMPLE).min(n))).reduce(join).expect("a column of rows has a sample"), m)
    };
    // What each form's exact pass gathers: what the encoding its sample takes needs (`Stats::wants`).
    let wants_of = |(sample, m): &(([Stats; 6], bool), usize), fs: std::ops::Range<usize>| {
        let mut want = [Stats::ALL; 6];
        for k in fs {
            want[k] = Stats::wants(sample.0[k].choice(*m).tag);
        }
        want
    };
    plan_count(0, 1);
    plan_count(1, n);
    let s = ID_SPLIT;
    let nf = if rel { 6 } else { 3 };
    let past = |st: &Stats| {
        let (lo, hi) = st.range();
        (hi as i128 - lo as i128) >= 1 << s
    };
    // The whole form's statistics first: they hold the column's range, and one under `2^ID_SPLIT` is kept whole.
    // Given (`sorted_columns`); every row's where the column is its own sample; else the sample's first. A sample
    // whose range passes `2^ID_SPLIT` says the column's does: the whole form's exact pass then waits on the other
    // forms' sample, and where one of them wins, that form's pass gathers the whole form's range beside it.
    let mut by_sample = None;
    let exact_whole = match whole {
        Some(st) => Some(st),
        None if n <= SAMPLE => {
            plan_count(2, n);
            Some(fold(0..1, [Stats::ALL; 6]).0[0])
        }
        None => {
            let sw = sample_of(0..1);
            if past(&sw.0.0[0]) {
                by_sample = Some(sw.0.0[0]);
                None
            } else {
                plan_count(2, n);
                Some(fold(0..1, wants_of(&sw, 0..1)).0[0])
            }
        }
    };
    let whole_plan = |st: Stats| ColPlan { split: 0, rel: false, parts: Parts::one((x, st.choice(n))), max: Some(st.range().1) };
    if let Some(st) = exact_whole
        && (n < 2 || !past(&st))
    {
        plan_count(3, n);
        return whole_plan(st);
    }
    // Past it, the other forms (split; and, where `rel`, less column 0's, whole and split) are judged on a sample
    // of the rows (`SAMPLE`), and only the one judged smallest, if smaller than whole there, is gathered whole
    // (the statistics its sample's encodings take) and taken if smaller still: a value's pass of one or two forms,
    // not five. The whole form's sample, taken already where its pass waited, is not taken again.
    let sampled = match by_sample {
        Some(w) => {
            let ((mut st, wraps), m) = sample_of(1..nf);
            st[0] = w;
            ((st, wraps), m)
        }
        None => sample_of(0..nf),
    };
    let ((sample, swraps), m) = sampled;
    plan_count(4, m * nf);
    // The whole form's exact statistics, where its pass waited: made when the column is kept whole.
    let gather_whole = || {
        exact_whole.unwrap_or_else(|| {
            plan_count(2, n);
            fold(0..1, wants_of(&sampled, 0..1)).0[0]
        })
    };
    // Each candidate: its forms, its split, whether less column 0's.
    let cands = [(1..3, s, false), (3..4, 0, true), (4..6, s, true)];
    // A searched column keeps its order less a constant only where no difference wraps; the split parts' never do
    // (each part is under 2^46).
    let wrapped = |w: bool| may_rel != Rel::Any && w;
    let est = |fs: std::ops::Range<usize>| fs.map(|k| sample[k].choice(m).bytes() + 2 * 64).sum::<usize>();
    let mut pick = None;
    let mut least = est(0..1);
    for (j, (fs, _, r)) in cands.iter().enumerate() {
        if (*r && !rel) || (j == 1 && wrapped(swraps)) {
            continue;
        }
        let e = est(fs.clone());
        if e < least {
            (least, pick) = (e, Some(j));
        }
    }
    let Some(j) = pick else {
        plan_count(9, 1);
        return whole_plan(gather_whole());
    };
    let (fs, split, r) = cands[j].clone();
    if m != n {
        plan_count(5, n * fs.len());
    }
    plan_count(6 + j, 1);
    // The candidate's exact pass; where the whole form's waited, the forms before it in the same pass, their range
    // alone (`Stats::wanting` nothing): the whole form's range is the column's greatest value.
    let (exact, wraps) = if m == n {
        (sample, swraps)
    } else if exact_whole.is_none() {
        let mut want = wants_of(&sampled, fs.clone());
        for w in &mut want[..fs.start] {
            *w = 0;
        }
        fold(0..fs.end, want)
    } else {
        fold(fs.clone(), wants_of(&sampled, fs.clone()))
    };
    if j == 1 && wrapped(wraps) {
        return whole_plan(gather_whole());
    }
    let max = Some(exact_whole.map_or(exact[0].range().1, |st| st.range().1));
    let part = |k: usize| -> (Part<'s>, Choice) { (Part { src, order, n, c, form: FORMS[k] }, exact[k].choice(n)) };
    let parts = if split > 0 { Parts::two(part(fs.start), part(fs.start + 1)) } else { Parts::one(part(fs.start)) };
    let cand = ColPlan { split, rel: r, parts, max };
    let cost = ColPlan::cost(&cand.parts);
    // Where the whole form's pass waited, a candidate under its sample's size, scaled to the column, is taken
    // without it; else against its exact size.
    if exact_whole.is_none() && cost < (sample[0].choice(m).bytes() + 2 * 64) * n / m {
        return cand;
    }
    let whole = whole_plan(gather_whole());
    if cost < ColPlan::cost(&whole.parts) {
        cand
    } else {
        plan_count(10, 1);
        plan_count(11, if m == n { 0 } else { n * fs.len() });
        whole
    }
}

/// A permutation index on column `c` planned: its distinct values (sorted), where each value's positions start, and
/// the positions grouped by value, in canonical order within a value; each with its encoding, chosen in parallel
/// when `par`.
fn plan_perm<'s>(scratch: &'s Scratch, src: Src<'s>, order: Option<&'s [u32]>, n: usize, c: usize, par: bool) -> IxPlan<'s> {
    use crate::col::Vals;
    let v = Part { src, order, n, c, form: Form::Whole };
    // Positions grouped by the column's value: a radix sort of the values (less their minimum), stable, so
    // positions stay in canonical order within a value.
    let lo = (0..n).map(|i| v.at(i)).min().unwrap_or(0);
    let hi = (0..n).map(|i| v.at(i)).max().unwrap_or(0);
    let keys: &mut [u64] = scratch.take(n);
    let perm: &mut [u32] = scratch.take(n);
    for (i, (k, p)) in keys.iter_mut().zip(perm.iter_mut()).enumerate() {
        *k = (v.at(i) as i128 - lo as i128) as u64;
        *p = i as u32;
    }
    let bits = 64 - ((hi as i128 - lo as i128) as u64).leading_zeros();
    crate::sort::radix_pairs(keys, perm, bits, scratch.take(n), scratch.take(n), par);
    let distinct = if n == 0 { 0 } else { 1 + keys.windows(2).filter(|w| w[0] != w[1]).count() };
    let kv: &mut [i64] = scratch.take(distinct);
    let st: &mut [i64] = scratch.take(distinct + 1);
    let mut d = 0;
    for i in 0..n {
        if i == 0 || keys[i] != keys[i - 1] {
            kv[d] = lo + keys[i] as i64;
            st[d] = i as i64;
            d += 1;
        }
    }
    st[distinct] = n as i64;
    let pm: &mut [i64] = scratch.take(n);
    for (o, &p) in pm.iter_mut().zip(perm.iter()) {
        *o = p as i64;
    }
    let (kv, st, pm) = (&*kv, &*st, &*pm);
    let pick = |j: usize| if par { choose([kv, st, pm][j]) } else { crate::col::choose_serial([kv, st, pm][j]) };
    // One after another inside a twin's item (no heap); the three at once on the host's cores past `PAR_MIN`.
    let [ck, cs, cp]: [Choice; 3] = if par && n >= PAR_MIN { each(true, 3, pick).try_into().unwrap() } else { [pick(0), pick(1), pick(2)] };
    IxPlan { col: c as u32, parts: [(kv, ck), (st, cs), (pm, cp)] }
}

/// Whether a column may be relative to column 0: `Any` off the order key; `Searched` in it after column 0, which
/// leads it (a probe searches it only within a range of one column-0 value, `Packed::probe`, where less column 0's
/// value is less a constant); `Never` in an order column 0 does not lead (searched where column 0 varies).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rel {
    Any,
    Searched,
    Never,
}

/// Whether column `c` may be relative to column 0, under the order recorded `lead`.
fn rel_to(lead: &[u16], c: usize) -> Rel {
    match () {
        _ if !lead.contains(&(c as u16)) => Rel::Any,
        _ if lead.first() == Some(&0) => Rel::Searched,
        _ => Rel::Never,
    }
}

#[allow(clippy::too_many_arguments)]
/// `whole`: each column's whole form's statistics where they were gathered as it was laid out (`sorted_columns`).
fn plan<'s>(scratch: &'s Scratch, arity: usize, spec: &Spec, lead: &[u16], src: Src<'s>, order: Option<&'s [u32]>, n: usize, par: bool, whole: Option<&[crate::col::Stats]>) -> Plan<'s> {
    let mut indexes = Vec::new();
    for ix in &spec.indexes {
        if on_order(lead, ix) {
            continue;
        }
        assert_eq!(ix.len(), 1, "a packed index off the order is on one column");
        indexes.push(plan_perm(scratch, src, order, n, ix[0] as usize, par));
    }
    let choices = each(par && n * arity >= PAR_MIN, arity, |c| plan_col(src, order, n, c, rel_to(lead, c), par, whole.map(|w| w[c])));
    Plan { arity, n, choices, indexes, levels: None, par }
}

/// Lays out the block (descriptors, and every column's words, zero), then packs the columns into it in
/// parallel: each column into its own words.
fn place(plan: &Plan, okey: &[u16], kind: u32) -> (Block, PackStats) {
    let block = crate::alloc::host(kind, plan.bytes());
    let p = place_at(&block, plan, okey);
    block.set_root(p);
    let stats = stats_of(plan, block.used());
    (block, stats)
}

fn stats_of(plan: &Plan, bytes: usize) -> PackStats {
    PackStats {
        rows: plan.n,
        bytes,
        cols: plan
            .choices
            .iter()
            .map(|c| {
                let tag = if c.parts.len() > 1 { "split" } else { crate::col::TAG_NAMES[c.parts[0].1.tag as usize] };
                (tag, c.parts[0].1.bits, c.parts.iter().map(|(_, ch)| ch.bytes()).sum())
            })
            .collect(),
        index_bytes: plan.indexes.iter().flat_map(|x| x.parts.iter()).map(|(_, c)| c.bytes()).sum(),
    }
}

/// A column to pack: its encoding, its values, and its words and runs' words in the block.
type Job<'a> = (&'a Choice, JobVals<'a>, &'a mut [u64], &'a mut [u64]);

/// Places `plan` in `block` (open): its descriptor first, then its columns' words, all from one point on, so the
/// packed relation is one contiguous range of the block (decision 0456 K4: it moves by `memcpy`).
fn place_at(block: &Block, plan: &Plan, okey: &[u16]) -> *mut Packed {
    let p: *mut Packed = block.alloc_t(1);
    let cp: *mut PCol = block.alloc_t(plan.arity);
    let ip: *mut PIndex = block.alloc_t(plan.indexes.len().max(1));
    let n = plan.n;
    let parts = plan.choices.iter().map(|c| c.parts.len()).sum::<usize>() + 3 * plan.indexes.len() + usize::from(plan.levels.is_some());
    let mut jobs: Vec<Job> = Vec::with_capacity(parts);
    unsafe {
        (*p).arity = plan.arity as u32;
        (*p).n = n as u32;
        (*p).nokey = okey.len() as u32;
        for (i, &c) in okey.iter().enumerate() {
            (*p).okey[i] = c;
        }
        // Columns are placed in schema order, their rows in canonical order.
        for (c, cpl) in plan.choices.iter().enumerate() {
            let pc = cp.add(c);
            (*pc).split = cpl.split;
            (*pc).rel = u32::from(cpl.rel);
            for (k, (v, ch)) in cpl.parts.iter().enumerate() {
                let at = if k == 0 { &raw mut (*pc).hi } else { &raw mut (*pc).lo };
                let (d, r) = IntCol::lay_out(at, block, ch);
                jobs.push((ch, JobVals::Part(*v), d, r));
            }
        }
        for (x, ixp) in plan.indexes.iter().enumerate() {
            let ix = ip.add(x);
            (*ix).col = ixp.col;
            let [(k, kc), (s, sc), (m, mc)] = &ixp.parts;
            for (at, v, ch) in [(&raw mut (*ix).keys, k, kc), (&raw mut (*ix).starts, s, sc), (&raw mut (*ix).perm, m, mc)] {
                let (d, r) = IntCol::lay_out(at, block, ch);
                jobs.push((ch, JobVals::Made(v), d, r));
            }
        }
        (*p).nindex = plan.indexes.len() as u32;
        block.span(&raw const (*p).cols, cp, plan.arity);
        block.span(&raw const (*p).indexes, ip, plan.indexes.len());
        if let Some((v, ch)) = &plan.levels {
            let (d, r) = IntCol::lay_out(&raw mut (*p).levels, block, ch);
            jobs.push((ch, JobVals::Made(v), d, r));
        }
    }
    if !plan.par {
        jobs.into_iter().for_each(|(ch, v, d, r)| crate::col::write_serial(ch, &v, d, r, &[]));
        return p;
    }
    let write = |(ch, v, d, r): Job| crate::col::write(ch, &v, d, r, &[]);
    if n * plan.arity >= PAR_MIN { rerail_context::on_cores(|| jobs.into_par_iter().carried().for_each(write)) } else { jobs.into_iter().for_each(write) }
    p
}

/// Packs what `view` reads (a full relation, or a base and its delta) into a new block of its exact size. A full
/// frozen relation's columns are read a chunk at a time; a base and its delta through their merged order, which is
/// the sort column's already, so nothing is sorted (`Order::Column`'s check).
pub fn pack(view: &View, spec: &Spec, kind: u32) -> (Block, PackStats) {
    crate::scratch::with(|s| {
        let a = view.arity();
        let (cols, n) = match view.base {
            None if view.rel().is_frozen() => {
                let n = view.rel().rows.len() as usize;
                let cols: &mut [i64] = s.take(n * a);
                let rows = &view.rel().rows;
                let read = |(c, out): (usize, &mut [i64])| rows.read_col(c, n as u32, out);
                if n * a >= PAR_MIN { rerail_context::on_cores(|| cols.par_chunks_mut(n.max(1)).carried().enumerate().for_each(read)) } else { cols.chunks_mut(n.max(1)).enumerate().for_each(read) }
                (cols, n)
            }
            _ => {
                let n = view.live_len();
                let cols: &mut [i64] = s.take(n * a);
                for (j, id) in view.ordered_iter().enumerate() {
                    for c in 0..a {
                        cols[c * n + j] = view.get(id, c);
                    }
                }
                (cols, n)
            }
        };
        let prepared = prepare_src(s, Src::Cols { raw: cols, n }, n, a, spec, None, Order::Column, None, true);
        place(&prepared.plan, &prepared.order, kind)
    })
}

/// Packs an open relation's rows directly, never freezing them in place: each column read once, sorted on the sort
/// column and deduplicated (`Order::Column`), encoded.
pub fn pack_open(rel: &crate::relation::Relation, spec: &Spec, kind: u32) -> (Block, PackStats) {
    assert!(!rel.is_delta(), "a delta is packed through its view, with its base");
    crate::scratch::with(|s| {
        let a = rel.arity as usize;
        let n = rel.rows.len() as usize;
        let rows = &rel.rows;
        let raw: &mut [i64] = s.take(n * a);
        let read = |(c, col): (usize, &mut [i64])| rows.read_col(c, n as u32, col);
        if n * a >= PAR_MIN {
            rerail_context::on_cores(|| raw.par_chunks_mut(n.max(1)).carried().enumerate().for_each(read))
        } else {
            raw.chunks_mut(n.max(1)).enumerate().for_each(read)
        }
        let raw = &*raw;
        let prepared = prepare_src(s, Src::Cols { raw, n }, n, a, spec, None, Order::Column, None, true);
        place(&prepared.plan, &prepared.order, kind)
    })
}

/// Rows ready to be placed (decision 0456 K3): in canonical order, without duplicates, each column's encoding chosen.
pub struct Prepared<'s> {
    plan: Plan<'s>,
    order: Vec<u16>,
    /// Whether the rows came in canonical order and distinct, so were not sorted.
    pub in_order: bool,
    /// The tick counter's ticks (`ticks`) each part of the preparing took: the order checked and the ranges read,
    /// the rows sorted and made distinct, the packing planned. A put's profile (`rerail_prof::kept_writes`) reads them.
    pub ticks: [u64; 3],
}

/// The processor's tick counter (as `rerail_prof::code_rule_dsl::logic::profile::ticks`, which this crate does not
/// depend on): arm64's virtual counter, x86-64's time-stamp counter. One register read: no system call.
#[inline(always)]
pub fn ticks() -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        let t: u64;
        // SAFETY: reads the virtual counter, which user code may read on every platform the engine runs on.
        unsafe { std::arch::asm!("mrs {}, cntvct_el0", out(reg) t, options(nomem, nostack, preserves_flags)) };
        t
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: the time-stamp counter is readable from user code.
        unsafe { core::arch::x86_64::_rdtsc() }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        0
    }
}

/// Whether `src`'s `n` rows are strictly increasing in `key`'s order: in canonical order, distinct.
/// A chunk of each key column is read at a time (`Src::read`) into the scratch, the row before a chunk kept from the
/// last.
fn in_canonical_order(s: &Scratch, src: Src<'_>, n: usize, key: &[usize]) -> bool {
    use crate::col::CHUNK;
    let (w, ch) = (key.len(), n.min(CHUNK));
    let cols: &mut [i64] = s.take(w * ch + w);
    let (cols, before) = cols.split_at_mut(w * ch);
    let mut i = 0;
    while i < n {
        let k = (n - i).min(CHUNK);
        for (j, &c) in key.iter().enumerate() {
            src.read(c, At::From(i), &mut cols[j * ch..j * ch + k]);
        }
        let got = &*cols;
        for r in 0..k {
            let row = |r: usize| (0..w).map(move |j| got[j * ch + r]);
            let ord = match (r, i) {
                (0, 0) => None,
                (0, _) => Some(before.iter().copied().cmp(row(0))),
                _ => Some(row(r - 1).cmp(row(r))),
            };
            if ord.is_some_and(|o| o != std::cmp::Ordering::Less) {
                return false;
            }
        }
        for (j, b) in before.iter_mut().enumerate() {
            *b = cols[j * ch + k - 1];
        }
        i += k;
    }
    true
}

/// For each of the rows `ids` names, in order, whether it equals the one before it in `key`'s columns: a chunk of
/// each key column read at a time, into the scratch.
fn repeats(s: &Scratch, src: Src<'_>, ids: &[u32], key: &[usize]) -> Vec<bool> {
    use crate::col::CHUNK;
    let (n, w) = (ids.len(), key.len());
    let ch = n.min(CHUNK);
    let mut out = vec![false; n];
    let cols: &mut [i64] = s.take(w * ch + w);
    let (cols, before) = cols.split_at_mut(w * ch);
    let mut i = 0;
    while i < n {
        let k = (n - i).min(CHUNK);
        for (j, &c) in key.iter().enumerate() {
            src.read(c, At::Rows(&ids[i..i + k]), &mut cols[j * ch..j * ch + k]);
        }
        for r in 0..k {
            out[i + r] = match (r, i) {
                (0, 0) => false,
                (0, _) => (0..w).all(|j| before[j] == cols[j * ch]),
                _ => (0..w).all(|j| cols[j * ch + r] == cols[j * ch + r - 1]),
            };
        }
        for (j, b) in before.iter_mut().enumerate() {
            *b = cols[j * ch + k - 1];
        }
        i += k;
    }
    out
}

/// Column `c`'s least and greatest values over `n` rows (`(i64::MAX, i64::MIN)` for none), read a chunk at a time.
fn col_range(src: Src<'_>, n: usize, c: usize) -> (i64, i64) {
    // A chunk's buffer cleared as far as the rows reach (`buf_of`: a few rows' put cleared 2 KB a call).
    let mut raw = rerail_delta_core::flat::encode::buf();
    let buf = rerail_delta_core::flat::encode::buf_of(&mut raw, n.min(crate::col::CHUNK));
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    let mut i = 0;
    while i < n {
        let k = (n - i).min(crate::col::CHUNK);
        src.read(c, At::From(i), &mut buf[..k]);
        for &v in &buf[..k] {
            (lo, hi) = (lo.min(v), hi.max(v));
        }
        i += k;
    }
    (lo, hi)
}

/// The order `prepare` lays rows out in. None sorts rows already in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    /// Sorted on the spec's sort column, stably (none: as given), unless the rows lie in order on it or on another
    /// column already; duplicates dropped by hashing the rows. The order recorded is the column they lie sorted on.
    /// A relation's (decision 0678 step 8).
    Column,
    /// `Column` for rows that are a set already (no row equal to another: a relation's own live rows, its dead bits
    /// covering the duplicates it dropped), so none is compared or hashed to drop one.
    Set,
    /// Sorted on the spec's sort column whatever order the rows came in (unless they lie in it already); duplicates
    /// dropped by hashing. For an entry whose reader searches that column (a documents' entry, by its document).
    Declared,
    /// Sorted on every column (the spec's sort column, then the rest); duplicates dropped. The order recorded is its
    /// first `MAX_KEY` columns: a table the store merges with others on leading columns (`sorted_put`).
    Rows,
    /// As given, every row; no order recorded.
    AsGiven,
}

/// `n` rows of `a` columns (`raw`, column-major), with each row's level when they have one, prepared to be placed:
/// `prepare_rows` over them.
#[allow(clippy::too_many_arguments)]
pub fn prepare<'s>(s: &'s Scratch, raw: &'s [i64], n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>, par: bool) -> Prepared<'s> {
    assert_eq!(raw.len(), n * a);
    prepare_src(s, Src::Cols { raw, n }, n, a, spec, levels, given, laid, par)
}

/// `rows`, with each row's level when they have one, prepared to be placed, read where they lie (decision 0353
/// step 8: nothing is read into columns first): one pass checks whether they are in canonical order and distinct
/// already (an input's granule usually is, and a relation that declares its output sorted, K7, always); else their
/// positions are sorted as `pack_open` sorts its rows, by the packed key or by comparing rows, and their duplicates
/// dropped, the levels following their rows. Then each column's encoding is chosen, read in that order.
///
/// `Order::AsGiven`: the rows are kept in the order given, none dropped, and the packed rows record no order (an
/// input's granule: its rows by owner, its readers' ranges by position, decision 0117 step 2).
///
/// `par`: its sorts, encodings' choices and placing spread over the host's cores past `PAR_MIN` (a relation packed
/// on the run's path); else all on this thread (a kept put, written off the run's path, where the pool's share cost
/// about 3x the cycles for 1.3-1.6x the wall: the put's work, not its wall, is what counts).
///
/// `laid`: how the rows lie, as their writers recorded them (AD-015: a relation's `Source::laid`), for
/// `Order::Column` and `Order::Set`: kept in that order (`prepare_column`). `None`: rows no writer recorded an order
/// for (a flat block's), sorted on the spec's column unless they lie in an order already.
pub fn prepare_rows<'s>(s: &'s Scratch, rows: &'s dyn RowsIn, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>, par: bool) -> Prepared<'s> {
    prepare_src(s, Src::Rows(rows), rows.n(), rows.arity(), spec, levels, given, laid, par)
}

#[allow(clippy::too_many_arguments)]
fn prepare_src<'s>(s: &'s Scratch, src: Src<'s>, n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>, par: bool) -> Prepared<'s> {
    order_src(s, src, n, a, spec, levels, given, laid, par, None).plan(s)
}

/// `n` rows of `a` columns (`raw`, column-major) put in their order and made distinct as `prepare` puts them, their
/// encodings not yet chosen (`Ordered::plan`): a small kept put's, packed with others (`kept::KeptW`).
#[allow(clippy::too_many_arguments)]
pub fn order<'s>(s: &'s Scratch, raw: &'s [i64], n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>) -> Ordered<'s> {
    order_stated(s, raw, n, a, spec, levels, given, laid, None)
}

/// `order`, the columns' whole forms' statistics gathered already as they were decoded (`decode_stated`): the plan
/// takes them where the rows stay as they lie (in order, none dropped), and gathers none.
#[allow(clippy::too_many_arguments)]
pub fn order_stated<'s>(s: &'s Scratch, raw: &'s [i64], n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>, known: Option<Vec<crate::col::Stats>>) -> Ordered<'s> {
    assert_eq!(raw.len(), n * a);
    assert!(known.as_ref().is_none_or(|k| k.len() == a), "a column's statistics a column");
    order_src(s, Src::Cols { raw, n }, n, a, spec, levels, given, laid, false, known)
}

/// `rows` put in their order as `order` puts columns, read where they lie (`prepare_rows`).
pub fn order_rows<'s>(s: &'s Scratch, rows: &'s dyn RowsIn, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>) -> Ordered<'s> {
    order_src(s, Src::Rows(rows), rows.n(), rows.arity(), spec, levels, given, laid, false, None)
}

/// Rows each run of which (a small kept put's, `Ordered::col_into`) lies in order `lead` and is distinct already,
/// planned to be placed as one packed relation (`kept::KeptW`'s small puts, packed together): nothing sorted or
/// compared, the order recorded `lead`, each column's encoding chosen over all of them.
pub fn prepare_placed<'s>(s: &'s Scratch, raw: &'s [i64], n: usize, a: usize, levels: Option<&'s [i64]>, lead: Vec<u16>) -> Prepared<'s> {
    assert_eq!(raw.len(), n * a);
    assert!(levels.is_none_or(|l| l.len() == n), "a level a row");
    Ordered { src: Src::Cols { raw, n }, order: None, m: n, a, lead, levels, whole: None, in_order: true, ticks: [0, 0], indexes: Vec::new(), par: false }.plan(s)
}

/// Rows put in their order and made distinct (`prepare`'s first steps), their encodings not yet chosen: the rows of
/// `src` at `order` (all of them in place where `None`), `m` of them.
pub struct Ordered<'s> {
    src: Src<'s>,
    order: Option<&'s [u32]>,
    m: usize,
    a: usize,
    /// The order recorded.
    lead: Vec<u16>,
    /// The rows' levels, in their order.
    levels: Option<&'s [i64]>,
    /// Each column's whole form's statistics where they were gathered as it was laid out (`sorted_columns`).
    whole: Option<Vec<crate::col::Stats>>,
    in_order: bool,
    /// `Prepared::ticks`' first two.
    ticks: [u64; 2],
    /// The spec's indexes.
    indexes: Vec<Vec<u16>>,
    par: bool,
}

impl<'s> Ordered<'s> {
    /// The rows' count, after duplicates were dropped.
    pub fn len(&self) -> usize {
        self.m
    }

    pub fn is_empty(&self) -> bool {
        self.m == 0
    }

    /// The rows' columns.
    pub fn arity(&self) -> usize {
        self.a
    }

    /// The order recorded (`Packed::okey`).
    pub fn lead(&self) -> &[u16] {
        &self.lead
    }

    /// Whether its columns' whole forms' statistics were given (`sorted_columns`'s, or a decode's: `decode_stated`).
    #[cfg(test)]
    pub fn whole_given(&self) -> bool {
        self.whole.is_some()
    }

    /// Whether the rows came in canonical order and distinct, so were not sorted (`Prepared::in_order`).
    pub fn in_order(&self) -> bool {
        self.in_order
    }

    /// The ticks of its order checked and its ranges read, and of its rows sorted and made distinct.
    pub fn ticks(&self) -> [u64; 2] {
        self.ticks
    }

    /// Their levels, in their order.
    pub fn levels(&self) -> Option<&'s [i64]> {
        self.levels
    }

    /// Column `c`'s values in the rows' order into `out` (`len` of them), a chunk at a time.
    pub fn col_into(&self, c: usize, out: &mut [i64]) {
        assert_eq!(out.len(), self.m);
        for (k, o) in out.chunks_mut(crate::col::CHUNK).enumerate() {
            let at = k * crate::col::CHUNK;
            match self.order {
                Some(ids) => self.src.read(c, At::Rows(&ids[at..at + o.len()]), o),
                None => self.src.read(c, At::From(at), o),
            }
        }
    }

    /// Each column's encoding chosen (`prepare`'s last step).
    pub fn plan(self, s: &'s Scratch) -> Prepared<'s> {
        let t = ticks();
        let spec = Spec { widths: Vec::new(), sort: None, indexes: self.indexes, min_log: 0 };
        let mut plan = match self.whole {
            Some(w) => plan(s, self.a, &spec, &self.lead, self.src, self.order, self.m, self.par, Some(&w)),
            None => plan(s, self.a, &spec, &self.lead, self.src, self.order, self.m, self.par, None),
        };
        plan.levels = self.levels.map(|v| (v, choose_on(v, self.par)));
        Prepared { plan, order: self.lead, in_order: self.in_order, ticks: [self.ticks[0], self.ticks[1], ticks() - t] }
    }
}

#[allow(clippy::too_many_arguments)]
fn order_src<'s>(s: &'s Scratch, src: Src<'s>, n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, given: Order, laid: Option<&crate::order::Laid>, par: bool, known: Option<Vec<crate::col::Stats>>) -> Ordered<'s> {
    assert!(levels.is_none_or(|l| l.len() == n), "a level a row");
    assert!(laid.is_none_or(|l| l.len() as usize == n), "an order recorded for every row");
    if matches!(given, Order::Column | Order::Set | Order::Declared) {
        let laid = laid.filter(|_| given != Order::Declared);
        return order_column(s, src, n, a, spec, levels, given != Order::Declared, given == Order::Set, laid, par, known);
    }
    let t0 = ticks();
    let key = canonical(spec, a);
    let as_given = given == Order::AsGiven;
    let in_order = as_given || in_canonical_order(s, src, n, &key);
    let mut t1 = ticks();
    let (order_ids, lv, m): (Option<&'s [u32]>, Option<&'s [i64]>, usize) = if in_order {
        let lv = levels.map(|l| {
            let out: &mut [i64] = s.take(n);
            for (o, &x) in out.iter_mut().zip(l) {
                *o = x as i64;
            }
            &*out
        });
        (None, lv, n)
    } else {
        let (lo, hi): (Vec<i64>, Vec<i64>) = (0..a).map(|c| col_range(src, n, c)).unzip();
        t1 = ticks();
        let ids: &mut [u32] = s.take(n);
        for (i, id) in ids.iter_mut().enumerate() {
            *id = i as u32;
        }
        let keys = sort_rows(s, src, n, &key, &lo, &hi, ids, par);
        // Each sorted row equal to the one before it, by the packed keys, or read a chunk at a time where they
        // do not name rows.
        let same_rows = match keys {
            Some(_) => None,
            None => Some(repeats(s, src, ids, &key)),
        };
        let order: &mut [u32] = s.take(n);
        let mut m = 0;
        for p in 0..n {
            let same = p > 0 && match (keys, &same_rows) {
                (Some(k), _) => k[p] == k[p - 1],
                (None, Some(r)) => r[p],
                (None, None) => unreachable!("repeats read where the keys do not name rows"),
            };
            if !same {
                order[m] = ids[p];
                m += 1;
            }
        }
        let order = &order[..m];
        let lv = levels.map(|l| {
            let out: &mut [i64] = s.take(m);
            for (o, &i) in out.iter_mut().zip(order) {
                *o = l[i as usize] as i64;
            }
            &*out
        });
        (Some(order), lv, m)
    };
    let t2 = ticks();
    let lead = recorded(spec, a, given);
    Ordered { src, order: order_ids, m, a, lead, levels: lv, whole: None, in_order: in_order && !as_given, ticks: [t1 - t0, t2 - t1], indexes: spec.indexes.clone(), par }
}

/// `prepare_src` in `Order::Column`: the rows sorted on the spec's one column unless they lie in its order, or in
/// another column's, already (that column is then the one recorded), and distinct by a table of their hashes
/// (`relation::distinct_sorted`), never sorted on every column.
/// `others`: whether another column's order is kept (`Order::Column`; `Order::Declared` keeps only the spec's).
/// `set`: the rows are distinct already (`Order::Set`).
/// `laid`: how they lie as their writers recorded them (AD-015). Where every run is led by one column's values, the
/// same column's (`led_runs`), that column is the sort column whatever the spec's: one run is kept as it lies, its
/// order recorded (no pass reads whether it is in order); two are merged on it (`sort::merge_runs`), more sorted on
/// it (`MERGE_RUNS`). Else (runs led by several columns, or by a hash) as with none.
#[allow(clippy::too_many_arguments)]
fn order_column<'s>(s: &'s Scratch, src: Src<'s>, n: usize, a: usize, spec: &Spec, levels: Option<&[u32]>, others: bool, set: bool, laid: Option<&crate::order::Laid>, par: bool, known: Option<Vec<crate::col::Stats>>) -> Ordered<'s> {
    let t0 = ticks();
    let led = laid.and_then(led_runs).filter(|(c, ..)| *c < a);
    let sort = led.as_ref().map(|(c, ..)| *c).or_else(|| spec.sort.map(|c| c as usize)).filter(|&c| c < a);
    // Rows in one recorded run need no range: nothing moves.
    let one_run = led.as_ref().is_some_and(|(_, ends, _)| ends.len() <= 1);
    let range = sort.map(|c| {
        if one_run {
            return (c, 0, 0);
        }
        let (lo, hi) = col_range(src, n, c);
        (c, lo, hi.max(lo))
    });
    let ids: &mut [u32] = s.take(n);
    for (i, id) in ids.iter_mut().enumerate() {
        *id = i as u32;
    }
    let t1 = ticks();
    // With a sort column: the rows sorted (unless in order), their columns laid out once in that order, and made
    // distinct within runs of one sort value (`sorted_columns`). Without one (no sort column, none in order): by a
    // table of every row's hash, read where they lie.
    let (m, on, cols, whole, worded) = match range {
        Some(_) => {
            let lies = led.as_ref().map(|(_, ends, _)| &ends[..]);
            let (m, on, cols, whole, worded) = sorted_columns(s, src, a, range, others, set, ids, par, levels, lies);
            (m, on, Some(cols), whole, worded)
        }
        None => {
            let (m, on) = distinct_src(s, src, a, range, others, ids, par);
            (m, on, None, None, None)
        }
    };
    let t2 = ticks();
    let ids = &ids[..m];
    // Rows sorted as words leave no order in `ids`: they moved (their sort column was not in order).
    let in_order = worded.is_none() && m == n && ids.iter().enumerate().all(|(i, &id)| id as usize == i);
    let order = (!in_order).then_some(ids);
    let lv = if let Some(lv) = worded { lv } else { levels.map(|l| {
        let out: &mut [i64] = s.take(m);
        for (p, o) in out.iter_mut().enumerate() {
            *o = l[order.map_or(p, |ids| ids[p] as usize)] as i64;
        }
        &*out
    }) };
    // The order recorded: a recorded run's (its value columns, `MAX_KEY` at most), else the column sorted on.
    let lead: Vec<u16> = match (&led, on) {
        (Some((_, ends, cols)), Some(_)) if ends.len() <= 1 => cols.clone(),
        _ => on.map(|c| c as u16).into_iter().collect(),
    };
    // The laid out columns are read in their order (none); else the source through the order.
    let (src, order, whole) = match cols {
        Some(raw) => (Src::Cols { raw, n: m }, None, whole),
        None => (src, order, None),
    };
    // Rows that stay as they lie (in order, none dropped) are the source's: the statistics their decode gathered
    // (`decode_stated`) are theirs.
    let whole = whole.or_else(|| known.filter(|_| in_order));
    Ordered { src, order, m, a, lead, levels: lv, whole, in_order, ticks: [t1 - t0, t2 - t1], indexes: spec.indexes.clone(), par }
}

/// Whether rows put in order `given` lie as `laid` records them in the order they are put in, so stay as they lie
/// (one run led by a column: `order_column` sorts none): their decode gathers their statistics (`decode_stated`).
/// A row a put drops (a continuation's duplicate) leaves them unused.
pub fn stays_as_laid(given: Order, laid: Option<&crate::order::Laid>) -> bool {
    matches!(given, Order::Column | Order::Set) && laid.and_then(led_runs).is_some_and(|(_, ends, _)| ends.len() <= 1)
}

/// `laid`'s runs where each is led by the values of one column, the same for all (none hashed): that column, each
/// run's end, and the order to record where there is one run (its value columns, `MAX_KEY` at most). `None` for no
/// rows, or runs led otherwise.
fn led_runs(laid: &crate::order::Laid) -> Option<(usize, Vec<u32>, Vec<u16>)> {
    let mut lead = None;
    let mut ends = Vec::new();
    for (_, b, o) in laid.runs() {
        let crate::order::Lead::Col(c) = *o.lead() else { return None };
        if lead.is_some_and(|l| l != c) {
            return None;
        }
        lead = Some(c);
        ends.push(b);
    }
    let first = laid.runs().next()?.2;
    let cols = first.value_cols().take(crate::relation::MAX_KEY).map(|c| c as u16).collect();
    Some((lead?, ends, cols))
}

/// `distinct_src`'s rows, sorted and distinct, as columns: `ids` (`0..n` on entry) sorted stably on the column the
/// rows lie in order on (`on`, as `distinct_src` finds it) or else on `want`'s (radix, unless in order); each column
/// then laid out once in that order (a gather a value, or the source's own columns where nothing moved); then each
/// row equal to one before it dropped. Equal rows share the sort column's value, so they lie in one run of it: a run
/// of one row is distinct as it is, a short run's rows are compared with each other, a long run's found in a table
/// of its own (in cache), never a table of every row (millions of slots, a cache miss a row). The rows kept, and
/// their order, are `distinct_sorted`'s: the first of each set of equal rows, in the sorted order. Returns the rows
/// kept (`ids[..m]`), the column they lie sorted on, and their columns (column-major, `m` a column). `set`: the rows
/// are distinct already, none dropped (checked where debug assertions are on). With them, where rows moved and
/// none was dropped, each column's whole form's statistics (`Stats`, `plan_col`'s first pass), gathered a chunk at a
/// time as the column is laid out, while the chunk is in cache: the plan then reads no column again for them.
/// Where the rows (and their `levels`, a set's) fit a word each (`WORD_SORT_BITS`), they are sorted as words, and
/// `ids` then hold no order: the last item returned is then the levels in the rows' order (`None`: `ids` hold it).
/// `lies`: the rows' recorded runs' ends, each run in order on `want`'s column (`led_runs`): one lies in it, nothing
/// read to find it so; two are merged (`sort::merge_runs`, `MERGE_RUNS`), more sorted on it. `None`: no order recorded (the order
/// found as above).
#[allow(clippy::too_many_arguments)]
fn sorted_columns<'s>(scratch: &'s Scratch, src: Src<'s>, a: usize, want: Option<(usize, i64, i64)>, others: bool, set: bool, ids: &mut [u32], par: bool, levels: Option<&[u32]>, lies: Option<&[u32]>) -> Sorted<'s> {
    let n = ids.len();
    let (c, lo, hi) = want.expect("a sort column");
    let varies = |c: usize| n > 0 && src.get(0, c) != src.get(n - 1, c);
    let on = match lies {
        Some(ends) if ends.len() <= 1 => Some(c),
        Some(_) => None,
        None => match col_sorted(src, n, c) {
            true => Some(c),
            false if others => (0..a).filter(|&k| k != c).find(|&k| varies(k) && col_sorted(src, n, k)),
            false => None,
        },
    };
    let key = on.unwrap_or(c);
    // Runs to merge: as few as `MERGE_RUNS` (a merge's round a pass over every row, slower a pass than a digit's);
    // more are sorted on the column as rows recorded in no order are.
    let merge = lies.filter(|e| e.len() > 1 && e.len() <= MERGE_RUNS);
    // A chunk's buffer from the scratch, as long as the rows (never cleared: a few rows' put cleared 2 KB a call).
    let buf: &mut [i64] = scratch.take(n.min(crate::col::CHUNK));
    // The sort's keys, sorted: the sort column's values less its least, in the rows' new order.
    let mut sorted: Option<&[u64]> = None;
    // Or the rows as words, sorted: each column's least, shift and bits (the levels' last, where given).
    let mut words: Option<Words<'_>> = None;
    let moved = on.is_none() && {
        let bits = 64 - ((hi as i128 - lo as i128) as u64).leading_zeros();
        if n > 1 && bits > 0 && merge.is_none() && bits <= WORD_SORT_BITS && !par && (set || levels.is_none()) && let Some(w) = rows_as_words(scratch, src, n, a, c, (lo, bits), levels) {
            words = Some(w);
            true
        } else if n > 1 && bits > 0 {
            let keys: &'s mut [u64] = scratch.take(n);
            let mut i = 0;
            while i < n {
                let k = (n - i).min(crate::col::CHUNK);
                src.read(c, At::From(i), &mut buf[..k]);
                for (x, &v) in keys[i..i + k].iter_mut().zip(&buf[..k]) {
                    *x = (v as i128 - lo as i128) as u64;
                }
                i += k;
            }
            let (tk, ti) = (scratch.take::<u64>(n), scratch.take::<u32>(n));
            match merge {
                // The recorded runs, each in order on the column, merged.
                Some(ends) => sorted = Some(crate::sort::merge_runs(keys, ids, ends, tk, ti)),
                None => {
                    crate::sort::radix_pairs(keys, ids, bits, tk, ti, par);
                    sorted = Some(keys);
                }
            }
            ids.iter().enumerate().any(|(i, &id)| id as usize != i)
        } else {
            false
        }
    };
    // Sorted as words: the levels unpacked in the rows' order, as the columns are below.
    let worded = words.as_ref().map(|(ws, f)| {
        levels.map(|_| {
            let (lo, sh, bits) = f[a];
            let out: &'s mut [i64] = scratch.take(n);
            for (o, &w) in out.iter_mut().zip(ws.iter()) {
                *o = lo.wrapping_add(word_field(w, sh, bits) as i64);
            }
            &*out
        })
    });
    // The columns in the rows' order: the source's own where they lie as columns and nothing moved.
    let cols: (&'s mut [i64], Option<Vec<crate::col::Stats>>) = match src {
        Src::Cols { raw, .. } if !moved => {
            if set {
                debug_assert!(dedupe_runs(scratch, a, key, raw, n, ids).is_none(), "a set's rows are distinct");
                return (n, on.or(Some(c)), raw, None, None);
            }
            // Read-only from here unless a row is dropped (then copied first, below).
            return dedupe_runs(scratch, a, key, raw, n, ids).map_or((n, on.or(Some(c)), raw, None, None), |(m, cols)| (m, on.or(Some(c)), cols, None, None));
        }
        _ => {
            let out: &mut [i64] = scratch.take(a * n);
            let gather = moved && n > PLAN_FEW;
            let mut whole = Vec::with_capacity(if gather { a } else { 0 });
            for k in 0..a {
                let col = &mut out[k * n..(k + 1) * n];
                // The sort column's from its sorted keys (no gather); every column's from the sorted words; else
                // read through the order.
                let keys = sorted.filter(|_| moved && k == c);
                let word = words.as_ref().map(|(ws, f)| (*ws, f[k]));
                // The field's value less its least fits its bits, so its least added back wraps to the value.
                let unpack = |(lo, sh, bits): (i64, u32, u32), w: u64| lo.wrapping_add(word_field(w, sh, bits) as i64);
                // Rows `i..` of the column in the rows' order, into `o`.
                let fill = |i: usize, o: &mut [i64]| match (word, keys) {
                    (Some((ws, f)), _) => {
                        for (o, &w) in o.iter_mut().zip(&ws[i..]) {
                            *o = unpack(f, w);
                        }
                    }
                    (None, Some(ks)) => {
                        for (o, &x) in o.iter_mut().zip(&ks[i..]) {
                            *o = (x as i128 + lo as i128) as i64;
                        }
                    }
                    (None, None) => src.read(k, if moved { At::Rows(&ids[i..i + o.len()]) } else { At::From(i) }, o),
                };
                // The whole form's statistics: those its sample's encoding takes (`sampled_want`), and the range.
                let mut st = gather.then(|| {
                    let at = |r: usize| {
                        let mut v = [0i64];
                        fill(r, &mut v);
                        v[0]
                    };
                    let (first, last) = (at(0), at(n - 1));
                    crate::col::Stats::piece(first, last, n, None).wanting(sampled_want(n, first, last, fill))
                });
                let mut i = 0;
                while i < n {
                    let e = (n - i).min(crate::col::CHUNK);
                    let o = &mut col[i..i + e];
                    fill(i, o);
                    if let Some(st) = &mut st {
                        st.push_chunk(i, o);
                    }
                    i += e;
                }
                whole.extend(st);
            }
            (out, gather.then_some(whole))
        }
    };
    let (cols, whole) = cols;
    if set {
        debug_assert!(dedupe_runs(scratch, a, key, cols, n, ids).is_none(), "a set's rows are distinct");
        return (n, on.or(Some(c)), cols, whole, worded);
    }
    match dedupe_runs(scratch, a, key, cols, n, ids) {
        Some((m, kept)) => (m, on.or(Some(c)), kept, None, worded),
        None => (n, on.or(Some(c)), cols, whole, worded),
    }
}

/// The most recorded runs merged (`sort::merge_runs`) rather than sorted: one round. idc_db28n on m3, a recursion's
/// rounds merged in pairs (flowd, 488K rows): 11 ns a row sorted and made distinct, against 5 sorted by digits.
const MERGE_RUNS: usize = 2;

/// The sort column's bits at most for its rows to be sorted as words (`rows_as_words`): past them, the rows' keys
/// and ids sort as fast (kept_lab_spike_word_sort: a 30-bit sort column's words were slower).
const WORD_SORT_BITS: u32 = 22;

/// `sorted_columns`'s result: the rows kept, the column they lie sorted on, their columns, the whole forms'
/// statistics, and the levels in the rows' order where the rows were sorted as words.
type Sorted<'s> = (usize, Option<usize>, &'s [i64], Option<Vec<crate::col::Stats>>, Option<Option<&'s [i64]>>);

/// The field of `bits` bits at `sh` of word `w` (`rows_as_words`'s): 0 where it has none (a constant column, which
/// lies at 64 where the columns before it fill the word).
#[inline]
fn word_field(w: u64, sh: u32, bits: u32) -> u64 {
    if bits == 0 { 0 } else { (w >> sh) & (u64::MAX >> (64 - bits)) }
}

/// Rows sorted as words (`rows_as_words`), and each field's least, shift and bits.
type Words<'s> = (&'s [u64], Vec<(i64, u32, u32)>);

/// `src`'s `n` rows a word each, sorted stably on column `c` (`sort_col`: its least value and bits): each column's
/// value less its least, in the bits its range takes, column `c` lowest, the words sorted on its bits alone
/// (`sort::radix_keys`, keys only). `None` where the columns take more than 64 bits together. Each column's least,
/// shift and bits besides, and the `levels`' (a field past the columns) where given. Where it applies, no id moves and no column is gathered through them
/// (kept_lab_spike_word_sort, m3: range and distinct 5.27 -> 3.27 ns a row over idc_db28n's big puts; the captured
/// replay, every put: 8.30 -> 7.37 ns, 29.6 -> 26.4 cycles a row, the same bytes).
fn rows_as_words<'s>(scratch: &'s Scratch, src: Src<'_>, n: usize, a: usize, c: usize, sort_col: (i64, u32), levels: Option<&[u32]>) -> Option<Words<'s>> {
    let mut fields = vec![(0i64, 0u32, 0u32); a + usize::from(levels.is_some())];
    fields[c] = (sort_col.0, 0, sort_col.1);
    let mut sh = sort_col.1;
    for (k, f) in fields.iter_mut().enumerate() {
        if k == c {
            continue;
        }
        let (lo, hi) = match levels.filter(|_| k == a) {
            Some(l) => l.iter().fold((i64::MAX, i64::MIN), |(lo, hi), &x| (lo.min(i64::from(x)), hi.max(i64::from(x)))),
            None => col_range(src, n, k),
        };
        let bits = 64 - ((hi.max(lo) as i128 - lo as i128) as u64).leading_zeros();
        if sh + bits > 64 {
            return None;
        }
        *f = (lo, sh, bits);
        sh += bits;
    }
    let keys: &'s mut [u64] = scratch.take(n);
    // A chunk's buffer from the scratch, as long as the rows (never cleared: a few rows' put cleared 2 KB a call).
    let buf: &mut [i64] = scratch.take(n.min(crate::col::CHUNK));
    for k in std::iter::once(c).chain((0..fields.len()).filter(|&k| k != c)) {
        let (lo, sh, bits) = fields[k];
        if bits == 0 && k != c {
            continue;
        }
        let mut i = 0;
        while i < n {
            let e = (n - i).min(crate::col::CHUNK);
            match levels.filter(|_| k == a) {
                Some(l) => buf[..e].iter_mut().zip(&l[i..i + e]).for_each(|(b, &x)| *b = i64::from(x)),
                None => src.read(k, At::From(i), &mut buf[..e]),
            }
            let ks = &mut keys[i..i + e];
            if k == c {
                for (x, &v) in ks.iter_mut().zip(&buf[..e]) {
                    *x = (v as i128 - lo as i128) as u64;
                }
            } else {
                for (x, &v) in ks.iter_mut().zip(&buf[..e]) {
                    *x |= ((v as i128 - lo as i128) as u64) << sh;
                }
            }
            i += e;
        }
    }
    Some((crate::sort::radix_keys(keys, sort_col.1, scratch.take(n)), fields))
}

/// `cols` (`a` columns of `n` rows, column-major), sorted on column `key`, with each row equal to an earlier one in
/// its run of `key`'s value dropped, and `ids` with them: `None` when every row is distinct (nothing written), else
/// the rows kept and their columns (`m` a column, in the scratch).
fn dedupe_runs<'s>(scratch: &'s Scratch, a: usize, key: usize, cols: &[i64], n: usize, ids: &mut [u32]) -> Option<(usize, &'s [i64])> {
    /// Runs past this many rows are made distinct by a table of their own; shorter ones by comparing their rows.
    const PAIRWISE: usize = 32;
    let kc = &cols[key * n..(key + 1) * n];
    let same = |i: usize, j: usize| (0..a).all(|k| k == key || cols[k * n + i] == cols[k * n + j]);
    let mut drop: Option<&'s mut [u8]> = None;
    let mut table: Vec<(u64, u32)> = Vec::new();
    // A run's rows' hashes (of the columns but the key), each row's read once: rows are compared whole only where
    // their hashes are equal.
    let mut hs: Vec<u64> = Vec::new();
    let mut st = 0;
    while st < n {
        // The run's end: the next row whose key differs (a run of one, the common case, is one compare).
        let mut e = st + 1;
        while e < n && kc[e] == kc[st] {
            e += 1;
        }
        if e - st > 1 {
            let dropped = |i: usize, drop: &mut Option<&'s mut [u8]>| {
                let d = drop.get_or_insert_with(|| {
                    let d: &'s mut [u8] = scratch.take(n);
                    d.fill(0);
                    d
                });
                d[i] = 1;
            };
            hs.clear();
            hs.extend((st..e).map(|i| (0..a).filter(|&k| k != key).fold(crate::SEED, |h, k| crate::mix(h, cols[k * n + i]))));
            if e - st <= PAIRWISE {
                for i in st + 1..e {
                    let h = hs[i - st];
                    if (st..i).any(|j| hs[j - st] == h && drop.as_ref().is_none_or(|d| d[j] == 0) && same(i, j)) {
                        dropped(i, &mut drop);
                    }
                }
            } else {
                let cap = (2 * (e - st)).next_power_of_two();
                table.clear();
                table.resize(cap, (0, u32::MAX));
                for i in st..e {
                    let h = hs[i - st];
                    let mut at = h as usize & (cap - 1);
                    loop {
                        match table[at] {
                            (_, u32::MAX) => {
                                table[at] = (h, i as u32);
                                break;
                            }
                            (g, j) if g == h && same(i, j as usize) => {
                                dropped(i, &mut drop);
                                break;
                            }
                            _ => at = (at + 1) & (cap - 1),
                        }
                    }
                }
            }
        }
        st = e;
    }
    let drop = drop?;
    let m = drop.iter().filter(|&&d| d == 0).count();
    // One value past the columns: each row is stored and the next store's place moves only for a row kept, so the
    // last column's stores reach one past its end (a column's others land on the next one's first, written after).
    let out: &mut [i64] = scratch.take(a * m + 1);
    for k in 0..a {
        let (from, to) = (&cols[k * n..(k + 1) * n], &mut out[k * m..(k + 1) * m + 1]);
        let mut j = 0;
        for (&v, &d) in from.iter().zip(drop.iter()) {
            to[j] = v;
            j += usize::from(d == 0);
        }
    }
    let mut j = 0;
    for i in 0..n {
        ids[j] = ids[i];
        j += usize::from(drop[i] == 0);
    }
    Some((m, &out[..a * m]))
}

/// Whether column `c` of `src`'s `n` rows lies in ascending order, read a chunk at a time; stops at the first chunk
/// out of order.
fn col_sorted(src: Src<'_>, n: usize, c: usize) -> bool {
    // A chunk's buffer cleared as far as the rows reach (`buf_of`: a few rows' put cleared 2 KB a call).
    let mut raw = rerail_delta_core::flat::encode::buf();
    let buf = rerail_delta_core::flat::encode::buf_of(&mut raw, n.min(crate::col::CHUNK));
    let mut last = i64::MIN;
    let mut i = 0;
    while i < n {
        let k = (n - i).min(crate::col::CHUNK);
        src.read(c, At::From(i), &mut buf[..k]);
        // A chunk's pairs compared without a branch a pair (`fold`, vectorized), then the chunk's first against the
        // last before it.
        let down = buf[..k].windows(2).fold(false, |d, w| d | (w[0] > w[1]));
        if down || buf[0] < last {
            return false;
        }
        last = buf[k - 1];
        i += k;
    }
    true
}

/// `relation::distinct_sorted` over `src`'s rows in their given order (`ids` is `0..n` on entry), each pass reading a
/// column a chunk at a time where it lies (`RowsIn::read`), never a value a call: the order check, the sort's keys,
/// and the rows' hashes (column by column, a chunk of rows a pass). Rows are compared value by value only where their
/// hashes are equal. The same rows kept, in the same order, as `distinct_sorted`'s, and the same column returned.
fn distinct_src(scratch: &Scratch, src: Src<'_>, a: usize, want: Option<(usize, i64, i64)>, others: bool, ids: &mut [u32], par: bool) -> (usize, Option<usize>) {
    let m = ids.len();
    debug_assert!(ids.iter().enumerate().all(|(i, &id)| id as usize == i), "ids are the rows in their given order");
    // `relation::in_order_on` over rows in their given order.
    let varies = |c: usize| m > 0 && src.get(0, c) != src.get(m - 1, c);
    let on = match want.map(|w| w.0).filter(|&c| col_sorted(src, m, c)) {
        Some(c) => Some(c),
        None if others => (0..a).filter(|&c| Some(c) != want.map(|w| w.0)).find(|&c| varies(c) && col_sorted(src, m, c)),
        None => None,
    };
    // A chunk's buffer from the scratch, as long as the rows (never cleared: a few rows' put cleared 2 KB a call).
    let buf: &mut [i64] = scratch.take(m.min(crate::col::CHUNK));
    if let Some((c, lo, hi)) = want.filter(|_| on.is_none()) {
        let bits = 64 - ((hi as i128 - lo as i128) as u64).leading_zeros();
        if m > 1 && bits > 0 {
            let keys: &mut [u64] = scratch.take(m);
            let mut i = 0;
            while i < m {
                let k = (m - i).min(crate::col::CHUNK);
                src.read(c, At::From(i), &mut buf[..k]);
                for (x, &v) in keys[i..i + k].iter_mut().zip(&buf[..k]) {
                    *x = (v as i128 - lo as i128) as u64;
                }
                i += k;
            }
            let (tk, ti) = (scratch.take::<u64>(m), scratch.take::<u32>(m));
            crate::sort::radix_pairs(keys, ids, bits, tk, ti, par);
        }
    }
    // Each row's hash, in `ids`' order: a column at a time, a chunk of rows a read, mixed lane by lane.
    let hs: &mut [u64] = scratch.take(m);
    hs.fill(crate::SEED);
    for c in 0..a {
        let mut i = 0;
        while i < m {
            let k = (m - i).min(crate::col::CHUNK);
            src.read(c, At::Rows(&ids[i..i + k]), &mut buf[..k]);
            for (h, &v) in hs[i..i + k].iter_mut().zip(&buf[..k]) {
                *h = crate::mix(*h, v);
            }
            i += k;
        }
    }
    let cap = (2 * m).next_power_of_two().max(2);
    let mask = cap - 1;
    let (slots, slot_h): (&mut [u32], &mut [u64]) = (scratch.take(cap), scratch.take(cap));
    slots.fill(u32::MAX);
    let mut left = 0;
    for p in 0..m {
        let (i, h) = (ids[p] as usize, hs[p]);
        let mut at = h as usize & mask;
        let seen = loop {
            match slots[at] {
                u32::MAX => {
                    (slots[at], slot_h[at]) = (i as u32, h);
                    break false;
                }
                j if slot_h[at] == h && (0..a).all(|c| src.get(j as usize, c) == src.get(i, c)) => break true,
                _ => at = (at + 1) & mask,
            }
        };
        if !seen {
            ids[left] = ids[p];
            left += 1;
        }
    }
    (left, on.or(want.map(|w| w.0)))
}

/// Sorts `ids` (positions of `src`'s rows, column `c` ranging over `lo[c]..=hi[c]`) into the canonical order of
/// `key`, reading the rows where they lie: as `relation::sort_canonical` sorts columns, the packed keys radix sorted
/// with the ids and returned alongside them when the key packs into 64 bits. A wider key is cut into runs of its
/// columns that each pack into 64 bits, and the ids radix sorted by each run's packed keys from the last run to the
/// first: the sort is stable (`radix_pairs`), so the last pass orders by the first run and keeps the later runs'
/// order within it. No row is compared, and each value is read once a pass: a comparison sort read two rows' values
/// a comparison, through the rows' reader (3.5 s of a cold run's kept writes on all, t56's corpus).
#[allow(clippy::too_many_arguments)]
fn sort_rows<'s>(scratch: &'s Scratch, src: Src<'_>, n: usize, key: &[usize], lo: &[i64], hi: &[i64], ids: &mut [u32], par: bool) -> Option<&'s [u64]> {
    let m = ids.len();
    let bits_for = |range: u64| 64 - range.leading_zeros();
    let kbits: Vec<u32> = key.iter().map(|&c| if n == 0 { 0 } else { bits_for((hi[c] as i128 - lo[c] as i128) as u64) }).collect();
    // The key's runs of columns, `[from, to)` in `key`, each packing into 64 bits; a column takes 64 at most.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let (mut from, mut bits) = (0, 0u32);
    for (j, &b) in kbits.iter().enumerate() {
        if bits + b > 64 {
            runs.push((from, j));
            (from, bits) = (j, 0);
        }
        bits += b;
    }
    runs.push((from, key.len()));
    let keys: &mut [u64] = scratch.take(m);
    let (tk, ti) = (scratch.take::<u64>(m), scratch.take::<u32>(m));
    // A chunk's buffer from the scratch, as long as the rows (never cleared: a few rows' put cleared 2 KB a call).
    let buf: &mut [i64] = scratch.take(m.min(crate::col::CHUNK));
    for &(a, b) in runs.iter().rev() {
        // Each column of the run read a chunk of ids at a time, where its rows lie, and shifted into the keys.
        keys.fill(0);
        for (&c, &kb) in key[a..b].iter().zip(&kbits[a..b]) {
            let mut i = 0;
            while i < m {
                let k = (m - i).min(crate::col::CHUNK);
                src.read(c, At::Rows(&ids[i..i + k]), &mut buf[..k]);
                for (x, &v) in keys[i..i + k].iter_mut().zip(&buf[..k]) {
                    // A column of one value takes no bits; `checked_shl` keeps a 64-bit shift of an empty key defined.
                    *x = x.checked_shl(kb).unwrap_or(0) | (v as i128 - lo[c] as i128) as u64;
                }
                i += k;
            }
        }
        crate::sort::radix_pairs(keys, ids, kbits[a..b].iter().sum(), tk, ti, par);
    }
    // One run's keys are the rows' keys: equal keys, equal rows. Several runs' last keys are the first run's alone.
    (runs.len() == 1).then_some(&*keys)
}

impl Prepared<'_> {
    /// Rows after duplicates were dropped.
    pub fn len(&self) -> usize {
        self.plan.n
    }

    pub fn is_empty(&self) -> bool {
        self.plan.n == 0
    }

    /// Its columns.
    pub fn arity(&self) -> usize {
        self.plan.arity
    }

    /// Column `c`'s greatest value, `None` with no rows: what choosing its encoding found.
    pub fn col_max(&self, c: usize) -> Option<i64> {
        self.plan.choices[c].max
    }

    /// The most bytes placing it takes.
    pub fn bytes(&self) -> usize {
        self.plan.bytes()
    }

    /// Places it in `block` (open), one contiguous range: the packed relation, and what it wrote.
    pub fn place_in<'b>(&self, block: &'b Block) -> (&'b Packed, PackStats) {
        let before = block.used();
        let p = place_at(block, &self.plan, &self.order);
        // SAFETY: placed in `block`, which lives as long as the reference.
        (unsafe { &*p }, stats_of(&self.plan, block.used() - before))
    }
}

/// A packed relation written an item at a time, in a block its writer holds open (a trace's layer, decision 0736):
/// `lay_out` lays its descriptors out, then each column is written by `write_col` and each permutation index by
/// `write_perm`, each call by itself, one after another inside (its parallel work is its caller's items). Its rows
/// are `rows`, read where they lie, in their order; nothing is made of them first.
pub mod writer {
    use super::*;

    /// Lays out a packed relation of `n` rows and `arity` columns in `block`: its descriptor, recorded order `okey`
    /// (its rows lie in that order), a column descriptor a column and an index descriptor for each column of
    /// `perms`, each empty until written. `None` when the block has no room.
    pub fn lay_out(block: &Block, arity: usize, n: usize, okey: &[u16], perms: &[u16]) -> Option<*mut Packed> {
        // Exact claims, each descriptor's clear state (empty spans, no columns) written over it, then its fields.
        let p: *mut Packed = block.try_claim_clear_t(1)?;
        let cp: *mut PCol = block.try_claim_clear_t(arity.max(1))?;
        let ip: *mut PIndex = block.try_claim_clear_t(perms.len().max(1))?;
        // SAFETY: just claimed in `block`, open, clear; the descriptors' spans set to their chunks.
        unsafe {
            (*p).arity = arity as u32;
            (*p).n = n as u32;
            (*p).nokey = okey.len().min(8) as u32;
            for (i, &c) in okey.iter().take(8).enumerate() {
                (*p).okey[i] = c;
            }
            for (x, &c) in perms.iter().enumerate() {
                (*ip.add(x)).col = u32::from(c);
            }
            (*p).nindex = perms.len() as u32;
            block.span(&raw const (*p).cols, cp, arity);
            block.span(&raw const (*p).indexes, ip, perms.len());
        }
        Some(p)
    }

    /// Lays `c`'s encoding out at `this` in `block`, its words an exact claim there (their clear bits written over
    /// them, as its writers OR theirs in), and writes `v` into them, one pass (the floor's `encode::write`; `dict`
    /// is `DICT`'s distinct values, sorted, empty for any other encoding).
    ///
    /// # Safety
    /// `this` is a clear descriptor in `block` (open), written by this call alone.
    pub(crate) unsafe fn put<V: crate::col::Vals + ?Sized>(block: &Block, this: *mut IntCol, ch: &Choice, v: &V, dict: &[i64]) -> bool {
        let words = ch.data_words + ch.runs_words;
        let Some(w) = block.try_claim_clear_t::<u64>(words.max(1)) else { return false };
        // SAFETY: `w` holds `words` clear words, just claimed; `this` is the caller's.
        let (d, r) = unsafe { IntCol::lay_out_at(this, block, w, ch) };
        rerail_delta_core::flat::encode::write(ch, v, d, r, dict, &rerail_delta_core::flat::encode::Serial);
        true
    }

    /// Why a column's write did not finish: its block had no room, or the phase's work arena ran out (`Full`: what
    /// it was asked for, so the phase's scratch slot is grown to it and the phase runs again).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Short {
        Block,
        Work(rerail_delta_core::flat::Full),
    }

    /// Whether column `c` of `p` is written: a phase run again over a grown slot writes only the columns it had not
    /// (a written column's descriptor holds its rows, which a laid out one does not).
    pub fn col_written(p: &Packed, c: usize) -> bool {
        p.n > 0 && p.cols.as_slice()[c].hi.n == p.n
    }

    /// Column `c` of `p` (laid out by `lay_out` in `block`), from `rows`: planned as `pack` plans it (`plan_col`:
    /// whole or split, relative to column 0 where it may be, the smallest), or, `dict`, whole, as the floor's
    /// `IntFrom` plans a column read at random (`DICT` where it is smallest, its distinct values counted in
    /// `scratch`'s arena). A column already written is left as it is.
    ///
    /// # Safety
    /// `p` lies in `block`, open, laid out by `lay_out`; column `c` is written by this call alone.
    pub unsafe fn write_col(block: &Block, p: &Packed, c: usize, rows: &dyn RowsIn, dict: bool, scratch: &Scratch) -> Result<(), Short> {
        use rerail_delta_core::flat::IntFrom;
        if col_written(p, c) {
            return Ok(());
        }
        let n = p.n as usize;
        let src = Src::Rows(rows);
        let lead = &p.okey[..p.nokey as usize];
        // SAFETY: column `c`'s descriptor, this call's alone (the caller's contract).
        let pc = unsafe { p.cols.as_ptr().cast_mut().add(c) };
        let room = |ok: bool| if ok { Ok(()) } else { Err(Short::Block) };
        if dict {
            let v = Part { src, order: None, n, c, form: Form::Whole };
            let f = IntFrom::plan(v, scratch.arena(), 0).map_err(Short::Work)?;
            // SAFETY: as below, the column whole.
            return room(unsafe { put(block, &raw mut (*pc).hi, f.choice(), f.vals(), f.dict()) });
        }
        let plan = plan_col(src, None, n, c, rel_to(lead, c), false, None);
        unsafe {
            (*pc).split = plan.split;
            (*pc).rel = u32::from(plan.rel);
            // The low part first, so the column reads as written (`col_written`) once both are.
            for (k, (v, ch)) in plan.parts.iter().enumerate().rev() {
                let at = if k == 0 { &raw mut (*pc).hi } else { &raw mut (*pc).lo };
                room(put(block, at, ch, v, &[]))?;
            }
        }
        Ok(())
    }

    /// Permutation index `x` of `p` (its column, `lay_out`'s `perms[x]`), from `rows`, its temporaries from
    /// `scratch`. False when the block has no room.
    ///
    /// # Safety
    /// As `write_col`'s, for index `x`.
    pub unsafe fn write_perm(block: &Block, p: &Packed, x: usize, rows: &dyn RowsIn, scratch: &Scratch) -> bool {
        let ix = unsafe { p.indexes.as_ptr().cast_mut().add(x) };
        let c = unsafe { (*ix).col } as usize;
        let plan = plan_perm(scratch, Src::Rows(rows), None, p.n as usize, c, false);
        let [(k, kc), (s, sc), (m, mc)] = &plan.parts;
        unsafe { put(block, &raw mut (*ix).keys, kc, *k, &[]) && put(block, &raw mut (*ix).starts, sc, *s, &[]) && put(block, &raw mut (*ix).perm, mc, *m, &[]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::kind;

    fn spec(a: usize) -> Spec {
        Spec { widths: vec![8; a], sort: Some(0), indexes: Vec::new(), min_log: 0 }
    }

    /// `distinct_src` keeps the rows `relation::distinct_sorted` keeps, in its order, and names its column: rows in the
    /// wanted order, in another column's, in neither (sorted on the wanted one), across chunks, with duplicates.
    #[test]
    fn chunked_distinct_keeps_what_distinct_sorted_keeps() {
        let n = 3 * crate::col::CHUNK + 17;
        let cases: Vec<Vec<i64>> = vec![
            // Column 0 ascending with repeats; column 1 a few values: duplicates in order.
            (0..n).map(|i| (i / 3) as i64).chain((0..n).map(|i| (i % 2) as i64)).collect(),
            // Column 0 shuffled, column 1 ascending: the other column's order kept.
            (0..n).map(|i| ((i * 7919) % 101) as i64).chain((0..n).map(|i| i as i64 / 5)).collect(),
            // Neither in order: sorted on column 0, duplicates dropped.
            (0..n).map(|i| ((i * 7919) % 97) as i64 - 40).chain((0..n).map(|i| ((i * 31) % 5) as i64)).collect(),
            // One row out of order past the first chunk.
            (0..n).map(|i| if i == crate::col::CHUNK + 3 { -1 } else { i as i64 }).chain((0..n).map(|_| 9)).collect(),
            // Three values of column 0, unsorted: runs of hundreds after the sort, their duplicates found by a table.
            (0..n).map(|i| (i % 3) as i64).chain((0..n).map(|i| (i % 50) as i64)).collect(),
        ];
        for (k, raw) in cases.iter().enumerate() {
            for others in [true, false] {
                crate::scratch::with(|s| {
                    let src = Src::Cols { raw, n };
                    let (lo, hi) = col_range(src, n, 0);
                    let want = Some((0, lo, hi));
                    let ids: &mut [u32] = s.take(n);
                    ids.iter_mut().enumerate().for_each(|(i, id)| *id = i as u32);
                    let got = distinct_src(s, src, 2, want, others, ids, true);
                    let got_ids = ids[..got.0].to_vec();
                    let ids: &mut [u32] = s.take(n);
                    ids.iter_mut().enumerate().for_each(|(i, id)| *id = i as u32);
                    let was = crate::relation::distinct_sorted(s, |c, i| raw[c * n + i], 2, want, others, ids);
                    let was_ids = ids[..was.0].to_vec();
                    assert_eq!((got, &got_ids), (was, &was_ids), "case {k}, others {others}");
                    // `sorted_columns`: the same rows kept, in the same order, laid out as columns.
                    let ids: &mut [u32] = s.take(n);
                    ids.iter_mut().enumerate().for_each(|(i, id)| *id = i as u32);
                    let (m, on, cols, _, _) = sorted_columns(s, src, 2, want, others, false, ids, true, None, None);
                    assert_eq!((m, on, &ids[..m]), (was.0, was.1, &was_ids[..]), "columns: case {k}, others {others}");
                    for (j, &id) in was_ids.iter().enumerate() {
                        assert_eq!([cols[j], cols[m + j]], [raw[id as usize], raw[n + id as usize]], "case {k}, row {j}");
                    }
                });
            }
        }
    }

    /// Rows (row-major) as columns.
    fn columns<const A: usize>(rows: &[[i64; A]]) -> Vec<i64> {
        (0..A).flat_map(|c| rows.iter().map(move |r| r[c])).collect()
    }

    fn read(p: &Packed) -> Vec<[i64; 2]> {
        read_rows(p)
    }

    fn read_rows<const A: usize>(p: &Packed) -> Vec<[i64; A]> {
        (0..p.len()).map(|i| std::array::from_fn(|c| p.get(i, c))).collect()
    }

    /// K-R2 (decision 0456): rows already in canonical order and distinct are packed without a sort, and read as the
    /// same rows given out of order are after theirs.
    #[test]
    fn a_sorted_input_is_not_sorted_again() {
        let sorted: Vec<[i64; 2]> = (0..5000).map(|i| [(i / 50 + 3) << 32 | i, i % 7]).collect();
        let mut shuffled = sorted.clone();
        shuffled.reverse();
        shuffled.extend_from_slice(&sorted[..100]);
        let block = Block::anon(kind::KEPT, 16 << 20);
        let (a, b) = crate::scratch::with(|s| {
            let ca = s.take::<i64>(10_000);
            ca.copy_from_slice(&columns(&sorted));
            let pa = prepare(s, ca, 5000, 2, &spec(2), None, Order::Column, None, true);
            let cb = s.take::<i64>(10_200);
            cb.copy_from_slice(&columns(&shuffled));
            let pb = prepare(s, cb, 5100, 2, &spec(2), None, Order::Column, None, true);
            assert!(pa.in_order && !pb.in_order);
            assert_eq!((pa.len(), pb.len()), (5000, 5000), "duplicates dropped");
            (read(pa.place_in(&block).0), read(pb.place_in(&block).0))
        });
        assert_eq!(a, sorted);
        assert_eq!(b, sorted);
    }

    /// Rows sorted as words (`rows_as_words`, on one thread) read as those sorted by keys and ids (`par`): a set's,
    /// with and without levels, and a column's with duplicates dropped, three columns of 12, 9 and 25 bits; and
    /// columns past 64 bits (by ids).
    #[test]
    fn rows_sorted_as_words_read_as_by_ids() {
        let mut x = 0x5DEE_CE66_D1CE_4E5Bu64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let n = 6000;
        let set: Vec<[i64; 3]> = (0..n).map(|i| [(next() % 3000) as i64 + 77, (i % 400) as i64 - 9, (((i * 7919) % 6000) as i64) << 12 | (next() % 4096) as i64]).collect();
        let mut dup = set.clone();
        dup.extend_from_slice(&set[..700]);
        let wide: Vec<[i64; 3]> = (0..n).map(|i| [(next() % 3000) as i64, (next() >> 14) as i64, ((i * 7919) % 6000) as i64]).collect();
        let block = Block::anon(kind::KEPT, 64 << 20);
        let levels: Vec<u32> = (0..n).map(|i| (i % 13) as u32 + 5).collect();
        for (rows, order, lv) in [(&set, Order::Set, None), (&set, Order::Set, Some(&levels[..])), (&dup, Order::Column, None), (&wide, Order::Set, Some(&levels[..]))] {
            let m = rows.len();
            let [words, by_ids] = [false, true].map(|par| {
                crate::scratch::with(|s| {
                    let c = s.take::<i64>(3 * m);
                    c.copy_from_slice(&columns(rows));
                    let p = prepare(s, c, m, 3, &spec(3), lv, order, None, par);
                    assert!(!p.in_order);
                    let placed = p.place_in(&block).0;
                    let lvs: Option<Vec<i64>> = placed.levels().map(|l| (0..placed.len()).map(|i| l.get(i)).collect());
                    (read_rows::<3>(placed), lvs)
                })
            });
            assert_eq!(words.0.len(), n, "duplicates dropped");
            assert_eq!(words.1.is_some(), lv.is_some());
            assert_eq!(words, by_ids);
        }
    }

    /// Columns that fill the word (8 bits sorted on, 56 beside) and a constant one past them, at bit 64, are sorted as
    /// words and read back whole (`word_field`: the constant's field had been read by a shift of 64).
    #[test]
    fn columns_filling_the_word_beside_a_constant_one_are_sorted_as_words() {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let n = 3000;
        let rows: Vec<[i64; 3]> = (0..n)
            .map(|i| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let wide = match i {
                    0 => 0,
                    1 => (1i64 << 56) - 1,
                    _ => ((x >> 8) & ((1u64 << 56) - 1)) as i64,
                };
                [(x % 256) as i64, wide, 42]
            })
            .collect();
        let block = Block::anon(kind::KEPT, 16 << 20);
        let [words, by_ids] = [false, true].map(|par| {
            crate::scratch::with(|s| {
                let c = s.take::<i64>(3 * n);
                c.copy_from_slice(&columns(&rows));
                let p = prepare(s, c, n, 3, &spec(3), None, Order::Set, None, par);
                read_rows::<3>(p.place_in(&block).0)
            })
        });
        assert_eq!(words.len(), n);
        assert_eq!(words, by_ids);
        let mut sorted = rows.clone();
        sorted.sort_unstable();
        let mut got = words.clone();
        got.sort_unstable();
        assert_eq!(got, sorted, "every row read back whole");
    }

    /// A set's rows (`Order::Set`: distinct already) are laid out as `Order::Column` lays them out, sorted where they
    /// are not in order, none dropped.
    #[test]
    fn a_sets_rows_are_laid_out_as_a_columns() {
        let sorted: Vec<[i64; 2]> = (0..5000).map(|i| [((i / 50 + 3) << 32) | (i % 97), i % 7 + (i << 8)]).collect();
        let mut shuffled = sorted.clone();
        shuffled.reverse();
        shuffled.rotate_left(1234);
        let block = Block::anon(kind::KEPT, 16 << 20);
        for rows in [&sorted, &shuffled] {
            let (a, b) = crate::scratch::with(|s| {
                let ca = s.take::<i64>(10_000);
                ca.copy_from_slice(&columns(rows));
                let pa = prepare(s, ca, 5000, 2, &spec(2), None, Order::Column, None, true);
                let cb = s.take::<i64>(10_000);
                cb.copy_from_slice(&columns(rows));
                let pb = prepare(s, cb, 5000, 2, &spec(2), None, Order::Set, None, true);
                assert_eq!((pa.len(), pb.len(), pa.in_order), (5000, 5000, pb.in_order));
                (read(pa.place_in(&block).0), read(pb.place_in(&block).0))
            });
            assert_eq!(a, b);
        }
    }

    /// Rows that come in order on a column other than the spec's (a join's output, in its probe side's order) are
    /// left in it, and that column is the order recorded: a probe of it is a range, one of the spec's column goes
    /// through its index.
    #[test]
    fn rows_in_another_columns_order_stay_in_it() {
        let rows: Vec<[i64; 2]> = (0..3000).map(|i| [(i * 7919) % 1000, i / 3]).collect();
        let block = Block::anon(kind::KEPT, 16 << 20);
        let spec = Spec { widths: vec![8; 2], sort: Some(0), indexes: vec![vec![0]], min_log: 0 };
        let p = crate::scratch::with(|s| {
            let c = s.take::<i64>(6000);
            c.copy_from_slice(&columns(&rows));
            let p = prepare(s, c, 3000, 2, &spec, None, Order::Column, None, true);
            assert!(p.in_order, "nothing sorted");
            p.place_in(&block).0
        });
        assert_eq!(read(p), rows);
        assert!(p.leads(1) && !p.leads(0));
        let by = |c: u16, k: i64| -> Vec<usize> {
            let mut got: Vec<usize> = p.probe(&[c], &[k]).collect();
            got.sort();
            got
        };
        assert!(matches!(p.probe(&[1], &[400]), Probe::Range(_)));
        assert_eq!(by(1, 400), vec![1200, 1201, 1202]);
        let want: Vec<usize> = (0..3000).filter(|&i| rows[i][0] == 919).collect();
        assert_eq!(by(0, 919), want);
    }

    /// K-R12 (decision 0456 K2): node ids (`document << 32 | slot << 18 | index`, documents numbered as digests are)
    /// are split at `ID_SPLIT`, a child's id relative to its parent's in column 0; every value reads back, by `get`,
    /// `for_each` and the order's probe, in fewer bytes than whole columns take.
    #[test]
    fn node_ids_split_at_their_granule() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut rows: Vec<[i64; 2]> = Vec::new();
        for _ in 0..300 {
            let doc = (next() >> 36) as i64 & 0x0fff_ffff;
            for slot in 0..(next() % 6) as i64 {
                for index in 0..(10 + next() % 80) as i64 {
                    let id = (doc << 32) | (slot << 18) | (index * 3);
                    rows.push([id, id + 1 + (next() % 4) as i64]);
                }
            }
        }
        rows.sort();
        rows.dedup();
        let n = rows.len();
        let block = Block::anon(kind::KEPT, 64 << 20);
        crate::scratch::with(|s| {
            let c = s.take::<i64>(2 * n);
            c.copy_from_slice(&columns(&rows));
            let p = prepare(s, c, n, 2, &spec(2), None, Order::Column, None, true);
            assert!(p.in_order);
            let (packed, stats) = p.place_in(&block);
            assert_eq!(read(packed), rows, "every value, by get");
            let (c0, c1) = (packed.col(0), packed.col(1));
            // The first column split; the child's, a few past its parent's, smallest whole and relative.
            assert_eq!((c0.form().to_string().as_str(), c1.form().to_string().as_str()), ("split", "pack rel"), "the forms chosen");
            let mut got = Vec::new();
            c1.for_each(|v| got.push(v));
            assert_eq!(got, rows.iter().map(|r| r[1]).collect::<Vec<_>>(), "every value, by for_each");
            // A chunk at once from any place, split and relative (`ColDec::fill`), as `get` reads it.
            for c in [c0, c1] {
                let (d, mut buf) = (c.dec(), [0i64; FILL]);
                for at in (0..n).step_by(97) {
                    let m = (n - at).min(FILL);
                    d.fill(at, &mut buf[..m]);
                    assert_eq!(buf[..m].to_vec(), (at..at + m).map(|i| d.get(i)).collect::<Vec<_>>(), "{} from {at}", c.form());
                }
            }
            for (i, r) in rows.iter().enumerate().step_by(7) {
                let at: Vec<usize> = packed.probe(&[0], &[r[0]]).collect();
                assert_eq!(at, vec![i], "the order's probe of row {i}");
                assert_eq!(c0.dec().lower_bound(0, n, r[0] + 1), i + 1, "a bound between ids");
            }
            assert_eq!(packed.probe(&[0], &[rows[0][0] - 1]).count(), 0, "an id before the first");
            // In an order on both columns, the second relative and searched within its first column's range.
            let both = Spec { sort: Some(0), ..spec(2) };
            let c = s.take::<i64>(2 * n);
            c.copy_from_slice(&columns(&rows));
            let held = Block::anon(kind::KEPT, 64 << 20);
            let (pb, _) = prepare(s, c, n, 2, &both, None, Order::Column, None, true).place_in(&held);
            assert_eq!(pb.col(1).form().to_string(), "pack rel", "an order column after column 0, relative");
            assert_eq!(read(pb), rows, "every value, by get");
            for (i, r) in rows.iter().enumerate().step_by(5) {
                assert_eq!(pb.probe(&[0, 1], &[r[0], r[1]]).collect::<Vec<_>>(), vec![i], "the probe of row {i}");
                assert_eq!(pb.probe(&[1, 0], &[r[1], r[0]]).collect::<Vec<_>>(), vec![i], "its columns either way");
                for miss in [r[1] - 1, r[1] + (1 << 20), i64::MIN, i64::MAX] {
                    assert_eq!(pb.probe(&[0, 1], &[r[0], miss]).count(), 0, "row {i}'s first column with {miss}");
                }
                let (lo, hi) = pb.col(0).dec().equal_range(0, n, r[0]);
                let d1 = pb.col(1).dec();
                assert_eq!(d1.lower_bound(lo, hi, r[1]), i, "a bound at row {i}");
                assert_eq!(d1.lower_bound(lo, hi, i64::MIN), lo, "a bound before them all");
                assert_eq!(d1.lower_bound(lo, hi, i64::MAX), hi, "a bound past them all");
            }
            // From a cursor (a merge join's inner side): keys in order, out of order, repeated, and absent, from any
            // start, answer as the whole search does.
            let d = c0.dec();
            let mut keys: Vec<i64> = rows.iter().step_by(3).map(|r| r[0]).collect();
            keys.extend([rows[5][0], rows[5][0], rows[0][0] - 1, rows[n - 1][0] + 1, rows[n / 2][0] + 1, rows[1][0]]);
            let mut at = 0usize;
            for (j, &key) in keys.iter().enumerate() {
                let want = d.equal_range(0, n, key);
                assert_eq!(d.equal_range_from(at, key), want, "key {j} from {at}");
                assert_eq!(d.equal_range_from(n + 5, key), want, "key {j} from past the end");
                at = want.0;
            }
            let whole: usize = [0, 1].iter().map(|&k| choose(&rows.iter().map(|r| r[k]).collect::<Vec<_>>()).bytes()).sum();
            let split: usize = stats.cols.iter().map(|c| c.2).sum();
            assert!(split * 2 < whole, "split {split} bytes against whole {whole}");
        });
    }

    /// Rows whose canonical key packs into more than 64 bits (three columns of about 50 bits each) are sorted by
    /// stable radix passes over runs of their columns, last run first: read back in canonical order, duplicates
    /// dropped, as a comparison of rows would order them.
    #[test]
    fn a_key_wider_than_64_bits_sorts_as_rows_compare() {
        let mut x = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 14) as i64
        };
        // Few distinct leading values, so later columns decide most orders; every tenth row a duplicate.
        let mut rows: Vec<[i64; 3]> = (0..4000).map(|_| [(next() % 5) << 40, next(), next() % 3]).collect();
        let dups: Vec<[i64; 3]> = rows.iter().step_by(10).copied().collect();
        rows.extend(dups);
        let mut want = rows.clone();
        want.sort();
        want.dedup();
        let n = rows.len();
        let block = Block::anon(kind::KEPT, 16 << 20);
        let got = crate::scratch::with(|s| {
            let c = s.take::<i64>(3 * n);
            // The test's rows into the scratch the pack reads
            for (k, v) in (0..3).flat_map(|c| rows.iter().map(move |r| r[c])).enumerate() {
                c[k] = v;
            }
            let p = prepare(s, c, n, 3, &Spec { widths: vec![8; 3], sort: Some(0), indexes: Vec::new(), min_log: 0 }, None, Order::Rows, None, true);
            assert!(!p.in_order);
            let packed = p.place_in(&block).0;
            (0..packed.len()).map(|i| [packed.get(i, 0), packed.get(i, 1), packed.get(i, 2)]).collect::<Vec<_>>()
        });
        assert_eq!(got, want);
    }

    /// AD-015: rows recorded in one run in order on column 1 (not column 0) are kept as they lie, that order
    /// recorded; rows recorded in two runs on column 1 are merged on it, as a stable sort on it orders them.
    #[test]
    fn rows_keep_the_order_their_writers_recorded() {
        use crate::order::{Laid, Order as RowOrder};
        let block = Block::anon(kind::KEPT, 16 << 20);
        let read = |p: Prepared<'_>| {
            let packed = p.place_in(&block).0;
            (0..packed.len()).map(|i| [packed.get(i, 0), packed.get(i, 1)]).collect::<Vec<_>>()
        };
        // One run: column 1 ascends, column 0 does not.
        let rows: Vec<[i64; 2]> = (0..3000).map(|i| [(i * 7919) % 3001, i]).collect();
        let mut laid = Laid::no_rows();
        laid.push(3000, RowOrder::on(1, &[0]));
        let got = crate::scratch::with(|s| {
            let c = s.take::<i64>(6000);
            c.copy_from_slice(&columns(&rows));
            let p = prepare(s, c, 3000, 2, &spec(2), None, Order::Column, Some(&laid), false);
            assert!(p.in_order);
            assert_eq!(p.order, vec![1, 0]);
            read(p)
        });
        assert_eq!(got, rows);
        // Two runs, each ascending on column 1, interleaved with each other.
        let rows: Vec<[i64; 2]> = (0..2000).map(|i| [i, 2 * i]).chain((0..1000).map(|i| [5000 + i, 3 * i])).collect();
        let mut laid = Laid::no_rows();
        laid.push(2000, RowOrder::on(1, &[]));
        laid.push(1000, RowOrder::on(1, &[]));
        let mut want = rows.clone();
        want.sort_by_key(|r| r[1]);
        let got = crate::scratch::with(|s| {
            let c = s.take::<i64>(6000);
            c.copy_from_slice(&columns(&rows));
            let p = prepare(s, c, 3000, 2, &spec(2), None, Order::Column, Some(&laid), false);
            assert!(!p.in_order);
            assert_eq!(p.order, vec![1]);
            read(p)
        });
        assert_eq!(got, want);
    }

    /// K-R3: each row's level is read at its packed position, the rows sorted or not.
    #[test]
    fn levels_follow_their_rows() {
        // In order on neither column (column 1 descends), so they are sorted.
        let rows: Vec<[i64; 2]> = (0..3000).map(|i| [(i * 7919) % 3001, 3000 - i]).collect();
        let levels: Vec<u32> = (0..3000).map(|i| (i % 13) as u32).collect();
        let block = Block::anon(kind::KEPT, 16 << 20);
        crate::scratch::with(|s| {
            let c = s.take::<i64>(6000);
            c.copy_from_slice(&columns(&rows));
            let p = prepare(s, c, 3000, 2, &spec(2), Some(&levels[..]), Order::Column, None, true);
            assert!(!p.in_order);
            let (packed, _) = p.place_in(&block);
            let lv = packed.levels().expect("levels kept");
            for i in 0..packed.len() {
                let orig = (3000 - packed.get(i, 1)) as usize;
                assert_eq!(lv.get(i), levels[orig] as i64, "row {i}");
            }
            assert!(packed.get(0, 0) <= packed.get(1, 0));
        });
        crate::scratch::with(|s| {
            let c = s.take::<i64>(6000);
            c.copy_from_slice(&columns(&rows));
            assert!(prepare(s, c, 3000, 2, &spec(2), None, Order::Column, None, true).place_in(&block).0.levels().is_none());
        });
    }
}
