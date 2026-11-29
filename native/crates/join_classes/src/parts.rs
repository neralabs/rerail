//! The parts: a source of chunks, steps over them, and the end that writes a class's rows.

use crate::chunk::{CHUNK, Chunk, WORDS};
use rerail_blocks::relation::Relation;

/// What makes a class's chunks: its first step.
pub trait Source<const S: usize> {
    type Setup<'a>;
    /// Each chunk it makes, given to `next`.
    fn each<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
}

/// A step over a chunk: what it makes from the chunk's live rows given to `next` (the chunk itself, for a test).
pub trait Step<const S: usize> {
    type Setup<'a>;
    fn run<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
    /// Its source done: what it holds back given to `next` (a probe's chunk of matches not yet full).
    #[inline(always)]
    fn end<N: FnMut(&mut Chunk<S>)>(_s: &Self::Setup<'_>, _next: &mut N) {}
}

/// A relation's rows, `cols[i]` into slot `slots[i]`, its dead rows not live.
pub struct Scan;
pub struct ScanSetup<'a> {
    pub rel: &'a Relation,
    pub cols: Vec<(usize, usize)>,
}

impl<const S: usize> Source<S> for Scan {
    type Setup<'a> = ScanSetup<'a>;
    #[inline(always)]
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ScanSetup<'_>, c: &mut Chunk<S>, next: &mut N) {
        let rows = &s.rel.rows;
        let n = rows.len() as usize;
        let dead = s.rel.own_dead();
        let mut at = 0usize;
        while at < n {
            let len = (n - at).min(CHUNK);
            for &(col, slot) in &s.cols {
                rows.read_range(col, at as u32, &mut c.cols[slot][..len]);
            }
            c.set_all_live(len);
            // Its dead rows' bits, a word at a time (`at` is a multiple of 64: CHUNK is).
            let first = at / 64;
            for k in 0..len.div_ceil(64).min(WORDS) {
                if let Some(&d) = dead.get(first + k) {
                    c.live[k] &= !d;
                }
            }
            next(c);
            at += len;
        }
    }
}

/// A comparison's operator (a test's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
}

/// A test of slot `a` against slot `b` or a constant, at its comparison point: rows it fails are no longer live.
pub struct Cmp;
pub struct CmpSetup {
    pub op: Op,
    pub a: usize,
    /// The other side: a slot, or a constant.
    pub b: Result<usize, i64>,
}

impl<const S: usize> Step<S> for Cmp {
    type Setup<'a> = CmpSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &CmpSetup, c: &mut Chunk<S>, next: &mut N) {
        let words = c.n.div_ceil(64);
        let a = &c.cols[s.a];
        // A word of verdicts at a time, ANDed into the live mask; the loop over a word's 64 rows has no branch.
        for k in 0..words {
            let mut keep = 0u64;
            for i in 0..64 {
                let r = k * 64 + i;
                let (x, y) = (a[r], match s.b {
                    Ok(b) => c.cols[b][r],
                    Err(v) => v,
                });
                let t = match s.op {
                    Op::Eq => x == y,
                    Op::Ne => x != y,
                    Op::Lt => x < y,
                    Op::Le => x <= y,
                };
                keep |= (t as u64) << i;
            }
            c.live[k] &= keep;
        }
        next(c);
    }
}

/// A class's rows: its live rows' slots `slots`, in order, each slot's appended to its column of `out`.
pub struct Emit;
pub struct EmitSetup<'o> {
    pub slots: Vec<usize>,
    pub out: core::cell::RefCell<&'o mut Vec<Vec<i64>>>,
}

impl<const S: usize> Step<S> for Emit {
    type Setup<'a> = EmitSetup<'a>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &EmitSetup<'_>, c: &mut Chunk<S>, _next: &mut N) {
        let mut out = s.out.borrow_mut();
        out.resize_with(s.slots.len(), Vec::new);
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        // A column at a time: its live rows gathered, appended in one pass.
        for (o, &slot) in out.iter_mut().zip(&s.slots) {
            let col = &c.cols[slot];
            o.extend(at[..n].iter().map(|&r| col[r as usize]));
        }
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
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextLenSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next(c);
    }
}

