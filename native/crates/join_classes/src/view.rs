//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through the program's own reads (`StageReader`: its index, a parent's
//! children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: its matches a chunk at a time, each one's columns read where the view holds them (`ViewCols`), its row
//! program a batch at a time, its rows out a column at a time (`parts::kept`, `parts::give`).

use crate::chunk::{Chunk, WORDS};
use crate::few::Few;
use crate::parts::{PASSED, SCAN_COLS};
use crate::parts::{Cols, Pairs, Source, Step, Val, give, kept};
use crate::rowprog::{Bind, Read, RowProg, Src};
use crate::text::Texts;
use crate::site::{ProgramSite, Site};
use core::marker::PhantomData;
use rerail_ukl_rust::join_program::{Stage, StageReader};

/// A view's reads as a site holds them (`Site::View`), each where the view lies: the matches of a binding's keys, the
/// rows of constant keys, and a match's column. Its tests are its own (a part's program has none). The program's is
/// its `StageReader`; the walk's, its view's probe (`setfix`'s `SetfixView`).
pub trait ViewRead {
    /// The matches of keys `kv`, each one's row to `f` until it returns false.
    fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool);
    /// The rows of keys `kv` (constants: a scan's), each to `f` until it returns false.
    fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool);
    /// Column `col` of row `r`, one `each` or `scan` gave.
    fn get(&self, r: u32, col: u32) -> i64;
    /// Whether keys `kv` have a match (a witness's probe).
    #[inline(always)]
    fn exists(&self, kv: &[i64; 8]) -> bool {
        let mut found = false;
        self.each(kv, |_| {
            found = true;
            false
        });
        found
    }
}

impl ViewRead for StageReader<'_> {
    #[inline(always)]
    fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        // SAFETY: a part's reader is live while the part is (`ViewSetup::new`).
        unsafe { StageReader::each(self, kv, f) }
    }
    #[inline(always)]
    fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        // SAFETY: as `each`'s.
        unsafe { StageReader::scan(self, kv, f) }
    }
    #[inline(always)]
    fn get(&self, r: u32, col: u32) -> i64 {
        // SAFETY: as `each`'s; `r` a row it gave.
        unsafe { StageReader::get(self, r, col) }
    }
    #[inline(always)]
    fn exists(&self, kv: &[i64; 8]) -> bool {
        // SAFETY: as `each`'s.
        unsafe { StageReader::exists(self, kv) }
    }
}

/// A stage as the device bound it to what it reads: its record (its relation's descriptor, its `v_*` fields set) and
/// the blocks its relation lies in.
#[derive(Clone, Copy)]
pub struct BoundStage<'a> {
    pub stage: &'a Stage,
    pub r: *const u8,
    pub rf: *const u8,
}

/// A view part's setup: its reader, its keys (their values a binding's), the view's columns its table holds (its row
/// program's columns their places), and its program (no tests: the reader's).
pub struct ViewSetup<'a, const S: usize, D: Site = ProgramSite> {
    reader: D::View<'a>,
    keys: Few<Val, 8>,
    cols: Few<u32, SCAN_COLS>,
    prog: RowProg<'a>,
    plain: Option<Few<(usize, usize), 16>>,
    carry: Few<usize, S>,
    /// Its matches (the first), and each passed count: the program's stage counters.
    pub passed: core::cell::RefCell<Few<u64, PASSED>>,
}

/// A view part's room (`Step::Room`, on its run's stack): its rows out not yet given on, and a chunk's matches at
/// most (each its row's place and its match's row of the view).
pub struct ViewRoom<const S: usize> {
    out: Chunk<S>,
    pairs: Pairs,
}

impl<const S: usize> ViewRoom<S> {
    #[inline(always)]
    pub fn new() -> Self {
        ViewRoom { out: Chunk::empty(), pairs: Pairs::new() }
    }
}

/// A view's matches as its reader holds them, read where they lie: a match's column `c` its view's column `cols[c]`.
struct ViewCols<'r, R: ViewRead> {
    reader: &'r R,
    cols: &'r [u32],
}

impl<R: ViewRead> Clone for ViewCols<'_, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: ViewRead> Copy for ViewCols<'_, R> {}

impl<R: ViewRead> Cols for ViewCols<'_, R> {
    #[inline(always)]
    fn col(&self, p: u32, c: usize) -> i64 {
        self.reader.get(p, self.cols[c])
    }
}

impl<const S: usize> Default for ViewRoom<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const S: usize> ViewSetup<'a, S> {
    /// A part of the program's view `v` (`of`, its reader the stage's `StageReader`).
    ///
    /// # Safety
    ///
    /// `v`'s view and blocks are live while it is (`StageReader::new`).
    pub unsafe fn new(v: BoundStage<'a>, keys: &[Val], cols: &[usize], prog: RowProg<'a>, carry: &[usize]) -> Self {
        // SAFETY: as this function's.
        Self::of(unsafe { StageReader::new(v.stage, v.r, v.rf) }, keys, cols, prog, carry)
    }
}

