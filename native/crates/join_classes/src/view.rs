//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through the program's own reads (`ViewReader`: its index, a parent's
//! children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: each match's columns read once into a table, its row program a batch at a time, its rows out a column
//! at a time (`parts::kept`, `parts::give`).

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::parts::{Source, Step, Val, give, kept};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Src};
use rerail_ukl_rust::join_program::{Stage, ViewReader};

/// A stage's view as the device bound it: its record (its `v_*` fields set) and its indexes' relation's blocks.
#[derive(Clone, Copy)]
pub struct ViewIn<'a> {
    pub stage: &'a Stage,
    pub r: *const u8,
    pub rf: *const u8,
}

/// A view part's setup: its reader, its keys (their values a binding's), the view's columns its table holds (its row
/// program's columns their places), and its program (no tests: the reader's).
pub struct ViewSetup<'a, const S: usize> {
    reader: ViewReader<'a>,
    keys: Vec<Val>,
    cols: Vec<u32>,
    prog: RowProg,
    plain: Option<Vec<(usize, usize)>>,
    carry: Vec<usize>,
    out: core::cell::RefCell<Box<Chunk<S>>>,
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's matches' columns, a row a match (`cols.len()` wide).
    table: core::cell::RefCell<Vec<i64>>,
    /// Its matches (the first), and each passed count: the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl<'a, const S: usize> ViewSetup<'a, S> {
    /// A part of view `v`, its keys `keys` (in its record's order), the view's columns `cols` and its program `prog`
    /// over them (its tests dropped: the reader's), its rows carrying `carry`.
    ///
    /// # Safety
    ///
    /// `v`'s view and blocks are live while it is (`ViewReader::new`).
    pub unsafe fn new(v: ViewIn<'a>, keys: Vec<Val>, cols: Vec<usize>, mut prog: RowProg, carry: Vec<usize>) -> Self {
        prog.tests.clear();
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let passed = vec![0; 1 + prog.passed.len()];
        ViewSetup {
            // SAFETY: as this function's.
            reader: unsafe { ViewReader::new(v.stage, v.r, v.rf) },
            keys,
            cols: cols.into_iter().map(|c| c as u32).collect(),
            prog,
            plain,
            carry,
            out: core::cell::RefCell::new(out),
            pairs: Default::default(),
            table: Default::default(),
            passed: core::cell::RefCell::new(passed),
        }
    }

    fn kv(&self, c: &Chunk<S>, r: usize) -> [i64; 8] {
        let mut kv = [0i64; 8];
        for (x, k) in kv.iter_mut().zip(&self.keys) {
            *x = match *k {
                Val::Slot(s) => c.cols[s][r],
                Val::Const(v) => v,
            };
        }
        kv
    }

    /// The matches of `c`'s live rows, each its row's place and its match's row of `table` (its columns read once),
    /// in the rows' order; only each row's first where `first`.
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, table: &mut Vec<i64>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let kv = self.kv(c, r as usize);
            // SAFETY: the reader's view is live (`new`); its rows are those it gave.
            unsafe {
                self.reader.each(&kv, |row| {
                    pairs.push((r, (table.len() / self.cols.len().max(1)) as u32));
                    for &col in &self.cols {
                        table.push(self.reader.get(row, col));
                    }
                    if self.cols.is_empty() {
                        table.push(0);
                    }
                    !first
                });
            }
        }
    }

    fn width(&self) -> usize {
        self.cols.len().max(1)
    }

    /// Of `c`'s live rows, those with a match no longer live where `no`, else those with none.
    fn exists(&self, c: &mut Chunk<S>, no: bool) {
        let (mut pairs, mut table) = (self.pairs.borrow_mut(), self.table.borrow_mut());
        pairs.clear();
        table.clear();
        self.find(c, true, &mut pairs, &mut table);
        let mut found = [0u64; WORDS];
        for &(r, _) in pairs.iter() {
            found[r as usize / 64] |= 1u64 << (r % 64);
        }
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}

/// A join over a view: each live row's matches its program keeps, given on a full chunk at a time.
pub struct ViewJoin;

impl<const S: usize> Step<S> for ViewJoin {
    type Setup<'a> = ViewSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        let (mut pairs, mut table) = (s.pairs.borrow_mut(), s.table.borrow_mut());
        pairs.clear();
        table.clear();
        s.find(c, false, &mut pairs, &mut table);
        if s.plain.is_none() {
            kept(&s.prog, c, &mut pairs, &table, s.width(), false, &mut s.passed.borrow_mut());
        } else {
            s.passed.borrow_mut()[0] += pairs.len() as u64;
        }
        give(&s.carry, s.plain.as_deref(), &s.prog, &table, s.width(), c, &pairs, &mut s.out.borrow_mut(), next);
    }

    fn end<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S>, next: &mut N) {
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next(o);
            o.n = 0;
        }
    }
}

/// A semi-join over a view: rows with no match are no longer live.
pub struct ViewSemi;

impl<const S: usize> Step<S> for ViewSemi {
    type Setup<'a> = ViewSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti;

impl<const S: usize> Step<S> for ViewAnti {
    type Setup<'a> = ViewSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan;

impl<const S: usize> Source<S> for ViewScan {
    type Setup<'a> = ViewSetup<'a, S>;
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        let kv = s.kv(c, 0);
        let w = s.width();
        // A chunk's rows: their columns, a row a match (`table`), then the program over them.
        let mut table = s.table.borrow_mut();
        let mut pairs = s.pairs.borrow_mut();
        table.clear();
        let mut flush = |table: &mut Vec<i64>, pairs: &mut Vec<(u16, u32)>, c: &mut Chunk<S>| {
            let n = table.len() / w;
            if n == 0 {
                return;
            }
            pairs.clear();
            pairs.extend((0..n).map(|j| (0u16, j as u32)));
            let mut passed = s.passed.borrow_mut();
            if s.plain.is_none() {
                kept(&s.prog, c, pairs, table, w, false, &mut passed);
            } else {
                passed[0] += n as u64;
            }
            drop(passed);
            // Its rows out: the scan's binding has no slot of its own, so none is carried.
            let mut o = s.out.borrow_mut();
            give(&[], s.plain.as_deref(), &s.prog, table, w, c, pairs, &mut o, next);
            table.clear();
        };
        // SAFETY: the reader's view is live (`new`); its rows are those it gave.
        unsafe {
            s.reader.scan(&kv, |row| {
                for &col in &s.cols {
                    table.push(s.reader.get(row, col));
                }
                if s.cols.is_empty() {
                    table.push(0);
                }
                if table.len() == BATCH * w {
                    flush(&mut table, &mut pairs, c);
                }
                true
            });
        }
        flush(&mut table, &mut pairs, c);
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next(o);
            o.n = 0;
        }
    }
}
