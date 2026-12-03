//! The parts: a source of chunks, steps over them, and the end that writes a class's rows.

use crate::chunk::{CHUNK, Chunk, WORDS};
pub use rerail_jp_chain::{Clock, Done, Join, Rest, STEPS_MOST, Source, Step, Then, drive, run_chain};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Rows, Src};
#[cfg(test)]
use rerail_join_site::SKIP;
pub use rerail_join_site::{At, Distinct, Matches, Flat, InPlace, Lookups, Out, Probed, Program, RelRows, Sink, Site, Val, give, kept, mix_lanes};
use rerail_blocks::relation::Relation;
#[cfg(test)]
use rerail_blocks::relation::RelationW;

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
        crate::rowprog::set_first(&mut keep, n);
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
    pub binds: Vec<(crate::rowprog::Read, usize)>,
    /// A based cell's document, where its rule's chunk has cells (`rowprog::Docs`).
    pub docs: Option<crate::rowprog::Docs>,
}

impl<const S: usize> Step<S> for Map {
    type Setup<'a> = MapSetup;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &MapSetup, c: &mut Chunk<S>, next: &mut N) {
        let n = c.n;
        let doc = |v: i64| crate::rowprog::doc_of(s.docs.as_ref(), v);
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
/// A class's rows: its live rows' slots `slots`, in order, taken by its site's sink (`Sink::take`).
pub struct Emit<D: Site = Program>(core::marker::PhantomData<D>);
pub struct EmitSetup<'o, D: Site = Program> {
    pub slots: Vec<usize>,
    pub out: &'o D::Sink<'o>,
}

impl<const S: usize, D: Site> Step<S> for Emit<D> {
    type Setup<'a> = EmitSetup<'a, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &EmitSetup<'_, D>, c: &mut Chunk<S>, _next: &mut N) {
        s.out.take(&s.slots, c);
    }
}


/// Slot `to` of each live row: the characters of the atom slot `from` names (`strlen` of a symbol, the program's
/// `names` stage). An id no run of the atoms holds has none: its row's value is 0 and the setup's `unheld` counts it
/// (the program's stage then runs on the host).
pub struct TextLen;
pub struct TextLenSetup {
    /// The atoms' directory (`rerail_blocks::atoms::str_in`'s), as the launch holds it.
    pub atoms: *const u8,
    pub from: usize,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextLen {
    type Setup<'a> = TextLenSetup;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &TextLenSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut unheld = 0;
        for r in 0..c.n {
            let v = c.cols[s.from][r];
            let t = if (0..=u32::MAX as i64).contains(&v) {
                // SAFETY: the launch's atoms directory, its blocks mapped while the class runs (its setup's maker's).
                unsafe { rerail_blocks::atoms::str_in(s.atoms, v as u32) }
            } else {
                None
            };
            c.cols[s.to][r] = match t {
                Some(t) => t.iter().filter(|&&b| b & 0xc0 != 0x80).count() as i64,
                None => {
                    unheld += c.is_live(r) as u64;
                    0
                }
            };
        }
        s.unheld.set(s.unheld.get() + unheld);
        next.take(c);
    }
}


