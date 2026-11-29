//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through the program's own reads (`StageReader`: its index, a parent's
//! children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: each match's columns read once into a table, its row program a batch at a time, its rows out a column
//! at a time (`parts::kept`, `parts::give`).

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::parts::{Flat, Program, Site, Source, Step, Val, give, kept};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Src};
use crate::text::Texts;
use rerail_ukl_rust::join_program::{Stage, StageReader};

/// A stage as the device bound it to what it reads: its record (its relation's descriptor, its `v_*` fields set) and
/// the blocks its relation lies in.
#[derive(Clone, Copy)]
pub struct BoundStage<'a> {
    pub stage: &'a Stage,
    pub r: *const u8,
    pub rf: *const u8,
}

/// A view's rows as a site reads them (a view part's reader, `Site::View`): a binding's matches of its keys, a scan's
/// rows of constant keys, each match's columns. The reader checks every key and test: its matches are the view's.
pub trait ViewRead {
    /// The rows of keys `kv` (the record's keys' values, in its order), each given to `f` while it returns true.
    ///
    /// # Safety
    ///
    /// The reader's rows are live (as it was made over them).
    unsafe fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool);
    /// A scan's rows (its keys constants, `kv`), each given to `f` while it returns true.
    ///
    /// # Safety
    ///
    /// As `each`'s.
    unsafe fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool);
    /// Row `r`'s column `col` (one the setup's `cols` names).
    ///
    /// # Safety
    ///
    /// As `each`'s; `r` is a row it gave.
    unsafe fn get(&self, r: u32, col: u32) -> i64;
    /// Whether keys `kv` have a row (a semi- or anti-join's test).
    ///
    /// # Safety
    ///
    /// As `each`'s.
    unsafe fn exists(&self, kv: &[i64; 8]) -> bool;
}

impl ViewRead for StageReader<'_> {
    #[inline(always)]
    unsafe fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        // SAFETY: as this function's.
        unsafe { StageReader::each(self, kv, f) }
    }
    #[inline(always)]
    unsafe fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        // SAFETY: as this function's.
        unsafe { StageReader::scan(self, kv, f) }
    }
    #[inline(always)]
    unsafe fn get(&self, r: u32, col: u32) -> i64 {
        // SAFETY: as this function's.
        unsafe { StageReader::get(self, r, col) }
    }
    #[inline(always)]
    unsafe fn exists(&self, kv: &[i64; 8]) -> bool {
        // SAFETY: as this function's.
        unsafe { StageReader::exists(self, kv) }
    }
}

/// A view part's setup: its reader (its site's, `Site::View`), its keys (their values a binding's), the view's
/// columns its table holds (its row program's columns their places), and its program (no tests: the reader's).
pub struct ViewSetup<'a, const S: usize, D: Site = Program> {
    reader: D::View<'a>,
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

impl<'a, const S: usize> ViewSetup<'a, S, Program> {
    /// A part of view `v`, its keys `keys` (in its record's order), the view's columns `cols` and its program `prog`
    /// over them (its tests dropped: the reader's), its rows carrying `carry`.
    ///
    /// # Safety
    ///
    /// `v`'s view and blocks are live while it is (`StageReader::new`).
    pub unsafe fn new(v: BoundStage<'a>, keys: Vec<Val>, cols: Vec<usize>, prog: RowProg, carry: Vec<usize>) -> Self {
        // SAFETY: as this function's.
        ViewSetup::over(unsafe { StageReader::new(v.stage, v.r, v.rf) }, keys, cols, prog, carry)
    }
}

impl<'a, const S: usize, D: Site> ViewSetup<'a, S, D> {
    /// A part of a view `reader` reads, its keys `keys` (in its record's order), the view's columns `cols` and its
    /// program `prog` over them (its tests dropped: the reader's), its rows carrying `carry`.
    pub fn over(reader: D::View<'a>, keys: Vec<Val>, cols: Vec<usize>, mut prog: RowProg, carry: Vec<usize>) -> Self {
        prog.tests.clear();
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let passed = vec![0; 1 + prog.passed.len()];
        ViewSetup {
            reader,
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
pub struct ViewJoin<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewJoin<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        let (mut pairs, mut table) = (s.pairs.borrow_mut(), s.table.borrow_mut());
        pairs.clear();
        table.clear();
        s.find(c, false, &mut pairs, &mut table);
        if s.plain.is_none() {
            kept(&s.prog, c, &mut pairs, &Flat { t: &table, w: s.width() }, false, &mut s.passed.borrow_mut());
        } else {
            s.passed.borrow_mut()[0] += pairs.len() as u64;
        }
        give(&s.carry, s.plain.as_deref(), &s.prog, &Flat { t: &table, w: s.width() }, c, &pairs, &mut s.out.borrow_mut(), next);
    }

    fn end<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, next: &mut N) {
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
pub struct ViewSemi<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewSemi<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewAnti<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Source<S> for ViewScan<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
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
                kept(&s.prog, c, pairs, &Flat { t: table, w }, false, &mut passed);
            } else {
                passed[0] += n as u64;
            }
            drop(passed);
            // Its rows out: the scan's binding has no slot of its own, so none is carried.
            let mut o = s.out.borrow_mut();
            give(&[], s.plain.as_deref(), &s.prog, &Flat { t: table, w }, c, pairs, &mut o, next);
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

/// A node's text whole (`row_text`'s op 4, function 10, of operand kind 4: `rr_node_text_any`'s), read where its
/// document's source lies through the stage's node view (`join_program::node_text`), nothing copied: each live row's
/// node (slot `from`) its text's value in slot `to`, its place in the run's book (`Texts`), one value a content (as
/// the program's canonical arena keeps them, decision 0659). A node the view does not hold is no row, counted
/// `unheld` (its stratum is then the host's, as the program's flag makes it).
pub struct NodeText;
pub struct NodeTextSetup<'a> {
    stage: &'a Stage,
    from: usize,
    to: usize,
    book: Texts,
    /// Each node's value once found.
    by_node: core::cell::RefCell<std::collections::HashMap<i64, i64>>,
    pub unheld: core::cell::Cell<u64>,
}

