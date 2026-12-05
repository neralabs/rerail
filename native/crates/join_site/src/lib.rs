//! A join class's site (join class crates, step b): what its parts read and write, as the site gives it them in
//! place: a relation's rows (`RelRows`), a probe's matches (`Probed`), a view's (`ViewRead`), the rows out (`Sink`,
//! `Out`); the values a part keys by (`Val`), a chunk's distinct keys (`Distinct`), its lookups' counts (`Lookups`),
//! and the matches kept and given on (`kept`, `give`).

use rerail_join_chunk::{CHUNK, Chunk};
use rerail_jp_chain::Rest;
use rerail_jp_rowprog::{BATCH, RowProg, Rows};
use rerail_blocks::relation::{Relation, RelationW};
use rerail_blocks::rows::RowsW;

mod forms;
pub use forms::*;
mod head;
pub use head::*;

/// The class traits' seal: only this crate's types implement them, each plain data its maker fills with views of
/// what it holds, read by this crate's code (`forms`). A class calls no code of its maker's: an impl of a class trait
/// anywhere else (setfix's) fails to compile.
mod sealed {
    pub trait Sealed {}
}
pub(crate) use sealed::Sealed;


/// Address space a class's rows reserve (nothing resident until written; a relation block's, `rerail_blocks::long`'s
/// reservation): 4 GiB, 256 MiB where there is no mapping.
#[cfg(any(unix, windows))]
const OUT_RESERVE: usize = 1 << 32;
#[cfg(not(any(unix, windows)))]
const OUT_RESERVE: usize = 256 << 20;

/// A class's rows: written into the table its consumer reads them from (`Out::into_cols`: column-major, a column's room
/// `cap` rows after another's), past its room into a relation of its own; or into that relation alone (`Out::new`).
/// Its relation holds a column a slot of its rows, in chunks that grow by quarter steps (`rerail_blocks::rows`),
/// reserved for the rows the program guesses when its first rows are claimed: rows past the guess grow its chunks (no
/// column copied), and rows short of it leave room unwritten (never resident).
pub struct Out {
    width: usize,
    /// The consumer's table: column `c`'s row `r` at `dst + at[c] * cap + r`; null, none.
    dst: *mut i64,
    /// The consumer's table's rows a column (`cap`), and those of them it may write from `dst` (`room`).
    cap: usize,
    room: usize,
    at: Vec<usize>,
    /// It counts its rows and holds none (`counting`): a class job's count phase.
    count_only: bool,
    /// Its rows in the consumer's table: rows `[0, held)`; rows past them, `held..`, its own relation's from its first.
    held: core::cell::Cell<usize>,
    own: core::cell::OnceCell<Own>,
    /// The rows its own relation reserves when made.
    guess: usize,
}

/// A class's own relation: its rows past the consumer's table (all its rows, with none).
struct Own {
    block: rerail_blocks::block::Block,
    rel: *const Relation,
    /// The relation's lock, which a claim past the rows reserved makes chunks under (`Rows::claim`).
    lock: std::sync::Mutex<()>,
}

impl Out {
    /// Room for a class's rows of `width` slots, its own: chunks for `rows` of them made when first claimed.
    pub fn new(width: usize, rows: usize) -> Out {
        Out { width, dst: core::ptr::null_mut(), cap: 0, room: 0, at: Vec::new(), count_only: false, held: core::cell::Cell::new(0), own: core::cell::OnceCell::new(), guess: rows }
    }

    /// A class's rows of `width` slots counted, none held (its `len` their count): a class job's count, whose scatter
    /// writes them where the count placed its table (`into_cols_from`).
    pub fn counting(width: usize) -> Out {
        Out { count_only: true, ..Out::new(width, 0) }
    }

