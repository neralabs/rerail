//! Value bitmaps: a relation's rows by the value of one column, each value's rows a roaring bitmap of their ids (the
//! design "The Order Planner": the bitmap form).
//!
//! One column's bitmaps serve every key that holds the column, alone or with others: a key on several bitmapped
//! columns is the intersection of their values' bitmaps, and a key column with none is checked on the candidates. An
//! order serves only its prefixes, and a hash only its whole key. A bitmap's ids ascend, so its candidates come in row
//! order: the order the relation's writer wrote them in.
//!
//! ```text
//! kind(n, k):    column 1's values [3, 7, 9]   bitmaps [{0, 4, 5}, {1, 2}, {3, 6}]
//! probe k = 7:   {1, 2}
//! probe (k = 3, c2 = x), c2 bitmapped too:   {0, 4, 5} ∧ c2's bitmap of x
//! ```

use rerail_blocks::vector::Vector;
use roaring::RoaringBitmap;

/// Column `col`'s distinct values over a relation's rows `0..n`, ascending, each with the ids of its rows.
pub(super) struct ValueBitmaps {
    pub(super) col: usize,
    values: Vector<i64>,
    maps: Vec<RoaringBitmap>,
}

impl ValueBitmaps {
    /// The bitmaps of column `col` over rows `0..n`, `value(id)` a row's value there: each row's (value, id) read once,
    /// sorted (ties by id), then each value's ids, ascending, one bitmap.
    pub(super) fn of(n: u32, col: usize, value: impl Fn(u32) -> i64) -> ValueBitmaps {
        let mut pairs: Vector<[i64; 2]> = (0..n).map(|id| [value(id), i64::from(id)]).collect();
        pairs[..].sort_unstable();
        let (mut values, mut maps) = (Vector::new(), Vec::new());
        for run in pairs[..].chunk_by(|a, b| a[0] == b[0]) {
            values.push(run[0][0]);
            maps.push(RoaringBitmap::from_sorted_iter(run.iter().map(|p| p[1] as u32)).expect("a value's ids ascend"));
        }
        ValueBitmaps { col, values, maps }
    }

    /// The rows whose column holds `v`: `None` where none does.
    #[inline]
    pub(super) fn rows(&self, v: i64) -> Option<&RoaringBitmap> {
        self.values.binary_search(&v).ok().map(|i| &self.maps[i])
    }

    /// Distinct values.
    pub(super) fn values(&self) -> usize {
        self.values.len()
    }

    /// Bytes held: each value and its bitmap's serialized size (what roaring holds, about).
    pub(super) fn bytes(&self) -> usize {
        self.values.len() * 8 + self.maps.iter().map(RoaringBitmap::serialized_size).sum::<usize>()
    }
}

/// A probe's candidates by bitmaps: none, one value's bitmap as it is held, or several intersected.
#[derive(Clone)]
pub(super) enum Bits<'a> {
    None,
    One(&'a RoaringBitmap),
    Owned(RoaringBitmap),
}

impl Bits<'_> {
    /// Calls `f` on each id, ascending, until it returns true; returns whether one did.
    #[inline]
    pub(super) fn any(&self, mut f: impl FnMut(u32) -> bool) -> bool {
        match self {
            Bits::None => false,
            Bits::One(b) => b.iter().any(&mut f),
            Bits::Owned(b) => b.iter().any(&mut f),
        }
    }

    /// The candidates' count.
    pub(super) fn len(&self) -> u64 {
        match self {
            Bits::None => 0,
            Bits::One(b) => b.len(),
            Bits::Owned(b) => b.len(),
        }
    }
}

/// The rows holding each of `keyed`'s values (a column's bitmaps and the key's value there): the intersection of
/// their bitmaps, smallest first, so each step is no bigger than the smallest. One alone is read as it is held.
pub(super) fn holding<'a>(keyed: &[(&'a ValueBitmaps, i64)]) -> Bits<'a> {
    // One column: its value's bitmap as held, nothing allocated.
    if let [(b, v)] = keyed {
        return b.rows(*v).map_or(Bits::None, Bits::One);
    }
    let mut maps: Vec<&RoaringBitmap> = Vec::with_capacity(keyed.len());
    for &(b, v) in keyed {
        match b.rows(v) {
            Some(m) => maps.push(m),
            None => return Bits::None,
        }
    }
    match maps.as_slice() {
        [] => Bits::None,
        [one] => Bits::One(one),
        _ => {
            maps.sort_unstable_by_key(|m| m.len());
            let mut out = maps[0] & maps[1];
            for m in &maps[2..] {
                if out.is_empty() {
                    break;
                }
                out &= *m;
            }
            if out.is_empty() { Bits::None } else { Bits::Owned(out) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every value's bitmap holds exactly its rows, ascending; a key on two bitmapped columns finds the rows holding
    /// both; an absent value finds none.
    #[test]
    fn a_columns_bitmaps_find_each_values_rows_and_two_intersect() {
        let n = 5000u32;
        let a = |id: u32| i64::from(id % 7);
        let b = |id: u32| i64::from((id * 31) % 11) - 5;
        let (ba, bb) = (ValueBitmaps::of(n, 0, a), ValueBitmaps::of(n, 1, b));
        assert_eq!(ba.values(), 7);
        assert_eq!(bb.values(), 11);
        for v in -6..8 {
            let want: Vec<u32> = (0..n).filter(|&id| a(id) == v).collect();
            let got: Vec<u32> = ba.rows(v).map(|m| m.iter().collect()).unwrap_or_default();
            assert_eq!(got, want, "column 0's value {v}");
            for w in [-5, 0, 3, 9] {
                let want: Vec<u32> = (0..n).filter(|&id| a(id) == v && b(id) == w).collect();
                let mut got = Vec::new();
                holding(&[(&ba, v), (&bb, w)]).any(|id| { got.push(id); false });
                assert_eq!(got, want, "({v}, {w})");
            }
        }
        assert!(matches!(holding(&[(&ba, 3)]), Bits::One(_)), "one column's bitmap read as held");
        assert!(ba.bytes() > 0);
    }

    /// Measurement aid: a value's rows walked through its bitmap (`Bits::any`) against the same ids in a list, in ns a
    /// row, for 1.1 M rows over 40 values (27.5 k rows a value) and over 6,000. Run in the profiling profile.
    #[test]
    #[ignore]
    fn a_bitmaps_walk_against_a_lists() {
        let n = 1_100_000u32;
        let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
        for values in [40u64, 6000] {
            let mut x = 0x2545_F491_4F6C_DD1Du64;
            let vals: Vec<i64> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % values) as i64 }).collect();
            let b = ValueBitmaps::of(n, 0, |id| vals[id as usize]);
            let lists: Vec<Vec<u32>> = (0..values as i64).map(|v| (0..n).filter(|&id| vals[id as usize] == v).collect()).collect();
            let (mut sum, t0) = (0u64, cpu());
            for _ in 0..5 { for v in 0..values as i64 { holding(&[(&b, v)]).any(|id| { sum += u64::from(id); false }); } }
            let t1 = cpu();
            for _ in 0..5 { for l in &lists { l.iter().any(|&id| { sum += u64::from(id); false }); } }
            let t2 = cpu();
            let rows = 5.0 * f64::from(n);
            println!("{values} values: bitmap walk {:.2} ns a row, list {:.2} ns a row, {} bytes ({sum})", (t1 - t0) / rows, (t2 - t1) / rows, b.bytes());
        }
    }
}