impl<'a> NodeTextSetup<'a> {
    /// A node's text of slot `from` into `to`, through view `v`'s record, its values in `book`.
    pub fn new(v: BoundStage<'a>, from: usize, to: usize, book: Texts) -> Self {
        NodeTextSetup { stage: v.stage, from, to, book, by_node: Default::default(), unheld: Default::default() }
    }

    /// The book its values are places in.
    pub fn book(&self) -> Texts {
        self.book.clone()
    }

    fn value(&self, node: i64) -> Option<i64> {
        if let Some(&v) = self.by_node.borrow().get(&node) {
            return Some(v);
        }
        // SAFETY: the stage's node view is live while its run is (`BoundStage`), and the book is read no longer.
        let v = unsafe {
            let b: &'a [u8] = rerail_ukl_rust::join_program::node_text(self.stage, node)?;
            self.book.borrow_mut().lying(b)
        };
        self.by_node.borrow_mut().insert(node, v);
        Some(v)
    }
}

impl<const S: usize> Step<S> for NodeText {
    type Setup<'a> = NodeTextSetup<'a>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &NodeTextSetup<'_>, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let r = r as usize;
            match s.value(c.cols[s.from][r]) {
                Some(v) => c.cols[s.to][r] = v,
                None => {
                    s.unheld.set(s.unheld.get() + 1);
                    c.live[r / 64] &= !(1 << (r % 64));
                }
            }
        }
        next(c);
    }
}

/// A witness's key (`witness_probe`'s): a slot of the binding, a column of the first atom's match, a constant.
#[derive(Clone, Copy, Debug)]
pub enum WKey {
    Slot(usize),
    Col(u32),
    Const(i64),
}

/// A witness (`witness_count_one`, decision 0277): each live row kept where its first atom has a match whose every
/// probe after holds (a row of its keys, an anti-join's none), as the CPU's walk takes them; its rows otherwise as
/// they came (no bind). Read through its site's readers (`Site::View`), so its witnesses are the site's. It counts,
/// as the walk does, the first atom's matches it tried and each probe's rows that held (`passed`).
pub struct Witness<D: Site = Program>(core::marker::PhantomData<D>);
pub struct WitnessSetup<'a, D: Site = Program> {
    main: D::View<'a>,
    keys: Vec<Val>,
    probes: Vec<(D::View<'a>, Vec<WKey>, bool)>,
    /// The first atom's matches tried, then each probe's that held.
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl<'a> WitnessSetup<'a> {
    /// A witness of `main` by `keys`, its probes each `(stage, keys, anti)`.
    ///
    /// # Safety
    ///
    /// Their records' relations and views are live while it is (`StageReader::new`).
    pub unsafe fn new(main: BoundStage<'a>, keys: Vec<Val>, probes: Vec<(BoundStage<'a>, Vec<WKey>, bool)>) -> Self {
        // SAFETY: as this function's.
        unsafe {
            WitnessSetup::over(
                StageReader::new(main.stage, main.r, main.rf),
                keys,
                probes.into_iter().map(|(b, k, anti)| (StageReader::new(b.stage, b.r, b.rf), k, anti)).collect(),
            )
        }
    }
}

impl<'a, D: Site> WitnessSetup<'a, D> {
    /// A witness of `main` (its site's reader) by `keys`, its probes each `(reader, keys, anti)`.
    pub fn over(main: D::View<'a>, keys: Vec<Val>, probes: Vec<(D::View<'a>, Vec<WKey>, bool)>) -> Self {
        let passed = core::cell::RefCell::new(vec![0; 1 + probes.len()]);
        WitnessSetup { main, keys, probes, passed }
    }
}

impl<const S: usize, D: Site> Step<S> for Witness<D> {
    type Setup<'a> = WitnessSetup<'a, D>;
    fn run<N: FnMut(&mut Chunk<S>)>(s: &WitnessSetup<'_, D>, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut passed = s.passed.borrow_mut();
        for &r in &at[..n] {
            let r = r as usize;
            let mut kv = [0i64; 8];
            for (x, k) in kv.iter_mut().zip(&s.keys) {
                *x = match *k {
                    Val::Slot(q) => c.cols[q][r],
                    Val::Const(v) => v,
                };
            }
            let mut found = false;
            // SAFETY: the readers' relations are live (`new`); `row` is one the first atom's gave.
            unsafe {
                s.main.each(&kv, |row| {
                    passed[0] += 1;
                    let all = s.probes.iter().zip(passed[1..].iter_mut()).all(|((p, keys, anti), n)| {
                        let mut pk = [0i64; 8];
                        for (x, k) in pk.iter_mut().zip(keys) {
                            *x = match *k {
                                WKey::Slot(q) => c.cols[q][r],
                                WKey::Col(col) => s.main.get(row, col),
                                WKey::Const(v) => v,
                            };
                        }
                        let held = p.exists(&pk) != *anti;
                        *n += u64::from(held);
                        held
                    });
                    found |= all;
                    !all
                });
            }
            if !found {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}
