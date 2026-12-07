//! A column's statistics for the planner (decision 0112), in a fixed size whatever the rows: the one linear sketch
//! (`rerail_blocks::sketch::Sketch`, decision 0678 step 10) of its distinct values, the sum of its values' rows squared,
//! its join counters and, while they stay bounded, each value's exact count. Exact counts are updated as rows
//! arrive, never by a planning-time scan.
//!
//! What this adds to it: past its few values it keeps its column's keys in a blocked Bloom filter too (`bloom::Kept`,
//! decision 0488), set from the same hash as each row is counted, and made again larger from the column where its
//! keys outgrow it, with a sample of the keys. The screens test probes against it, and the planner counts the keys
//! two columns share by it. A row is taken out as it was put in (`remove`, decision 0678 step 7); its keys' filter
//! keeps a removed key: keys may hold more than the column, never fewer.

use crate::code_rule_dsl::logic::bloom::{self, Keys, Kept, Reading, Sample, Words};
use std::sync::Arc;

/// The values whose rows it counts exactly: `join_size::Counts`' few.
const SMALL: usize = crate::code_rule_dsl::logic::join_size::EXACT;

pub(super) struct Sketch {
    /// Its rows' sketch: its arrays in the run's room, this sketch their one writer; the planner's join sizes and the
    /// statistics' keys read its counts there.
    core: rerail_blocks::sketch::Sketch,
    /// Its keys' filter, once it holds more than `SMALL` values (while its counts hold them, they are its keys). This
    /// sketch is its one writer; the planner's statistics and the screens read it where it is.
    keys: Option<Arc<Kept>>,
    /// Whether it writes `keys`: a clone reads the filter it was cloned with until it first adds a key, then writes a
    /// copy of its own (a filter has one writer; the one it shares keeps all of the clone's keys until then).
    own_keys: bool,
    /// A sample of its distinct keys (`bloom::Sample`), offered each key its filter takes as new.
    sample: Sample,
    /// The keys its filter is made for when it first makes one (`expecting`): a column whose rows are known before it
    /// is counted is made for all of them, so it never outgrows its filter and is not read again (`grow`); `fit`
    /// folds it to its keys after. 0: `4 * SMALL`.
    hint: usize,
    /// Whether its registers count its values by their texts' hashes (`StatHash`): two sketches' registers compare
    /// (`overlap`) only where they count alike.
    pub(super) by_text: bool,
    /// The hash it counts by, where it is its texts' (`StatHash`): its counters and its sample's ranks are by it, and
    /// the planner's point queries of its counters hash a value by it too (`JoinCounts::by_text`).
    text: Option<crate::code_rule_dsl::logic::join_size::TextHash>,
}

impl Default for Sketch {
    fn default() -> Sketch {
        Sketch { core: rerail_blocks::sketch::Sketch::new_in(crate::code_rule_dsl::facts::rows::run_room()), keys: None, own_keys: true, sample: Sample::default(), hint: 0, by_text: false, text: None }
    }
}

/// A clone shares the filter until it adds to it (`own_keys`): a kept relation reopened to be maintained copies its
/// columns' filters only where its rows change them. Its core shares its counts the same way.
impl Clone for Sketch {
    fn clone(&self) -> Sketch {
        Sketch { core: self.core.clone(), keys: self.keys.clone(), own_keys: false, sample: self.sample.clone(), hint: self.hint, by_text: self.by_text, text: self.text.clone() }
    }
}

/// The keys' hash: the Bloom filters' too (`logic::bloom`), so a filter and a sketch see the same keys alike.
#[inline]
pub(super) fn mix(v: i64) -> u64 {
    crate::code_rule_dsl::logic::bloom::hash(v)
}

/// The hash a column's distinct values are estimated by (its HyperLogLog's registers and rank counts) and its join-size
/// counters count by: `mix` of the value, or, for a column of symbols where the run hashes them by their texts
/// (`text_hash`), the text's hash kept with its atom, the same whatever ids the run's interning gave them (decision
/// 0742). Its keys' filter is always by `mix`: probes test ids; its sample's ranks are by its texts too. The floor's
/// sketch places a row by it as it adds and as it removes the row (`add_by`, `remove_by`).
pub(super) type StatHash<'a> = Option<Stat<'a>>;