/// A key's value: a slot's, or a constant.
#[derive(Clone, Copy, Debug)]
pub enum Val {
    Slot(usize),
    Const(i64),
}

/// A value of a probe's table (`Table`): 32 bits where every value it holds fits them, else 64.
trait Lane: Copy {
    fn wide(self) -> i64;
}
impl Lane for u32 {
    #[inline(always)]
    fn wide(self) -> i64 {
        self as i64
    }
}
impl Lane for i64 {
    #[inline(always)]
    fn wide(self) -> i64 {
        self
    }
}

/// The columns a probe reads of its relation (its keys', then its binds'), a row of them a place of its index
/// (`Index::rows`' order), row-major: a bucket's candidates and everything read of them one run of memory, in the
/// order the walk reads it, the index's own rows not read again. 32 bits a value where every value fits them.
enum Table {
    N(Vec<u32>),
    W(Vec<i64>),
}

impl Table {
    /// `cols` of `rel`, a row a place of `rows` (its index's): each column decoded a chunk at a time where it lies
    /// (`read_range`) and each value put at its row's place, nothing of the relation decoded whole.
    fn of(rel: &Relation, rows: &[u32], cols: &[usize]) -> Table {
        let (n, w, m) = (rel.rows.len() as usize, cols.len(), rows.len());
        // Each row's place in the index's order (`NO_PLACE`: a row it does not hold).
        const NO_PLACE: u32 = u32::MAX;
        let mut place = vec![NO_PLACE; n];
        for (p, &r) in rows.iter().enumerate() {
            assert!(place[r as usize] == NO_PLACE, "an index's row at one place");
            place[r as usize] = p as u32;
        }
        // Narrow first; past a value 32 bits do not hold, made again wide.
        fn fill<T: Copy>(rel: &Relation, place: &[u32], cols: &[usize], m: usize, fits: fn(&[i64]) -> bool, of: fn(i64) -> T) -> Option<Vec<T>> {
            let (n, w) = (place.len(), cols.len());
            let mut out: Vec<T> = Vec::with_capacity(m * w);
            let dst = out.as_mut_ptr();
            let mut buf = [0i64; CHUNK];
            for (c, &col) in cols.iter().enumerate() {
                let (mut at, mut put) = (0, 0);
                while at < n {
                    let len = (n - at).min(CHUNK);
                    rel.rows.read_range(col, at as u32, &mut buf[..len]);
                    // A chunk's values held to the lane in one pass (a vector's), before any is put.
                    if !fits(&buf[..len]) {
                        return None;
                    }
                    for (&v, &p) in buf[..len].iter().zip(&place[at..at + len]) {
                        if p != NO_PLACE {
                            // SAFETY: `p * w + c` is below `m * w` (a place of `m`), the capacity; each written once.
                            unsafe { dst.add(p as usize * w + c).write(of(v)) };
                            put += 1;
                        }
                    }
                    at += len;
                }
                assert_eq!(put, m, "every place of the index a row of its relation");
            }
            // SAFETY: every place's every column written (each column put `m` values, at distinct places).
            unsafe { out.set_len(m * w) };
            Some(out)
        }
        let _ = w;
        // Every value below 2^32 where the chunk's largest, unsigned (a negative one past them all), is.
        let narrow: fn(&[i64]) -> bool = |b| b.iter().fold(0u64, |m, &v| m.max(v as u64)) <= u32::MAX as u64;
        match fill(rel, &place, cols, m, narrow, |v| v as u32) {
            Some(t) => Table::N(t),
            None => Table::W(fill(rel, &place, cols, m, |_| true, |v| v).expect("every value 64 bits")),
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Table::N(t) => 4 * t.len(),
            Table::W(t) => 8 * t.len(),
        }
    }
}

