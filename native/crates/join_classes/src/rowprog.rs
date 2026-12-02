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

/// The most matches a pass takes.
pub const BATCH: usize = crate::chunk::CHUNK;

/// A stage's row program, set up from its record: what of a match its program reads. Empty (`is_empty`), its matches
/// are its rows out and its binds its relation's columns.
#[derive(Clone, Debug, Default)]
pub struct RowProg {
    /// Column pairs of the row that must be equal (`test_a`, `test_b`).
    pub tests: Vec<(usize, usize)>,
    /// The range a row's column must lie in (`Stage::rng`), tested with the column pairs.
    pub range: Option<Range>,
    /// The record's columns (`col_kind`, `col_idx`, `col_doc`) and parameters (`par_*`).
    pub cols: Vec<Read>,
    pub pars: Vec<Read>,
    /// Its operations (`ops`): bit x of a match's value is operation x's.
    pub ops: Vec<[u32; 4]>,
    /// Its arithmetic (`arith`: op, x, y, which of them are parameters).
    pub arith: Vec<[u32; 4]>,
    /// The bit a row out needs (`outputs[last]`), and each passed count's (`outputs[passed[q]]`, none: every defined).
    pub last: Option<u32>,
    pub passed: Vec<Option<u32>>,
    /// Its binds, each into its slot.
    pub binds: Vec<(Bind, usize)>,
    /// The document its `doc` reads read (`Docs`).
    pub docs: Docs,
}

/// The document of a location value, as a `doc` read reads it: a node's located id's key (its top half, `None`), or
/// the site's, which knows the cells of the chunk the rule is made in (decision 0724 §9: a based cell's document is
/// its page's, as setfix's `JoinRule::document` reads it). Read as the top half alone, every based cell's document
/// was 0: `docof($f) < $d` passed nodes the walk refused.
#[derive(Clone, Default)]
pub struct Docs(pub Option<std::sync::Arc<dyn Fn(i64) -> i64 + Send + Sync>>);

impl Docs {
    /// The document of `v`.
    #[inline(always)]
    pub fn of(&self, v: i64) -> i64 {
        match &self.0 {
            Some(f) => f(v),
            None => v >> 32,
        }
    }
}

impl std::fmt::Debug for Docs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Docs(the site's)" } else { "Docs(top half)" })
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

impl RowProg {
    /// Whether it has nothing but binds of its relation's columns.
    pub fn is_plain(&self) -> bool {
        self.tests.is_empty() && self.range.is_none() && self.ops.is_empty() && self.last.is_none() && self.passed.is_empty() && self.binds.iter().all(|b| matches!(b.0, Bind::Read(Read { src: Src::Col(_), doc: false })))
    }

    /// Whether a bind is arithmetic (a match it cannot make is no row out: `defined`).
    fn has_arith(&self) -> bool {
        self.binds.iter().any(|b| matches!(b.0, Bind::Arith(_)))
    }

    /// Whether it keeps fewer matches than its tests do (`filter`): an operation's last bit, or arithmetic that may
    /// make no value. A semi-join's match must pass it too (`ProbeSetup::exists`: a probe past the tail, its filters
    /// fused, made a semi-join).
    pub fn filters(&self) -> bool {
        self.last.is_some() || self.has_arith()
    }

    #[inline(always)]
    fn read<R: Rows>(&self, r: &R, x: Read, j: usize) -> i64 {
        let v = match x.src {
            Src::Col(c) => r.col(j, c),
            Src::Slot(k) => r.slot(j, k),
            Src::Const(v) => v,
        };
        if x.doc { self.docs.of(v) } else { v }
    }

    /// Of `m` matches, those whose rows pass its tests, a bit each (`matches`'s tests), into `keep`.
    #[inline(always)]
    pub fn tested<R: Rows>(&self, r: &R, m: usize, keep: &mut [u64; BATCH / 64]) {
        set_first(keep, m);
        for &(a, b) in &self.tests {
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
                        let a = self.read(r, a, j);
                        if eq { x >= a } else { x > a }
                    });
                    let hi = g.hi.is_none_or(|(b, eq)| {
                        let b = self.read(r, b, j);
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
        let a = &self.arith[a];
        let side = |par: bool, i: u32| self.read(r, if par { self.pars[i as usize] } else { self.cols[i as usize] }, j);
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
            for (k, w) in keep[..words].iter_mut().enumerate() {
                let mut ok = 0u64;
                for i in 0..64.min(m - k * 64) {
                    let j = k * 64 + i;
                    let made = self.binds.iter().all(|b| !matches!(b.0, Bind::Arith(a) if self.arith_of(r, a, j).is_none()));
                    ok |= (made as u64) << i;
                }
                *w &= ok;
            }
        }
        if self.ops.is_empty() && self.passed.iter().all(Option::is_none) && self.last.is_none() {
            let n: u64 = keep[..words].iter().map(|w| u64::from(w.count_ones())).sum();
            for p in &mut passed[1..=self.passed.len()] {
                *p += n;
            }
            return;
        }
        // A word of matches at a time: each operation's bit of each of them (a pass an operation, its compare a lane
        // a match), then their passed counts and their last bits.
        for k in 0..words {
            let n = 64.min(m - k * 64);
            let mut v = [0u64; 64];
            for (x, o) in self.ops.iter().enumerate() {
                if o[0] == 0 {
                    let w = (o[3] >> 8) & 255;
                    let left = self.cols[o[1] as usize];
                    let right = if o[2] & 0x8000_0000 != 0 { self.pars[(o[2] & 0xffff) as usize] } else { self.cols[o[2] as usize] };
                    let cmp = o[3] & 255;
                    for (i, vi) in v[..n].iter_mut().enumerate() {
                        let (a, c) = (lane_of(self.read(r, left, k * 64 + i), w), lane_of(self.read(r, right, k * 64 + i), w));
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
            for (q, &bit) in self.passed.iter().enumerate() {
                passed[1 + q] += u64::from((keep[k] & bits(bit)).count_ones());
            }
            keep[k] &= bits(self.last);
        }
    }

    /// Match `j`'s binds, each its slot's value, given to `put`.
    #[inline(always)]
    pub fn bind<R: Rows>(&self, r: &R, j: usize, mut put: impl FnMut(usize, i64)) {
        for &(b, slot) in &self.binds {
            let v = match b {
                Bind::Read(x) => self.read(r, x, j),
                Bind::Arith(a) => self.arith_of(r, a, j).unwrap_or(0),
            };
            put(slot, v);
        }
    }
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