    /// `into`, its column `c` the table's column `at[c]` (a stage's table, a column a slot: its rows' slots `at`).
    ///
    /// # Safety
    /// `dst` holds `(max(at) + 1) * cap` values, its columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols(at: &[usize], dst: *mut i64, cap: usize) -> Out {
        Out { dst, cap, room: cap, at: at.to_vec(), ..Out::new(at.len(), cap) }
    }

    /// `into_cols`, its rows from row `from` of the table (`cap` rows a column): a class job's scatter, where its
    /// count placed it.
    ///
    /// # Safety
    /// As `into_cols`'s, its rows `from..cap` of columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols_from(at: &[usize], dst: *mut i64, cap: usize, from: usize) -> Out {
        let from = from.min(cap);
        // SAFETY: the caller's: `dst` holds `cap` rows a column, `from` of them within.
        Out { dst: unsafe { dst.add(from) }, cap, room: cap - from, at: at.to_vec(), ..Out::new(at.len(), cap - from) }
    }

    fn own(&self) -> &Own {
        self.own.get_or_init(|| {
            let block = rerail_blocks::block::Block::anon(rerail_blocks::block::kind::FACTS, OUT_RESERVE);
            // A class of no slots counts its rows (a column held, never written).
            let spec = rerail_blocks::relation::Spec { widths: vec![8; self.width.max(1)], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
            let rel: *const Relation = Relation::create(&block, &spec, None);
            // SAFETY: the relation lies in `block`, which `Own` holds (its mapping never moves).
            unsafe { &*rel }.rows.reserve(&block, self.guess.max(1) as u64);
            Own { block, rel, lock: std::sync::Mutex::new(()) }
        })
    }

    /// Its own relation's rows (its rows past the consumer's table), where made.
    fn spilled(&self) -> Option<&rerail_blocks::rows::Rows> {
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        self.own.get().map(|o| unsafe { &(*o.rel).rows })
    }

    /// Its rows past its consumer's table (all of them, with none): rows `held()..len()`.
    pub fn past(&self) -> usize {
        self.spilled().map_or(0, |r| r.len() as usize)
    }

    /// Its rows in its consumer's table: rows `[0, held)`.
    pub fn held(&self) -> usize {
        self.held.get()
    }

    /// Its slots a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Its rows.
    pub fn len(&self) -> usize {
        self.held() + self.past()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Row `i`'s slot `c`.
    pub fn get(&self, i: usize, c: usize) -> i64 {
        let h = self.held();
        if i < h {
            // SAFETY: row `i` of the consumer's table, within its room and written (`i < held`).
            unsafe { *self.dst.add(self.at[c] * self.cap + i) }
        } else {
            self.spilled().expect("a row past its table's").get((i - h) as u32, c)
        }
    }

    /// Column `c`'s rows `from..from + out.len()`, a chunk at a time.
    pub fn read(&self, c: usize, from: usize, out: &mut [i64]) {
        let h = self.held();
        let mid = h.saturating_sub(from).min(out.len());
        if mid > 0 {
            // SAFETY: rows `[from, from + mid)` of the consumer's table, within `[0, held)`.
            out[..mid].copy_from_slice(unsafe { core::slice::from_raw_parts(self.dst.add(self.at[c] * self.cap + from), mid) });
        }
        if mid < out.len() {
            self.spilled().expect("rows past its table's").read_range(c, (from + mid - h) as u32, &mut out[mid..]);
        }
    }

    /// Its columns, each whole (a test's or the lab's comparison).
    pub fn cols(&self) -> Vec<Vec<i64>> {
        (0..self.width)
            .map(|c| {
                let mut v = vec![0; self.len()];
                self.read(c, 0, &mut v);
                v
            })
            .collect()
    }

    /// `n` rows' room claimed, each column's written by `write(column, first, room)`: its rows `first..` of the
    /// `n`, as many as `room` holds. Into the consumer's table as far as its room, none past it before; the rest at
    /// the end of its own relation.
    fn put(&self, n: usize, mut write: impl FnMut(usize, usize, &mut [core::mem::MaybeUninit<i64>])) {
        let h = self.held();
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.room - h) };
        if fit > 0 {
            for c in 0..self.width {
                // SAFETY: rows `[h, h + fit)` of column `c` lie in the consumer's table (`h + fit <= cap`), which only
                // this `Out` writes (`into`'s contract); nothing reads them before they are written.
                write(c, 0, unsafe { core::slice::from_raw_parts_mut(self.dst.add(self.at[c] * self.cap + h).cast(), fit) });
            }
            self.held.set(h + fit);
        }
        if fit == n {
            return;
        }
        let own = self.own();
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        let rows = unsafe { &(*own.rel).rows };
        let first = rows.claim(&own.block, &own.lock, (n - fit) as u32);
        let mut buf = [core::mem::MaybeUninit::<i64>::uninit(); CHUNK];
        for c in 0..self.width {
            write(c, fit, &mut buf[..n - fit]);
            // SAFETY: `write` wrote `buf[..n - fit]` just above.
            rows.write_range(c, first, unsafe { core::slice::from_raw_parts(buf.as_ptr().cast::<i64>(), n - fit) });
        }
    }

    /// `put`, each column's `n` values `col(column)` as they lie (a chunk's column all live).
    fn put_cols<'c>(&self, n: usize, col: impl Fn(usize) -> &'c [i64]) {
        let h = self.held();
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.room - h) };
        if fit > 0 {
            for c in 0..self.width {
                // SAFETY: as `put`'s.
                unsafe { core::slice::from_raw_parts_mut(self.dst.add(self.at[c] * self.cap + h), fit) }.copy_from_slice(&col(c)[..fit]);
            }
            self.held.set(h + fit);
        }
        if fit == n {
            return;
        }
        let own = self.own();
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        let rows = unsafe { &(*own.rel).rows };
        let first = rows.claim(&own.block, &own.lock, (n - fit) as u32);
        for c in 0..self.width {
            rows.write_range(c, first, &col(c)[fit..n]);
        }
    }
}

