//! A stage's row program over its matches (the program's `St::matches`, `defined`, `eval` and `write_binds`): its
//! tests of the matched row's columns, its checked arithmetic, its operations' bits, its passed counts and its binds,
//! each a pass over a batch of matches, one value a match a lane (so a compare is a vector's).
//!
//! A match is a binding (its chunk's row) and a row of the probed relation (its place in the stage's `Table`, or a
//! scan's chunk); `Rows` reads the two.

/// A value a stage reads of a match: a column of its relation's row (the column's place in the stage's table), a slot
/// of its binding, or a constant; `doc` its top half (a node id's document).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Col(usize),
    Slot(usize),
    Const(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Read {
    pub src: Src,
    pub doc: bool,
}

/// A stage's range of a column of its row (the program's `St::in_range`): its place in the table, and each end's
/// value and whether it is in the range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub col: usize,
    pub lo: Option<(Read, bool)>,
    pub hi: Option<(Read, bool)>,
}

impl Range {
    /// Whether an end is a slot's value.
    pub fn reads_slots(&self) -> bool {
        [self.lo, self.hi].iter().flatten().any(|(r, _)| matches!(r.src, Src::Slot(_)))
    }
}

/// A bind of a match into a slot: a column of its row, a read (`col_kind`'s or `par_kind`'s), or arithmetic `j`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bind {
    Read(Read),
    Arith(usize),
}

use crate::few::Few;
use rerail_ukl_rust::join_program::Stage;
use rerail_ukl_rust::join_program::rec::{BIND_ARITH, BIND_COLUMN, BIND_PARAM, CONST, NONE, RIGHT};

/// The most matches a pass takes.
pub const BATCH: usize = crate::chunk::CHUNK;

/// The relation columns a row program places at most (`RowProg::at`): a record's columns' indexes below it.
pub const RCOLS: usize = 32;
/// The slots a run presets at most (`Preset`).
pub const PRESET: usize = 16;

/// The values a run presets for some slots (a binding's, given before its chunks: setfix's): a program's read of one
/// reads its value, not a chunk's column. Its run writes it before each binding's chunks; its parts' programs read it
/// as they read their records, where it lies.
#[derive(Default)]
pub struct Preset {
    v: [core::cell::Cell<Option<i64>>; PRESET],
}

impl Preset {
    /// Slot `s` preset to `v` (none: read from the chunk).
    pub fn set(&self, s: usize, v: Option<i64>) {
        if let Some(c) = self.v.get(s) {
            c.set(v);
        }
    }

    #[inline(always)]
    pub fn get(&self, s: usize) -> Option<i64> {
        self.v.get(s).and_then(core::cell::Cell::get)
    }
}

/// A record of no program: no tests, operations, outputs, passed counts or binds (`RowProg::default`'s).
struct Empty(Stage);
// SAFETY: its pointers are null and it is never written.
unsafe impl Sync for Empty {}
static EMPTY: Empty = Empty({
    // SAFETY: a record is plain integers and pointers: all zeros is one (of no tests, operations or binds).
    let mut s: Stage = unsafe { core::mem::zeroed() };
    s.last = NONE;
    s
});

/// A stage's row program: its record, read where it lies (its tests, range, columns, parameters, operations,
/// arithmetic, outputs, passed counts and binds), each of the relation's columns it reads at its place in the part's
/// table (`at`: its keys' first, then the columns the part reads), and each slot a run presets read as its value
/// (`preset`). Nothing of the record is copied: a field is read where it is used, once a pass (a batch of matches).
#[derive(Clone, Copy)]
pub struct RowProg<'a> {
    rec: &'a Stage,
    at: [u8; RCOLS],
    /// Whether its record's column tests are its own (a view part's are its reader's).
    tested: bool,
    /// The range a row's column must lie in (`Stage::rng`), its ends' values decoded (a key's, past its keys).
    range: Option<Range>,
    /// A bind past its record's: a table place's value into a slot (a level's pairs' group, setfix's).
    extra: Option<(u8, u8)>,
    preset: Option<&'a Preset>,
}

