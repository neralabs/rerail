//! A join class's scan, filter, map and pass parts (join class crates, step b):
//! a relation's rows read where they lie, a chunk at a time.

use rerail_join_chunk::{CHUNK, Chunk, WORDS};
use rerail_jp_chain::{Rest, Source, Step};
use rerail_jp_rowprog::{BATCH, Bind, Read, RowProg, Rows, Src};
use rerail_join_site::*;
use rerail_blocks::relation::Relation;

/// A relation's rows, its dead rows not live, through its row program (`prog`, its columns `cols` of the relation):
/// a chunk of its columns read where they lie, its tests and operations over them, its binds into their slots.
pub struct Scan<D: Site = Program>(core::marker::PhantomData<D>);
pub struct ScanSetup<'a, D: Site = Program> {
    pub rel: D::Rows<'a>,
    pub cols: Vec<usize>,
    pub prog: RowProg,
    /// Its plain binds, each `(relation column, slot)`, read straight into their slots (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// A chunk of its columns, a column of `CHUNK` each, where its program is not plain.
    scratch: core::cell::RefCell<Vec<i64>>,
    /// Its rows (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl<'a, D: Site> ScanSetup<'a, D> {
    /// A scan of `rel`'s rows (as its site holds them): its columns `cols` read, through its row program `prog`.
    pub fn over(rel: D::Rows<'a>, cols: Vec<usize>, prog: RowProg) -> Self {
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (cols[c], slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let scratch = if plain.is_some() { Vec::new() } else { vec![0; cols.len() * CHUNK] };
        let passed = vec![0; 1 + prog.passed.len()];
        ScanSetup { rel, cols, prog, plain, scratch: core::cell::RefCell::new(scratch), passed: core::cell::RefCell::new(passed) }
    }

    /// A scan of `rel`'s columns `binds`, each `(column, slot)`, and nothing else.
    pub fn binding_over(rel: D::Rows<'a>, binds: &[(usize, usize)]) -> Self {
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(i), doc: false }), slot)).collect(), ..RowProg::default() };
        ScanSetup::over(rel, binds.iter().map(|b| b.0).collect(), prog)
    }
}

impl<'a> ScanSetup<'a, Program> {
    /// `over` a relation in its block (the program's site).
    pub fn new(rel: &'a Relation, cols: Vec<usize>, prog: RowProg) -> Self {
        ScanSetup::over(rel, cols, prog)
    }

    /// `binding_over` a relation in its block.
    pub fn binding(rel: &'a Relation, binds: &[(usize, usize)]) -> Self {
        ScanSetup::binding_over(rel, binds)
    }
}

/// A chunk of a scan's rows, as its row program reads them.
struct Scanned<'m> {
    cols: &'m [i64],
}

impl Rows for Scanned<'_> {
    #[inline(always)]
    fn slot(&self, _j: usize, _k: usize) -> i64 {
        unreachable!("a scan's program reads no slot: none is bound before it")
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.cols[c * CHUNK + j]
    }
}

impl<const S: usize, D: Site> Source<S> for Scan<D> {
    type Setup<'a> = ScanSetup<'a, D>;
    #[inline(never)]
    fn each<N: Rest<S>>(s: &ScanSetup<'_, D>, c: &mut Chunk<S>, next: &mut N) {
        let rows = &s.rel;
        let n = rows.len();
        let mut scratch = s.scratch.borrow_mut();
        let mut at = 0usize;
        while at < n {
            let len = (n - at).min(CHUNK);
            match &s.plain {
                Some(binds) => {
                    for &(col, slot) in binds {
                        rows.read_range(col, at as u32, &mut c.cols[slot][..len]);
                    }
                }
                None => {
                    for (i, &col) in s.cols.iter().enumerate() {
                        rows.read_range(col, at as u32, &mut scratch[i * CHUNK..i * CHUNK + len]);
                    }
                }
            }
            c.set_all_live(len);
            // Its dead rows' bits, a word at a time (`at` is a multiple of 64: CHUNK is).
            let first = at / 64;
            for k in 0..len.div_ceil(64).min(WORDS) {
                c.live[k] &= !rows.dead_word(first + k);
            }
            if s.plain.is_none() {
                let r = Scanned { cols: &scratch };
                let mut keep = [0u64; BATCH / 64];
                s.prog.tested(&r, len, &mut keep);
                for (k, l) in keep.iter_mut().zip(&c.live) {
                    *k &= l;
                }
                s.prog.filter(&r, len, &mut keep, &mut s.passed.borrow_mut());
                c.live = keep;
                for k in 0..len.div_ceil(64) {
                    let mut w = keep[k];
                    while w != 0 {
                        let j = k * 64 + w.trailing_zeros() as usize;
                        s.prog.bind(&r, j, |slot, v| c.cols[slot][j] = v);
                        w &= w - 1;
                    }
                }
            } else {
                s.passed.borrow_mut()[0] += c.live_count() as u64;
            }
            next.take(c);
            at += len;
        }
    }
}