/// Where a class's rows go, as its site takes them: the program's table (`Out`), setfix's fresh rows (its own, in
/// `rerail_setfix`). A chunk's live rows' slots `slots`, in order.
pub trait Sink: Sealed {
    fn take<const S: usize>(&self, slots: &[usize], c: &Chunk<S>);
}


/// The program's rows: each slot's written to its column of the `Out` (only counted, where it counts).
impl Sealed for Out {}

/// A class's rows, collected: each live row's emitted slots, in order (a lab replay's, a check's).
#[derive(Default)]
pub struct Collect {
    pub rows: core::cell::RefCell<Vec<i64>>,
}

impl Sealed for Collect {}

impl Sink for Collect {
    #[inline(always)]
    fn take<const S: usize>(&self, slots: &[usize], c: &Chunk<S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut rows = self.rows.borrow_mut();
        for &r in &at[..n] {
            rows.extend(slots.iter().map(|&k| c.cols[k][r as usize & (CHUNK - 1)]));
        }
    }
}

impl Sink for Out {
    #[inline(always)]
    fn take<const S: usize>(&self, slots: &[usize], c: &Chunk<S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            return;
        }
        let out = self;
        if out.count_only {
            out.held.set(out.held.get() + n);
            return;
        }
        // A column at a time, into its room where it lies: a chunk all live (and kept), its column written as it
        // is; else its live rows gathered. Written before read (never zeroed): each room's `[0, n)`.
        if n == c.n {
            out.put_cols(n, |k| &c.cols[slots[k]][..n]);
        } else {
            out.put(n, |k, first, room| {
                let col = &c.cols[slots[k]];
                for (x, &r) in room.iter_mut().zip(&at[first..n]) {
                    x.write(col[r as usize & (CHUNK - 1)]);
                }
            });
        }
    }
}
/// Lanes a vector of the key hash takes (`mix_lanes`).
const MIX_LANES: usize = 8;

/// Each of `h`'s hashes with its key's next value `vals` mixed in (`rerail_blocks::mix`), `MIX_LANES` keys a vector
/// (`rerail_ukl_rust::lanes::key_mix`: 32-bit multiplies), the rest one at a time. A key's hash is its values mixed
/// in turn into `rerail_blocks::SEED`, a value a pass over its keys.
/// `mix_lanes` of column `col` at rows `rows` (`h[i]` mixed with `col[rows[i]]`): a chunk's column read where it lies,
/// through its live rows, a lane's values loaded from their rows.
#[inline(never)]
pub fn mix_lanes_at(h: &mut [u64], col: &[i64], rows: &[u16]) {
    use rerail_ukl_rust::lanes::{V, key_mix};
    let (mut hs, mut rs) = (h.chunks_exact_mut(MIX_LANES), rows.chunks_exact(MIX_LANES));
    for (h, r) in (&mut hs).zip(&mut rs) {
        let v: [u64; MIX_LANES] = core::array::from_fn(|i| col[r[i] as usize] as u64);
        key_mix(V::<MIX_LANES>::from_slice(h), V::<MIX_LANES>::from_slice(&v)).copy_to_slice(h);
    }
    for (h, &r) in hs.into_remainder().iter_mut().zip(rs.remainder()) {
        *h = rerail_blocks::mix(*h, col[r as usize]);
    }
}

