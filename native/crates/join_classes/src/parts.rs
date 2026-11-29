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

/// A class's rows: its live rows' slots `slots`, in order, appended to `out` row by row.
pub struct Emit;
pub struct EmitSetup<'o> {
    pub slots: Vec<usize>,
    pub out: core::cell::RefCell<&'o mut Vec<i64>>,
}

impl<const S: usize> Step<S> for Emit {
    type Setup<'a> = EmitSetup<'a>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &EmitSetup<'_>, c: &mut Chunk<S>, _next: &mut N) {
        let mut out = s.out.borrow_mut();
        out.reserve(c.live_count() * s.slots.len());
        c.each_live(|r| {
            for &slot in &s.slots {
                out.push(c.cols[slot][r]);
            }
        });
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

/// A probe of a relation by one of its hashed indexes: each key's value (`keys`, matched to the relation's column
/// `rcols`), and the columns it reads (its keys', to tell a bucket's keys apart, and `binds`', each into its slot).
/// What it reads of the relation is decoded once a run (`read_range`), its columns' values then read by row.
pub struct ProbeSetup<'a, const S: usize> {
    pub rel: &'a Relation,
    pub index: usize,
    pub keys: Vec<(Val, usize)>,
    pub binds: Vec<(usize, usize)>,
    /// The relation's columns it reads, decoded: by column, empty for one it does not.
    cols: Vec<Vec<i64>>,
    /// Its matches not yet given on (a join's), and how many.
    out: core::cell::RefCell<Box<Chunk<S>>>,
}

impl<'a, const S: usize> ProbeSetup<'a, S> {
    pub fn new(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, binds: Vec<(usize, usize)>) -> Self {
        let n = rel.rows.len();
        let width = keys.iter().map(|k| k.1).chain(binds.iter().map(|b| b.1)).max().map_or(0, |c| c + 1);
        let mut cols = vec![Vec::new(); width];
        for &c in keys.iter().map(|(_, c)| c).chain(binds.iter().map(|(c, _)| c)) {
            if cols[c].is_empty() && n > 0 {
                cols[c] = vec![0; n as usize];
                rel.rows.read_range(c, 0, &mut cols[c]);
            }
        }
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        ProbeSetup { rel, index, keys, binds, cols, out: core::cell::RefCell::new(out) }
    }

    /// Live row `r` of `c`'s matches' rows, in its bucket's order, each given to `f`.
    #[inline(always)]
    fn each_match(&self, c: &Chunk<S>, r: usize, mut f: impl FnMut(u32) -> bool) {
        let mut kv = [0i64; 8];
        for (i, &(v, _)) in self.keys.iter().enumerate() {
            kv[i] = match v {
                Val::Slot(k) => c.cols[k][r],
                Val::Const(x) => x,
            };
        }
        let nk = self.keys.len();
        let h = rerail_blocks::key_hash(&kv[..nk]);
        for &row in self.rel.group(self.index, h) {
            if self.keys.iter().enumerate().all(|(i, &(_, col))| self.cols[col][row as usize] == kv[i]) && !f(row) {
                return;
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
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        c.each_live(|r| {
            s.each_match(c, r, |row| {
                if o.n == CHUNK {
                    o.set_all_live(CHUNK);
                    next(o);
                    o.n = 0;
                }
                let at = o.n;
                for k in 0..S {
                    o.cols[k][at] = c.cols[k][r];
                }
                for &(col, slot) in &s.binds {
                    o.cols[slot][at] = s.cols[col][row as usize];
                }
                o.n += 1;
                true
            });
        });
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
        for k in 0..c.n.div_ceil(64) {
            let mut w = c.live[k];
            let mut drop = 0u64;
            while w != 0 {
                let b = w.trailing_zeros();
                let mut found = false;
                s.each_match(c, k * 64 + b as usize, |_| {
                    found = true;
                    false
                });
                drop |= (found as u64) << b;
                w &= w - 1;
            }
            c.live[k] &= !drop;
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
                let mut c = Chunk::<S>::boxed();
                join!(@chain $src, c; $($step),*);
                join!(@ends; $($step),*);
            }
        }
    };
    (@chain $src:ident, $c:ident; $($step:ident),*) => {
        <$src as Source<S>>::each($src, &mut $c, &mut |c: &mut Chunk<S>| join!(@steps c; $($step),*));
    };
    (@ends; ) => {};
    (@ends; $first:ident $(, $rest:ident)*) => {
        <$first as Step<S>>::end($first, &mut |c: &mut Chunk<S>| { join!(@steps c; $($rest),*); });
        join!(@ends; $($rest),*);
    };
    (@steps $c:ident; ) => {
        let _ = $c;
    };
    (@steps $c:ident; $first:ident $(, $rest:ident)*) => {
        <$first as Step<S>>::run($first, $c, &mut |c: &mut Chunk<S>| { join!(@steps c; $($rest),*); })
    };
}

join!(A, B);
join!(A, B, C);
join!(A, B, C, D);
join!(A, B, C, D, E);
join!(A, B, C, D, E, F);
join!(A, B, C, D, E, F, G);
join!(A, B, C, D, E, F, G, H);

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{RelW, Spec};
    use std::sync::Mutex;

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
