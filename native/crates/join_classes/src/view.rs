//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through its site's reader (`Site::View`: setfix's, its index, a
//! parent's children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: each match's columns read once into a table, its row program a batch at a time, its rows out a column
//! at a time (`parts::kept`, `parts::give`).

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::parts::{Distinct, Flat, Lookups, Program, Rest, Site, Source, Step, Val, give, kept};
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
    /// The rows of a chunk's `nd` keys at once: `kvs` their values, key column by key column (`CHUNK` a column, in the
    /// record's order), each row given to `f` with its key's place, the keys in order, while `f` returns true for that
    /// key. By default `each` a key; a reader that probes a chunk of keys at once (setfix's, a call a chunk) reads
    /// them in one probe.
    ///
    /// # Safety
    ///
    /// As `each`'s.
    unsafe fn each_keys(&self, kvs: &[i64], nk: usize, nd: usize, mut f: impl FnMut(usize, u32) -> bool) {
        for d in 0..nd {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            // SAFETY: as this call's.
            unsafe { self.each(&kv, |r| f(d, r)) };
        }
    }
    /// Whether each of a chunk's `n` keys has a row (`exists` of each): `kvs` as `each_keys`'s, `held[j]` key `j`'s. By
    /// default `exists` a key; a reader that probes a chunk of keys at once reads them in one probe.
    ///
    /// # Safety
    ///
    /// As `each`'s.
    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]) {
        for (j, h) in held[..n].iter_mut().enumerate() {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + j];
            }
            // SAFETY: as this call's.
            *h = unsafe { self.exists(&kv) };
        }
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
    out: core::cell::RefCell<crate::chunk::Boxed<S>>,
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
        for d in 0..nd {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            self.lookups.key(&kv[..nk]);
        }
        // The distinct keys' rows in one read (`each_keys`), key by key in order: key `d`'s rows of `table` from
        // `from[d]`.
        let mut from = [0u32; CHUNK + 1];
        let mut upto = 0usize;
        from[0] = (table.len() / width) as u32;
        // SAFETY: the reader's view is live (`new`); its rows are those it gave.
        unsafe {
            self.reader.each_keys(&kvs, nk, nd, |d, row| {
                debug_assert!(d >= upto, "a reader's keys' rows in the keys' order");
                while upto < d {
                    upto += 1;
                    from[upto] = (table.len() / width) as u32;
                }
                for &col in &self.cols {
                    table.push(self.reader.get(row, col));
                }
                if self.cols.is_empty() {
                    table.push(0);
                }
                !first
            });
        }
        while upto < nd {
            upto += 1;
            from[upto] = (table.len() / width) as u32;
        }
        // Each distinct key's rows, noted as its lookup (`Lookups::noting`); the rows that shared a key, apart.
        if self.lookups.is_noting() {
            let mut kv = [0i64; 8];
            for d in 0..nd {
                for (q, x) in kv[..nk].iter_mut().enumerate() {
                    *x = kvs[q * CHUNK + d];
                }
                self.lookups.note_key(&kv[..nk], u64::from(from[d + 1] - from[d]));
            }
        }
        self.lookups.note_shared(n.saturating_sub(nd) as u64);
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
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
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

    fn end<N: Rest<S>>(s: &ViewSetup<'_, S, D>, next: &mut N) {
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next.take(o);
            o.n = 0;
        }
    }
}