/// `mix_lanes` of one value `v` for every row (a constant head term's).
#[inline(never)]
pub fn mix_lanes_const(h: &mut [u64], v: i64) {
    use rerail_ukl_rust::lanes::{V, key_mix};
    let vs = V::<MIX_LANES>::from_slice(&[v as u64; MIX_LANES]);
    let mut hs = h.chunks_exact_mut(MIX_LANES);
    for h in &mut hs {
        key_mix(V::<MIX_LANES>::from_slice(h), vs).copy_to_slice(h);
    }
    for h in hs.into_remainder() {
        *h = rerail_blocks::mix(*h, v);
    }
}

#[inline(never)]
pub fn mix_lanes(h: &mut [u64], vals: &[i64]) {
    use rerail_ukl_rust::lanes::{V, key_mix};
    let (mut hs, mut vs) = (h.chunks_exact_mut(MIX_LANES), vals.chunks_exact(MIX_LANES));
    for (h, v) in (&mut hs).zip(&mut vs) {
        let v: [u64; MIX_LANES] = core::array::from_fn(|i| v[i] as u64);
        key_mix(V::<MIX_LANES>::from_slice(h), V::<MIX_LANES>::from_slice(&v)).copy_to_slice(h);
    }
    for (h, &v) in hs.into_remainder().iter_mut().zip(vs.remainder()) {
        *h = rerail_blocks::mix(*h, v);
    }
}

/// A key's value: a slot's, or a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Val {
    Slot(usize),
    Const(i64),
}

/// What a probe's matches are read through: column `c` of the match at place `p` (the probe's columns: its keys',
/// then its binds'). A view's chunk of matches (`Flat`), or a relation's index read where it lies (`Probed`).
pub trait At: Sealed {
    fn at(&self, p: u32, c: usize) -> i64;
    /// Column `c` at places `ps`, into `out` (as long).
    #[inline(always)]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        for (o, &p) in out.iter_mut().zip(ps) {
            *o = self.at(p, c);
        }
    }
}

/// A chunk's matches gathered row-major, `w` values a match (a view's scratch, `view::ViewSetup`).
pub struct Flat<'t> {
    pub t: &'t [i64],
    pub w: usize,
}

impl Sealed for Flat<'_> {}

impl At for Flat<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.t[p as usize * self.w + c]
    }
}

/// A relation's index as a site holds it, read where it lies: each key's candidate places, and each place's
/// columns (`At`): a form's data (`forms`).
pub trait Probed: At {
    /// Whether every candidate holds its key (a sorted order's range): none is compared.
    const EXACT: bool;
    /// Whether it holds no row.
    fn empty(&self) -> bool;
    /// Whether every candidate holds its key, decided by the probe as built (`EXACT`, or a form whose candidate is
    /// the answer of a membership test: setfix's `Tested`).
    #[inline(always)]
    fn exact(&self) -> bool {
        Self::EXACT
    }
    /// Each of the `n` rows' candidate places (their keys' values key by key in `kv`, `CHUNK` a key, then the
    /// probe's `ends`' values likewise), as
    /// `(row's place in the n, first place, past the last)`, in the rows' order, into `spans`.
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>);
}

/// A relation's rows as a site holds them, read where they lie: a scan's (`Scan`).
pub trait RelRows: Sealed {
    /// Its rows (a scan reads `0..len`).
    fn len(&self) -> usize;
    /// Column `c` of rows `from..from + out.len()`.
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]);
    /// Its dead rows `64 w..64 w + 64`, a bit a row from its first (0 past its words).
    fn dead_word(&self, w: usize) -> u64;
}

/// A chunk's distinct keys (`of`): a table of the keys seen in the chunk, each slot the chunk it was written in
/// (`stamp`) and the key's place, so a chunk starts with none seen and nothing is cleared. Where chunk after chunk
/// shares no key (`unshared` of them running), the next `SKIP` take each row's key as its own (`skip` left): the
/// table costs a hash and a probe a row, and saves nothing there.
pub struct Distinct {
    stamp: u32,
    slots: Vec<(u32, u16)>,
    unshared: u32,
    skip: u32,
}