/// The floor's form of a `StatHash`: its hash alone.
#[inline]
fn floor(stat: StatHash<'_>) -> rerail_blocks::sketch::StatHash<'_> {
    stat.map(|s| s.by)
}

/// A column's texts' hash (`StatHash`): read under one hold of the atoms (`by`), and as the planner holds it after
/// (`owned`, each read on its own).
#[derive(Clone, Copy)]
pub(super) struct Stat<'a> {
    pub by: &'a dyn Fn(i64) -> u64,
    pub owned: &'a crate::code_rule_dsl::logic::join_size::TextHash,
}

/// Whether a column of symbols' statistics count each value by its text's hash (decision 0742): so they are the same
/// whatever order the run's threads interned its texts in. `RERAIL_SKETCH_TEXT_HASH=off` counts them by atom id (to
/// compare).
pub fn text_hash() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SKETCH_TEXT_HASH").map_or(true, |v| v != "off"))
}

#[inline]
fn stat_of(stat: StatHash<'_>, v: i64) -> u64 {
    match stat {
        Some(s) => (s.by)(v),
        None => mix(v),
    }
}

/// The distinct keys HyperLogLog registers `registers` (`Sketch`'s format: 256, each a key's leading zeros past its
/// hash's top byte, plus one) estimate: a dedup's batch's (decision 0747), as a column's.
pub fn hll_distinct(registers: impl Iterator<Item = u8>) -> usize {
    let mut r = [0u8; rerail_blocks::sketch::kept_form::REGISTERS];
    for (x, v) in r.iter_mut().zip(registers) {
        *x = v;
    }
    rerail_blocks::sketch::kept_form::estimate(r, u64::MAX) as usize
}

/// A key's rank in its column's sample: by its text's hash where the column counts so (`Sample::offer_ranked`).
#[inline]
fn rank_of(stat: StatHash<'_>, v: i64, h: u64) -> u64 {
    crate::code_rule_dsl::logic::bloom::rank(if stat.is_some() { stat_of(stat, v) } else { h })
}

/// The values `Sketch::add_batch` hashes and counts at a time: its hash arrays stay in the cache.
const PIECE: usize = 4096;

/// `Sketch::add_batch`'s piece of values and their hashes (`mix`, and the statistics' where the column counts by its
/// texts'), the hashes kept for its keys, and the place of the piece's first value in the batch.
#[derive(Default)]
struct Piece {
    vs: Vec<i64>,
    hs: Vec<u64>,
    ss: Vec<u64>,
    keyed: Vec<(u64, u64)>,
    at: usize,
}

/// A column's values, read in turn where they lie (`Sketch::add_batch`'s).
pub(super) trait Values {
    fn each(&self, f: impl FnMut(i64));
}

impl Sketch {
    /// A sketch of a column of `rows` rows, counted at once (a kept relation's, read in): its filter, when it makes
    /// one, made for every row, so the column has at most its keys and never outgrows it. `fit` after.
    pub(super) fn expecting(rows: usize) -> Sketch {
        Sketch { hint: rows, ..Sketch::default() }
    }

    /// Its filter folded to the size its keys would have grown it to (`grow`'s: twice them), where it was made larger
    /// (`expecting`): no value read again.
    pub(super) fn fit(&mut self) {
        let Some(keys) = &self.keys else { return };
        let to = bloom::kept_words_for(2 * self.ndv().max(Words::keys(&**keys) as usize));
        if to < keys.in_block().len() {
            self.keys = Some(Arc::new(keys.folded_to(to)));
            self.own_keys = true;
        }
    }

    pub(super) fn add(&mut self, v: i64) {
        self.add_by(v, None);
    }

    /// `add`, its statistics counting `v` by `stat`.
    pub(super) fn add_by(&mut self, v: i64, stat: StatHash<'_>) {
        self.add_n_by(v, 1, stat);
    }

    /// `n` rows of value `v`, its statistics counting `v` by `stat` once (avoiding repeated hashes & filter
    /// insertions across contiguous runs of equal values, e.g. sorted column 0 in `retain_cells_live`).
    pub(super) fn add_n_by(&mut self, v: i64, n: u64, stat: StatHash<'_>) {
        if n == 0 {
            return;
        }
        self.counting(stat);
        let ended = self.core.add_n_by(v, n, floor(stat));
        if self.keys.is_some() {
            let h = mix(v);
            self.add_key(h, rank_of(stat, v, h));
        }
        if let Some(values) = ended {
            self.start_keys(values, stat);
        }
    }