impl Default for RowProg<'_> {
    fn default() -> Self {
        RowProg { rec: &EMPTY.0, at: [0; RCOLS], tested: false, range: None, extra: None, preset: None }
    }
}

impl core::fmt::Debug for RowProg<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RowProg").field("tests", &self.ntests()).field("ops", &self.ops().len()).field("binds", &self.binds().len()).finish()
    }
}

/// What a pass reads of its matches: match `j`'s binding's slot `k`, and its row's table column `c`.
pub trait Rows {
    fn slot(&self, j: usize, k: usize) -> i64;
    fn col(&self, j: usize, c: usize) -> i64;
}

#[inline(always)]
fn lane_of(v: i64, w: u32) -> i64 {
    match w {
        16 => v as i16 as i64,
        32 => v as i32 as i64,
        _ => v,
    }
}

/// A program's binds decoded for a pass (`RowProg::binds`): each its value and its slot, one more than a record's.
pub type Binds = Few<(Bind, usize), 17>;

impl<'a> RowProg<'a> {
    /// The program of record `rec`, its relation's columns at their places `at` (each read column's), its tests its
    /// own where `tested`, its range `range` (decoded by its builder, `class::row_prog`, which checked every field).
    pub fn of(rec: &'a Stage, at: [u8; RCOLS], tested: bool, range: Option<Range>) -> Self {
        RowProg { rec, at, tested, range, extra: None, preset: None }
    }

    /// It, each slot `p` presets read as its value.
    pub fn with_preset(mut self, p: &'a Preset) -> Self {
        self.preset = Some(p);
        self
    }

    /// It, binding table place `place`'s value into `slot` after its record's binds.
    pub fn with_extra(mut self, place: usize, slot: usize) -> Self {
        self.extra = Some((place as u8, slot as u8));
        self
    }

    /// It without its column tests (a view part's: its reader tests them).
    pub fn untested(mut self) -> Self {
        self.tested = false;
        self
    }

    /// Its column tests' count.
    #[inline(always)]
    pub fn ntests(&self) -> usize {
        if self.tested { self.rec.ntests.min(8) as usize } else { 0 }
    }

    /// Its range.
    #[inline(always)]
    pub fn range(&self) -> Option<&Range> {
        self.range.as_ref()
    }

