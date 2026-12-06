//! A sorted order's search, written once (t56 step 3): the ids of a relation sorted by some of its columns, and beside
//! them, in the relation's block (`relation::Relation::try_add_order`, decision 0478 step 5b), the leading value of
//! every `FENCE`th id (`fences`), and each id's 8-bit print of its whole key (`prints`, an order probed by whole keys). The set engine's runs
//! (`setfix::runs::Run`) and the batch's relations (`facts::vtab::Relation`) both search their orders here.
//!
//! A probe by a whole key reads the fences, then the span's prints, eight a word, and then only the rows
//! whose print is the key's: about one row read a probe, where a bisection read about eight, each a decode of the
//! row's sealed chunk.

// The sorted orders' reads: the floor's one definition (`rerail_delta_core::order`).
pub use rerail_delta_core::order::*;

/// The order rows lie in (the design "Planned Row Orders", step 4): every row stored is in one, and there is no
/// value for none. It leads with a column, or with the hash of one or more columns (`Lead`), then the columns
/// `then` in turn; rows tied on all of those lie as their writer wrote them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Order {
    lead: Lead,
    then: crate::vector::Vector<usize>,
}

/// What an `Order` sorts by first.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Lead {
    /// A column's value.
    Col(usize),
    /// The hash (`crate::mix` from `crate::SEED`) of columns `first` and `more`, in turn; ties by those columns.
    Hash { first: usize, more: crate::vector::Vector<usize> },
}

impl Order {
    /// In order on column `first`, then on `then` in turn.
    pub fn on(first: usize, then: &[usize]) -> Order {
        Order { lead: Lead::Col(first), then: then.iter().copied().collect() }
    }

    /// In order on every one of `k` columns in turn, from column 0 (a row of no columns: on column 0, which every row
    /// ties on).
    pub fn every(k: usize) -> Order {
        Order::on(0, &(1..k.max(1)).collect::<Vec<_>>())
    }

    /// In order on the hash of columns `first` and `more`, then on `then` in turn.
    pub fn hashed(first: usize, more: &[usize], then: &[usize]) -> Order {
        Order { lead: Lead::Hash { first, more: more.iter().copied().collect() }, then: then.iter().copied().collect() }
    }

    /// The order on `cols` in turn, where `cols` names one at least: a derivation that carries no column (a head that
    /// drops its scan's leading column) has no order to record, and its plan chooses one to write in.
    pub fn of_cols(cols: &[usize]) -> Option<Order> {
        let (&first, then) = cols.split_first()?;
        Some(Order::on(first, then))
    }

    /// What it sorts by first.
    pub fn lead(&self) -> &Lead {
        &self.lead
    }

