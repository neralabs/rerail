//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through its site's reader (`Site::View`: setfix's, its index, a
//! parent's children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: each match's columns read once into a table, its row program a batch at a time, its rows out a column
//! at a time (`parts::kept`, `parts::give`).

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::parts::{Distinct, Flat, Lookups, Next, Program, Site, Source, Step, Val, give, kept};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Src};
use crate::text::Texts;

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
    /// Whether it reads many keys in one call (`spans_n`, `holds`): a witness then reads a chunk's keys at once.
    fn batched(&self) -> bool {
        false
    }
    /// The candidates of `n` keys (key `i`'s value of its column `q` at `kv[q * CHUNK + i]`), as `(i, first place,
    /// past the last)` in the keys' order, into `spans`; each candidate checked by `holds`.
    ///
    /// # Safety
    ///
    /// As `each`'s; only where `batched`.
    unsafe fn spans_n(&self, _kv: &[i64], _n: usize, _spans: &mut Vec<(u16, u32, u32)>) {
        unreachable!("a reader not batched")
    }
    /// Whether candidate `r` (of `spans_n`) holds key `i` of `kv` and the atom's tests.
    ///
    /// # Safety
    ///
    /// As `spans_n`'s.
    unsafe fn holds(&self, _r: u32, _kv: &[i64], _i: usize) -> bool {
        unreachable!("a reader not batched")
    }
}

/// No view: a site that reads none (`Program`, a relation in its block).
pub enum NoView {}