pub struct ProbeSetup<'a, const S: usize, D: Site = Program> {
    pub probed: D::Probed<'a>,
    pub keys: Vec<(Val, usize)>,
    /// Values its probed reads after the keys' (`kv` past them, `CHUNK` a value): the ends of a range it narrows
    /// each key's candidates to (`bounded`). Empty: none.
    pub ends: Vec<Val>,
    /// Its row program: its tests, operations and binds of a match.
    pub prog: RowProg,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Vec<usize>,
    /// Its row program's plain binds, each `(probe column, slot)`, where it has nothing else (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// Its matches not yet given on (a join's), and how many.
    out: core::cell::RefCell<Box<Chunk<S>>>,
    /// A chunk's matches: each its row's place in the chunk and the match's place in the index.
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key), and their candidates' spans.
    kv: core::cell::RefCell<Vec<i64>>,
    spans: core::cell::RefCell<Vec<(u16, u32, u32)>>,
    /// A chunk's distinct keys (`Distinct`), and the places that hold each, a key's after the one before's.
    distinct: core::cell::RefCell<Distinct>,
    held: core::cell::RefCell<Vec<u32>>,
    /// Its matches (the first), and each passed count (`RowProg::filter`): the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
    /// Its lookups (a profile's).
    pub lookups: Lookups,
    /// A plain probe's held matches' bound columns (`held_binds`), and a column's values at them.
    flat: core::cell::RefCell<Vec<i64>>,
    gathered: core::cell::RefCell<Vec<i64>>,
    /// A chunk's candidates tested a key column at a time (`holding`): their places, keys, a column's values at them,
    /// and whether each holds its key so far.
    cands: core::cell::RefCell<(Vec<u32>, Vec<u16>, Vec<i64>, Vec<bool>)>,
    /// A chunk's places (`Places`), kept: made zeroed a chunk, 8 KB, they were most of annotation_reachable's probes
    /// of a few rows a chunk (its largest memset).
    places: core::cell::RefCell<Box<Places>>,
}

/// A probe's chunk's live rows' places (`at`), each one's distinct key (`of`), and where each distinct key's matches
/// begin among the held ones (`from`): only the first rows' and keys' are written and read.
struct Places {
    at: [u16; CHUNK],
    of: [u16; CHUNK],
    from: [u32; CHUNK + 1],
}

impl Default for Places {
    fn default() -> Self {
        Places { at: [0; CHUNK], of: [0; CHUNK], from: [0; CHUNK + 1] }
    }
}


impl<'a, const S: usize> ProbeSetup<'a, S, Program> {
    /// A probe of `rel` by its index `index`: its `keys`, the probe's columns after them `cols` (the relation's), and
    /// its row program `prog` over them.
    pub fn new(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, cols: Vec<usize>, prog: RowProg) -> Self {
        let all: Vec<usize> = keys.iter().map(|k| k.1).chain(cols.iter().copied()).collect();
        ProbeSetup::over(InPlace::new(rel, index, &all), keys, prog)
    }

    /// A probe of `rel` by its index `index`, its matches' columns `binds` each `(column, slot)`, and nothing else.
    pub fn binding(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, binds: &[(usize, usize)]) -> Self {
        let nk = keys.len();
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(nk + i), doc: false }), slot)).collect(), ..RowProg::default() };
        ProbeSetup::new(rel, index, keys, binds.iter().map(|b| b.0).collect(), prog)
    }
}