/// A filter's row program over a chunk's live rows (the program's `FILTER` stage: its one candidate each binding,
/// its columns the binding's slots): its operations' last bit, its arithmetic made, its binds into their slots.
pub struct Filter;
pub struct FilterSetup {
    pub prog: RowProg,
    /// Its rows in (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl FilterSetup {
    pub fn new(prog: RowProg) -> Self {
        let passed = vec![0; 1 + prog.passed.len()];
        FilterSetup { prog, passed: core::cell::RefCell::new(passed) }
    }
}

/// A chunk's live rows, as a filter's program reads them: match `j` its `j`th live row.
struct Live<'m, const S: usize> {
    c: &'m Chunk<S>,
    at: &'m [u16],
}

impl<const S: usize> Rows for Live<'_, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.at[j] as usize]
    }
    #[inline(always)]
    fn col(&self, _j: usize, _c: usize) -> i64 {
        unreachable!("a filter reads no relation's column")
    }
}

impl<const S: usize> Step<S> for Filter {
    type Setup<'a> = FilterSetup;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &FilterSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut keep = [0u64; BATCH / 64];
        rerail_jp_rowprog::set_first(&mut keep, n);
        let mut binds = [(0usize, 0i64); 16];
        {
            let r = Live { c, at: &at[..n] };
            s.prog.filter(&r, n, &mut keep, &mut s.passed.borrow_mut());
        }
        // Its live rows less those it drops; its binds of those it keeps, in place.
        let mut live = [0u64; WORDS];
        for j in 0..n {
            if keep[j / 64] >> (j % 64) & 1 == 0 {
                continue;
            }
            let row = at[j] as usize;
            live[row / 64] |= 1 << (row % 64);
            if !s.prog.binds.is_empty() {
                let mut m = 0;
                s.prog.bind(&Live { c, at: &at[..n] }, j, |slot, v| {
                    binds[m] = (slot, v);
                    m += 1;
                });
                for &(slot, v) in &binds[..m] {
                    c.cols[slot][row] = v;
                }
            }
        }
        c.live = live;
        next.take(c);
    }
}

/// A map of a chunk's rows (the program's `stage_map_range`): each bind's slot a column of its own or a constant
/// (`doc`: its document, `docs`), over every row.
pub struct Map;
pub struct MapSetup {
    pub binds: Vec<(rerail_jp_rowprog::Read, usize)>,
    /// A based cell's document, where its rule's chunk has cells (`rowprog::Docs`).
    pub docs: Option<rerail_jp_rowprog::Docs>,
}

impl<const S: usize> Step<S> for Map {
    type Setup<'a> = MapSetup;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &MapSetup, c: &mut Chunk<S>, next: &mut N) {
        let n = c.n;
        let doc = |v: i64| rerail_jp_rowprog::doc_of(s.docs.as_ref(), v);
        for &(x, slot) in &s.binds {
            match x.src {
                Src::Const(v) => c.cols[slot][..n].fill(if x.doc { doc(v) } else { v }),
                Src::Slot(k) if k == slot => {
                    if x.doc {
                        c.cols[slot][..n].iter_mut().for_each(|v| *v = doc(*v));
                    }
                }
                Src::Slot(k) => {
                    let (from, to) = if k < slot {
                        let (a, b) = c.cols.split_at_mut(slot);
                        (&a[k], &mut b[0])
                    } else {
                        let (a, b) = c.cols.split_at_mut(k);
                        (&b[0], &mut a[slot])
                    };
                    for (t, &f) in to[..n].iter_mut().zip(&from[..n]) {
                        *t = if x.doc { doc(f) } else { f };
                    }
                }
                Src::Col(_) => unreachable!("a map reads no relation's column"),
            }
        }
        next.take(c);
    }
}

/// A stage that does nothing to its rows (a step the plan covers with another's).
pub struct Pass;

impl<const S: usize> Step<S> for Pass {
    type Setup<'a> = ();
    #[inline(never)]
    fn run<N: Rest<S>>(_s: &(), c: &mut Chunk<S>, next: &mut N) {
        next.take(c);
    }
}
