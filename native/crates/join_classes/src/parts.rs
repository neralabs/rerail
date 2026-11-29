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
            }
        }
    };
    (@chain $src:ident, $c:ident; $($step:ident),*) => {
        <$src as Source<S>>::each($src, &mut $c, &mut |c: &mut Chunk<S>| join!(@steps c; $($step),*));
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
        assert_eq!(out, want);
    }
}
