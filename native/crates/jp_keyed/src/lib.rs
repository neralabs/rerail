//! A join class's probes by key (join class crates, step b):
//! a join's, a semi-join's and an anti-join's, through its site's probe.

use rerail_join_chunk::{CHUNK, Chunk, WORDS};
use rerail_jp_chain::{Rest, Step};
use rerail_jp_rowprog::{Bind, Read, RowProg, Src};
use rerail_join_site::*;



pub struct ProbeSetup<'a, const S: usize, F: ProbeForm> {
    pub probed: F::Data<'a>,
    pub keys: Vec<(Val, usize)>,
    /// Values its probed reads after the keys' (`kv` past them, `CHUNK` a value): the ends of a range it narrows
    /// each key's candidates to (`bounded`). Empty: none.
    pub ends: Vec<Val>,
    /// Its row program: its tests, operations and binds of a match.
    pub prog: RowProg,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Vec<usize>,
    /// Its row program's plain binds, each `(probe column, slot)`, where it has nothing else (`RowProg::is_plain`).
    pub plain: Option<Vec<(usize, usize)>>,
    /// Its matches not yet given on (a join's), and how many.
    pub out: core::cell::RefCell<rerail_join_chunk::Boxed<S>>,
    /// A chunk's matches: each its row's place in the chunk and the match's place in the index.
    pub pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key), and their candidates' spans.
    pub kv: core::cell::RefCell<Vec<i64>>,
    pub spans: core::cell::RefCell<Vec<(u16, u32, u32)>>,
    /// A chunk's distinct keys (`Distinct`), and the places that hold each, a key's after the one before's.
    pub distinct: core::cell::RefCell<Distinct>,
    pub held: core::cell::RefCell<Vec<u32>>,
    /// Its matches (the first), and each passed count (`RowProg::filter`): the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
    /// Its lookups (a profile's).
    pub lookups: Lookups,
    /// A plain probe's held matches' bound columns (`held_binds`), and a column's values at them.
    pub flat: core::cell::RefCell<Vec<i64>>,
    pub gathered: core::cell::RefCell<Vec<i64>>,
    /// A chunk's candidates tested a key column at a time (`holding`): their places, keys, a column's values at them,
    /// and whether each holds its key so far.
    pub cands: core::cell::RefCell<Cands>,
}

/// Candidate buffers tested a key column at a time: places, keys, a column's values, and whether each holds its key.
pub type Cands = (Vec<u32>, Vec<u16>, Vec<i64>, Vec<bool>);

/// A probe's chunk's live rows' places (`at`), each one's distinct key (`of`), and where each distinct key's matches
/// begin among the held ones (`from`): only the first rows' and keys' are written and read. The thread's
/// (`with_places`): zeroed at each chunk's probe (8 KB), they cost more than a probe of a few keys; a probe setup's
/// own, allocated with it, cost more again (setups outnumber chunks: 3.9 G on the data layer's 50 files).
pub struct Places {
    pub at: [u16; CHUNK],
    pub of: [u16; CHUNK],
    pub from: [u32; CHUNK + 1],
}

impl Default for Places {
    fn default() -> Self {
        Places { at: [0; CHUNK], of: [0; CHUNK], from: [0; CHUNK + 1] }
    }
}

std::thread_local! {
    /// The thread's probe places (`Places`), zeroed once.
    static PLACES: core::cell::RefCell<Box<Places>> = core::cell::RefCell::new(Box::default());
}

/// `f` of the thread's probe places; a probe inside another's (a lookup's rows made by a join of their own) its own.
pub fn with_places<R>(f: impl FnOnce(&mut Places) -> R) -> R {
    let mut f = Some(f);
    let r = PLACES.try_with(|cell| cell.try_borrow_mut().ok().map(|mut p| (f.take().expect("once"))(&mut p)));
    match r {
        Ok(Some(r)) => r,
        _ => (f.take().expect("once"))(&mut Places::default()),
    }
}


impl<'a, const S: usize, F: ProbeForm> ProbeSetup<'a, S, F> {
    /// A probe through `probed` (its form's data: its columns the keys', then the binds'), its `keys` and row program
    /// `prog`.
    pub fn over(probed: F::Data<'a>, keys: Vec<(Val, usize)>, prog: RowProg) -> Self {
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let kv = vec![0; keys.len() * CHUNK];
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = vec![0; 1 + prog.passed.len()];
        ProbeSetup { probed, keys, ends: Vec::new(), prog, carry: (0..S).collect(), plain, out: core::cell::RefCell::new(out), pairs: Default::default(), kv: core::cell::RefCell::new(kv), spans: Default::default(), distinct: Default::default(), held: Default::default(), passed: core::cell::RefCell::new(passed), lookups: Lookups::default(), flat: Default::default(), gathered: Default::default(), cands: Default::default() }
    }