    /// It counts by `stat` from here on: its texts' hash kept for the planner (`counts`).
    fn counting(&mut self, stat: StatHash<'_>) {
        if let Some(s) = stat {
            self.by_text = true;
            if self.text.is_none() {
                self.text = Some(Arc::clone(s.owned));
            }
        }
    }

    /// Key `h` (ranked `r`) into its filter (its own copy first, where it shares one), and offered to its sample: by
    /// its rank, not by whether the filter took it as new (a filter's bits collide by id, so which keys it passed over
    /// would follow the run's interning, decision 0742; the sample holds a key once).
    #[inline]
    fn add_key(&mut self, h: u64, r: u64) {
        let Some(keys) = &mut self.keys else { return };
        if !self.own_keys {
            *keys = Arc::new(Kept::clone(keys));
            self.own_keys = true;
        }
        keys.add_hashed(h);
        self.sample.offer_ranked(h, r);
    }

    /// Its `SMALL + 1`th value: its keys from here on in a filter, from the values it held and this one (`values`).
    fn start_keys(&mut self, values: impl IntoIterator<Item = i64>, stat: StatHash<'_>) {
        let keys = Kept::new(bloom::kept_words_for((4 * SMALL).max(self.hint)));
        for v in values {
            let h = mix(v);
            keys.add_hashed(h);
            self.sample.offer_ranked(h, rank_of(stat, v, h));
        }
        self.keys = Some(Arc::new(keys));
        self.own_keys = true;
    }

    /// Values `batch` (its column's rows past those it has) added, as `add` each then `grow`: their counts first,
    /// then their keys, and a filter they would outgrow (its distinct values, as the sketch counts them now, past its
    /// bits) made once at twice them from `all` (every value, theirs too), not written a key at a time first.
    ///
    /// A value's hashes are made once (step 3b of the rules' graph page): its filter's (`mix`) and its statistics'
    /// (its text's, where the column counts so: read once), a piece of `PIECE` values at a time, and the core counts a
    /// piece from them a part at a time (`add_batch_by`). The keys its filter takes keep both hashes until the counts
    /// are done; a value's text hash was read twice before, for its counts and again for its rank in the sample.
    pub(super) fn add_batch(&mut self, batch: &impl Values, all: &impl Values, stat: StatHash<'_>) {
        self.counting(stat);
        // The batch's first value its filter takes: none it had before its filter was made (they are in it).
        let mut from = if self.keys.is_some() { 0 } else { usize::MAX };
        let mut piece = Piece::default();
        batch.each(|v| {
            piece.vs.push(v);
            if piece.vs.len() == PIECE {
                self.add_piece(&mut piece, stat, &mut from);
            }
        });
        self.add_piece(&mut piece, stat, &mut from);
        let Some(keys) = &self.keys else { return };
        let words = Words::len(&**keys);
        if words < bloom::MAX_KEPT_WORDS && self.ndv().saturating_mul(bloom::KEPT_BITS_PER_KEY) > words * 64 {
            let made = Kept::new(bloom::kept_words_for(2 * self.ndv()));
            all.each(|v| {
                let h = mix(v);
                made.add_hashed(h);
                self.sample.offer_ranked(h, rank_of(stat, v, h));
            });
            self.keys = Some(Arc::new(made));
            self.own_keys = true;
            return;
        }
        for &(h, s) in &piece.keyed {
            self.add_key(h, bloom::rank(s));
        }
        self.grow_from(all);
    }

    /// The values `piece` holds counted (`add_batch`): their hashes made once, the core's counts from them, and the
    /// hashes of those past `from` (the first value its filter takes, `add_batch`'s) kept for its keys.
    fn add_piece(&mut self, piece: &mut Piece, stat: StatHash<'_>, from: &mut usize) {
        let Piece { vs, hs, ss, keyed, at } = piece;
        if vs.is_empty() {
            return;
        }
        hs.clear();
        hs.extend(vs.iter().map(|&v| mix(v)));
        let by: &[u64] = match stat {
            Some(s) => {
                ss.clear();
                ss.extend(vs.iter().map(|&v| (s.by)(v)));
                ss
            }
            None => hs,
        };
        if let Some((i, values)) = self.core.add_batch_by(vs, by, floor(stat)) {
            self.start_keys(values, stat);
            *from = *at + i + 1;
        }
        if self.keys.is_some() {
            let first = from.saturating_sub(*at).min(vs.len());
            keyed.extend(hs[first..].iter().zip(&by[first..]).map(|(&h, &s)| (h, s)));
        }
        *at += vs.len();
        vs.clear();
    }

