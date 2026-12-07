//! A view's parts (`node`, `child`, `field` and the rest, read in place, and the `has` axis): a view's rows lie in its
//! batch's documents, so its matches are found through its site's reader (`Site::View`: setfix's, its index, a
//! parent's children, a node's own row, a walk of the tape) and its tests are the reader's. What a part adds is the chunked
//! work after: each match's columns read once into a table, its row program a batch at a time, its rows out a column
//! at a time (`parts::kept`, `parts::give`).

use rerail_join_chunk::{CHUNK, Chunk, WORDS};
use rerail_join_site::{Distinct, Flat, Lookups, Val, ViewForm, give, kept};
use rerail_jp_chain::{Rest, Source, Step};
use rerail_jp_rowprog::{BATCH, Bind, Read, RowProg, Src};
pub use rerail_join_site::{NoView, ViewRead};


/// A view part's setup: its reader (its site's, `Site::View`), its keys (their values a binding's), the view's
/// columns its table holds (its row program's columns their places), and its program (no tests: the reader's).
pub struct ViewSetup<'a, const S: usize, F: ViewForm> {
    reader: F::Data<'a>,
    keys: Vec<Val>,
    cols: Vec<u32>,
    prog: RowProg,
    plain: Option<Vec<(usize, usize)>>,
    carry: Vec<usize>,
    out: core::cell::RefCell<rerail_join_chunk::Boxed<S>>,
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's keys' rows as its reader found them (`ViewRead::find`), kept, grown not made a chunk.
    found: core::cell::RefCell<Vec<u32>>,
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

impl<'a, const S: usize, F: ViewForm> ViewSetup<'a, S, F> {
    /// A part of a view `reader` reads, its keys `keys` (in its record's order), the view's columns `cols` and its
    /// program `prog` over them (its tests dropped: the reader's), its rows carrying `carry`.
    pub fn over(reader: F::Data<'a>, keys: Vec<Val>, cols: Vec<usize>, mut prog: RowProg, carry: Vec<usize>) -> Self {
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
            found: Default::default(),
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
    pub fn reader(&self) -> &F::Data<'a> {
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
        self.lookups.keys_of(&kvs, nk, nd);
        // The chunk's distinct keys looked up together, then each found row's columns read into the table, a row a
        // match: the table's row `t` is the found row `t`.
        let mut found = self.found.borrow_mut();
        let mut from = [0u32; CHUNK + 1];
        // SAFETY: the reader's view is live (`new`); its rows are those it gave.
        unsafe { self.reader.find(&kvs, nd, first, &mut found, &mut from) };
        let width = self.width();
        let base = (table.len() / width) as u32;
        table.reserve(found.len() * width);
        for &row in found.iter() {
            for &col in &self.cols {
                // SAFETY: `row` is one its last `find` gave.
                table.push(unsafe { self.reader.get(row, col) });
            }
            if self.cols.is_empty() {
                table.push(0);
            }
        }
        let before = pairs.len();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            pairs.extend((base + from[d as usize]..base + from[d as usize + 1]).map(|t| (r, t)));
        }
        self.lookups.add(nd as u64, 0, (pairs.len() - before) as u64);
        self.lookups.note_keys(&kvs, nk, n, nd, |d| u64::from(from[d + 1] - from[d]));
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
pub struct ViewJoin<F: ViewForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ViewForm> Step<S> for ViewJoin<F> {
    type Setup<'a> = ViewSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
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