/// A semi-join over a view: rows with no match are no longer live.
pub struct ViewSemi<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewSemi<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next.take(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for ViewAnti<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next.take(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Source<S> for ViewScan<D> {
    type Setup<'a> = ViewSetup<'a, S, D>;
    fn each<N: Rest<S>>(s: &ViewSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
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
            next.take(o);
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
    /// A value the source gives as it is, no text (a node's path word): the slot's value.
    Value(i64),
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
    /// Each node's value once found (none: no row), by a fast hash (SipHash's was a quarter of the step's CPU).
    by_node: core::cell::RefCell<std::collections::HashMap<i64, Option<i64>, foldhash::fast::FixedState>>,
    /// The site's read ahead of a chunk's nodes not yet found (`ahead`), and its buffer.
    ahead: Option<Box<dyn Fn(&[i64]) + 'a>>,
    nodes: core::cell::RefCell<Vec<i64>>,
    /// Each node read through `read` every time, no value kept (`unmemoized`): a source that keeps its own.
    unmemoized: bool,
}

impl<'a> NodeTextSetup<'a> {
    /// A node's text of slot `from` into `to`, read by the site's `read`, its values in `book`.
    pub fn reading(read: Box<dyn Fn(i64) -> Option<NodeBytes<'a>> + 'a>, from: usize, to: usize, book: Texts) -> Self {
        NodeTextSetup { read, from, node: None, to, book, found: None, or_none: false, by_node: Default::default(), ahead: None, nodes: Default::default(), unmemoized: false }
    }

    /// Each node read through its reader every time, none kept here: a source that keeps its values itself (a node's
    /// path, `node_path`'s words), where a table of them a run was two lookups and an insert a row more than the walk's.
    pub fn unmemoized(mut self) -> Self {
        self.unmemoized = true;
        self
    }

    /// Its chunk's nodes not yet found handed to `f` first, at once (two or more): a source that reads them together
    /// (a node's path, its granules made at once).
    pub fn ahead(mut self, f: Box<dyn Fn(&[i64]) + 'a>) -> Self {
        self.ahead = Some(f);
        self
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
        if self.unmemoized {
            return self.read_value(node);
        }
        if let Some(&v) = self.by_node.borrow().get(&node) {
            return v;
        }
        let v = self.read_value(node);
        self.by_node.borrow_mut().insert(node, v);
        v
    }

    fn read_value(&self, node: i64) -> Option<i64> {
        match (self.read)(node) {
            Some(NodeBytes::Lent(b)) => self.of_bytes(b, true),
            Some(NodeBytes::Made(b)) => self.of_bytes(&b, false),
            Some(NodeBytes::Value(v)) => Some(v),
            None => None,
        }
    }
}

impl<const S: usize> Step<S> for NodeText {
    type Setup<'a> = NodeTextSetup<'a>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &NodeTextSetup<'_>, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if let (Some(ahead), None) = (&s.ahead, s.node) {
            let mut nodes = s.nodes.borrow_mut();
            nodes.clear();
            if s.unmemoized {
                nodes.extend(at[..n].iter().map(|&r| c.cols[s.from][r as usize]));
            } else {
                let by_node = s.by_node.borrow();
                nodes.extend(at[..n].iter().map(|&r| c.cols[s.from][r as usize]).filter(|n| !by_node.contains_key(n)));
            }
            if nodes.len() >= 2 {
                ahead(&nodes);
            }
        }
        for &r in &at[..n] {
            let r = r as usize;
            match s.value(s.node.unwrap_or(c.cols[s.from][r])) {
                Some(v) => c.cols[s.to][r] = v,
                None => c.live[r / 64] &= !(1 << (r % 64)),
            }
        }
        next.take(c);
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
    /// The first atom's columns its probes read (`WKey::Col`), read as each match is given.
    wcols: Vec<u32>,
    bufs: core::cell::RefCell<WitnessBufs>,
    /// SPIKE (`remembering`): the first atom's rows that hold each key, each with its columns the probes read
    /// (`wcols`), kept across chunks: `(row, cols...)` a row.
    remember: core::cell::RefCell<Option<crate::parts::Remembering<std::sync::Arc<[i64]>>>>,
}

/// A witness's round's buffers: the open keys' values, their matches (each one's key's place among the open keys and
/// its columns `wcols`), how far each reached through the probes, and a probe's keys and answers a chunk at a time.
#[derive(Default)]
struct WitnessBufs {
    open: Vec<u16>,
    okv: Vec<i64>,
    taken: Vec<u32>,
    more: Vec<bool>,
    cand: Vec<u16>,
    vals: Vec<i64>,
    stage: Vec<u8>,
    alive: Vec<u32>,
    next: Vec<u32>,
    pk: Vec<i64>,
    held: Vec<bool>,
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
        let mut wcols = Vec::new();
        for (_, ks, _) in &probes {
            for k in ks {
                if let WKey::Col(c) = *k
                    && !wcols.contains(&c)
                {
                    wcols.push(c);
                }
            }
        }
        WitnessSetup { main, keys, probes, passed, lookups, reads, kvs, distinct: Default::default(), wcols, bufs: Default::default(), remember: Default::default() }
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
    fn run<N: Rest<S>>(s: &WitnessSetup<'_, D>, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            next.take(c);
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
        if s.remember.borrow().as_ref().is_some_and(crate::parts::Remembering::on) {
            // SAFETY: the readers' relations are live (`new`).
            unsafe { s.remembered(&kvs, nd, &slot, &mut found, &mut counts) };
        } else {
            s.rounds(&kvs, nd, &slot, &mut found, &mut counts);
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
        next.take(c);
    }
}

impl<D: Site> WitnessSetup<'_, D> {
    /// Each of the `nd` distinct keys' answer (`kvs`' first values its keys', `slot` a probe's slot's value) into
    /// `found`, and the rows each step tried into `counts` (`1 + probes` a key).
    fn rounds(&self, kvs: &[i64], nd: usize, slot: &dyn Fn(usize, usize) -> i64, found: &mut [u64; WORDS], counts: &mut [u64]) {
        let s = self;
        let np = 1 + s.probes.len();
        let nk = s.keys.len();
        for d in 0..nd {
            let mut kv = [0i64; 8];
            for (q, x) in kv[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            s.lookups[0].key(&kv[..nk]);
        }
        s.lookups[0].add(nd as u64, 0, 0);
        // Rounds, as the walk's fused step takes a chunk: each open key's next matches (`per` of them: 4, then twice
        // as many a round) in one call of the first atom's reader, then each probe of every match that reached it in
        // one call of its reader. A key's matches past its first witness are tried no further than its round's; its
        // counts are the walk's, each match taken in order until its first witness.
        let nw = s.wcols.len();
        let mut b = s.bufs.borrow_mut();
        let WitnessBufs { open, okv, taken, more, cand, vals, stage, alive, next: nxt, pk, held } = &mut *b;
        open.clear();
        open.extend(0..nd as u16);
        okv.resize(nk.max(1) * CHUNK, 0);
        pk.resize(8 * CHUNK, 0);
        held.resize(CHUNK, false);
        let (mut start, mut per) = (0u32, 4u32);
        while !open.is_empty() {
            let no = open.len();
            for (i, &d) in open.iter().enumerate() {
                for q in 0..nk {
                    okv[q * CHUNK + i] = kvs[q * CHUNK + d as usize];
                }
            }
            taken.clear();
            taken.resize(no, 0);
            more.clear();
            more.resize(no, false);
            cand.clear();
            vals.clear();
            // SAFETY: the readers' relations are live (`new`); `row` is one the first atom's gave, read before its next call.
            unsafe {
                s.main.each_keys(okv, nk, no, |i, row| {
                    let t = taken[i];
                    taken[i] += 1;
                    if t < start {
                        return true;
                    }
                    if t >= start + per {
                        more[i] = true;
                        return false;
                    }
                    cand.push(i as u16);
                    for &c in &s.wcols {
                        vals.push(s.main.get(row, c));
                    }
                    true
                });
            }
            stage.clear();
            stage.resize(cand.len(), 0);
            alive.clear();
            alive.extend(0..cand.len() as u32);
            for ((p, keys, anti), l) in s.probes.iter().zip(&s.lookups[1..]) {
                nxt.clear();
                if keys.is_empty() {
                    // SAFETY: as above.
                    let h = unsafe { p.exists(&[0; 8]) } != *anti;
                    l.add(alive.len() as u64, 0, if h { alive.len() as u64 } else { 0 });
                    if h {
                        nxt.extend_from_slice(alive);
                    }
                } else {
                    for batch in alive.chunks(CHUNK) {
                        for (q, k) in keys.iter().enumerate() {
                            let col = &mut pk[q * CHUNK..q * CHUNK + batch.len()];
                            for (x, &ci) in col.iter_mut().zip(batch) {
                                let ci = ci as usize;
                                *x = match *k {
                                    WKey::Slot(v) => slot(open[cand[ci] as usize] as usize, v),
                                    WKey::Col(c) => vals[ci * nw + s.wcols.iter().position(|&w| w == c).expect("a column the probes read")],
                                    WKey::Const(v) => v,
                                };
                            }
                        }
                        l.keys_of(pk, keys.len(), batch.len());
                        // SAFETY: as above.
                        unsafe { p.exists_keys(pk, keys.len(), batch.len(), held) };
                        if l.is_noting() {
                            for (b, &got) in held[..batch.len()].iter().enumerate() {
                                let mut pv = [0i64; 8];
                                for (q, v) in pv[..keys.len()].iter_mut().enumerate() {
                                    *v = pk[q * CHUNK + b];
                                }
                                l.note_key(&pv[..keys.len()], u64::from(got != *anti));
                            }
                        }
                        let mut h = 0;
                        for (&ci, &got) in batch.iter().zip(held.iter()) {
                            if got != *anti {
                                h += 1;
                                stage[ci as usize] += 1;
                                nxt.push(ci);
                            }
                        }
                        l.add(batch.len() as u64, 0, h);
                    }
                }
                core::mem::swap(alive, nxt);
            }
            // Each key's matches in order until its first witness: the walk's counts.
            let full = s.probes.len() as u8;
            let mut ci = 0;
            let mut kept = 0;
            while ci < cand.len() {
                let i = cand[ci] as usize;
                let d = open[i] as usize;
                let tally = &mut counts[d * np..(d + 1) * np];
                let mut witness = false;
                while ci < cand.len() && cand[ci] as usize == i {
                    if !witness {
                        tally[0] += 1;
                        s.lookups[0].found.set(s.lookups[0].found.get() + 1);
                        for t in &mut tally[1..=stage[ci] as usize] {
                            *t += 1;
                        }
                        // Noted as the walk asks them (`Lookups::noting`): each probe this match reached, its key and
                        // whether it held, up to the first that did not.
                        if s.lookups[1..].iter().any(|l| l.is_noting()) {
                            for (pi, ((_, keys, _), l)) in s.probes.iter().zip(&s.lookups[1..]).enumerate().take(stage[ci] as usize + 1) {
                                let mut k = [0i64; 8];
                                for (x, w) in k.iter_mut().zip(keys) {
                                    *x = match *w {
                                        WKey::Slot(v) => slot(d, v),
                                        WKey::Col(c) => vals[ci * nw + s.wcols.iter().position(|&w| w == c).expect("a column the probes read")],
                                        WKey::Const(v) => v,
                                    };
                                }
                                l.note_key(&k[..keys.len()], u64::from(pi < stage[ci] as usize));
                            }
                        }
                        witness = stage[ci] == full;
                    }
                    ci += 1;
                }
                if witness {
                    found[d / 64] |= 1 << (d % 64);
                    more[i] = false;
                }
            }
            for i in 0..no {
                if more[i] {
                    open[kept] = open[i];
                    kept += 1;
                }
            }
            open.truncate(kept);
            start += per;
            per = per.saturating_mul(2);
        }
        // Each distinct key's lookup of the first atom, noted with the matches it took (the walk's: until its witness).
        if s.lookups[0].is_noting() {
            let mut kv = [0i64; 8];
            for d in 0..nd {
                for (q, x) in kv[..nk].iter_mut().enumerate() {
                    *x = kvs[q * CHUNK + d];
                }
                s.lookups[0].note_key(&kv[..nk], counts[d * np]);
            }
        }
    }

    /// SPIKE: `rounds`' answers and counts, each key's first-atom rows that hold it (and their columns the probes read)
    /// from the table where it holds the key, else read (`each_keys`) and kept; then rounds over those rows, a key's
    /// next row each, each probe of a round's rows in one call (`exists_keys`): the same rows tried in the same order,
    /// so the same answers.
    ///
    /// # Safety
    ///
    /// The readers' relations are live (`new`).
    unsafe fn remembered(&self, kvs: &[i64], nd: usize, slot: &dyn Fn(usize, usize) -> i64, found: &mut [u64; WORDS], counts: &mut [u64]) {
        let s = self;
        let np = 1 + s.probes.len();
        let nk = s.keys.len();
        let stride = 1 + s.wcols.len();
        let mut rb = s.remember.borrow_mut();
        let rm = rb.as_mut().expect("a remembering witness");
        let mut b = s.bufs.borrow_mut();
        let WitnessBufs { pk, held, .. } = &mut *b;
        pk.resize(8 * CHUNK, 0);
        held.resize(CHUNK, false);
        s.lookups[0].add(nd as u64, 0, 0);
        // Each key's rows: held, or its key gathered to read (`miss_kv`, the `u`th at `miss_of[u]`).
        rm.got.clear();
        rm.miss_of.clear();
        for d in 0..nd {
            let mut k = [0i64; 8];
            for (q, x) in k[..nk].iter_mut().enumerate() {
                *x = kvs[q * CHUNK + d];
            }
            let hit = rm.get(&k[..nk]);
            if hit.is_none() {
                let u = rm.miss_of.len();
                for q in 0..nk {
                    rm.miss_kv[q * CHUNK + u] = kvs[q * CHUNK + d];
                }
                rm.miss_of.push(d as u16);
            }
            rm.got.push(hit);
        }
        let nm = rm.miss_of.len();
        if nm > 0 {
            let mut rows: Vec<Vec<i64>> = vec![Vec::new(); nm];
            // SAFETY: the caller's; `r` a row the first atom gave, read before its next.
            unsafe {
                s.main.each_keys(&rm.miss_kv, nk, nm, |u, r| {
                    rows[u].push(i64::from(r));
                    for &c in &s.wcols {
                        rows[u].push(s.main.get(r, c));
                    }
                    true
                });
            }
            for (u, r) in rows.into_iter().enumerate() {
                let mut k = [0i64; 8];
                for (q, x) in k[..nk].iter_mut().enumerate() {
                    *x = rm.miss_kv[q * CHUNK + u];
                }
                let a: std::sync::Arc<[i64]> = r.into();
                let d = rm.miss_of[u] as usize;
                rm.got[d] = Some(a.clone());
                rm.put(&k[..nk], a);
            }
        }
        // The rounds: each key's next holding row (`next[d]`, of its `got`), then each probe of them.
        let col_at = |c: u32| s.wcols.iter().position(|&x| x == c).expect("a column the probes read");
        let mut next = [0u32; CHUNK];
        let mut live: Vec<u16> = (0..nd as u16).filter(|&d| rm.got[d as usize].as_ref().is_some_and(|g| !g.is_empty())).collect();
        let mut tried: Vec<(u16, u32)> = Vec::with_capacity(live.len());
        while !live.is_empty() {
            tried.clear();
            live.retain(|&d| {
                let g = rm.got[d as usize].as_ref().expect("a key's rows");
                let i = next[d as usize] as usize;
                if i * stride >= g.len() {
                    return false;
                }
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
                if keys.is_empty() {
                    // SAFETY: the caller's.
                    let h = unsafe { v.exists(&[0; 8]) };
                    held[..tried.len()].fill(h);
                } else {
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
                    // SAFETY: the caller's.
                    unsafe { v.exists_keys(pk, keys.len(), tried.len(), held) };
                }
                let mut i = 0;
                tried.retain(|&(d, _)| {
                    let h = held[i] != *anti;
                    i += 1;
                    l.add(1, 0, u64::from(h));
                    counts[d as usize * np + 1 + p] += u64::from(h);
                    h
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    /// A reader of rows `(key, col 0)` held by key, counting its calls: `each` and `exists` a key, `each_keys` and
    /// `exists_keys` a chunk.
    #[derive(Default)]
    struct Held {
        rows: Vec<(i64, i64)>,
        each: Cell<u64>,
        chunks: Cell<u64>,
        asked: Cell<u64>,
    }

    impl ViewRead for &Held {
        unsafe fn each(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
            self.each.set(self.each.get() + 1);
            for (r, &(k, _)) in self.rows.iter().enumerate() {
                if k == kv[0] && !f(r as u32) {
                    return;
                }
            }
        }
        unsafe fn scan(&self, _: &[i64; 8], _: impl FnMut(u32) -> bool) {
            unreachable!("a witness scans none")
        }
        unsafe fn get(&self, r: u32, _: u32) -> i64 {
            self.rows[r as usize].1
        }
        unsafe fn exists(&self, kv: &[i64; 8]) -> bool {
            self.asked.set(self.asked.get() + 1);
            self.rows.iter().any(|&(k, _)| k == kv[0])
        }
        unsafe fn each_keys(&self, kvs: &[i64], _: usize, nd: usize, mut f: impl FnMut(usize, u32) -> bool) {
            self.chunks.set(self.chunks.get() + 1);
            for d in 0..nd {
                for (r, &(k, _)) in self.rows.iter().enumerate() {
                    if k == kvs[d] && !f(d, r as u32) {
                        break;
                    }
                }
            }
        }
        unsafe fn exists_keys(&self, kvs: &[i64], _: usize, n: usize, held: &mut [bool]) {
            self.chunks.set(self.chunks.get() + 1);
            for (j, h) in held[..n].iter_mut().enumerate() {
                *h = self.rows.iter().any(|&(k, _)| k == kvs[j]);
            }
        }
    }

    struct Test;
    impl Site for Test {
        type Rows<'a> = &'a rerail_blocks::relation::Relation;
        type Probed<'a> = crate::parts::InPlace<'a>;
        type Sink<'a> = crate::parts::Out;
        type View<'a> = &'a Held;
    }

    /// A witness (`r(d) :- k(d), m(d, n), !x(n)`) reads its first atom's rows of a chunk's open keys in one call
    /// (`each_keys`, setfix's one probe a chunk) and tests its probe on every match a call (`exists_keys`), not a
    /// call a key or a match: a round each open key's next 4 matches, then 8, 16, until each has its first witness.
    /// Its counts are the walk's, each key's matches taken in order until its first witness. A call a key and a
    /// match, `rf_local_rr_dk`'s 69 k lookups cost 1.3 s against the walk's 0.24 s, which asks a chunk at a time.
    #[test]
    fn a_witness_reads_its_matches_and_tests_its_probes_a_chunk_at_once() {
        // Key d < 100 has nodes 10d .. 10d + d % 5; x holds the nodes ending 0 or 1, so key d has a witness (its
        // third node) when d % 5 >= 3. Key 1000 has 30 nodes, x holding its first 12: its witness the 13th, in the
        // third round.
        let mut rows: Vec<(i64, i64)> = (0..100i64).flat_map(|d| (0..d % 5).map(move |i| (d, 10 * d + i))).collect();
        rows.extend((0..30).map(|i| (1_000, 20_000 + 10 * i + i64::from(i >= 12) * 5)));
        let m = Held { rows, ..Held::default() };
        let x = Held { rows: (0..21_000i64).filter(|n| n % 10 < 2).map(|n| (n, n)).collect(), ..Held::default() };
        let s: WitnessSetup<'_, Test> = WitnessSetup::over(&m, vec![Val::Slot(0)], vec![(&x, vec![WKey::Col(0)], true)]);
        // Each key d < 100 three times (rows that share a key share its answer), then key 1000.
        let mut c = Chunk::<1>::boxed();
        c.set_all_live(301);
        for r in 0..300 {
            c.cols[0][r] = (r % 100) as i64;
        }
        c.cols[0][300] = 1_000;
        // The chain past the witness: the rows it keeps.
        struct Kept(Vec<i64>);
        impl crate::parts::Rest<1> for Kept {
            fn take(&mut self, c: &mut Chunk<1>) {
                self.0 = (0..c.n).filter(|&r| c.is_live(r)).map(|r| c.cols[0][r]).collect();
            }
            fn ends(&mut self) {}
        }
        let mut kept = Kept(vec![]);
        Witness::<Test>::run(&s, &mut c, &mut kept);
        let kept = kept.0;
        let mut want: Vec<i64> = (0..300).map(|r| r % 100).filter(|d| d % 5 >= 3).collect();
        want.push(1_000);
        assert_eq!(kept, want, "each key with a node x does not hold");
        assert_eq!((m.chunks.get(), m.each.get()), (3, 0), "the first atom read a round at once (4, 8, 16 matches a key), never a key at a time");
        assert_eq!((x.chunks.get(), x.asked.get()), (3, 0), "the probe asked a round's matches at once, never a match at a time");
        // As the walk counts: key d % 5 == 3 or 4 tries three nodes (its witness the third), others all; key 1000 13.
        let tried: u64 = (0..100i64).map(|d| match d % 5 { 3 | 4 => 3, k => k as u64 }).sum();
        let passed = s.passed.borrow().clone();
        assert_eq!(passed[0], 3 * tried + 13, "the matches tried, counted for each row");
        let held: u64 = (0..100i64).map(|d| u64::from(d % 5 >= 3)).sum();
        assert_eq!(passed[1], 3 * held + 1, "a probe's rows that held: one a witness");
    }
}
