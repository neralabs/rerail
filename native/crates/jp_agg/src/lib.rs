//! A join class's aggregate part (join class crates, step b):
//! each distinct key's matches folded once.

use rerail_join_chunk::{CHUNK, Chunk};
use rerail_jp_chain::{Rest, Step};
use rerail_join_site::*;
use rerail_jp_keyed::{Places, ProbeSetup, with_places};


/// An aggregate over each live row's matches (the program's `aggregate`, mode `AGG`): their count, or the sum, least
/// or most of their column `col`; bound into `slot` (`bind`), else a row whose slot `slot` is not it no longer live.
/// A least or most of no match is no row; a sum past 64 bits sets `over` (the program's counter: its stratum's rows
/// are then the host's).
pub struct Agg<F: ProbeForm>(core::marker::PhantomData<F>);
pub struct AggSetup<'a, const S: usize, F: ProbeForm> {
    pub probe: ProbeSetup<'a, S, F>,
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

impl<const S: usize, F: ProbeForm> Step<S> for Agg<F> {
    type Setup<'a> = AggSetup<'a, S, F>;
    fn run<N: Rest<S>>(s: &AggSetup<'_, S, F>, c: &mut Chunk<S>, next: &mut N) {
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

impl<F: ProbeForm> Agg<F> {
    /// `run`'s fold of a chunk whose matches pass no test against their rows: the chunk's distinct keys' matches
    /// (`ProbeSetup::spans`, `holding`), each key's folded once, then each live row its key's value.
    #[inline(never)]
    fn by_key<const S: usize>(s: &AggSetup<'_, S, F>, c: &mut Chunk<S>) {
        // The chunk's places, the thread's (`with_places`).
        with_places(|places| Self::by_key_in(s, c, places))
    }

    #[inline(always)]
    fn by_key_in<const S: usize>(s: &AggSetup<'_, S, F>, c: &mut Chunk<S>, places: &mut Places) {
        let p = &s.probe;
        let Places { at, of, from } = places;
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
            p.lookups.note_chunk(&kv, p.keys.len() + p.ends.len(), m, nd, &spans);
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