impl<'a, const S: usize, D: Site> ViewSetup<'a, S, D> {
    /// A part of a view its reader `reader` reads, its keys `keys` (in its record's order), the view's columns `cols`
    /// and its program `prog` over them (its tests dropped: the reader's), its rows carrying `carry`.
    pub fn of(reader: D::View<'a>, keys: &[Val], cols: &[usize], prog: RowProg<'a>, carry: &[usize]) -> Self {
        let mut v = ViewSetup {
            reader,
            keys: Few::of(keys),
            cols: cols.iter().map(|&c| c as u32).collect(),
            prog: RowProg::default(),
            plain: None,
            carry: Few::of(carry),
            passed: Default::default(),
        };
        v.set_prog(prog);
        v
    }

    /// Its program, set again (a binding's values preset into it): its tests dropped (the reader's), its plain binds
    /// and its counts made again.
    pub fn set_prog(&mut self, prog: RowProg<'a>) {
        let prog = prog.untested();
        self.plain = prog.is_plain().then(|| prog.binds().iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        self.passed = core::cell::RefCell::new((0..=prog.npassed()).map(|_| 0).collect());
        self.prog = prog;
    }

    /// Its reader.
    pub fn reader(&self) -> &D::View<'a> {
        &self.reader
    }

    /// Its keys (in its record's order), each a binding's slot or a value: a caller's to set again (a binding's
    /// values preset).
    pub fn keys_mut(&mut self) -> &mut [Val] {
        &mut self.keys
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

    /// The matches of `c`'s live rows, each its row's place and its match's row of the view, in the rows' order,
    /// into `pairs`, given to `full` each time it is full; only each row's first where `first`.
    fn find<F: FnMut(&mut Pairs)>(&self, c: &Chunk<S>, first: bool, pairs: &mut Pairs, full: &mut F) {
        let at = c.live();
        let n = at.len();
        for &r in &at[..n] {
            let kv = self.kv(c, r as usize);
            self.reader.each(&kv, |row| {
                pairs.push((r, row));
                if pairs.is_full() {
                    full(pairs);
                }
                !first
            });
        }
    }

    /// Its matches' columns, as its program reads them: the view's, where they lie.
    #[inline(always)]
    fn cols(&self) -> ViewCols<'_, D::View<'a>> {
        ViewCols { reader: &self.reader, cols: &self.cols }
    }

    /// Of `c`'s live rows, those with a match no longer live where `no`, else those with none.
    fn exists(&self, room: &mut ViewRoom<S>, c: &mut Chunk<S>, no: bool) {
        let pairs = &mut room.pairs;
        pairs.clear();
        let mut found = [0u64; WORDS];
        let mut mark = |pairs: &mut Pairs| {
            for &(r, _) in pairs.iter() {
                found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
            }
            pairs.clear();
        };
        self.find(c, true, pairs, &mut mark);
        mark(pairs);
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}

/// A join over a view: each live row's matches its program keeps, given on a full chunk at a time.
pub struct ViewJoin<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewJoin<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    type Room = ViewRoom<S>;
    #[inline(always)]
    fn room() -> ViewRoom<S> {
        ViewRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, room: &mut ViewRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        let ViewRoom { out, pairs } = room;
        pairs.clear();
        let mut take = |pairs: &mut Pairs| {
            if s.plain.is_none() {
                kept(&s.prog, c, pairs, s.cols(), false, &mut s.passed.borrow_mut());
            } else {
                s.passed.borrow_mut()[0] += pairs.len() as u64;
            }
            give(&s.carry, s.plain.as_deref(), &s.prog, s.cols(), c, pairs, out, next);
            pairs.clear();
        };
        s.find(c, false, pairs, &mut take);
        take(pairs);
    }

    fn end<N: FnMut(&mut Chunk<S>)>(_s: &ViewSetup<'_, S, D>, room: &mut ViewRoom<S>, next: &mut N) {
        let o = &mut room.out;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next(o);
            o.n = 0;
        }
    }
}