/// The chunks of none shared in a row after which `Distinct` stops looking, and how many it then takes as they come.
const UNSHARED: u32 = 2;
pub const SKIP: u32 = 32;

impl Default for Distinct {
    fn default() -> Self {
        Distinct { stamp: 0, slots: vec![(0, 0); 2 * CHUNK], unshared: 0, skip: 0 }
    }
}

impl Distinct {
    /// The distinct keys of `n` rows (`kv`'s, `width` values a row, `CHUNK` apart), moved to the front of `kv` in the
    /// order first seen; each row's key's place among them into `of`. How many.
    #[inline(never)]
    ///
    /// Taking each row's key as its own (`skip`) is the same answer: every reader of `of` reads a row's answer at its
    /// key's place, so a key two rows share is looked up twice, not once, and nothing else changes.
    pub fn of(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        #[cfg(debug_assertions)]
        let rows: Vec<i64> = (0..width).flat_map(|q| kv[q * CHUNK..q * CHUNK + n].to_vec()).collect();
        let nd = self.places(kv, width, n, of);
        // Each row's place holds its key, and each place is one of the `nd`.
        #[cfg(debug_assertions)]
        for j in 0..n {
            let d = of[j] as usize;
            debug_assert!(d < nd, "row {j}'s key's place {d} of {nd}");
            debug_assert!((0..width).all(|q| kv[q * CHUNK + d] == rows[q * n + j]), "row {j}'s key at its place {d}");
        }
        nd
    }

    /// `of`'s work: the table's, or each row's own place while skipping.
    #[inline(always)]
    fn places(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        if self.skip > 0 {
            self.skip -= 1;
            for (j, o) in of[..n].iter_mut().enumerate() {
                *o = j as u16;
            }
            return n;
        }
        let nd = self.table(kv, width, n, of);
        if nd == n {
            self.unshared += 1;
            if self.unshared >= UNSHARED {
                (self.unshared, self.skip) = (0, SKIP);
            }
        } else {
            self.unshared = 0;
        }
        nd
    }

    /// `of` by the table.
    fn table(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.slots.iter_mut().for_each(|s| s.0 = 0);
            self.stamp = 1;
        }
        let mask = self.slots.len() - 1;
        let mut nd = 0usize;
        for j in 0..n {
            let h = (0..width).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q * CHUNK + j]));
            let mut s = (h as usize) & mask;
            let d = loop {
                let (stamp, d) = self.slots[s];
                if stamp != self.stamp {
                    // A key not seen: moved to place `nd` (none after `j` read yet; `nd <= j`).
                    for q in 0..width {
                        kv[q * CHUNK + nd] = kv[q * CHUNK + j];
                    }
                    self.slots[s] = (self.stamp, nd as u16);
                    nd += 1;
                    break nd - 1;
                }
                if (0..width).all(|q| kv[q * CHUNK + d as usize] == kv[q * CHUNK + j]) {
                    break d as usize;
                }
                s = (s + 1) & mask;
            };
            of[j] = d as u16;
        }
        nd
    }
}

/// A probe of a relation by one of its indexes, read where it lies (`D::Probed`): each key's value (`keys`, matched
/// to the probe's columns' first), and what its row program reads of a match (`prog`, its columns the probe's: the
/// keys' first, then the binds').
/// A part's lookups, as a profile reads them: the rows whose keys it looked up (`asks`), the candidates those
/// lookups gave (`walked`), those holding their row's keys (`found`); and, counting (`counting`), each distinct key
/// it looked up (its keys' values, then a range's ends). Counted a chunk at a time, the keys only where counting.
#[derive(Default)]
pub struct Lookups {
    pub asks: core::cell::Cell<u64>,
    pub walked: core::cell::Cell<u64>,
    pub found: core::cell::Cell<u64>,
    pub keys: core::cell::RefCell<Option<std::collections::HashSet<Vec<i64>>>>,
    /// Noting (`noting`): each key it looks up with the candidates that key read, and the rows a chunk's key answered
    /// beside the row it was asked for (`Notes`): a site's measure of repeated lookups, read by whoever ran the class.
    pub notes: core::cell::RefCell<Option<Notes>>,
    noting: core::cell::Cell<bool>,
}