    /// The columns it orders by values, in turn, past a hashed lead (`then`), or from the leading column.
    pub fn value_cols(&self) -> impl Iterator<Item = usize> + '_ {
        let first = match self.lead {
            Lead::Col(c) => Some(c),
            Lead::Hash { .. } => None,
        };
        first.into_iter().chain(self.then.iter().copied())
    }

    /// The hashed columns of a hashed lead.
    pub fn hash_cols(&self) -> Option<impl Iterator<Item = usize> + '_> {
        match &self.lead {
            Lead::Col(_) => None,
            Lead::Hash { first, more } => Some(std::iter::once(*first).chain(more.iter().copied())),
        }
    }

    /// Whether it is led by values (no hash): its value columns are then every column it orders by.
    pub fn by_values(&self) -> bool {
        matches!(self.lead, Lead::Col(_))
    }

    /// A row's hash of a hashed lead's columns (`value` reads its columns), as the order sorts by it.
    pub fn hash_of(&self, value: &dyn Fn(usize) -> i64) -> Option<u64> {
        self.hash_cols().map(|cs| cs.fold(crate::SEED, |h, c| crate::mix(h, value(c))))
    }

    /// How row `a` compares with row `b` (each read by column) in this order: by the lead's hash first where it is
    /// hashed, then by its hashed columns, then by `then`; rows equal on all of those compare equal.
    pub fn cmp(&self, a: &dyn Fn(usize) -> i64, b: &dyn Fn(usize) -> i64) -> std::cmp::Ordering {
        if let (Some(ha), Some(hb)) = (self.hash_of(a), self.hash_of(b)) {
            let by = ha.cmp(&hb).then_with(|| self.hash_cols().into_iter().flatten().map(|c| a(c).cmp(&b(c))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
            if by.is_ne() {
                return by;
            }
        }
        self.value_cols().map(|c| a(c).cmp(&b(c))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    }

    /// Whether row `a` may come before row `b` in this order (not after it).
    pub fn le(&self, a: &dyn Fn(usize) -> i64, b: &dyn Fn(usize) -> i64) -> bool {
        self.cmp(a, b).is_le()
    }
}

/// How rows `0..len` lie: runs back to back from row 0, each in its `Order`, together every row. A source's rows (each
/// document's a run of a view of the tape), a relation's (a run a writer's write). Only no rows have no run.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Laid {
    /// Each run's end and order: run `i` is rows `ends[i - 1]..ends[i]` (from 0).
    runs: Vec<(u32, Order)>,
}

impl Laid {
    /// No rows.
    pub fn no_rows() -> Laid {
        Laid { runs: Vec::new() }
    }

    /// Rows `0..n` in one run, in `order`.
    pub fn one(n: u32, order: Order) -> Laid {
        let mut l = Laid::no_rows();
        l.push(n, order);
        l
    }

    /// Rows `len()..len() + n` in `order`: joined to the last run where it is in the same order and `joins` (its
    /// last row is not past the first of these). The order is copied only where it starts a run: callers push a row
    /// at a time.
    pub fn push_joined(&mut self, n: u32, order: &Order, joins: bool) {
        if n == 0 {
            return;
        }
        let end = self.len() + n;
        match self.runs.last_mut() {
            Some((e, o)) if joins && o == order => *e = end,
            _ => self.runs.push((end, order.clone())),
        }
    }

    /// Rows `0..n` (`value(row, column)` reads them) whose writer wrote them in `order`: a run where a row falls below
    /// the one before it.
    pub fn stated(n: u32, order: Order, value: &dyn Fn(u32, usize) -> i64) -> Laid {
        let mut l = Laid::no_rows();
        for r in 0..n {
            let joins = r > 0 && order.le(&|c| value(r - 1, c), &|c| value(r, c));
            l.push_joined(1, &order, joins);
        }
        l
    }

    /// Rows `len()..len() + n`, a run in `order`.
    pub fn push(&mut self, n: u32, order: Order) {
        if n > 0 {
            self.runs.push((self.len() + n, order));
        }
    }

    /// Rows `lo..hi`, numbered from 0, as they lie: its runs cut to them.
    pub fn slice(&self, lo: u32, hi: u32) -> Laid {
        let mut l = Laid::no_rows();
        for (a, b, o) in self.within(lo, hi) {
            l.push(b - a, o.clone());
        }
        l
    }

    /// Its rows less those of `gone` (ascending, each below `len()`), numbered from 0 again: each run less its rows
    /// gone, in its order still (rows taken from an ordered run leave it ordered).
    pub fn without(&self, gone: &[u32]) -> Laid {
        let mut l = Laid::no_rows();
        for (a, b, o) in self.runs() {
            let out = gone.partition_point(|&g| g < b) - gone.partition_point(|&g| g < a);
            l.push(b - a - out as u32, o.clone());
        }
        l
    }

    /// Its rows `ids`, in turn, numbered from 0: each in its run's order, joined to the row before where that row is
    /// of the same run and lay before it.
    pub fn picked(&self, ids: &[u32]) -> Laid {
        // Rising ids (a relation's live rows): each run's are its rows picked, together, so counted a run at a time.
        if ids.is_sorted_by(|a, b| a < b) {
            let mut l = Laid::no_rows();
            for (a, b, o) in self.runs() {
                let k = ids.partition_point(|&i| i < b) - ids.partition_point(|&i| i < a);
                l.push(k as u32, o.clone());
            }
            return l;
        }
        let ends: Vec<u32> = self.runs.iter().map(|r| r.0).collect();
        let mut l = Laid::no_rows();
        let mut last: Option<(usize, u32)> = None;
        for &id in ids {
            let r = ends.partition_point(|&e| e <= id);
            let joins = last.is_some_and(|(lr, lid)| lr == r && lid < id);
            l.push_joined(1, &self.runs[r].1, joins);
            last = Some((r, id));
        }
        l
    }

    /// `other`'s runs after its own, each as it is (none joined).
    pub fn extend(&mut self, other: &Laid) {
        for (a, b, o) in other.runs() {
            self.push(b - a, o.clone());
        }
    }

    /// The rows it covers.
    pub fn len(&self) -> u32 {
        self.runs.last().map_or(0, |r| r.0)
    }

    /// Whether it covers no row.
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// Each run: its rows `lo..hi` and its order.
    pub fn runs(&self) -> impl Iterator<Item = (u32, u32, &Order)> + '_ {
        let mut lo = 0;
        self.runs.iter().map(move |(hi, o)| {
            let r = (lo, *hi, o);
            lo = *hi;
            r
        })
    }

    /// The runs of rows `lo..hi`, each cut to them.
    pub fn within(&self, lo: u32, hi: u32) -> impl Iterator<Item = (u32, u32, &Order)> + '_ {
        self.runs().filter(move |&(a, b, _)| a < hi && b > lo).map(move |(a, b, o)| (a.max(lo), b.min(hi), o))
    }

    /// The order of every row of `lo..hi`, where one run holds them all.
    pub fn one_order(&self, lo: u32, hi: u32) -> Option<&Order> {
        let mut it = self.within(lo, hi);
        let (a, b, o) = it.next()?;
        (a == lo && b == hi).then_some(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rising ids keep each run's rows picked as one run of its order, runs with none picked gone; ids out of order
    /// split where one falls behind the one before.
    #[test]
    fn picked_rows_keep_their_runs() {
        let mut l = Laid::no_rows();
        l.push(4, Order::on(0, &[]));
        l.push(3, Order::on(1, &[]));
        l.push(5, Order::on(0, &[]));
        let runs = |l: &Laid| l.runs().map(|(a, b, o)| (a, b, o.clone())).collect::<Vec<_>>();
        assert_eq!(runs(&l.picked(&[0, 2, 3, 8, 9, 11])), vec![(0, 3, Order::on(0, &[])), (3, 6, Order::on(0, &[]))]);
        assert_eq!(runs(&l.picked(&[1, 5, 6, 7])), vec![(0, 1, Order::on(0, &[])), (1, 3, Order::on(1, &[])), (3, 4, Order::on(0, &[]))]);
        assert_eq!(runs(&l.picked(&[3, 1, 2])), vec![(0, 1, Order::on(0, &[])), (1, 3, Order::on(0, &[]))]);
    }

    /// An order of runs of equal keys, searched by fences alone, by fences and prints, and with no fences (AD-005: an
    /// `Order` index may keep none), finds each key's span as a scan does, for keys present and absent, and keys whose
    /// rows cross fences: by its first column (printed on it), and by both columns (printed on the first alone, or on
    /// both).
    #[test]
    fn an_orders_search_finds_a_scans_span() {
        // Rows (3k, j): each lead 3k held k % 5 + 1 times (150 more for some, crossing fences), j its place among them.
        let mut rows: Vec<[i64; 2]> = Vec::new();
        for k in 0..400i64 {
            for j in 0..(k % 5 + 1 + if k % 37 == 0 { 150 } else { 0 }) {
                rows.push([3 * k, j]);
            }
        }
        let n = rows.len();
        let fences: Vec<i64> = rows.iter().step_by(FENCE).map(|r| r[0]).collect();
        let lead: Vec<u8> = rows.iter().map(|r| print_vals(std::iter::once(r[0]))).collect();
        let both: Vec<u8> = rows.iter().map(|r| print_vals(r.iter().copied())).collect();
        let held = &rows;
        let cmp = |key: &[i64]| { let key = key.to_vec(); move |i: usize, m: usize| held[i][..m].cmp(&key[..m]) };
        let span = |key: &[i64]| (rows.partition_point(|r| r[..key.len()] < *key), rows.partition_point(|r| r[..key.len()] <= *key));
        let same = |got: (usize, usize), want: (usize, usize), what: &str| {
            if want.0 == want.1 { assert_eq!(got.0, got.1, "{what} (absent)") } else { assert_eq!(got, want, "{what}") }
        };
        for lead_key in -2..1210i64 {
            let key = [lead_key];
            assert_eq!(find(n, &fences, &[], 0, &key, cmp(&key)), span(&key), "fences, key {key:?}");
            assert_eq!(find(n, &[], &[], 0, &key, cmp(&key)), span(&key), "no fences, key {key:?}");
            same(find(n, &[], &lead, 1, &key, cmp(&key)), span(&key), &format!("no fences, printed on the lead, key {key:?}"));
            same(find(n, &fences, &lead, 1, &key, cmp(&key)), span(&key), &format!("printed on the lead, key {key:?}"));
            same(find(n, &fences, &both, 2, &key, cmp(&key)), span(&key), &format!("printed on both, a lead key {key:?} (bisected)"));
            for j in [-1, 0, 2, 7, 160] {
                let key = [lead_key, j];
                assert_eq!(find(n, &fences, &[], 0, &key, cmp(&key)), span(&key), "fences, key {key:?}");
                same(find(n, &fences, &lead, 1, &key, cmp(&key)), span(&key), &format!("printed on the lead, key {key:?}"));
                same(find(n, &fences, &both, 2, &key, cmp(&key)), span(&key), &format!("printed on both, key {key:?}"));
            }
        }
    }
    /// A span longer than `PRINTED_SPAN_MOST` (an order whose lead holds one value for most of its rows) is bisected, not
    /// read print by print, and finds what a scan finds: each key's span, present or absent, printed on both columns.
    #[test]
    fn a_long_span_is_bisected_to_a_scans_span() {
        // Rows (1, j / 3) for 18,000 rows: one lead, a span of nearly the whole order; then (2, 0).
        let mut rows: Vec<[i64; 2]> = (0..18_000i64).map(|j| [1, j / 3]).collect();
        rows.push([2, 0]);
        let n = rows.len();
        assert!(n > PRINTED_SPAN_MOST);
        let fences: Vec<i64> = rows.iter().step_by(FENCE).map(|r| r[0]).collect();
        let both: Vec<u8> = rows.iter().map(|r| print_vals(r.iter().copied())).collect();
        let held = &rows;
        let cmp = |key: &[i64]| { let key = key.to_vec(); move |i: usize, m: usize| held[i][..m].cmp(&key[..m]) };
        let span = |key: &[i64]| (rows.partition_point(|r| r[..key.len()] < *key), rows.partition_point(|r| r[..key.len()] <= *key));
        for key in [[1, 0], [1, 1], [1, 2999], [1, 5999], [1, 6000], [1, -1], [2, 0], [0, 0]] {
            let (got, want) = (find(n, &fences, &both, 2, &key, cmp(&key)), span(&key));
            if want.0 == want.1 { assert_eq!(got.0, got.1, "key {key:?} (absent)") } else { assert_eq!(got, want, "key {key:?}") }
        }
    }
}