/// A semi-join over a view: rows with no match are no longer live.
pub struct ViewSemi<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewSemi<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    type Room = ViewRoom<S>;
    #[inline(always)]
    fn room() -> ViewRoom<S> {
        ViewRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, room: &mut ViewRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(room, c, false);
        next(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewAnti<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    type Room = ViewRoom<S>;
    #[inline(always)]
    fn room() -> ViewRoom<S> {
        ViewRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, room: &mut ViewRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(room, c, true);
        next(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Source<S> for ViewScan<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    type Room = ViewRoom<S>;
    #[inline(always)]
    fn room() -> ViewRoom<S> {
        ViewRoom::new()
    }
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ViewSetup<'_, S, D>, room: &mut ViewRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        let kv = s.kv(c, 0);
        // A chunk's rows at a time, read where the view holds them, then the program over them.
        let ViewRoom { out, pairs } = room;
        pairs.clear();
        let mut flush = |pairs: &mut Pairs, c: &mut Chunk<S>| {
            if pairs.is_empty() {
                return;
            }
            let mut passed = s.passed.borrow_mut();
            if s.plain.is_none() {
                kept(&s.prog, c, pairs, s.cols(), false, &mut passed);
            } else {
                passed[0] += pairs.len() as u64;
            }
            drop(passed);
            // Its rows out: the scan's binding has no slot of its own, so none is carried.
            give(&[], s.plain.as_deref(), &s.prog, s.cols(), c, pairs, out, next);
            pairs.clear();
        };
        s.reader.scan(&kv, |row| {
            pairs.push((0, row));
            if pairs.is_full() {
                flush(pairs, c);
            }
            true
        });
        flush(pairs, c);
        let o = out;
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
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &NodeTextSetup<'_>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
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
/// they came (no bind). Read through its site's view readers (`Site::View`): at the program's, its witnesses the
/// program's.
pub struct Witness<D = ProgramSite>(PhantomData<D>);

/// A witness's setup: its first atom's reader and keys, and each probe's reader, keys and whether it is an anti-join.
pub struct WitnessSetup<'a, D: Site = ProgramSite> {
    main: D::View<'a>,
    keys: Few<Val, 8>,
    probes: Few<(D::View<'a>, Few<WKey, 8>, bool), { crate::class::WITNESS_MOST }>,
    /// Its first atom's matches tried, then each probe's passes (the walk's counts of its steps, the probes tried in
    /// turn until one fails, the matches until one passes them all).
    pub passed: core::cell::RefCell<Few<u64, PASSED>>,
}

impl<'a, D: Site> WitnessSetup<'a, D> {
    /// A witness of the view `main` reads by `keys`, its probes each `(its reader, keys, anti)`.
    pub fn of(main: D::View<'a>, keys: &[Val], probes: impl IntoIterator<Item = (D::View<'a>, Few<WKey, 8>, bool)>) -> Self {
        let probes: Few<_, { crate::class::WITNESS_MOST }> = probes.into_iter().collect();
        let passed = core::cell::RefCell::new((0..=probes.len()).map(|_| 0).collect());
        WitnessSetup { main, keys: Few::of(keys), probes, passed }
    }

    /// Its main reader and its probes' (a site's to set again as it runs).
    pub fn readers(&self) -> (&D::View<'a>, impl Iterator<Item = &D::View<'a>>) {
        (&self.main, self.probes.iter().map(|p| &p.0))
    }

    /// Its keys (in its record's order), each a binding's slot or a value: a caller's to set again (a binding's
    /// values preset).
    pub fn keys_mut(&mut self) -> &mut [Val] {
        &mut self.keys
    }

    /// Each probe's keys, set again: probe `m`'s `keys(m)` (a binding's values preset).
    pub fn set_probe_keys(&mut self, mut keys: impl FnMut(usize) -> Few<WKey, 8>) {
        for (m, p) in self.probes.iter_mut().enumerate() {
            p.1 = keys(m);
        }
    }
}

impl<'a> WitnessSetup<'a> {
    /// A witness of `main` by `keys`, its probes each `(stage, keys, anti)`.
    ///
    /// # Safety
    ///
    /// Their records' relations and views are live while it is (`StageReader::new`).
    pub unsafe fn new(main: BoundStage<'a>, keys: &[Val], probes: impl IntoIterator<Item = (BoundStage<'a>, Few<WKey, 8>, bool)>) -> Self {
        // SAFETY: as this function's.
        unsafe {
            WitnessSetup::of(StageReader::new(main.stage, main.r, main.rf), keys, probes.into_iter().map(|(b, k, anti)| (StageReader::new(b.stage, b.r, b.rf), k, anti)))
        }
    }
}

impl<const S: usize, D: Site> Step<S> for Witness<D> {
    type Setup<'a> = WitnessSetup<'a, D>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    fn run<N: FnMut(&mut Chunk<S>)>(s: &WitnessSetup<'_, D>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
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
            let mut passed = s.passed.borrow_mut();
            s.main.each(&kv, |row| {
                passed[0] += 1;
                let all = s.probes.iter().enumerate().all(|(m, (p, keys, anti))| {
                    let mut pk = [0i64; 8];
                    for (x, k) in pk.iter_mut().zip(keys) {
                        *x = match *k {
                            WKey::Slot(q) => c.cols[q][r],
                            WKey::Col(col) => s.main.get(row, col),
                            WKey::Const(v) => v,
                        };
                    }
                    let pass = p.exists(&pk) != *anti;
                    passed[1 + m] += u64::from(pass);
                    pass
                });
                found |= all;
                !all
            });
            if !found {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}