    fn end<N: Rest<S>>(s: &ViewSetup<'_, S, F>, next: &mut N) {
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
pub struct ViewSemi<F: ViewForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ViewForm> Step<S> for ViewSemi<F> {
    type Setup<'a> = ViewSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next.take(c);
    }
}

/// An anti-join over a view: rows with a match are no longer live.
pub struct ViewAnti<F: ViewForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ViewForm> Step<S> for ViewAnti<F> {
    type Setup<'a> = ViewSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ViewSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next.take(c);
    }
}

/// A scan of a view, its keys constants (a kind's nodes, a field's rows): its rows that pass the reader, through its
/// program a chunk at a time, as a scan's (`parts::Scan`).
pub struct ViewScan<F: ViewForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ViewForm> Source<S> for ViewScan<F> {
    type Setup<'a> = ViewSetup<'a, S, F>;
    fn each<N: Rest<S>>(s: &ViewSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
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

/// A witness's key (`witness_probe`'s): a slot of the binding, a column of the first atom's match, a constant.
#[derive(Clone, Copy, Debug)]
pub enum WKey {
    Slot(usize),
    Col(u32),
    Const(i64),
}

/// A witness (`witness_count_one`, decision 0277): each live row kept where its first atom has a match whose every
/// probe after holds (a row of its keys, an anti-join's none), as the CPU's walk takes them; its rows otherwise as
/// they came (no bind). Read through its form's readers (`ViewForm`), so its witnesses are the site's. It counts,
/// as the walk does, the first atom's matches it tried and each probe's rows that held (`passed`).
pub struct Witness<F: ViewForm>(core::marker::PhantomData<F>);
pub struct WitnessSetup<'a, F: ViewForm> {
    main: F::Data<'a>,
    keys: Vec<Val>,
    probes: Vec<(F::Data<'a>, Vec<WKey>, bool)>,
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

impl<'a, F: ViewForm> WitnessSetup<'a, F> {
    /// Its readers: its first atom's, then each probe's.
    pub fn readers(&self) -> impl Iterator<Item = &F::Data<'a>> {
        core::iter::once(&self.main).chain(self.probes.iter().map(|p| &p.0))
    }

    /// A witness of `main` (its site's reader) by `keys`, its probes each `(reader, keys, anti)`.
    pub fn over(main: F::Data<'a>, keys: Vec<Val>, probes: Vec<(F::Data<'a>, Vec<WKey>, bool)>) -> Self {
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
        WitnessSetup { main, keys, probes, passed, lookups, reads, kvs, distinct: Default::default(), wcols, bufs: Default::default() }
    }
}

impl<const S: usize, F: ViewForm> Step<S> for Witness<F> {
    type Setup<'a> = WitnessSetup<'a, F>;
    fn run<N: Rest<S>>(s: &WitnessSetup<'_, F>, c: &mut Chunk<S>, next: &mut N) {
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
                    let mut any = [false];
                    // SAFETY: as above.
                    unsafe { p.exists_keys(&[], 0, 1, &mut any) };
                    let h = any[0] != *anti;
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
                        // Each probe key noted with whether it held (its rows read, as the walk's one-row test).
                        l.note_keys(pk, keys.len(), batch.len(), batch.len(), |j| u64::from(held[j] != *anti));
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
        // Each distinct key noted with its first atom's matches tried, and the rows that shared another's key.
        s.lookups[0].note_keys(&kvs, nk, n, nd, |d| counts[d * np]);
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

/// Slot `to` of each live row: node `from`'s text read in place through its batch's views' directory
/// (`rerail_reads::dir_reads`), either as a made text in `book` or (`found`) its atom id in `atoms`.
/// A node the directory does not hold (comment/match span or foreign batch) increments `unheld` and drops the row.
pub struct NodeText;
pub struct NodeTextSetup {
    pub b: *const *mut u8,
    pub dir: *const rerail_reads::views::ViewDir,
    pub atoms: *const u8,
    pub book: rerail_jp_text::Texts,
    pub from: usize,
    pub to: usize,
    pub lines: bool,
    pub found: bool,
    pub or_none: bool,
    pub unheld: core::cell::Cell<u64>,
}

impl NodeTextSetup {
    /// Resolves `dir_ref` (`rerail_blocks::descriptor::Ref`) through the host descriptor table `b`.
    ///
    /// # Safety
    /// `dir_ref` must name a live `ViewDir` in `b` for the duration of the run.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn from_dir_ref(
        b: *const u64,
        dir_ref: u64,
        atoms: *const u8,
        book: rerail_jp_text::Texts,
        from: usize,
        to: usize,
        lines: bool,
        found: bool,
        or_none: bool,
    ) -> Self {
        let b = b.cast::<*mut u8>();
        let dir = unsafe { (*b.add((dir_ref >> 32) as usize)).cast_const().wrapping_add(dir_ref as u32 as usize).cast::<rerail_reads::views::ViewDir>() };
        NodeTextSetup { b, dir, atoms, book, from, to, lines, found, or_none, unheld: Default::default() }
    }
}

impl<const S: usize> Step<S> for NodeText {
    type Setup<'a> = NodeTextSetup;
    fn run<N: Rest<S>>(s: &NodeTextSetup, c: &mut Chunk<S>, next: &mut N) {
        use rerail_reads::views::{NO_DOC, NO_SPAN, ViewDir};
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            next.take(c);
            return;
        }
        let mut last_m = NO_DOC;
        let mut last_doc: Option<rerail_reads::view_reads::Doc<'_>> = None;
        for &r in &at[..n] {
            let r = r as usize;
            let cell = c.cols[s.from][r];
            if cell < 0 || s.dir.is_null() {
                s.unheld.set(s.unheld.get() + 1);
                c.live[r / 64] &= !(1 << (r % 64));
                continue;
            }
            // SAFETY: `s.dir` and `s.b` are kept alive by the caller for the duration of the run.
            let m = unsafe { ViewDir::doc_of_cell(s.dir, cell, last_m) };
            if m == NO_DOC {
                s.unheld.set(s.unheld.get() + 1);
                c.live[r / 64] &= !(1 << (r % 64));
                continue;
            }
            if m != last_m || last_doc.is_none() {
                last_m = m;
                last_doc = Some(unsafe { rerail_reads::dir_reads::doc(s.b, s.dir, m) });
            }
            let doc = last_doc.as_ref().expect("doc just loaded");
            let low = unsafe { ViewDir::pos_of_cell(s.dir, cell) };
            let text_opt = if doc.line_span(low) != NO_SPAN {
                if !s.lines {
                    c.live[r / 64] &= !(1 << (r % 64));
                    continue;
                }
                doc.line_text(low)
            } else {
                let l = doc.number(low);
                if l == u32::MAX {
                    s.unheld.set(s.unheld.get() + 1);
                    c.live[r / 64] &= !(1 << (r % 64));
                    continue;
                }
                doc.text(l)
            };
            let Some(text) = text_opt else {
                s.unheld.set(s.unheld.get() + 1);
                c.live[r / 64] &= !(1 << (r % 64));
                continue;
            };
            let bytes = text.as_bytes();
            if s.found {
                // SAFETY: the run's atoms' directory, its blocks mapped while the class runs.
                match unsafe { rerail_blocks::atoms::find_through(s.atoms, bytes, rerail_blocks::atoms::text_hash(bytes)) } {
                    Some(a) => c.cols[s.to][r] = i64::from(a),
                    None if s.or_none => c.cols[s.to][r] = rerail_jp_text::NO_ATOM,
                    None => c.live[r / 64] &= !(1 << (r % 64)),
                }
            } else {
                c.cols[s.to][r] = s.book.borrow_mut().made(bytes);
            }
        }
        next.take(c);
    }
}