impl<'a, const S: usize, D: Site> ProbeSetup<'a, S, D> {
    /// A probe through `probed` (its columns the keys', then the binds'), its `keys` and row program `prog`.
    pub fn over(probed: D::Probed<'a>, keys: Vec<(Val, usize)>, prog: RowProg) -> Self {
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let kv = vec![0; keys.len() * CHUNK];
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = vec![0; 1 + prog.passed.len()];
        ProbeSetup { probed, keys, ends: Vec::new(), prog, carry: (0..S).collect(), plain, out: core::cell::RefCell::new(out), pairs: Default::default(), kv: core::cell::RefCell::new(kv), spans: Default::default(), distinct: Default::default(), held: Default::default(), passed: core::cell::RefCell::new(passed), lookups: Lookups::default(), flat: Default::default(), gathered: Default::default(), cands: Default::default(), places: Default::default() }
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
    fn spans(&self, c: &Chunk<S>, at: &mut [u16; CHUNK], of: &mut [u16; CHUNK], kv: &mut [i64], spans: &mut Vec<(u16, u32, u32)>) -> (usize, usize) {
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
    fn holding(&self, spans: &[(u16, u32, u32)], kv: &[i64], nd: usize, first: bool, held: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) -> u64 {
        held.clear();
        let most: usize = spans.iter().map(|&(_, lo, hi)| (hi - lo) as usize).sum();
        // Every candidate tried (not only each key's first) and compared: its key columns read a column at a time
        // over them all (`At::gather`, a relation's where its rows lie), not a value a candidate and column.
        if !first && !(<D::Probed<'a> as Probed>::EXACT || self.probed.exact()) && most > 1 {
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
    fn holds(&self, p: u32, kv: &[i64], j: usize) -> bool {
        let x = &self.probed;
        if <D::Probed<'a> as Probed>::EXACT || x.exact() {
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
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>) {
        self.matched(c, first, pairs, false);
    }

    /// `find`, or where `by_held`, each pair's second its match's place in `held` (its key's, read once however many
    /// rows share the key), not the match's place.
    #[inline(always)]
    fn matched(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, by_held: bool) {
        let mut places = self.places.borrow_mut();
        let Places { at, of, from } = &mut **places;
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
    }

    /// A join's plain binds (`plain`, each `(probe column, slot)`) of the chunk's matches: the pairs (`matched`'s by
    /// `held`), and each held match's bound columns read once into `flat` (`w` wide, row-major), a column at a time.
    #[inline(never)]
    fn held_binds(&self, c: &Chunk<S>, binds: &[(usize, usize)], pairs: &mut Vec<(u16, u32)>, flat: &mut Vec<i64>) -> usize {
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
    fn kept(&self, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, exists: bool) {
        kept(&self.prog, c, pairs, &self.probed, exists, &mut self.passed.borrow_mut());
    }

    /// Column `col` of the probe's place `p`.
    #[inline(always)]
    fn at(&self, p: u32, col: usize) -> i64 {
        self.probed.at(p, col)
    }

    /// Of `c`'s live rows, those with a match (that passes the program's tests) no longer live where `no`, else
    /// those with none.
    #[inline(never)]
    fn exists(&self, c: &mut Chunk<S>, no: bool) {
        let mut found = [0u64; WORDS];
        // A program that filters (`RowProg::filters`: a probe's fused filters, its part made a semi-join past the
        // tail) is run on each match, as a join's matches are kept: a match exists where one passes it.
        let filters = self.prog.filters();
        if self.prog.tests.is_empty() && !filters {
            let mut places = self.places.borrow_mut();
            let Places { at, of, .. } = &mut **places;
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
pub struct Probe<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Probe<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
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

    fn end<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, next: &mut N) {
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
pub struct Anti<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Anti<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next.take(c);
    }
}

/// An aggregate over each live row's matches (the program's `aggregate`, mode `AGG`): their count, or the sum, least
/// or most of their column `col`; bound into `slot` (`bind`), else a row whose slot `slot` is not it no longer live.
/// A least or most of no match is no row; a sum past 64 bits sets `over` (the program's counter: its stratum's rows
/// are then the host's).
pub struct Agg<D: Site = Program>(core::marker::PhantomData<D>);
pub struct AggSetup<'a, const S: usize, D: Site = Program> {
    pub probe: ProbeSetup<'a, S, D>,
    /// 0 a count, 1 a sum, 2 the least, 3 the most.
    pub kind: u32,
    /// The probe's column of the value folded (none for a count).
    pub col: Option<usize>,
    pub bind: bool,
    pub slot: usize,
    pub over: core::cell::Cell<bool>,
    /// A least or most bounded by a row's value (the walk's bounded scalar, decision 0511): only the values on the
    /// bound's side of it folded, below it for a most, above for a least (`true`: strictly).
    pub bound: Option<(Val, bool)>,
    /// A chunk's distinct keys' folds (`Agg::run`'s), each key's value and whether it has one: kept, grown not cleared.
    pub folds: core::cell::RefCell<Vec<(i64, bool)>>,
}

impl<const S: usize, D: Site> Step<S> for Agg<D> {
    type Setup<'a> = AggSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &AggSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        let p = &s.probe;
        // No test of a match against its row: each distinct key's matches folded once (`holding`, a key the chunk's
        // rows share read once), each row given its key's fold, as the walk's summary of a key (`Summary`, its bag)
        // is made once. A row a pair each match and a fold each row read a key's group again for every row holding
        // it: `import_last`'s max over its own key, 1.13 s against the walk's 0.05 s on `all`.
        if p.prog.tests.is_empty() && s.bound.is_none() {
            Self::by_key(s, c);
            next.take(c);
            return;
        }
        let mut pairs = p.pairs.borrow_mut();
        pairs.clear();
        p.find(c, false, &mut pairs);
        if !p.prog.tests.is_empty() {
            p.kept(c, &mut pairs, true);
        }
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        // Each live row's matches, in its order: the pairs are in the rows' order.
        let mut q = 0;
        for &r in &at[..n] {
            let (mut cnt, mut sum, mut mn, mut mx, mut any, mut over) = (0i64, 0i64, 0i64, 0i64, false, false);
            // The bound's value for this row, and which side of it is folded: below for the most, above for the least.
            let limit = s.bound.map(|(v, strict)| {
                let l = match v {
                    Val::Slot(x) => c.cols[x][r as usize],
                    Val::Const(k) => k,
                };
                (l, strict)
            });
            let most = s.kind == 3;
            while q < pairs.len() && pairs[q].0 == r {
                if let (Some((l, strict)), Some(col)) = (limit, s.col) {
                    let x = p.at(pairs[q].1, col);
                    let inside = match (most, strict) {
                        (true, true) => x < l,
                        (true, false) => x <= l,
                        (false, true) => x > l,
                        (false, false) => x >= l,
                    };
                    if !inside {
                        q += 1;
                        continue;
                    }
                }
                cnt += 1;
                if let Some(col) = s.col {
                    let x = p.at(pairs[q].1, col);
                    // Bounded (`bound`): a value past the bound is not the group's.
                    if let Some((l, strict)) = limit {
                        let inside = match (s.kind == 3, strict) {
                            (true, true) => x < l,
                            (true, false) => x <= l,
                            (false, true) => x > l,
                            (false, false) => x >= l,
                        };
                        if !inside {
                            q += 1;
                            continue;
                        }
                    }
                    let (y, o) = sum.overflowing_add(x);
                    over |= o;
                    sum = y;
                    mn = if any { mn.min(x) } else { x };
                    mx = if any { mx.max(x) } else { x };
                    any = true;
                }
                q += 1;
            }
            let r = r as usize;
            let v = match s.kind {
                1 if over => {
                    s.over.set(true);
                    None
                }
                2 | 3 if !any => None,
                0 => Some(cnt),
                1 => Some(sum),
                2 => Some(mn),
                _ => Some(mx),
            };
            let keep = match v {
                Some(v) if s.bind => {
                    c.cols[s.slot][r] = v;
                    true
                }
                Some(v) => c.cols[s.slot][r] == v,
                None => false,
            };
            if !keep {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next.take(c);
    }
}

impl<D: Site> Agg<D> {
    /// `run`'s fold of a chunk whose matches pass no test against their rows: the chunk's distinct keys' matches
    /// (`ProbeSetup::spans`, `holding`), each key's folded once, then each live row its key's value.
    #[inline(never)]
    fn by_key<const S: usize>(s: &AggSetup<'_, S, D>, c: &mut Chunk<S>) {
        let p = &s.probe;
        let mut places = p.places.borrow_mut();
        let Places { at, of, from } = &mut **places;
        let mut kv = p.kv.borrow_mut();
        let mut spans = p.spans.borrow_mut();
        let (m, nd) = p.spans(c, at, of, &mut kv, &mut spans);
        // No candidates (`spans`: an empty probed): every live row's group is empty.
        let n = if m == 0 { c.live_rows(at) } else { m };
        let mut folds = s.folds.borrow_mut();
        if folds.len() < nd {
            folds.resize(nd, (0, false));
        }
        if m > 0 {
            let mut held = p.held.borrow_mut();
            let tried = p.holding(&spans, &kv, nd, false, &mut held, from);
            for (d, f) in folds[..nd].iter_mut().enumerate() {
                let group = &held[from[d] as usize..from[d + 1] as usize];
                *f = match (s.kind, s.col) {
                    (0, _) => (group.len() as i64, true),
                    (_, None) => (0, false),
                    (1, Some(col)) => {
                        let (mut sum, mut over) = (0i64, false);
                        for &q in group {
                            let (y, o) = sum.overflowing_add(p.probed.at(q, col));
                            over |= o;
                            sum = y;
                        }
                        if over {
                            s.over.set(true);
                        }
                        (sum, !over)
                    }
                    (2, Some(col)) => group.iter().map(|&q| p.probed.at(q, col)).min().map_or((0, false), |v| (v, true)),
                    (_, Some(col)) => group.iter().map(|&q| p.probed.at(q, col)).max().map_or((0, false), |v| (v, true)),
                };
            }
            let matches: u64 = of[..n].iter().map(|&d| u64::from(from[d as usize + 1] - from[d as usize])).sum();
            p.lookups.add(nd as u64, tried, matches);
            p.lookups.keys_of(&kv, p.keys.len() + p.ends.len(), nd);
        }
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let (v, has) = if m == 0 { (0, s.kind == 0) } else { folds[d as usize] };
            let r = r as usize;
            let keep = has
                && if s.bind {
                    c.cols[s.slot][r] = v;
                    true
                } else {
                    c.cols[s.slot][r] == v
                };
            if !keep {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
    }
}

/// A semi-join's probe: rows with no match are no longer live.
pub struct Semi<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Semi<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next.take(c);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{RelW, Spec};
    use std::sync::Mutex;

    /// A class is one loop over its chain's types: no part reaches the next through `dyn` (the wiring of 0a12b985c5),
    /// and no chain is wired from its parts' names as it runs.
    #[test]
    fn classes_are_monomorphized_chains_never_wired() {
        let wired = ["dyn FnMut", "dyn Link", "dyn Head", "dyn Step", "dyn Source", "dyn Next", "run_any"];
        for (name, src) in [("parts.rs", include_str!("parts.rs")), ("classes.rs", include_str!("classes.rs")), ("view.rs", include_str!("view.rs")), ("text.rs", include_str!("text.rs"))] {
            for w in wired {
                let hits = src.lines().filter(|l| !l.trim_start().starts_with("//") && !l.contains("let wired") && l.contains(w)).count();
                assert_eq!(hits, 0, "{name} wires a chain at run time: {w}");
            }
        }
        let classes = include_str!("classes.rs");
        assert!(classes.matches("crate::parts::run_chain!(").count() > 0);
    }

    /// `Distinct::of` over chunks of keys all distinct, then of few keys each shared by many rows: every row's place
    /// holds its key, while it looks for shared keys and while it skips; after the skip it finds the shared ones again.
    #[test]
    fn distinct_places_hold_each_rows_key_whether_it_looks_or_skips() {
        let mut d = Distinct::default();
        let width = 2;
        let (distinct_chunks, shared) = (10usize, 7i64);
        let mut skipped = 0;
        for chunk in 0..(distinct_chunks + 3 * SKIP as usize) {
            let mut kv = vec![0i64; width * CHUNK];
            for j in 0..CHUNK {
                let k = if chunk < distinct_chunks { (chunk * CHUNK + j) as i64 } else { j as i64 % shared };
                kv[j] = k;
                kv[CHUNK + j] = -k - 1;
            }
            let rows = kv.clone();
            let mut of = [0u16; CHUNK];
            let nd = d.of(&mut kv, width, CHUNK, &mut of);
            for j in 0..CHUNK {
                let p = of[j] as usize;
                assert!(p < nd, "chunk {chunk} row {j}: place {p} of {nd}");
                assert_eq!((kv[p], kv[CHUNK + p]), (rows[j], rows[CHUNK + j]), "chunk {chunk} row {j}'s key at its place");
            }
            if chunk >= distinct_chunks && nd == CHUNK {
                skipped += 1;
            }
            // Past the longest a skip that began among the distinct chunks lasts, the shared keys are found.
            if chunk > distinct_chunks + SKIP as usize {
                assert_eq!(nd, shared as usize, "chunk {chunk}: the shared keys, looked for again");
            }
        }
        assert!(skipped <= SKIP as usize, "at most one skip's chunks taken as they come: {skipped}");
    }

    /// A class's rows, row by row.
    fn rows(out: &Out) -> Vec<i64> {
        let cols = out.cols();
        (0..out.len()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A relation of `n` rows of 3 columns, `(i, i % 7, i % 5)`.
    fn rel(block: &Block, n: i64) -> &Relation {
        let spec = Spec { widths: vec![8; 3], sort: None, indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        let flat: Vec<i64> = (0..n).flat_map(|i| [i, i % 7, i % 5]).collect();
        RelW { block, rel, lock: &lock }.extend(&flat);
        rel
    }

    /// `Scan`, `Filter` and `Emit` over more than a chunk: the rows a filter keeps, as the rows themselves say.
    #[test]
    fn a_scan_and_its_tests_emit_the_rows_that_pass() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 1 equal to 3, and slot 2 less than slot 1: two compares and their and.
        let read = |src| crate::rowprog::Read { src, doc: false };
        let prog = RowProg {
            cols: vec![read(Src::Slot(1)), read(Src::Slot(2))],
            pars: vec![read(Src::Const(3))],
            ops: vec![[0, 0, 0x8000_0000, 64 << 8], [0, 1, 0, 2 | 64 << 8], [3, 0, 1, 0]],
            last: Some(2),
            passed: vec![Some(0), Some(2)],
            ..RowProg::default()
        };
        let filter = FilterSetup::new(prog);
        let emit = EmitSetup { slots: vec![0, 2], out: &out };
        Join::<(Scan, Filter, Emit)>::run::<3>(&scan, &filter, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
        let eq = (0..n).filter(|i| i % 7 == 3).count() as u64;
        assert_eq!(*filter.passed.borrow(), vec![n as u64, eq, want.len() as u64 / 2]);
    }

    /// `Scan`, `Split` and `Emit` over more than a chunk: each row's splits a row each (none, one or two a row here),
    /// its slots carried and its parts bound, in its rows' order, the last chunk's given at the end.
    #[test]
    fn a_split_gives_each_split_a_row() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(3, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        // Row `i`'s splits: `i % 3` of them, the `k`th `(k, 10 i + k)`, its second part tested nowhere.
        let call = Box::new(|v: &[i64; 3], out: &mut Vec<[i64; 2]>| out.extend((0..v[0] % 3).map(|k| [k, 10 * v[0] + k])));
        let split = crate::text::SplitSetup::<4>::new([Val::Slot(0), Val::Slot(1), Val::Const(0)], vec![(0, 3), (1, 1)], vec![0, 2], call);
        let emit = EmitSetup { slots: vec![0, 1, 3], out: &out };
        Join::<(Scan, crate::text::Split, Emit)>::run::<4>(&scan, &split, &emit);
        drop(emit);
        let want: Vec<i64> = (0..n).flat_map(|i| (0..i % 3).flat_map(move |k| [i, 10 * i + k, k])).collect();
        assert_eq!(rows(&out), want);
    }

    /// A relation of `rows`, its hashed index on its column 0 built (`node_keyed`'s tests').
    fn indexed<'b>(block: &'b Block, rows: &[[i64; 2]]) -> &'b Relation {
        let spec = Spec { widths: vec![8; 2], sort: None, indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        RelW { block, rel, lock: &lock }.extend(&rows.iter().flatten().copied().collect::<Vec<_>>());
        let n = rel.rows.len();
        // SAFETY: one thread; the rows are written.
        let room = unsafe { rel.try_reserve_index(block, &[0], n) }.expect("room");
        unsafe {
            rel.build_index(&room);
            rel.index_built(&room);
        }
        rel
    }

    /// A probe's matches, a row each in its bucket's order (the relation's ids'), past chunks' ends; an anti-join's
    /// rows those with none.
    #[test]
    fn a_probe_fans_out_and_an_anti_join_keeps_the_rows_with_no_match() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let c = indexed(&cb, &[[7, 0], [100, 0], [205, 1]]);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let probe = ProbeSetup::<4>::binding(b, 0, vec![(Val::Slot(1), 0)], &[(1, 3)]);
        let anti = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Probe, Anti, Emit)>::run::<4>(&scan, &probe, &anti, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let want: Vec<i64> = (0..n)
            .flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v)))
            .filter(|&(_, v)| ![7, 100, 205].contains(&v))
            .flat_map(|(i, v)| [i, v])
            .collect();
        assert!(want.len() > 2 * CHUNK, "matches past a chunk");
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// `Scan, Agg` over more than a chunk, each key held by many rows (`rel`'s `i % 7`) and key 0 by no match: each
    /// fold (a count, a sum, the least, the most) bound, and a count tested, as each row's own group gives it; each
    /// chunk's distinct keys looked up once (`Agg::by_key`), not a row at a time, and every row's matches counted.
    #[test]
    fn an_aggregate_folds_each_distinct_key_once_and_gives_each_row_its_keys_fold() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        // Key k holds k rows, `(k, 10 k + r)`: key 0 none.
        let group: Vec<[i64; 2]> = (0..7).flat_map(|k| (0..k).map(move |r| [k, 10 * k + r])).collect();
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &group);
        let fold = |kind: u32, k: i64| -> Option<i64> {
            let vs: Vec<i64> = group.iter().filter(|g| g[0] == k).map(|g| g[1]).collect();
            match kind {
                0 => Some(vs.len() as i64),
                1 => Some(vs.iter().sum()),
                2 => vs.iter().copied().min(),
                _ => vs.iter().copied().max(),
            }
        };
        for (kind, bind) in [(0, true), (1, true), (2, true), (3, true), (0, false)] {
            let out = Out::new(2, 16);
            let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
            // Bound into slot 3; tested against slot 2 (`i % 5`).
            let slot = if bind { 3 } else { 2 };
            let probe = ProbeSetup::<4>::new(b, 0, vec![(Val::Slot(1), 0)], vec![1], RowProg::default());
            probe.lookups.counting();
            let agg = AggSetup { probe, kind, col: (kind != 0).then_some(1), bind, slot, over: Default::default(), bound: None, folds: Default::default() };
            let emit = EmitSetup { slots: vec![0, slot], out: &out };
            Join::<(Scan, Agg, Emit)>::run::<4>(&scan, &agg, &emit);
            drop(emit);
            let want: Vec<i64> = (0..n)
                .filter_map(|i| {
                    let v = fold(kind, i % 7)?;
                    (bind || v == i % 5).then_some([i, v])
                })
                .flatten()
                .collect();
            assert!(rows(&out) == want, "fold {kind}, bind {bind}: {} values against {}", rows(&out).len(), want.len());
            let chunks = (n as usize).div_ceil(CHUNK) as u64;
            assert_eq!(agg.probe.lookups.asks.get(), 7 * chunks, "fold {kind}: a chunk's seven keys looked up once each");
            let matches: u64 = (0..n).map(|i| (i % 7) as u64).sum();
            assert_eq!(agg.probe.lookups.found.get(), matches, "fold {kind}: every row's matches counted");
        }
    }

    /// A document read (`Read::doc`) reads the site's documents (`Docs`), in a map and in a filter: a node cell's
    /// document is its page's, which its value's top half is not (decision 0724 §9). Read as the top half, every cell
    /// of a based chunk was document 0, and `docof($f) < $d` kept rows the walk dropped.
    #[test]
    fn a_document_read_reads_the_sites_documents() {
        use crate::rowprog::{Docs, Read, RowProg, Src};
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 1_000;
        let a = rel(&block, n);
        // A page of 100 cells a document, as a chunk's cells number them.
        let docs = Some(Docs(std::sync::Arc::new(|v: i64| v / 100)));
        let doc_of = |k| Read { src: Src::Slot(k), doc: true };
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let map = MapSetup { binds: vec![(doc_of(0), 3)], docs: docs.clone() };
        // The document of slot 0 below 3.
        let filter = FilterSetup::new(RowProg {
            cols: vec![doc_of(0)],
            pars: vec![Read { src: Src::Const(3), doc: false }],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
            last: Some(0),
            docs,
            ..RowProg::default()
        });
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Map, Filter, Emit)>::run::<4>(&scan, &map, &filter, &emit);
        drop(emit);
        let want: Vec<i64> = (0..300).flat_map(|i| [i, i / 100]).collect();
        assert_eq!(rows(&out), want);
    }

    /// A stage's row program as the program's stages run it: a filter's compare of a slot with a constant, a probe's
    /// compare of its row's column with one, its checked arithmetic bound, its passed counts, and a semi-join's rows
    /// those with a match.
    #[test]
    fn a_row_program_filters_binds_and_counts_as_the_stages_do() {
        use crate::rowprog::{Bind, Read, RowProg, Src};
        let rd = |src| Read { src, doc: false };
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let hits: Vec<i64> = (0..400).map(|x| x * 13).collect();
        let c = indexed(&cb, &hits.iter().map(|&h| [h, 0]).collect::<Vec<_>>());
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 2 (`i % 5`) not 0.
        let filter = FilterSetup::new(RowProg {
            cols: vec![rd(Src::Slot(2))],
            pars: vec![rd(Src::Const(0))],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 1]],
            last: Some(0),
            ..RowProg::default()
        });
        // Its row's column 1 below 150; slot 3 its column 1 plus slot 0.
        let probe = ProbeSetup::<4>::new(
            b,
            0,
            vec![(Val::Slot(1), 0)],
            vec![1],
            RowProg {
                cols: vec![rd(Src::Col(1)), rd(Src::Slot(0))],
                pars: vec![rd(Src::Const(150))],
                ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
                arith: vec![[0, 0, 1, 0]],
                binds: vec![(Bind::Arith(0), 3)],
                last: Some(0),
                passed: vec![None, Some(0)],
                ..RowProg::default()
            },
        );
        let semi = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Filter, Probe, Semi, Emit)>::run::<4>(&scan, &filter, &probe, &semi, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let matched: Vec<(i64, i64)> = (0..n).filter(|i| i % 5 != 0).flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v))).collect();
        let kept: Vec<(i64, i64)> = matched.iter().copied().filter(|&(_, v)| v < 150).collect();
        let want: Vec<i64> = kept.iter().map(|&(i, v)| (i, v + i)).filter(|(_, x)| hits.contains(x)).flat_map(|(i, x)| [i, x]).collect();
        assert!(!want.is_empty());
        assert!(out == want, "{} rows, want {}", out.len() / 2, want.len() / 2);
        assert_eq!(*probe.passed.borrow(), vec![matched.len() as u64, matched.len() as u64, kept.len() as u64]);
        // A filter's matches: every row it took.
        assert_eq!(filter.passed.borrow()[0], n as u64);
    }
}