    /// `grow` of values read where they lie.
    fn grow_from(&mut self, all: &impl Values) {
        let Some(keys) = &self.keys else { return };
        if !keys.outgrown() {
            return;
        }
        let made = Kept::new(bloom::kept_words_for(2 * self.ndv().max(Words::keys(&**keys) as usize)));
        all.each(|v| {
            made.add_hashed(mix(v));
        });
        self.keys = Some(Arc::new(made));
        self.own_keys = true;
    }

    /// A row of value `v` taken out, as `add` put it in (`Sketch::remove`). The row must be one it was given.
    pub(super) fn remove(&mut self, v: i64) {
        self.remove_by(v, None);
    }

    /// `remove` of a row added by `stat` (`add_by`): the cells its add counted.
    pub(super) fn remove_by(&mut self, v: i64, stat: StatHash<'_>) {
        self.core.remove_n_by(v, 1, floor(stat));
    }

    /// Distinct values.
    pub(super) fn ndv(&self) -> usize {
        self.core.ndv()
    }

    /// Estimated fraction of the probe column's distinct keys present in the build column.
    pub(super) fn overlap(&self, other: &Self) -> f64 {
        self.core.overlap(&other.core)
    }

    /// The sum over values of each value's rows squared.
    pub(super) fn sq(&self) -> u64 {
        self.core.sq()
    }

    /// Each value's rows, while they are exact: read from the sketch's arrays.
    pub(super) fn exact_counts(&self) -> Option<rerail_blocks::vector::Vector<[i64; 2]>> {
        self.core.exact_counts()
    }

    /// Its filter made again at twice its keys where they outgrew it (`Kept::outgrown`), from `all`: every value it
    /// was given (a dead row's too: a filter may hold more keys than its column, never fewer). The filters double,
    /// so a column's values are read again a few times at most, and only by a column of many distinct values.
    pub(super) fn grow<I: Iterator<Item = i64>>(&mut self, all: impl FnOnce() -> I) {
        let Some(keys) = &self.keys else { return };
        if !keys.outgrown() {
            return;
        }
        let made = Kept::new(bloom::kept_words_for(2 * self.ndv().max(Words::keys(&**keys) as usize)));
        for v in all() {
            made.add_hashed(mix(v));
        }
        self.keys = Some(Arc::new(made));
        self.own_keys = true;
    }

    /// Its keys, as the statistics read them: its few values, else its filter (held where it is) as read now.
    pub(super) fn keys(&self) -> Keys {
        match (self.core.counts().few_len(), &self.keys) {
            (Some(_), _) => Keys::Few(Arc::clone(self.core.counts())),
            (None, Some(k)) => Keys::Filter(Arc::new(Reading::of(Arc::clone(k), &self.sample, self.text.is_some()))),
            (None, None) => unreachable!("a sketch past its few values keeps their filter"),
        }
    }

    /// Its counts for the planner's join sizes (`logic::join_size`): its counters, and its few values' counts.
    pub(super) fn counts(&self) -> crate::code_rule_dsl::logic::join_size::JoinCounts {
        crate::code_rule_dsl::logic::join_size::JoinCounts::new(Arc::clone(self.core.counts()), self.core.rows(), self.sq()).by_text(self.text.clone())
    }

    /// Its keys' filter, where it keeps one (past its few values); else its few values are its keys.
    pub(crate) fn filter(&self) -> Option<&Arc<Kept>> {
        self.keys.as_ref()
    }