    /// It, its probed handed the values `ends` after the keys' (`Probed::spans`'s `kv`, past `nkeys`): a range's ends.
    pub fn bounded(mut self, ends: Vec<Val>) -> Self {
        self.kv.get_mut().resize((self.keys.len() + ends.len()) * CHUNK, 0);
        self.ends = ends;
        self
    }

    /// It, its matches carrying only `slots` of their rows (those bound before it: the rest are bound after, or
    /// never read).
    pub fn carrying(mut self, slots: Vec<usize>) -> Self {
        self.carry = slots;
        self
    }

    /// `c`'s live rows' places into `at`, their distinct keys' values key by key into `kv` (`Distinct::of`: each
    /// row's key's place there into `of`), and each distinct key's candidates' spans into `spans`, in its place's
    /// order: how many rows, and how many distinct keys. A key a chunk's rows share is looked up once. A chunk all
    /// live, each key's column is copied whole; else gathered at the places.
    #[inline(never)]
    pub fn spans(&self, c: &Chunk<S>, at: &mut [u16; CHUNK], of: &mut [u16; CHUNK], kv: &mut [i64], spans: &mut Vec<(u16, u32, u32)>) -> (usize, usize) {
        spans.clear();
        let n = c.live_rows(at);
        if self.probed.empty() || n == 0 {
            return (0, 0);
        }
        let dense = n == c.n;
        for (i, v) in self.keys.iter().map(|k| k.0).chain(self.ends.iter().copied()).enumerate() {
            let vals = &mut kv[i * CHUNK..i * CHUNK + n];
            match v {
                Val::Slot(k) if dense => vals.copy_from_slice(&c.cols[k][..n]),
                Val::Slot(k) => {
                    let col = &c.cols[k];
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = col[r as usize & (CHUNK - 1)];
                    }
                }
                Val::Const(x) => vals.fill(x),
            }
        }
        let nd = self.distinct.borrow_mut().of(kv, self.keys.len() + self.ends.len(), n, of);
        self.probed.spans(self.keys.len(), kv, nd, spans);
        (n, nd)
    }

    /// Each distinct key's places that hold it (`held`, a key's after the one before's: key `d`'s from `from[d]` to
    /// `from[d + 1]`), from `spans` (`spans`'s, in key order); only its first where `first`. How many candidates
    /// were tried.
    #[inline(never)]
    pub fn holding(&self, spans: &[(u16, u32, u32)], kv: &[i64], nd: usize, first: bool, held: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) -> u64 {
        held.clear();
        let most: usize = spans.iter().map(|&(_, lo, hi)| (hi - lo) as usize).sum();
        // Every candidate tried (not only each key's first) and compared: its key columns read a column at a time
        // over them all (`At::gather`, a relation's where its rows lie), not a value a candidate and column.
        if !first && !(<F::Data<'a> as Probed>::EXACT || self.probed.exact()) && most > 1 {
            let (ps, ds, vals, ok) = &mut *self.cands.borrow_mut();
            ps.clear();
            ds.clear();
            for &(d, lo, hi) in spans {
                ps.extend(lo..hi);
                ds.extend(core::iter::repeat_n(d, (hi - lo) as usize));
            }
            ok.clear();
            ok.resize(most, true);
            vals.resize(most, 0);
            for i in 0..self.keys.len() {
                self.probed.gather(i, ps, vals);
                let key = &kv[i * CHUNK..];
                for ((o, &v), &d) in ok.iter_mut().zip(vals.iter()).zip(ds.iter()) {
                    *o &= v == key[d as usize];
                }
            }
            let mut next = 0usize;
            for (t, (&p, &d)) in ps.iter().zip(ds.iter()).enumerate() {
                let d = d as usize;
                while next <= d {
                    from[next] = held.len() as u32;
                    next += 1;
                }
                if ok[t] {
                    held.push(p);
                }
            }
            while next <= nd {
                from[next] = held.len() as u32;
                next += 1;
            }
            return most as u64;
        }
        held.reserve(most);
        let room = &mut held.spare_capacity_mut()[..most];
        let (mut k, mut tried, mut next) = (0usize, 0u64, 0usize);
        for &(d, lo, hi) in spans {
            let d = d as usize;
            while next <= d {
                from[next] = k as u32;
                next += 1;
            }
            if first && k > from[d] as usize {
                continue;
            }
            for p in lo..hi {
                tried += 1;
                room[k].write(p);
                if self.holds(p, kv, d) {
                    k += 1;
                    if first {
                        break;
                    }
                }
            }
        }
        while next <= nd {
            from[next] = k as u32;
            next += 1;
        }
        // SAFETY: places [0, k) of `held` are written above, `k <= most` its room's.
        unsafe { held.set_len(k) };
        tried
    }

    /// Whether place `p` holds row `j`'s keys (`kv`'s, key by key).
    #[inline(always)]
    pub fn holds(&self, p: u32, kv: &[i64], j: usize) -> bool {
        let x = &self.probed;
        if <F::Data<'a> as Probed>::EXACT || x.exact() {
            return true;
        }
        match self.keys.len() {
            1 => x.at(p, 0) == kv[j],
            2 => (x.at(p, 0) == kv[j]) & (x.at(p, 1) == kv[CHUNK + j]),
            3 => (x.at(p, 0) == kv[j]) & (x.at(p, 1) == kv[CHUNK + j]) & (x.at(p, 2) == kv[2 * CHUNK + j]),
            nk => (0..nk).fold(true, |ok, i| ok & (x.at(p, i) == kv[i * CHUNK + j])),
        }
    }

    /// The matches of `c`'s live rows, each its row's place and the match's place, in the rows' order and each one's
    /// candidates', into `pairs`; only each row's first where `first`. A pass over the rows a step: their keys, their
    /// candidates' spans, then their places, so no row's loads wait on another's.
    #[inline(never)]
    pub fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>) {
        self.matched(c, first, pairs, false);
    }

    /// `find`, or where `by_held`, each pair's second its match's place in `held` (its key's, read once however many
    /// rows share the key), not the match's place.
    #[inline(always)]
    pub fn matched(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, by_held: bool) {
        with_places(|p| self.matched_in(c, first, pairs, by_held, p))
    }

    #[inline(always)]
    fn matched_in(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, by_held: bool, places: &mut Places) {
        let Places { at, of, from } = places;
        let mut kv = self.kv.borrow_mut();
        let mut spans = self.spans.borrow_mut();
        let (n, nd) = self.spans(c, at, of, &mut kv, &mut spans);
        if n == 0 {
            return;
        }
        let mut held = self.held.borrow_mut();
        let tried = self.holding(&spans, &kv, nd, first, &mut held, from);
        let base = pairs.len();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let (lo, hi) = (from[d as usize], from[d as usize + 1]);
            if by_held {
                pairs.extend((lo..hi).map(|t| (r, t)));
            } else {
                pairs.extend(held[lo as usize..hi as usize].iter().map(|&p| (r, p)));
            }
        }
        self.lookups.add(nd as u64, tried, (pairs.len() - base) as u64);
        self.lookups.keys_of(&kv, self.keys.len() + self.ends.len(), nd);
        self.lookups.note_chunk(&kv, self.keys.len() + self.ends.len(), n, nd, &spans);
    }

    /// A join's plain binds (`plain`, each `(probe column, slot)`) of the chunk's matches: the pairs (`matched`'s by
    /// `held`), and each held match's bound columns read once into `flat` (`w` wide, row-major), a column at a time.
    #[inline(never)]
    pub fn held_binds(&self, c: &Chunk<S>, binds: &[(usize, usize)], pairs: &mut Vec<(u16, u32)>, flat: &mut Vec<i64>) -> usize {
        self.matched(c, false, pairs, true);
        let held = self.held.borrow();
        let w = binds.iter().map(|&(col, _)| col + 1).max().unwrap_or(0);
        // Grown, not cleared: only the bound columns are written and read (`Flat`), so a chunk zeroes none of it (a
        // clear and fill a chunk was annotation_reachable's second largest cost by class).
        if flat.len() < held.len() * w {
            flat.resize(held.len() * w, 0);
        }
        let mut vals = self.gathered.borrow_mut();
        vals.resize(held.len(), 0);
        for &(col, _) in binds {
            self.probed.gather(col, &held, &mut vals);
            for (t, &v) in vals.iter().enumerate() {
                flat[t * w + col] = v;
            }
        }
        w
    }

    /// Of `pairs`, those its row program keeps (`kept`).
    pub fn kept(&self, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, exists: bool) {
        kept(&self.prog, c, pairs, &self.probed, exists, &mut self.passed.borrow_mut());
    }

    /// Column `col` of the probe's place `p`.
    #[inline(always)]
    pub fn at(&self, p: u32, col: usize) -> i64 {
        self.probed.at(p, col)
    }

    /// `exists`'s rows of a probe with no tests: each distinct key's first holding candidate, the rows whose key it is
    /// set in `found`.
    #[inline(always)]
    fn exists_any(&self, c: &Chunk<S>, found: &mut [u64; WORDS], places: &mut Places) {
        let Places { at, of, .. } = places;
        let mut kv = self.kv.borrow_mut();
        let mut spans = self.spans.borrow_mut();
        let (n, nd) = self.spans(c, at, of, &mut kv, &mut spans);
        // Each distinct key's first holding candidate, and no candidate past it.
        let mut any = [0u64; WORDS];
        let (mut tried, mut held) = (0u64, 0u64);
        for &(d, lo, hi) in spans.iter() {
            let d = d as usize;
            if any[d / 64] >> (d % 64) & 1 != 0 {
                continue;
            }
            for p in lo..hi {
                tried += 1;
                if self.holds(p, &kv, d) {
                    any[d / 64] |= 1 << (d % 64);
                    break;
                }
            }
        }
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let hit = any[d as usize / 64] >> (d % 64) & 1;
            held += hit;
            found[(r as usize / 64) & (WORDS - 1)] |= hit << (r % 64);
        }
        self.lookups.add(nd as u64, tried, held);
        self.lookups.keys_of(&kv, self.keys.len() + self.ends.len(), nd);
        self.lookups.note_chunk(&kv, self.keys.len() + self.ends.len(), n, nd, &spans);
    }

    /// Of `c`'s live rows, those with a match (that passes the program's tests) no longer live where `no`, else
    /// those with none.
    #[inline(never)]
    pub fn exists(&self, c: &mut Chunk<S>, no: bool) {
        let mut found = [0u64; WORDS];
        // A program that filters (`RowProg::filters`: a probe's fused filters, its part made a semi-join past the
        // tail) is run on each match, as a join's matches are kept: a match exists where one passes it.
        let filters = self.prog.filters();
        if self.prog.tests.is_empty() && !filters {
            with_places(|p| self.exists_any(c, &mut found, p));
        } else {
            let mut pairs = self.pairs.borrow_mut();
            pairs.clear();
            self.find(c, false, &mut pairs);
            if filters {
                // As the walk's fused probe counts them: every match its program ran on (`passed[0]`, the walk's batch
                // of a binding's candidates), the rows with one it kept the part's rows out.
                let mut scratch = vec![0u64; 1 + self.prog.passed.len()];
                let n = pairs.len() as u64;
                kept(&self.prog, c, &mut pairs, &self.probed, false, &mut scratch);
                for &(r, _) in pairs.iter() {
                    found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
                }
                self.passed.borrow_mut()[0] += n;
            } else {
                self.kept(c, &mut pairs, true);
                for &(r, _) in pairs.iter() {
                    found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
                }
            }
        }
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}