/// A probe of a relation by one of its hashed indexes: each key's value (`keys`, matched to the relation's column
/// `rcols`), and the columns it reads (its keys', to tell a bucket's keys apart, and `binds`', each into its slot),
/// laid out once a run in its index's order (`Table`).
pub struct ProbeSetup<'a, const S: usize> {
    pub rel: &'a Relation,
    pub index: usize,
    pub keys: Vec<(Val, usize)>,
    pub binds: Vec<(usize, usize)>,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Vec<usize>,
    /// Its keys' columns, then its binds', a row a place of its index.
    table: Table,
    /// Its table's columns.
    width: usize,
    /// Its matches not yet given on (a join's), and how many.
    out: core::cell::RefCell<Box<Chunk<S>>>,
    /// A chunk's matches: each its row's place in the chunk and the match's place in the index's order.
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key).
    kv: core::cell::RefCell<Vec<i64>>,
}

impl<'a, const S: usize> ProbeSetup<'a, S> {
    pub fn new(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, binds: Vec<(usize, usize)>) -> Self {
        let cols: Vec<usize> = keys.iter().map(|k| k.1).chain(binds.iter().map(|b| b.0)).collect();
        let table = Table::of(rel, rel.index_at(index).rows.as_slice(), &cols);
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let kv = vec![0; keys.len() * CHUNK];
        ProbeSetup { rel, index, keys, binds, carry: (0..S).collect(), width: cols.len(), table, out: core::cell::RefCell::new(out), pairs: Default::default(), kv: core::cell::RefCell::new(kv) }
    }

    /// The bytes its table holds.
    pub fn table_bytes(&self) -> usize {
        self.table.bytes()
    }

    /// It, its matches carrying only `slots` of their rows (those bound before it: the rest are bound after, or
    /// never read).
    pub fn carrying(mut self, slots: Vec<usize>) -> Self {
        self.carry = slots;
        self
    }