    pub(super) fn bytes(&self) -> usize {
        self.keys.as_ref().map_or(0, |k| k.bytes()) + self.sample.hashes().len() * 8 + self.core.bytes()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Step 3b of the rules' graph page: `add_batch` (a piece's hashes made once, the core's counts from them a part
    /// at a time, the keys' hashes kept) makes the sketch the batch added a value at a time made (that code, kept
    /// here as the reference): the same core, filter words and sample, by value and by a statistic's hash, in one
    /// batch or several, across its few values' end and its filter's growth.
    #[test]
    fn a_batch_hashed_once_is_the_batch_added_a_value_at_a_time() {
        struct Vals<'a>(&'a [i64]);
        impl Values for Vals<'_> {
            fn each(&self, mut f: impl FnMut(i64)) {
                for &v in self.0 {
                    f(v)
                }
            }
        }
        // `add_batch` as it was before step 3b.
        fn reference(sk: &mut Sketch, batch: &[i64], all: &[i64], stat: StatHash<'_>) {
            sk.counting(stat);
            let mut from = if sk.keys.is_some() { 0 } else { usize::MAX };
            let mut i = 0usize;
            for &v in batch {
                i += 1;
                if let Some(values) = sk.core.add_n_by(v, 1, floor(stat)) {
                    sk.start_keys(values, stat);
                    from = i;
                }
            }
            let Some(keys) = &sk.keys else { return };
            let words = Words::len(&**keys);
            if words < bloom::MAX_KEPT_WORDS && sk.ndv().saturating_mul(bloom::KEPT_BITS_PER_KEY) > words * 64 {
                let made = Kept::new(bloom::kept_words_for(2 * sk.ndv()));
                for &v in all {
                    let h = mix(v);
                    made.add_hashed(h);
                    sk.sample.offer_ranked(h, rank_of(stat, v, h));
                }
                sk.keys = Some(Arc::new(made));
                sk.own_keys = true;
                return;
            }
            for (i, &v) in batch.iter().enumerate() {
                if i >= from {
                    let h = mix(v);
                    sk.add_key(h, rank_of(stat, v, h));
                }
            }
            sk.grow_from(&Vals(all));
        }
        let by = |v: i64| bloom::hash(v.wrapping_mul(31).wrapping_add(7));
        let owned: crate::code_rule_dsl::logic::join_size::TextHash = Arc::new(by);
        let cases: [(&str, Vec<i64>); 4] = [
            ("few values", (0..500).map(|i| i % 20).collect()),
            ("labels", (0..20_000).map(|i| (i % 3_000) * 293).collect()),
            ("many", (0..50_000).map(|i| (i % 20_000) * 7_919 + (1 << 40)).collect()),
            ("runs of a value", (0..20_000).map(|i| i / 7).collect()),
        ];
        for (what, all) in &cases {
            for by_text in [false, true] {
                let stat = by_text.then_some(Stat { by: &by, owned: &owned });
                for batches in [1, 3, 9] {
                    let (mut one, mut hashed) = (Sketch::default(), Sketch::default());
                    let size = all.len().div_ceil(batches);
                    let mut end = 0;
                    for part in all.chunks(size) {
                        end += part.len();
                        reference(&mut one, part, &all[..end], stat);
                        hashed.add_batch(&Vals(part), &Vals(&all[..end]), stat);
                    }
                    let at = format!("{what}, by {}, {batches} batches", if by_text { "text" } else { "value" });
                    assert!(one.core == hashed.core, "{at}: the core");
                    let words = |s: &Sketch| s.keys.as_ref().map(|k| (0..Words::len(&**k)).map(|i| k.word(i)).collect::<Vec<_>>());
                    assert_eq!(words(&one), words(&hashed), "{at}: the filter");
                    assert_eq!(one.sample.hashes(), hashed.sample.hashes(), "{at}: the sample");
                    assert_eq!((one.ndv(), one.sq()), (hashed.ndv(), hashed.sq()), "{at}: distinct, squares");
                }
            }
        }
    }

    /// Decision 0478 step 6c: a sketch's arrays (registers, counters, exact counts in each form) are block arrays.
    #[test]
    fn a_sketchs_arrays_are_in_blocks() {
        let mut s = Sketch::default();
        assert!(s.core.in_blocks());
        for i in 0..100 { s.add(i); }
        assert!(s.core.is_exact() && s.core.in_blocks(), "a page of counts");
        let mut t = Sketch::default();
        for i in 0..100 { t.add(i * 9_999); }
        assert!(t.core.is_exact() && t.core.in_blocks(), "a label set's slots");
        assert_eq!(t.ndv(), 100);
    }

    /// Decision 0742: two columns of symbols counted by their texts tell the same statistics whatever ids the run's
    /// interning gave the texts: their distinct values, their rows squared, their join's size and the keys they share.
    /// Counted by their ids, the same rows told others (a run's threads intern in their own order).
    #[test]
    fn a_symbol_columns_statistics_are_the_same_whatever_ids_its_texts_got() {
        // 4,000 texts; two runs numbered them apart: one in a run of ids (the threads interned them together), the
        // other spread among a million (each between other threads' texts). A column of 20,000 rows, a few texts
        // heavy, and another of half its texts and some of its own.
        let text = |i: i64| crate::code_rule_dsl::logic::bloom::hash(i ^ 0x7e57);
        let ids = |run: i64| -> Vec<i64> { (0..4_000).map(|i| if run == 0 { i + 1 } else { (i * 7_919) % 1_000_003 + 1 }).collect() };
        let col_a: Vec<usize> = (0..20_000usize).map(|r| if r % 10 < 3 { r % 20 } else { r % 3_000 }).collect();
        let col_b: Vec<usize> = (0..9_000usize).map(|r| if r % 2 == 0 { r % 1_500 } else { 3_000 + r % 1_000 }).collect();
        let told = |run: i64, by_text: bool| {
            let id = ids(run);
            let mut of_id = vec![0usize; 1_000_004];
            for (t, &v) in id.iter().enumerate() {
                of_id[v as usize] = t;
            }
            let owned: crate::code_rule_dsl::logic::join_size::TextHash = Arc::new(move |v: i64| text(of_id[v as usize] as i64));
            let by = |v: i64| owned(v);
            let stat = by_text.then_some(Stat { by: &by, owned: &owned });
            let sketch = |col: &[usize]| {
                let mut s = Sketch::default();
                for &t in col {
                    s.add_by(id[t], stat);
                }
                s
            };
            let (a, b) = (sketch(&col_a), sketch(&col_b));
            let (ka, kb) = (a.keys(), b.keys());
            (a.ndv(), a.sq(), b.ndv(), a.counts().join(&b.counts()).rows.to_bits(), ka.distinct().to_bits(), ka.shared(&kb).map(f64::to_bits))
        };
        assert_eq!(told(0, true), told(1, true), "by their texts");
        assert_ne!(told(0, false), told(1, false), "by their ids");
    }

    /// Decision 0353: the planner's join counts and few keys are the sketch's own counts, read where they lie: a row
    /// the sketch adds after they were taken is in them (nothing was copied). A clone reads them until it adds, then
    /// writes counts of its own, and the first sketch's stay as they were.
    #[test]
    fn the_planners_counts_are_the_sketchs_own() {
        use crate::code_rule_dsl::logic::join_size::JoinCounts;
        let mut s = Sketch::default();
        for v in 0..10 {
            s.add(v);
        }
        let (counts, keys) = (s.counts(), s.keys());
        let Keys::Few(few) = &keys else { panic!("few values") };
        assert!(Arc::ptr_eq(few, s.core.counts()), "the keys are the sketch's counts");
        let ten = JoinCounts::of([10]);
        assert_eq!(counts.join(&ten).rows, 0.0);
        s.add(10);
        assert_eq!((few.few_len(), counts.join(&ten).rows), (Some(11), 1.0), "read where they lie, after the add");
        let mut c = s.clone();
        assert!(Arc::ptr_eq(c.core.counts(), s.core.counts()), "a clone reads them");
        c.add(10);
        assert!(!Arc::ptr_eq(c.core.counts(), s.core.counts()), "a clone writes its own once it adds");
        assert_eq!((counts.join(&ten).rows, c.counts().join(&ten).rows), (1.0, 2.0));
        // Past its few values, the counters, still the sketch's own.
        for v in 11..1_000 {
            s.add(v);
        }
        assert!(few.few_len().is_none() && Arc::ptr_eq(few, s.core.counts()));
        // Past them, a clone reads them where they lie until it adds.
        let mut d = s.clone();
        assert!(Arc::ptr_eq(d.core.counts(), s.core.counts()), "a clone reads them");
        d.add(5);
        assert!(!Arc::ptr_eq(d.core.counts(), s.core.counts()), "a clone writes its own once it adds");
    }

    /// A clone taken while the sketch keeps its few values still has keys after the sketch passes them: the sketch,
    /// adding while they are shared, takes counts of its own, and ends those few values (`Counts::end_few`), not the
    /// clone's.
    #[test]
    fn a_clone_of_few_values_keeps_its_keys_when_the_sketch_passes_them() {
        let mut s = Sketch::default();
        for v in 0..10 {
            s.add(v * 1_000_003);
        }
        let c = s.clone();
        for v in 10..(2 * SMALL as i64) {
            s.add(v * 1_000_003);
        }
        assert!(s.core.counts().few_len().is_none() && matches!(s.keys(), Keys::Filter(_)));
        let Keys::Few(few) = c.keys() else { panic!("the clone's ten values are its keys") };
        assert_eq!((few.few_len(), c.ndv()), (Some(10), 10));
    }

    /// A clone's counts are the column's as it was cloned: the first sketch's later rows, past its few values here,
    /// never reach them, and the clone still has its few values as its keys (the 9,010-file run's panic: "a sketch
    /// past its few values keeps their filter", from a clone whose shared counts the first sketch had ended).
    #[test]
    fn a_clone_keeps_its_counts_when_the_first_sketch_adds() {
        let mut s = Sketch::default();
        for v in 0..10 {
            s.add(v);
        }
        let c = s.clone();
        for v in 10..1_000 {
            s.add(v);
        }
        assert!(!Arc::ptr_eq(c.core.counts(), s.core.counts()));
        assert_eq!((c.core.counts().few_len(), c.ndv(), c.core.rows()), (Some(10), 10, 10));
        assert!(matches!(c.keys(), Keys::Few(_)), "its few values are its keys");
        assert!(s.core.counts().few_len().is_none() && matches!(s.keys(), Keys::Filter(_)));
        let mut c = c;
        c.add(3);
        assert_eq!(c.core.counts().few_len(), Some(10), "the clone, alone now, writes the counts in place");
    }

    #[test]
    fn sketches_estimate_distinct_values_and_squares() {
        let mut few = Sketch::default();
        for i in 0..1000 {
            few.add(i % 10);
        }
        assert_eq!((few.ndv(), few.sq()), (10, 10 * 100 * 100));
        let mut many = Sketch::default();
        for i in 0..200_000i64 {
            many.add(i % 50_000);
        }
        let ndv = many.ndv() as f64;
        assert!((ndv / 50_000.0 - 1.0).abs() < 0.2, "{ndv}");
        // 50,000 values of 4 rows: 800,000.
        let sq = many.sq() as f64;
        assert!((sq / 800_000.0 - 1.0).abs() < 0.35, "{sq}");
        let mut skewed = Sketch::default();
        for i in 0..100_000i64 {
            skewed.add(if i % 2 == 0 { 7 } else { i });
        }
        // One value of 50,000 rows dominates: about 2.5e9.
        let sq = skewed.sq() as f64;
        assert!((sq / 2.5e9 - 1.0).abs() < 0.2, "{sq}");
    }

    /// Past its few values a sketch keeps its keys' filter: every key added is held as it grows from 256 to
    /// 100,000 keys, and a clone writes a copy of its own once it adds.
    #[test]
    fn a_sketch_keeps_a_filter_of_its_keys_as_they_grow() {
        let mut sk = Sketch::default();
        assert!(matches!(sk.keys(), Keys::Few(_)));
        let values = |n: i64| (0..n).map(|i| i * 7_919);
        for v in values(256) {
            sk.add(v);
        }
        let first = Arc::clone(sk.filter().expect("past its few values"));
        for v in values(100_000).skip(256) {
            sk.add(v);
            if v % 1_024 == 0 {
                sk.grow(|| values(100_000).take_while(|&x| x <= v));
            }
        }
        sk.grow(|| values(100_000));
        let Keys::Filter(reading) = sk.keys() else { panic!("a filter") };
        let grown = Arc::clone(&reading.filter);
        assert!(grown.len() > first.len() && values(100_000).all(|v| grown.may_hold(v)), "{} words", grown.len());
        assert_eq!(reading.sample.len(), bloom::SAMPLE);
        let distinct = sk.keys().distinct();
        assert!((distinct / 100_000.0 - 1.0).abs() < 0.1, "{distinct}");
        let absent = (1..).map(|i| -i).find(|&v| !grown.may_hold(v)).unwrap();
        let mut copy = sk.clone();
        copy.add(absent);
        assert!(copy.keys().may_hold(absent) && !sk.keys().may_hold(absent), "a clone's key is in its own filter only");
    }

    /// Decision 0678 step 7: a row removed leaves the sketch as if it was never added, in each of its forms (few
    /// values, a page of counts, a label set, and past them the rank counts behind its registers), so its distinct
    /// values, squares and join counts are the live rows'. Each removal is O(1).
    #[test]
    fn a_removed_row_leaves_the_sketch_as_if_never_added() {
        let same = |a: &Sketch, b: &Sketch, what: &str| {
            assert_eq!((a.core.rows(), a.ndv(), a.sq()), (b.core.rows(), b.ndv(), b.sq()), "{what}: rows, distinct values, squares");
            if !a.core.is_exact() || a.core.counts().few_len().is_some() {
                assert_eq!(a.core.registers(), b.core.registers(), "{what}: registers");
            }
            assert_eq!(a.core.counts().counters().collect::<Vec<_>>(), b.core.counts().counters().collect::<Vec<_>>(), "{what}: join counters");
            let exact = |s: &Sketch| s.exact_counts().map(|v| { let mut v: Vec<[i64; 2]> = v.to_vec(); v.sort(); v });
            assert_eq!(exact(a), exact(b), "{what}: exact counts");
        };
        // (all rows, rows removed, what is left), for each form.
        let few: Vec<i64> = (0..30).map(|i| i % 10).collect();
        let page: Vec<i64> = (0..600).map(|i| i % 200).collect();
        let labels: Vec<i64> = (0..600).map(|i| (i % 200) * 293).collect();
        let many: Vec<i64> = (0..60_000i64).map(|i| (i % 20_000) * 7_919 + (1 << 40)).collect();
        for (what, all) in [("few values", few), ("a page", page), ("labels", labels), ("many", many)] {
            // Every third row gone, and one value's every row.
            let gone = |i: usize, v: i64| i.is_multiple_of(3) || v == all[1];
            let mut s = Sketch::default();
            for &v in &all {
                s.add(v);
            }
            for (_, &v) in all.iter().enumerate().filter(|&(i, &v)| gone(i, v)) {
                s.remove(v);
            }
            let mut fresh = Sketch::default();
            for (_, &v) in all.iter().enumerate().filter(|&(i, &v)| !gone(i, v)) {
                fresh.add(v);
            }
            if what == "many" {
                // Its few values ended with other values than the fresh one's: the registers and counters are the
                // live rows' all the same.
                assert!(!s.core.is_exact());
                assert_eq!((s.core.rows(), s.core.registers(), s.core.counts().counters().collect::<Vec<_>>()), (fresh.core.rows(), fresh.core.registers(), fresh.core.counts().counters().collect::<Vec<_>>()));
                assert_eq!((s.ndv(), s.sq()), (fresh.ndv(), fresh.sq()));
            } else {
                same(&s, &fresh, what);
            }
            // A value removed whole and added again counts again.
            s.add(all[1]);
            fresh.add(all[1]);
            assert_eq!((s.ndv(), s.sq()), (fresh.ndv(), fresh.sq()), "{what}: a value back");
        }
    }

    // Bounded histograms (were the integration test `bounded_histograms`, which included this file alone: it reads
    // the engine's filters now).
    #[test]
    fn compact_integer_domains_keep_exact_counts_past_64_distinct_values() {
        let mut s=Sketch::default();
        let mut sq=0;
        for value in 0..200 { for _ in 0..value+1 { s.add(value); } sq+=(value as u64+1).pow(2); }
        assert_eq!(s.ndv(),200,"bounded labels must retain exact cardinality");
        assert_eq!(s.sq(),sq,"bounded labels must retain exact posting counts");
        assert_eq!(s.exact_counts().unwrap().iter().map(|&[v,n]|(v,n)).collect::<std::collections::HashMap<_,_>>()[&137],138);
        assert!(s.bytes()<20_000,"histogram memory must be bounded");
        s.add(1_i64<<40);
        assert!(s.exact_counts().is_none(),"an escaped domain must fall back, not claim a complete histogram");
    }
    #[test]
    fn sparse_label_domains_also_keep_exact_counts_with_bounded_memory() {
        let mut s=Sketch::default();
        for i in 0..200 {for _ in 0..3 {s.add(i*293);}}
        assert_eq!(s.exact_counts().unwrap().len(),200);
        assert_eq!(s.sq(),1800);
        assert!(s.bytes()<65536);
        for i in 200..2000 {s.add((i*293)%60000);}
        assert!(s.exact_counts().is_none(),"large domains must return to bounded sketches");
    }
    #[test]
    fn label_ids_do_not_lose_histograms_when_the_atom_arena_grows() {
        let mut s=Sketch::default();
        for i in 0..200 {s.add(600_000+i*293);}
        assert_eq!(s.exact_counts().unwrap().len(),200);
    }
}