/// A join's probe: each live row's matches its row program keeps, each a row of its slots and the match's binds,
/// given on a full chunk at a time.
pub struct Probe<F: ProbeForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ProbeForm> Step<S> for Probe<F> {
    type Setup<'a> = ProbeSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
        // The chunk's matches first, each its row's place and the match's place (`pairs`), those its program keeps,
        // then the rows out a column at a time, a chunk of them full at a time.
        let mut pairs = s.pairs.borrow_mut();
        pairs.clear();
        let mut out = s.out.borrow_mut();
        match s.plain.as_deref() {
            // Plain binds: each held match's columns read once, its rows given from them (`Flat`) however many
            // rows share its key (a probe by a constant: every row's).
            Some(binds) => {
                let mut flat = s.flat.borrow_mut();
                let w = s.held_binds(c, binds, &mut pairs, &mut flat);
                s.passed.borrow_mut()[0] += pairs.len() as u64;
                give(&s.carry, Some(binds), &s.prog, &Flat { t: &flat, w }, c, &pairs, &mut out, next);
            }
            None => {
                s.find(c, false, &mut pairs);
                s.kept(c, &mut pairs, false);
                give(&s.carry, None, &s.prog, &s.probed, c, &pairs, &mut out, next);
            }
        }
    }

    fn end<N: Rest<S>>(s: &ProbeSetup<'_, S, F>, next: &mut N) {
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

/// An anti-join's probe: rows with a match are no longer live.
pub struct Anti<F: ProbeForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ProbeForm> Step<S> for Anti<F> {
    type Setup<'a> = ProbeSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next.take(c);
    }
}


/// A semi-join's probe: rows with no match are no longer live.
pub struct Semi<F: ProbeForm>(core::marker::PhantomData<F>);

impl<const S: usize, F: ProbeForm> Step<S> for Semi<F> {
    type Setup<'a> = ProbeSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next.take(c);
    }
}