impl ViewRead for NoView {
    unsafe fn each(&self, _: &[i64; 8], _: impl FnMut(u32) -> bool) {
        match *self {}
    }
    unsafe fn scan(&self, _: &[i64; 8], _: impl FnMut(u32) -> bool) {
        match *self {}
    }
    unsafe fn get(&self, _: u32, _: u32) -> i64 {
        match *self {}
    }
    unsafe fn exists(&self, _: &[i64; 8]) -> bool {
        match *self {}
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
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key), and their distinct keys (`Distinct`).
    kvs: core::cell::RefCell<Vec<i64>>,
    distinct: core::cell::RefCell<Distinct>,
    /// Its matches (the first), and each passed count: the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
    /// Its lookups (a profile's): a row's keys looked up, the rows found (the reader's candidates are its own).
    pub lookups: Lookups,
    /// A scan's rows to read, in place of its reader's scan of them (`scan_rows`, a window of them): a run under a
    /// budget, a chunk of them at a time.
    pub rows: core::cell::RefCell<Option<Vec<u32>>>,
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
        let keys_len = keys.len();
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
            kvs: core::cell::RefCell::new(vec![0; keys_len * CHUNK]),
            distinct: Default::default(),
            passed: core::cell::RefCell::new(passed),
            lookups: Lookups::default(),
            rows: Default::default(),
        }
    }

    /// A scan's rows, each its reader gives for its keys, in its order; none where a key is a slot's (a binding's).
    pub fn scan_rows(&self) -> Option<Vec<u32>> {
        let mut kv = [0i64; 8];
        for (x, k) in kv.iter_mut().zip(&self.keys) {
            let Val::Const(v) = *k else { return None };
            *x = v;
        }
        let mut rows = Vec::new();
        // SAFETY: the reader's view is live (`new`).
        unsafe {
            self.reader.scan(&kv, |r| {
                rows.push(r);
                true
            });
        }
        Some(rows)
    }

    /// Its reader (a profile reads its own counts).
    pub fn reader(&self) -> &D::View<'a> {
        &self.reader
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
    /// in the rows' order; only each row's first where `first`. A key the chunk's rows share is looked up once
    /// (`Distinct`), its matches' rows of `table` each such row's.
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, table: &mut Vec<i64>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            return;
        }
        let nk = self.keys.len();
        let mut kvs = self.kvs.borrow_mut();
        for (q, k) in self.keys.iter().enumerate() {
            let vals = &mut kvs[q * CHUNK..q * CHUNK + n];
            match *k {
                Val::Slot(s) => {
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = c.cols[s][r as usize];
                    }
                }
                Val::Const(v) => vals.fill(v),
            }
        }
        let mut of = [0u16; CHUNK];
        let nd = self.distinct.borrow_mut().of(&mut kvs, nk, n, &mut of);
        let width = self.width();
        let mut from = [0u32; CHUNK + 1];
        for (d, f) in from[..nd].iter_mut().enumerate() {
            *f = (table.len() / width) as u32;
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            self.lookups.key(&kv[..nk]);
            let had = table.len();
            // SAFETY: the reader's view is live (`new`); its rows are those it gave.
            unsafe {
                self.reader.each(&kv, |row| {
                    for &col in &self.cols {
                        table.push(self.reader.get(row, col));
                    }
                    if self.cols.is_empty() {
                        table.push(0);
                    }
                    !first
                });
            }
            self.lookups.note_key(&kv[..nk], ((table.len() - had) / width) as u64);
        }
        self.lookups.note_shared(n.saturating_sub(nd) as u64);
        from[nd] = (table.len() / width) as u32;
        let before = pairs.len();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            pairs.extend((from[d as usize]..from[d as usize + 1]).map(|t| (r, t)));
        }
        self.lookups.add(nd as u64, 0, (pairs.len() - before) as u64);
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
    #[inline(never)]
    fn run(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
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

    fn end(s: &ViewSetup<'_, S, D>, next: &mut Next<'_, S>) {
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
    #[inline(never)]
    fn run(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
        s.exists(c, false);
        next(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewAnti<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(never)]
    fn run(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
        s.exists(c, true);
        next(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Source<S> for ViewScan<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    fn each(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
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
        s.lookups.add(1, 0, 0);
        let mut take = |row: u32| {
            s.lookups.found.set(s.lookups.found.get() + 1);
            // SAFETY: the reader's view is live (`new`); `row` is one it gave.
            for &col in &s.cols {
                table.push(unsafe { s.reader.get(row, col) });
            }
            if s.cols.is_empty() {
                table.push(0);
            }
            if table.len() == BATCH * w {
                flush(&mut table, &mut pairs, c);
            }
            true
        };
        match s.rows.borrow().as_deref() {
            // A window of the rows its scan gives (`scan_rows`).
            Some(rows) => {
                for &r in rows {
                    take(r);
                }
            }
            // SAFETY: the reader's view is live (`new`); its rows are those it gave.
            None => unsafe { s.reader.scan(&kv, &mut take) },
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
/// document's source lies, nothing copied where the site lends it, by the site's own reader (setfix's node source, as
/// its walk reads it). Each live row's node (slot `from`) its text's value in slot `to`: its place in the run's book
/// (`Texts`), one value a content (decision 0659); or, `found`, the atom the text is, no row where none is (the walk's
/// `PROBE_OUT`). A node the source does not hold is no row (the walk's function of no value).
pub struct NodeText;

/// A node's text as its site reads it: lent from where it lies, or made (a source that has it only as a value).
pub enum NodeBytes<'a> {
    Lent(&'a [u8]),
    Made(Vec<u8>),
}

pub struct NodeTextSetup<'a> {
    /// The site's reader of a node's text.
    read: Box<dyn Fn(i64) -> Option<NodeBytes<'a>> + 'a>,
    from: usize,
    /// Its node a constant (a slot the walk presets), in place of slot `from`'s.
    node: Option<i64>,
    to: usize,
    book: Texts,
    /// Its value the atom its text is (the atoms' directory, the store's hash), none where none is.
    found: Option<(*const u8, fn(&[u8]) -> u64)>,
    /// Found, `NO_ATOM` where no atom is, not no row (`or_none`).
    or_none: bool,
    /// Each node's value once found (none: no row).
    by_node: core::cell::RefCell<std::collections::HashMap<i64, Option<i64>>>,
}

impl<'a> NodeTextSetup<'a> {
    /// A node's text of slot `from` into `to`, read by the site's `read`, its values in `book`.
    pub fn reading(read: Box<dyn Fn(i64) -> Option<NodeBytes<'a>> + 'a>, from: usize, to: usize, book: Texts) -> Self {
        NodeTextSetup { read, from, node: None, to, book, found: None, or_none: false, by_node: Default::default() }
    }

    /// Its node constant `node`, not a slot's.
    pub fn of_node(mut self, node: i64) -> Self {
        self.node = Some(node);
        self
    }

    /// Its value the atom its text is, found in the atoms' directory `atoms` by the store's hash `hash`, no row where
    /// none is.
    pub fn found(mut self, atoms: *const u8, hash: fn(&[u8]) -> u64) -> Self {
        self.found = Some((atoms, hash));
        self
    }

    /// Found (`found`), `NO_ATOM` where no atom is (a negated atom's key), not no row.
    pub fn or_none(mut self) -> Self {
        self.or_none = true;
        self
    }

    /// The book its values are places in.
    pub fn book(&self) -> Texts {
        self.book.clone()
    }

    fn of_bytes(&self, b: &[u8], lent: bool) -> Option<i64> {
        if let Some((atoms, hash)) = self.found {
            // SAFETY: the run's atoms' directory, its blocks mapped while the class runs (`found`'s caller's).
            let a = unsafe { rerail_blocks::atoms::find_through(atoms, b, hash(b)) }.map(i64::from);
            return if self.or_none { Some(a.unwrap_or(crate::text::NO_ATOM)) } else { a };
        }
        Some(if lent {
            // SAFETY: a lent text lies where its source holds it while the run is, and the book is read no longer.
            unsafe { self.book.borrow_mut().lying(b) }
        } else {
            self.book.borrow_mut().made(b)
        })
    }

    /// Its node's value: none where the source holds no text of it.
    fn value(&self, node: i64) -> Option<i64> {
        if let Some(&v) = self.by_node.borrow().get(&node) {
            return v;
        }
        let v = match (self.read)(node) {
            Some(NodeBytes::Lent(b)) => self.of_bytes(b, true),
            Some(NodeBytes::Made(b)) => self.of_bytes(&b, false),
            None => None,
        };
        self.by_node.borrow_mut().insert(node, v);
        v
    }
}

impl<const S: usize> Step<S> for NodeText {
    type Setup<'a> = NodeTextSetup<'a>;
    #[inline(never)]
    fn run(s: &NodeTextSetup<'_>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let r = r as usize;
            match s.value(s.node.unwrap_or(c.cols[s.from][r])) {
                Some(v) => c.cols[s.to][r] = v,
                None => c.live[r / 64] &= !(1 << (r % 64)),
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
    /// Its lookups (a profile's): the first atom's, then each probe's.
    pub lookups: Vec<Lookups>,
    /// The slots its answer reads (its keys', then its probes' slots'), and a chunk's rows' values of them, slot by
    /// slot (`CHUNK` a slot), their distinct ones first (`Distinct`): rows that share them share the answer.
    reads: Vec<Val>,
    kvs: core::cell::RefCell<Vec<i64>>,
    distinct: core::cell::RefCell<Distinct>,
    /// A batched witness's (`batched`): the first atom's candidates, a probe's, and a probe's keys (`CHUNK` a key).
    spans: core::cell::RefCell<(Vec<(u16, u32, u32)>, Vec<(u16, u32, u32)>, Vec<i64>)>,
    /// SPIKE (`remembering`): the first atom's rows that hold each key, each with its columns the probes read
    /// (`cols`), kept across chunks: `(row, cols...)` a row.
    remember: core::cell::RefCell<Option<crate::parts::Remembering<std::sync::Arc<[i64]>>>>,
    cols: Vec<u32>,
}

impl<'a, D: Site> WitnessSetup<'a, D> {
    /// A witness of `main` (its site's reader) by `keys`, its probes each `(reader, keys, anti)`.
    pub fn over(main: D::View<'a>, keys: Vec<Val>, probes: Vec<(D::View<'a>, Vec<WKey>, bool)>) -> Self {
        let passed = core::cell::RefCell::new(vec![0; 1 + probes.len()]);
        let lookups = (0..=probes.len()).map(|_| Lookups::default()).collect();
        let mut reads = keys.clone();
        for (_, ks, _) in &probes {
            for k in ks {
                if let WKey::Slot(q) = *k
                    && !reads.contains(&Val::Slot(q))
                {
                    reads.push(Val::Slot(q));
                }
            }
        }
        let kvs = core::cell::RefCell::new(vec![0; reads.len() * CHUNK]);
        let mut cols = Vec::new();
        for (_, ks, _) in &probes {
            for k in ks {
                if let WKey::Col(c) = *k && !cols.contains(&c) { cols.push(c) }
            }
        }
        WitnessSetup { main, keys, probes, passed, lookups, reads, kvs, distinct: Default::default(), spans: core::cell::RefCell::new((Vec::new(), Vec::new(), vec![0; 8 * CHUNK])), remember: Default::default(), cols }
    }

    /// SPIKE: it, its first atom's holding rows by key kept across chunks in `to`'s way (`parts::Remember`). Only a
    /// witness whose first atom's relation is fixed while `to` is kept; its probes are read each time.
    pub fn remembering(self, to: std::sync::Arc<crate::parts::Remembered<std::sync::Arc<[i64]>>>) -> Self {
        *self.remember.borrow_mut() = Some(crate::parts::Remembering::new(to, self.keys.len()));
        self
    }
}

impl<const S: usize, D: Site> Step<S> for Witness<D> {
    type Setup<'a> = WitnessSetup<'a, D>;
    fn run(s: &WitnessSetup<'_, D>, c: &mut Chunk<S>, next: &mut Next<'_, S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            next(c);
            return;
        }
        // Each row's values of the slots the answer reads; the answer once for each distinct one, its counts added for
        // each row that has it, as the walk counts each row's.
        let w = s.reads.len();
        let mut kvs = s.kvs.borrow_mut();
        for (q, v) in s.reads.iter().enumerate() {
            let vals = &mut kvs[q * CHUNK..q * CHUNK + n];
            match *v {
                Val::Slot(k) => {
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = c.cols[k][r as usize];
                    }
                }
                Val::Const(x) => vals.fill(x),
            }
        }
        let mut of = [0u16; CHUNK];
        let nd = s.distinct.borrow_mut().of(&mut kvs, w, n, &mut of);
        let slot = |d: usize, q: usize| kvs[s.reads.iter().position(|&v| v == Val::Slot(q)).expect("a slot the answer reads") * CHUNK + d];
        let np = 1 + s.probes.len();
        let mut found = [0u64; WORDS];
        let mut counts = vec![0u64; nd * np];
        // SAFETY: the readers' relations are live (`new`).
        if s.remember.borrow().as_ref().is_some_and(crate::parts::Remembering::on) && s.main.batched() && s.probes.iter().all(|p| p.0.batched()) {
            unsafe { s.batched_remembered(&kvs, nd, &slot, &mut found, &mut counts) };
        } else if s.main.batched() && s.probes.iter().all(|p| p.0.batched()) {
            unsafe { s.batched(&kvs, nd, &slot, &mut found, &mut counts) };
        } else {
            s.one_by_one(&kvs, nd, &slot, &mut found, &mut counts);
        }
        s.lookups[0].note_shared(n.saturating_sub(nd) as u64);
        let mut passed = s.passed.borrow_mut();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let (r, d) = (r as usize, d as usize);
            for (p, &t) in passed.iter_mut().zip(&counts[d * np..(d + 1) * np]) {
                *p += t;
            }
            if found[d / 64] >> (d % 64) & 1 == 0 {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}

impl<D: Site> WitnessSetup<'_, D> {
    /// Each of the `nd` distinct keys' answer (`kvs`' first values its keys', `slot` a probe's slot's value) into
    /// `found`, and the rows each step tried into `counts` (`1 + probes` a key): a key at a time, its first atom's
    /// rows each tried until one holds every probe.
    fn one_by_one(&self, kvs: &[i64], nd: usize, slot: &dyn Fn(usize, usize) -> i64, found: &mut [u64; WORDS], counts: &mut [u64]) {
        let s = self;
        let np = 1 + s.probes.len();
        for d in 0..nd {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..s.keys.len()].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            let tally = &mut counts[d * np..(d + 1) * np];
            let mut any = false;
            // SAFETY: the readers' relations are live (`new`); `row` is one the first atom's gave.
            unsafe {
                s.lookups[0].add(1, 0, 0);
                s.lookups[0].key(&kv[..s.keys.len()]);
                s.main.each(&kv, |row| {
                    tally[0] += 1;
                    s.lookups[0].found.set(s.lookups[0].found.get() + 1);
                    let all = s.probes.iter().zip(tally[1..].iter_mut()).zip(&s.lookups[1..]).all(|(((p, keys, anti), t), l)| {
                        let mut pk = [0i64; 8];
                        for (x, k) in pk.iter_mut().zip(keys) {
                            *x = match *k {
                                WKey::Slot(q) => slot(d, q),
                                WKey::Col(col) => s.main.get(row, col),
                                WKey::Const(v) => v,
                            };
                        }
                        l.key(&pk[..keys.len()]);
                        let held = p.exists(&pk) != *anti;
                        l.note_key(&pk[..keys.len()], u64::from(held));
                        l.add(1, 0, u64::from(held));
                        *t += u64::from(held);
                        held
                    });
                    any |= all;
                    !all
                });
            }
            s.lookups[0].note_key(&kv[..s.keys.len()], tally[0]);
            found[d / 64] |= u64::from(any) << (d % 64);
        }
    }

    /// SPIKE: `batched`, each key's first-atom rows that hold it (and their columns the probes read) from the table where
    /// it holds the key, else searched (`spans_n`, `holds`, `get`) and kept; then the rounds as `batched`'s, over those
    /// rows: the same rows tried in the same order, so the same answers.
    ///
    /// # Safety
    ///
    /// The readers' relations are live (`new`).
    unsafe fn batched_remembered(&self, kvs: &[i64], nd: usize, slot: &dyn Fn(usize, usize) -> i64, found: &mut [u64; WORDS], counts: &mut [u64]) {
        let s = self;
        let np = 1 + s.probes.len();
        let nk = s.keys.len();
        let stride = 1 + s.cols.len();
        let mut rb = s.remember.borrow_mut();
        let rm = rb.as_mut().expect("a remembering witness");
        let mut sp = s.spans.borrow_mut();
        let (ms, ps, pk) = &mut *sp;
        let key = |d: usize| {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            kv
        };
        // Each key's rows: held, or its key gathered to search (`miss_kv`, the `u`th at `miss_of[u]`).
        rm.got.clear();
        rm.miss_of.clear();
        for d in 0..nd {
            s.lookups[0].add(1, 0, 0);
            let k = key(d);
            let hit = rm.get(&k[..nk]);
            if hit.is_none() {
                let u = rm.miss_of.len();
                for q in 0..nk { rm.miss_kv[q * CHUNK + u] = kvs[q * CHUNK + d]; }
                rm.miss_of.push(d as u16);
            }
            rm.got.push(hit);
        }
        let nm = rm.miss_of.len();
        if nm > 0 {
            ms.clear();
            // SAFETY: the caller's.
            unsafe { s.main.spans_n(&rm.miss_kv, nm, ms) };
            let mut rows: Vec<Vec<i64>> = vec![Vec::new(); nm];
            for &(u, lo, hi) in ms.iter() {
                let u = u as usize;
                for r in lo..hi {
                    // SAFETY: the caller's; `r` a candidate `spans_n` gave.
                    if unsafe { s.main.holds(r, &rm.miss_kv, u) } {
                        rows[u].push(i64::from(r));
                        for &c in &s.cols {
                            // SAFETY: as above.
                            rows[u].push(unsafe { s.main.get(r, c) });
                        }
                    }
                }
            }
            for (u, r) in rows.into_iter().enumerate() {
                let mut k = [0i64; 8];
                for (q, x) in k[..nk].iter_mut().enumerate() { *x = rm.miss_kv[q * CHUNK + u]; }
                let a: std::sync::Arc<[i64]> = r.into();
                let d = rm.miss_of[u] as usize;
                rm.got[d] = Some(a.clone());
                rm.put(&k[..nk], a);
            }
        }
        // The rounds: each key's next holding row (`next[d]`, of its `got`), then each probe of them.
        let col_at = |c: u32| s.cols.iter().position(|&x| x == c).expect("a column the probes read");
        let mut next = [0u32; CHUNK];
        let mut live: Vec<u16> = (0..nd as u16).filter(|&d| rm.got[d as usize].as_ref().is_some_and(|g| !g.is_empty())).collect();
        let mut tried: Vec<(u16, u32)> = Vec::with_capacity(live.len());
        while !live.is_empty() {
            tried.clear();
            live.retain(|&d| {
                let g = rm.got[d as usize].as_ref().expect("a key's rows");
                let i = next[d as usize] as usize;
                if i * stride >= g.len() { return false }
                next[d as usize] += 1;
                tried.push((d, i as u32));
                true
            });
            for &(d, _) in &tried {
                counts[d as usize * np] += 1;
                s.lookups[0].found.set(s.lookups[0].found.get() + 1);
            }
            for (p, ((v, keys, anti), l)) in s.probes.iter().zip(&s.lookups[1..]).enumerate() {
                if tried.is_empty() {
                    break;
                }
                for (i, &(d, t)) in tried.iter().enumerate() {
                    let g = rm.got[d as usize].as_ref().expect("a key's rows");
                    for (q, k) in keys.iter().enumerate() {
                        pk[q * CHUNK + i] = match *k {
                            WKey::Slot(x) => slot(d as usize, x),
                            WKey::Col(col) => g[t as usize * stride + 1 + col_at(col)],
                            WKey::Const(x) => x,
                        };
                    }
                }
                ps.clear();
                // SAFETY: the caller's.
                unsafe { v.spans_n(pk, tried.len(), ps) };
                let mut has = [0u64; WORDS];
                for &(i, lo, hi) in ps.iter() {
                    let i = i as usize;
                    // SAFETY: the caller's; each a candidate `spans_n` gave.
                    if has[i / 64] >> (i % 64) & 1 == 0 && (lo..hi).any(|r| unsafe { v.holds(r, pk, i) }) {
                        has[i / 64] |= 1 << (i % 64);
                    }
                }
                let mut i = 0;
                tried.retain(|&(d, _)| {
                    let held = (has[i / 64] >> (i % 64) & 1 == 1) != *anti;
                    i += 1;
                    l.add(1, 0, u64::from(held));
                    counts[d as usize * np + 1 + p] += u64::from(held);
                    held
                });
            }
            for &(d, _) in &tried {
                let d = d as usize;
                found[d / 64] |= 1 << (d % 64);
            }
            // A key answered (a row held every probe) or out of rows leaves the rounds.
            live.retain(|&d| found[d as usize / 64] >> (d as usize % 64) & 1 == 0);
        }
    }

    /// `one_by_one`'s answers and counts, each step's lookups a chunk's keys in one call (`ViewRead::spans_n`): in
    /// rounds, each round every key not yet answered its first atom's next row that holds, then each probe of those
    /// rows whose probes before it held. A key's rows are tried in their order, each until one holds every probe, as
    /// one at a time: the same rows tried, the same counts.
    ///
    /// # Safety
    ///
    /// The readers' relations are live (`new`).
    unsafe fn batched(&self, kvs: &[i64], nd: usize, slot: &dyn Fn(usize, usize) -> i64, found: &mut [u64; WORDS], counts: &mut [u64]) {
        let s = self;
        let np = 1 + s.probes.len();
        let nk = s.keys.len();
        let mut sp = s.spans.borrow_mut();
        let (ms, ps, pk) = &mut *sp;
        ms.clear();
        // SAFETY: the caller's.
        unsafe { s.main.spans_n(kvs, nd, ms) };
        let key = |d: usize| {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            kv
        };
        for d in 0..nd {
            s.lookups[0].add(1, 0, 0);
            s.lookups[0].key(&key(d)[..nk]);
        }
        // Each key's candidates: its spans `at[d]..end[d]` of `ms`, the next row at `row[d]`.
        let (mut at, mut end, mut row) = ([0u32; CHUNK], [0u32; CHUNK], [0u32; CHUNK]);
        for (x, &(d, lo, _)) in ms.iter().enumerate() {
            let d = d as usize;
            if end[d] == 0 {
                at[d] = x as u32;
                row[d] = lo;
            }
            end[d] = x as u32 + 1;
        }
        let mut live: Vec<u16> = (0..nd as u16).filter(|&d| end[d as usize] > 0).collect();
        let mut tried: Vec<(u16, u32)> = Vec::with_capacity(live.len());
        while !live.is_empty() {
            // Each key's next row of its first atom that holds; a key with none left is answered (no).
            tried.clear();
            live.retain(|&d| {
                let d = d as usize;
                while at[d] < end[d] {
                    let (_, _, hi) = ms[at[d] as usize];
                    while row[d] < hi {
                        let r = row[d];
                        row[d] += 1;
                        // SAFETY: the caller's; `r` a candidate `spans_n` gave.
                        if unsafe { s.main.holds(r, kvs, d) } {
                            tried.push((d as u16, r));
                            return true;
                        }
                    }
                    at[d] += 1;
                    if at[d] < end[d] {
                        row[d] = ms[at[d] as usize].1;
                    }
                }
                false
            });
            for &(d, _) in &tried {
                counts[d as usize * np] += 1;
                s.lookups[0].found.set(s.lookups[0].found.get() + 1);
            }
            // Each probe of the rows whose probes before it held, their keys in one call.
            for (p, ((v, keys, anti), l)) in s.probes.iter().zip(&s.lookups[1..]).enumerate() {
                if tried.is_empty() {
                    break;
                }
                for (i, &(d, r)) in tried.iter().enumerate() {
                    for (q, k) in keys.iter().enumerate() {
                        pk[q * CHUNK + i] = match *k {
                            WKey::Slot(x) => slot(d as usize, x),
                            // SAFETY: the caller's; `r` a row the first atom gave.
                            WKey::Col(col) => unsafe { s.main.get(r, col) },
                            WKey::Const(x) => x,
                        };
                    }
                }
                ps.clear();
                // SAFETY: the caller's.
                unsafe { v.spans_n(pk, tried.len(), ps) };
                let mut has = [0u64; WORDS];
                for &(i, lo, hi) in ps.iter() {
                    let i = i as usize;
                    // SAFETY: the caller's; each a candidate `spans_n` gave.
                    if has[i / 64] >> (i % 64) & 1 == 0 && (lo..hi).any(|r| unsafe { v.holds(r, pk, i) }) {
                        has[i / 64] |= 1 << (i % 64);
                    }
                }
                let mut i = 0;
                tried.retain(|&(d, _)| {
                    let mut pv = [0i64; 8];
                    for (q, x) in pv[..keys.len()].iter_mut().enumerate() {
                        *x = pk[q * CHUNK + i];
                    }
                    let held = (has[i / 64] >> (i % 64) & 1 == 1) != *anti;
                    i += 1;
                    l.key(&pv[..keys.len()]);
                    l.note_key(&pv[..keys.len()], u64::from(held));
                    l.add(1, 0, u64::from(held));
                    counts[d as usize * np + 1 + p] += u64::from(held);
                    held
                });
            }
            // A row that held every probe answers its key.
            for &(d, _) in &tried {
                let d = d as usize;
                found[d / 64] |= 1 << (d % 64);
            }
            live.retain(|&d| found[d as usize / 64] >> (d as usize % 64) & 1 == 0);
        }
        for d in 0..nd {
            s.lookups[0].note_key(&key(d)[..nk], counts[d * np]);
        }
    }
}