    /// Its operations (`ops`): bit x of a match's value is operation x's.
    #[inline(always)]
    pub fn ops(&self) -> &'a [[u32; 4]] {
        &self.rec.ops[..self.rec.nops.min(64) as usize]
    }

    /// The bit a row out needs (`outputs[last]`).
    #[inline(always)]
    pub fn last(&self) -> Option<u32> {
        (self.rec.last != NONE).then(|| self.rec.outputs[self.rec.last as usize & 15])
    }

    /// Its passed counts' count, and count `q`'s bit (`outputs[passed[q]]`, none: every defined).
    #[inline(always)]
    pub fn npassed(&self) -> usize {
        self.rec.npassed.min(16) as usize
    }

    #[inline(always)]
    fn passed_bit(&self, q: usize) -> Option<u32> {
        let p = self.rec.passed[q];
        (p != NONE).then(|| self.rec.outputs[p as usize & 15])
    }

    #[inline(always)]
    fn slot_read(&self, s: u32, doc: bool) -> Read {
        match self.preset.and_then(|p| p.get(s as usize)) {
            Some(v) => Read { src: Src::Const(v), doc },
            None => Read { src: Src::Slot(s as usize), doc },
        }
    }

    /// Its record's column `k` (`col_kind`, `col_idx`, `col_doc`): a relation's column at its place, or a slot.
    #[inline(always)]
    pub fn col(&self, k: usize) -> Read {
        let (r, doc) = (self.rec, self.rec.col_doc[k] != 0);
        if r.col_kind[k] == RIGHT { Read { src: Src::Col(self.at[r.col_idx[k] as usize & (RCOLS - 1)] as usize), doc } } else { self.slot_read(r.col_idx[k], doc) }
    }

    /// Its record's parameter `k` (`par_*`): a constant, or a slot.
    #[inline(always)]
    pub fn par(&self, k: usize) -> Read {
        let (r, doc) = (self.rec, self.rec.par_doc[k] != 0);
        if r.par_kind[k] == CONST { Read { src: Src::Const(r.par_const[k]), doc } } else { self.slot_read(r.par_slot[k], doc) }
    }

    /// Its binds, each its value and its slot (`bind_*`, then its extra), decoded for a pass.
    #[inline(always)]
    pub fn binds(&self) -> Binds {
        let r = self.rec;
        let mut b: Binds = (0..r.nbinds.min(16) as usize)
            .map(|k| {
                let i = r.bind_idx[k] as usize;
                let v = match r.bind_kind[k] {
                    BIND_COLUMN => Bind::Read(self.col(i)),
                    BIND_PARAM => Bind::Read(self.par(i)),
                    BIND_ARITH => Bind::Arith(i),
                    _ => Bind::Read(Read { src: Src::Col(self.at[i & (RCOLS - 1)] as usize), doc: false }),
                };
                (v, r.bind_slot[k] as usize)
            })
            .collect();
        if let Some((p, s)) = self.extra {
            b.push((Bind::Read(Read { src: Src::Col(p as usize), doc: false }), s as usize));
        }
        b
    }

    /// Whether it has nothing but binds of its relation's columns.
    pub fn is_plain(&self) -> bool {
        self.ntests() == 0 && self.range.is_none() && self.ops().is_empty() && self.last().is_none() && self.npassed() == 0 && self.binds().iter().all(|b| matches!(b.0, Bind::Read(Read { src: Src::Col(_), doc: false })))
    }

    /// Whether a bind is arithmetic (a match it cannot make is no row out: `defined`).
    fn has_arith(&self) -> bool {
        self.rec.bind_kind[..self.rec.nbinds.min(16) as usize].contains(&BIND_ARITH)
    }

    #[inline(always)]
    fn read<R: Rows>(r: &R, x: Read, j: usize) -> i64 {
        let v = match x.src {
            Src::Col(c) => r.col(j, c),
            Src::Slot(k) => r.slot(j, k),
            Src::Const(v) => v,
        };
        if x.doc { v >> 32 } else { v }
    }

    /// Of `m` matches, those whose rows pass its tests, a bit each (`matches`'s tests), into `keep`.
    #[inline(always)]
    pub fn tested<R: Rows>(&self, r: &R, m: usize, keep: &mut [u64; BATCH / 64]) {
        set_first(keep, m);
        for t in 0..self.ntests() {
            let (a, b) = (self.at[self.rec.test_a[t] as usize & (RCOLS - 1)] as usize, self.at[self.rec.test_b[t] as usize & (RCOLS - 1)] as usize);
            for (k, w) in keep[..m.div_ceil(64)].iter_mut().enumerate() {
                let mut bits = 0u64;
                for i in 0..64.min(m - k * 64) {
                    let j = k * 64 + i;
                    bits |= ((r.col(j, a) == r.col(j, b)) as u64) << i;
                }
                *w &= bits;
            }
        }
        if let Some(g) = self.range {
            for (k, w) in keep[..m.div_ceil(64)].iter_mut().enumerate() {
                let mut bits = 0u64;
                for i in 0..64.min(m - k * 64) {
                    let j = k * 64 + i;
                    let x = r.col(j, g.col);
                    let lo = g.lo.is_none_or(|(a, eq)| {
                        let a = Self::read(r, a, j);
                        if eq { x >= a } else { x > a }
                    });
                    let hi = g.hi.is_none_or(|(b, eq)| {
                        let b = Self::read(r, b, j);
                        if eq { x <= b } else { x < b }
                    });
                    bits |= ((lo && hi) as u64) << i;
                }
                *w &= bits;
            }
        }
    }

    /// Arithmetic `a` of match `j`, as the CPU's checked arithmetic gives it: none on an overflow or a zero divisor.
    #[inline(always)]
    fn arith_of<R: Rows>(&self, r: &R, a: usize, j: usize) -> Option<i64> {
        let a = &self.rec.arith[a & 7];
        let side = |par: bool, i: u32| Self::read(r, if par { self.par(i as usize & 15) } else { self.col(i as usize & 15) }, j);
        let (x, y) = (side(a[3] & 1 != 0, a[1]), side(a[3] & 2 != 0, a[2]));
        match a[0] {
            0 => x.checked_add(y),
            1 => x.checked_sub(y),
            2 => x.checked_mul(y),
            3 => x.checked_div(y),
            4 => x.checked_rem(y),
            5 => Some(x.max(y)),
            _ => Some(x.min(y)),
        }
    }

    /// Of the matches `keep` holds (its tests passed), those that are rows out: each one's operations' value (`v`,
    /// a lane a match, an operation a pass), its arithmetic made (`defined`), its passed counts added to `passed`
    /// (the first the matches', `p0`), and its last bit. `keep` is then its rows out.
    #[inline(always)]
    pub fn filter<R: Rows>(&self, r: &R, m: usize, keep: &mut [u64; BATCH / 64], passed: &mut [u64]) {
        let words = m.div_ceil(64);
        passed[0] += keep[..words].iter().map(|w| u64::from(w.count_ones())).sum::<u64>();
        if self.has_arith() {
            let arith: Few<usize, 16> = self.binds().iter().filter_map(|b| if let Bind::Arith(a) = b.0 { Some(a) } else { None }).collect();
            for (k, w) in keep[..words].iter_mut().enumerate() {
                let mut ok = 0u64;
                for i in 0..64.min(m - k * 64) {
                    let j = k * 64 + i;
                    let made = arith.iter().all(|&a| self.arith_of(r, a, j).is_some());
                    ok |= (made as u64) << i;
                }
                *w &= ok;
            }
        }
        let (ops, last, np) = (self.ops(), self.last(), self.npassed());
        if ops.is_empty() && (0..np).all(|q| self.passed_bit(q).is_none()) && last.is_none() {
            let n: u64 = keep[..words].iter().map(|w| u64::from(w.count_ones())).sum();
            for p in &mut passed[1..=np] {
                *p += n;
            }
            return;
        }
        // Each operation's columns, decoded once (a pass's).
        let sides: Few<(Read, Read), 64> = ops
            .iter()
            .map(|o| if o[0] == 0 { (self.col(o[1] as usize & 15), if o[2] & 0x8000_0000 != 0 { self.par((o[2] & 0xffff) as usize & 15) } else { self.col(o[2] as usize & 15) }) } else { (Read { src: Src::Const(0), doc: false }, Read { src: Src::Const(0), doc: false }) })
            .collect();
        // A word of matches at a time: each operation's bit of each of them (a pass an operation, its compare a lane
        // a match), then their passed counts and their last bits.
        for (k, kw) in keep[..words].iter_mut().enumerate() {
            let n = 64.min(m - k * 64);
            let mut v = [0u64; 64];
            for (x, o) in ops.iter().enumerate() {
                if o[0] == 0 {
                    let w = (o[3] >> 8) & 255;
                    let (left, right) = sides[x];
                    let cmp = o[3] & 255;
                    for (i, vi) in v[..n].iter_mut().enumerate() {
                        let (a, c) = (lane_of(Self::read(r, left, k * 64 + i), w), lane_of(Self::read(r, right, k * 64 + i), w));
                        let b = match cmp {
                            0 => a == c,
                            1 => a != c,
                            2 => a < c,
                            _ => a <= c,
                        };
                        *vi |= (b as u64) << x;
                    }
                } else {
                    let (op, p, q) = (o[0], o[1] & 63, o[2] & 63);
                    for vi in &mut v[..n] {
                        let (bp, bq) = ((*vi >> p) & 1, (*vi >> q) & 1);
                        let b = match op {
                            1 => (o[1] != 0) as u64,
                            2 => (bp == 0) as u64,
                            3 => bp & bq,
                            4 => bp | bq,
                            5 => bp ^ bq,
                            _ => bp & !bq & 1,
                        };
                        *vi |= b << x;
                    }
                }
            }
            let bits = |bit: Option<u32>| -> u64 {
                let Some(b) = bit else { return !0 };
                v[..n].iter().enumerate().fold(0u64, |out, (i, vi)| out | ((vi >> (b & 63)) & 1) << i)
            };
            for q in 0..np {
                passed[1 + q] += u64::from((*kw & bits(self.passed_bit(q))).count_ones());
            }
            *kw &= bits(last);
        }
    }

    /// Match `j`'s binds (`binds`, decoded for its pass), each its slot's value, given to `put`.
    #[inline(always)]
    pub fn bind<R: Rows>(&self, binds: &[(Bind, usize)], r: &R, j: usize, mut put: impl FnMut(usize, i64)) {
        for &(b, slot) in binds {
            let v = match b {
                Bind::Read(x) => Self::read(r, x, j),
                Bind::Arith(a) => self.arith_of(r, a, j).unwrap_or(0),
            };
            put(slot, v);
        }
    }
}