    /// The matches of `c`'s live rows, each its row's place and the match's place, in the rows' order and each one's
    /// bucket's, into `pairs`; only each row's first where `first`. A pass over the rows a step: their keys' hashes,
    /// their buckets' bounds, then their buckets' places, so no row's loads wait on another's.
    #[inline(always)]
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let ix = self.rel.index_at(self.index);
        let offs = ix.offs.as_slice();
        if offs.is_empty() || n == 0 {
            return;
        }
        // Each live row's keys' values, key by key, and their hash.
        let mut kv = self.kv.borrow_mut();
        let mut h = [rerail_blocks::SEED; CHUNK];
        for (i, &(v, _)) in self.keys.iter().enumerate() {
            let vals = &mut kv[i * CHUNK..i * CHUNK + n];
            match v {
                Val::Slot(k) => {
                    let col = &c.cols[k];
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = col[r as usize];
                    }
                }
                Val::Const(x) => vals.fill(x),
            }
            for (h, &x) in h[..n].iter_mut().zip(vals.iter()) {
                *h = rerail_blocks::mix(*h, x);
            }
        }
        let mut span = [(0u32, 0u32); CHUNK];
        for (sp, &h) in span[..n].iter_mut().zip(&h[..n]) {
            let b = (h & ix.mask) as usize;
            *sp = (offs[b], offs[b + 1]);
        }
        match &self.table {
            Table::N(t) => self.walk(t, &at[..n], &span[..n], &kv, first, pairs),
            Table::W(t) => self.walk(t, &at[..n], &span[..n], &kv, first, pairs),
        }
    }

    /// Each row's bucket's places whose keys are its keys, into `pairs`.
    #[inline(always)]
    fn walk<T: Lane>(&self, t: &[T], at: &[u16], span: &[(u32, u32)], kv: &[i64], first: bool, pairs: &mut Vec<(u16, u32)>) {
        let (w, nk) = (self.width, self.keys.len());
        if nk == 1 {
            // One key (most probes'): a bucket's keys at a stride of the table's width.
            for (j, (&r, &(lo, hi))) in at.iter().zip(span).enumerate() {
                let v = kv[j];
                for p in lo..hi {
                    if t[p as usize * w].wide() == v {
                        pairs.push((r, p));
                        if first {
                            break;
                        }
                    }
                }
            }
        } else {
            for (j, (&r, &(lo, hi))) in at.iter().zip(span).enumerate() {
                for p in lo..hi {
                    let row = &t[p as usize * w..p as usize * w + nk];
                    if row.iter().enumerate().all(|(i, x)| x.wide() == kv[i * CHUNK + j]) {
                        pairs.push((r, p));
                        if first {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Its binds of the matches `p` into `o`'s slots, rows `at..`.
    #[inline(always)]
    fn bind(&self, p: &[(u16, u32)], o: &mut Chunk<S>, at: usize) {
        #[inline(always)]
        fn put<T: Lane, const S: usize>(t: &[T], w: usize, col: usize, p: &[(u16, u32)], to: &mut [i64]) {
            for (x, &(_, pl)) in to.iter_mut().zip(p) {
                *x = t[pl as usize * w + col].wide();
            }
        }
        let nk = self.keys.len();
        for (b, &(_, slot)) in self.binds.iter().enumerate() {
            let to = &mut o.cols[slot][at..at + p.len()];
            match &self.table {
                Table::N(t) => put::<u32, S>(t, self.width, nk + b, p, to),
                Table::W(t) => put::<i64, S>(t, self.width, nk + b, p, to),
            }
        }
    }
}

/// A join's probe: each live row's matches, each a row of its slots and the match's binds, given on a full chunk at
/// a time.
pub struct Probe;

impl<const S: usize> Step<S> for Probe {
    type Setup<'a> = ProbeSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        // The chunk's matches first, each its row's place and the match's place (`pairs`), then the rows out a column
        // at a time, a chunk of them full at a time.
        let mut pairs = s.pairs.borrow_mut();
        pairs.clear();
        s.find(c, false, &mut pairs);
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        let mut done = 0;
        while done < pairs.len() {
            let take = (CHUNK - o.n).min(pairs.len() - done);
            let (p, at) = (&pairs[done..done + take], o.n);
            for &k in &s.carry {
                let (from, to) = (&c.cols[k], &mut o.cols[k][at..at + take]);
                for (t, &(r, _)) in to.iter_mut().zip(p) {
                    *t = from[r as usize];
                }
            }
            s.bind(p, o, at);
            o.n += take;
            done += take;
            if o.n == CHUNK {
                o.set_all_live(CHUNK);
                next(o);
                o.n = 0;
            }
        }
    }

    fn end<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, next: &mut N) {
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

/// An anti-join's probe: rows with a match are no longer live.
pub struct Anti;

impl<const S: usize> Step<S> for Anti {
    type Setup<'a> = ProbeSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        let mut pairs = s.pairs.borrow_mut();
        pairs.clear();
        s.find(c, true, &mut pairs);
        for &(r, _) in pairs.iter() {
            c.live[r as usize / 64] &= !(1u64 << (r % 64));
        }
        next(c);
    }
}

/// A class: a source and its steps, run over each chunk in turn.
pub struct Join<T>(core::marker::PhantomData<T>);

macro_rules! join {
    ($src:ident $(, $step:ident)*) => {
        #[allow(non_snake_case)]
        impl<$src, $($step),*> Join<($src, $($step,)*)> {
            /// The class's work over `S` slots: every chunk of its source through its steps, in one loop a step.
            pub fn run<const S: usize>($src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
                Self::run_counted::<S>(&counts, $src, $($step),*)
            }

            /// `run`, the live rows each step takes added to `counts` (its first step's at 0): the rows out of the part
            /// before it, as the program's stage counts them.
            pub fn run_counted<const S: usize>(counts: &[core::cell::Cell<u64>; STEPS_MOST], $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let mut c = Chunk::<S>::boxed();
                let counts = &counts[..];
                join!(@chain $src, c, counts; $($step),*);
                join!(@ends counts; $($step),*);
            }
        }
    };
    (@chain $src:ident, $c:ident, $n:ident; $($step:ident),*) => {
        <$src as Source<S>>::each($src, &mut $c, &mut |c: &mut Chunk<S>| join!(@steps c, $n; $($step),*));
    };
    (@ends $n:ident; ) => {};
    (@ends $n:ident; $first:ident $(, $rest:ident)*) => {
        {
            let next = &$n[1..];
            <$first as Step<S>>::end($first, &mut |c: &mut Chunk<S>| { join!(@steps c, next; $($rest),*); });
            join!(@ends next; $($rest),*);
        }
    };
    (@steps $c:ident, $n:ident; ) => {
        let _ = ($c, $n);
    };
    (@steps $c:ident, $n:ident; $first:ident $(, $rest:ident)*) => {
        {
            $n[0].set($n[0].get() + $c.live_count() as u64);
            let next = &$n[1..];
            <$first as Step<S>>::run($first, $c, &mut |c: &mut Chunk<S>| { join!(@steps c, next; $($rest),*); })
        }
    };
}

/// The most steps a class has (`Join::run_counted`'s counts).
pub const STEPS_MOST: usize = 16;

join!(A, B);
join!(A, B, C);
join!(A, B, C, D);
join!(A, B, C, D, E);
join!(A, B, C, D, E, F);
join!(A, B, C, D, E, F, G);
join!(A, B, C, D, E, F, G, H);
join!(A, B, C, D, E, F, G, H, I);
join!(A, B, C, D, E, F, G, H, I, J);
join!(A, B, C, D, E, F, G, H, I, J, K);
join!(A, B, C, D, E, F, G, H, I, J, K, L);

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{RelW, Spec};
    use std::sync::Mutex;

    /// Columns' rows, row by row.
    fn rows(cols: &[Vec<i64>]) -> Vec<i64> {
        (0..cols.first().map_or(0, Vec::len)).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A relation of `n` rows of 3 columns, `(i, i % 7, i % 5)`.
    fn rel(block: &Block, n: i64) -> &Relation {
        let spec = Spec { widths: vec![8; 3], order: Vec::new(), indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        let flat: Vec<i64> = (0..n).flat_map(|i| [i, i % 7, i % 5]).collect();
        RelW { block, rel, lock: &lock }.extend(&flat);
        rel
    }

    /// `Scan`, `Cmp` and `Emit` over more than a chunk: the rows a filter keeps, as the rows themselves say.
    #[test]
    fn a_scan_and_its_tests_emit_the_rows_that_pass() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let mut out = Vec::new();
        let scan = ScanSetup { rel: r, cols: vec![(0, 0), (1, 1), (2, 2)] };
        let eq = CmpSetup { op: Op::Eq, a: 1, b: Err(3) };
        let lt = CmpSetup { op: Op::Lt, a: 2, b: Ok(1) };
        let emit = EmitSetup { slots: vec![0, 2], out: core::cell::RefCell::new(&mut out) };
        Join::<(Scan, Cmp, Cmp, Emit)>::run::<3>(&scan, &eq, &lt, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// A relation of `rows`, its hashed index on its column 0 built (`node_keyed`'s tests').
    fn indexed<'b>(block: &'b Block, rows: &[[i64; 2]]) -> &'b Relation {
        let spec = Spec { widths: vec![8; 2], order: Vec::new(), indexes: Vec::new(), min_log: 4 };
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
        let mut out = Vec::new();
        let scan = ScanSetup { rel: a, cols: vec![(0, 0), (1, 1), (2, 2)] };
        let probe = ProbeSetup::<4>::new(b, 0, vec![(Val::Slot(1), 0)], vec![(1, 3)]);
        let anti = ProbeSetup::<4>::new(c, 0, vec![(Val::Slot(3), 0)], vec![]);
        let emit = EmitSetup { slots: vec![0, 3], out: core::cell::RefCell::new(&mut out) };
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
}