/// A part's noted lookups (`Lookups::noting`), as the walk's repeats measure them (`RERAIL_REPEATS`): each key it
/// looked up (its keys' values, then a range's ends: `width` values a key in `vals`), in the order looked up, with the
/// candidates that key read (`read`); and the rows whose key another row of their chunk had (`shared`), answered by
/// that row's lookup. Plain data, taken by whoever ran the class (`Lookups::take_notes`): the class calls nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    pub width: usize,
    pub vals: Vec<i64>,
    pub read: Vec<u64>,
    pub shared: u64,
}

impl Notes {
    fn key(&mut self, kv: &[i64], read: u64) {
        debug_assert!(self.read.is_empty() || self.width == kv.len(), "a part's keys are one width");
        self.width = kv.len();
        self.vals.extend_from_slice(kv);
        self.read.push(read);
    }
}

impl Lookups {
    /// Noting each lookup (`Notes`), from empty.
    pub fn noting(&self) {
        *self.notes.borrow_mut() = Some(Notes::default());
        self.noting.set(true);
    }

    /// Its notes so far (empty where not noting), its notes empty again.
    pub fn take_notes(&self) -> Notes {
        self.notes.borrow_mut().as_mut().map(core::mem::take).unwrap_or_default()
    }

    /// Where noting, a chunk's lookups: its `n` rows' `nd` distinct keys (`kv`'s, `width` values a key, `CHUNK`
    /// apart), each with the candidates of its spans (`(key, first, past the last)`).
    #[inline(always)]
    pub fn note_chunk(&self, kv: &[i64], width: usize, n: usize, nd: usize, spans: &[(u16, u32, u32)]) {
        if self.noting.get() {
            let mut read = vec![0u64; nd];
            for &(d, lo, hi) in spans {
                if let Some(r) = read.get_mut(d as usize) {
                    *r += u64::from(hi - lo);
                }
            }
            self.note_keys(kv, width, n, nd, |d| read[d]);
        }
    }

    /// Where noting, a chunk's `nd` distinct keys (as `note_chunk`'s), key `d` having read `read(d)` candidates, and
    /// the `n - nd` rows that shared another row's key.
    #[inline(always)]
    pub fn note_keys(&self, kv: &[i64], width: usize, n: usize, nd: usize, read: impl Fn(usize) -> u64) {
        if self.noting.get() {
            self.note_keys_now(kv, width, n, nd, read);
        }
    }

    #[inline(never)]
    fn note_keys_now(&self, kv: &[i64], width: usize, n: usize, nd: usize, read: impl Fn(usize) -> u64) {
        let mut notes = self.notes.borrow_mut();
        let Some(notes) = notes.as_mut() else { return };
        let mut key = vec![0i64; width];
        for d in 0..nd {
            for (q, x) in key.iter_mut().enumerate() {
                *x = kv[q * CHUNK + d];
            }
            notes.key(&key, read(d));
        }
        notes.shared += n.saturating_sub(nd) as u64;
    }

    /// Where noting, one key looked up that read `read` candidates.
    #[inline(always)]
    pub fn note_key(&self, kv: &[i64], read: u64) {
        if self.noting.get()
            && let Some(notes) = self.notes.borrow_mut().as_mut()
        {
            notes.key(kv, read);
        }
    }

    /// Where noting, `n` rows answered by a key another row of their chunk looked up.
    #[inline(always)]
    pub fn note_shared(&self, n: u64) {
        if self.noting.get()
            && let Some(notes) = self.notes.borrow_mut().as_mut()
        {
            notes.shared += n;
        }
    }

    /// Counting each distinct key it looks up, too.
    pub fn counting(&self) {
        *self.keys.borrow_mut() = Some(Default::default());
    }

    /// `n` lookups that gave `walked` candidates, of which `found` held their keys.
    #[inline(always)]
    pub fn add(&self, n: u64, walked: u64, found: u64) {
        self.asks.set(self.asks.get() + n);
        self.walked.set(self.walked.get() + walked);
        self.found.set(self.found.get() + found);
    }

    /// Where counting, the keys of a chunk's `n` rows (`kv`'s, `width` values a row, `CHUNK` apart).
    #[inline(never)]
    pub fn keys_of(&self, kv: &[i64], width: usize, n: usize) {
        if let Some(k) = self.keys.borrow_mut().as_mut() {
            for j in 0..n {
                k.insert((0..width).map(|q| kv[q * CHUNK + j]).collect());
            }
        }
    }