/// A record of binds and column tests alone (a site's atom of no fused program, a test's): each bind `(relation
/// column, slot)` its column as it is (`BIND_RIGHT`), each test a pair of relation columns.
pub fn plain_record(binds: &[(usize, usize)], tests: &[(usize, usize)]) -> Stage {
    // SAFETY: a record is plain integers and pointers: all zeros is one (of no tests, operations or binds).
    let mut d: Stage = unsafe { core::mem::zeroed() };
    d.last = NONE;
    for (k, &(c, s)) in binds.iter().enumerate().take(16) {
        d.bind_kind[k] = rerail_ukl_rust::join_program::rec::BIND_RIGHT;
        d.bind_idx[k] = c as u32;
        d.bind_slot[k] = s as u32;
    }
    d.nbinds = binds.len().min(16) as u32;
    for (k, &(a, b)) in tests.iter().enumerate().take(8) {
        d.test_a[k] = a as u32;
        d.test_b[k] = b as u32;
    }
    d.ntests = tests.len().min(8) as u32;
    d
}

/// Bits `[0, m)` of `keep` set, the rest clear.
#[inline(always)]
pub fn set_first(keep: &mut [u64; BATCH / 64], m: usize) {
    let full = m / 64;
    keep[..full].fill(!0);
    if full < keep.len() {
        keep[full] = if m % 64 == 0 { 0 } else { (1u64 << (m % 64)) - 1 };
        keep[full + 1..].fill(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Matches of column 0's values 0..m and slot 0's value `s` each.
    struct Ten {
        s: i64,
    }

    impl Rows for Ten {
        fn slot(&self, _j: usize, _k: usize) -> i64 {
            self.s
        }
        fn col(&self, j: usize, _c: usize) -> i64 {
            j as i64
        }
    }

    fn kept(p: &RowProg, r: &Ten, m: usize) -> Vec<usize> {
        let mut keep = [0u64; BATCH / 64];
        p.tested(r, m, &mut keep);
        (0..m).filter(|&j| keep[j / 64] >> (j % 64) & 1 == 1).collect()
    }

    /// A stage's range (the program's `in_range`): a row's column within its ends, each in or out, a constant or a
    /// slot's value; none, every row.
    #[test]
    fn a_range_keeps_the_rows_its_ends_hold() {
        let r = Ten { s: 7 };
        let end = |src, inc| Some((Read { src, doc: false }, inc));
        let with = |lo, hi| RowProg { range: Some(Range { col: 0, lo, hi }), ..RowProg::default() };
        assert_eq!(kept(&RowProg::default(), &r, 10), (0..10).collect::<Vec<_>>(), "no range: every row");
        assert_eq!(kept(&with(None, end(Src::Const(3), false)), &r, 10), vec![0, 1, 2], "below 3");
        assert_eq!(kept(&with(None, end(Src::Const(3), true)), &r, 10), vec![0, 1, 2, 3], "at most 3");
        assert_eq!(kept(&with(end(Src::Const(3), false), end(Src::Slot(0), true)), &r, 10), vec![4, 5, 6, 7], "past 3, at most the slot's 7");
        assert_eq!(kept(&with(end(Src::Slot(0), true), None), &r, 200), (7..200).collect::<Vec<_>>(), "from the slot's 7, past a word of matches");
        assert!(with(None, end(Src::Slot(0), true)).range.unwrap().reads_slots() && !with(None, end(Src::Const(1), true)).range.unwrap().reads_slots());
    }
}