    /// Where counting, one key.
    #[inline(always)]
    pub fn key(&self, kv: &[i64]) {
        if let Some(k) = self.keys.borrow_mut().as_mut() {
            k.insert(kv.to_vec());
        }
    }

    /// Its distinct keys, where counting.
    pub fn distinct(&self) -> Option<u64> {
        self.keys.borrow().as_ref().map(|k| k.len() as u64)
    }
}
/// Of `pairs` (each a chunk row's place in `c` and its match's place, read through `x`), those `prog` keeps (its
/// tests passed; a join's, its operations' last bit and its arithmetic made too), in order: `pairs` cut to them, its
/// passed counts added to `passed`. `exists`: a semi- or anti-join's, its tests only.
pub fn kept<X: At, const S: usize>(prog: &RowProg, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, x: &X, exists: bool, passed: &mut [u64]) {
    let mut put = 0;
    let mut at = 0;
    while at < pairs.len() {
        let m = (pairs.len() - at).min(BATCH);
        let mut keep = [0u64; BATCH / 64];
        {
            let r = Matches { c, pairs: &pairs[at..at + m], x };
            prog.tested(&r, m, &mut keep);
            if !exists {
                prog.filter(&r, m, &mut keep, passed);
            }
        }
        for j in 0..m {
            if keep[j / 64] >> (j % 64) & 1 != 0 {
                pairs[put] = pairs[at + j];
                put += 1;
            }
        }
        at += m;
    }
    pairs.truncate(put);
}

/// A join's matches `pairs` (as `kept`'s) given on as rows out, a full chunk `o` at a time: each its row's slots
/// `carry` and its binds (`plain`'s, each `(probe column, slot)`, else `prog`'s), a column at a time.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub fn give<X: At, N: Rest<S>, const S: usize>(carry: &[usize], plain: Option<&[(usize, usize)]>, prog: &RowProg, x: &X, c: &Chunk<S>, pairs: &[(u16, u32)], o: &mut Chunk<S>, next: &mut N) {
    let mut done = 0;
    while done < pairs.len() {
        let take = (CHUNK - o.n).min(pairs.len() - done);
        let (p, at) = (&pairs[done..done + take], o.n);
        // Matches of consecutive rows, one a row (a probe's fan-out of one over a run of live rows): each carried
        // column a copy of the run; else a gather. The test is one pass of compares and ands (a vector's).
        let r0 = p[0].0 as usize;
        let run = r0 + take <= CHUNK && p.iter().enumerate().fold(true, |ok, (i, &(r, _))| ok & (r as usize == r0 + i));
        for &k in carry {
            let (from, to) = (&c.cols[k], &mut o.cols[k][at..at + take]);
            if run {
                to.copy_from_slice(&from[r0..r0 + take]);
            } else {
                // A row's place is below `CHUNK`: masked, its load needs no bound's branch, so the loop unrolls.
                let from: &[i64; CHUNK] = from;
                for (v, &(r, _)) in to.iter_mut().zip(p) {
                    *v = from[r as usize & (CHUNK - 1)];
                }
            }
        }
        match plain {
            Some(binds) => {
                for &(col, slot) in binds {
                    for (v, &(_, pl)) in o.cols[slot][at..at + take].iter_mut().zip(p) {
                        *v = x.at(pl, col);
                    }
                }
            }
            None => {
                let m = Matches { c, pairs: p, x };
                let mut vals = [(0usize, 0i64); 16];
                for j in 0..take {
                    let mut n = 0;
                    prog.bind(&m, j, |slot: usize, v: i64| {
                        vals[n] = (slot, v);
                        n += 1;
                    });
                    for &(slot, v) in &vals[..n] {
                        o.cols[slot][at + j] = v;
                    }
                }
            }
        }
        o.n += take;
        done += take;
        if o.n == CHUNK {
            o.set_all_live(CHUNK);
            next.take(o);
            o.n = 0;
        }
    }
}

/// A batch of a probe's matches, as its row program reads them.
pub struct Matches<'m, X, const S: usize> {
    c: &'m Chunk<S>,
    pairs: &'m [(u16, u32)],
    x: &'m X,
}

impl<X: At, const S: usize> Rows for Matches<'_, X, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.pairs[j].0 as usize]
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.x.at(self.pairs[j].1, c)
    }
}

/// A view's rows as a site reads them (a view part's reader): a chunk's keys' matches looked up together,
/// a scan's rows of constant keys, each match's columns. The reader checks every key and test: its matches are the
/// view's. There is no lookup of one key: a part hands the reader its chunk's distinct keys at once, so the reader's
/// probe is one pass over them (its order's merge, its index's buckets a chunk at a time), never a walk a key.
pub trait ViewRead: Sealed {
    /// The rows of keys `0..n` (key `d`'s `q`th value at `kv[q * CHUNK + d]`, `n <= CHUNK`), looked up together:
    /// key `d`'s rows at `rows[from[d]..from[d + 1]]`, in the reader's order; only its first where `first`.
    ///
    /// # Safety
    ///
    /// The reader's rows are live (as it was made over them).
    unsafe fn find(&self, kv: &[i64], n: usize, first: bool, rows: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]);
    /// A scan's rows (its keys constants, `kv`), each given to `f` while it returns true.
    ///
    /// # Safety
    ///
    /// As `find`'s.
    unsafe fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool);
    /// Row `r`'s column `col` (one the setup's `cols` names).
    ///
    /// # Safety
    ///
    /// As `find`'s; `r` is a row it gave, its last `find`'s where its rows are a batch's.
    unsafe fn get(&self, r: u32, col: u32) -> i64;
    /// The rows of a chunk's `nd` keys, key by key in order, each given to `f` with its key's place while `f` returns
    /// true for that key (`kvs` as `find`'s `kv`, `nk` values a key): a witness's round of each key's next matches,
    /// stopped at a key's round's end, which `find` (a key's every row) cannot.
    ///
    /// # Safety
    ///
    /// As `find`'s.
    unsafe fn each_keys(&self, kvs: &[i64], nk: usize, nd: usize, f: impl FnMut(usize, u32) -> bool);
    /// Whether each of a chunk's `n` keys has a row: `kvs` as `each_keys`'s, `held[j]` key `j`'s (a semi- or
    /// anti-join's test, a chunk of keys at once; `nk` 0 asks whether the reader has a row at all).
    ///
    /// # Safety
    ///
    /// As `find`'s.
    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]);
}

/// No view: a class that reads none.
pub enum NoView {}

impl Sealed for NoView {}

impl ViewRead for NoView {
    unsafe fn find(&self, _: &[i64], _: usize, _: bool, _: &mut Vec<u32>, _: &mut [u32; CHUNK + 1]) {
        match *self {}
    }
    unsafe fn scan(&self, _: &[i64; 8], _: impl FnMut(u32) -> bool) {
        match *self {}
    }
    unsafe fn get(&self, _: u32, _: u32) -> i64 {
        match *self {}
    }
    unsafe fn each_keys(&self, _: &[i64], _: usize, _: usize, _: impl FnMut(usize, u32) -> bool) {
        match *self {}
    }
    unsafe fn exists_keys(&self, _: &[i64], _: usize, _: usize, _: &mut [bool]) {
        match *self {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chunk's lookups as noted (`Lookups::noting`): each distinct key (two columns, `CHUNK` apart) with the
    /// candidates its spans hold, then the rows that shared a key; nothing where not noting.
    #[test]
    fn a_chunks_lookups_are_noted_key_by_key_with_the_rows_that_shared_them() {
        let mut kv = vec![0i64; 2 * CHUNK];
        (kv[0], kv[CHUNK]) = (7, 70);
        (kv[1], kv[CHUNK + 1]) = (8, 80);
        // Key 0's candidates in two spans (3 and 2), key 1's in one (4); five rows asked them.
        let spans = [(0u16, 10u32, 13u32), (1, 20, 24), (0, 30, 32)];
        let quiet = Lookups::default();
        quiet.note_chunk(&kv, 2, 5, 2, &spans);
        assert_eq!(quiet.take_notes(), Notes::default(), "nothing noted where not noting");
        let l = Lookups::default();
        l.noting();
        l.note_chunk(&kv, 2, 5, 2, &spans);
        assert_eq!(l.take_notes(), Notes { width: 2, vals: vec![7, 70, 8, 80], read: vec![5, 4], shared: 3 });
        assert_eq!(l.take_notes(), Notes::default(), "taken once");
    }
}
