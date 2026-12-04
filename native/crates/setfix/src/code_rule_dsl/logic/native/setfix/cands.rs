//! A step's candidates (moved out of `run_join_in_each`, the spike on a test asked as the probe alone): where an
//! atom's rows are, and the rows a key finds there.

use std::sync::Arc;
use super::*;

/// Where an atom's candidate tuples are: an input relation or a component relation, by id.
#[derive(Clone, Copy)]
pub(super) enum Rows<'a> { In(&'a InRel), Comp(&'a Rel), Source(&'a View) }
impl<'a> Rows<'a> {
    pub(super) fn row(self, id: u32) -> RowRef<'a> {
        match self { Rows::In(r) => r.at(id as usize).read(), Rows::Comp(r) => RowRef::Rows(&r.data, id, r.k), Rows::Source(v) => RowRef::Source(v, id as usize).read() }
    }
    /// `row`, a view's columns in `need` alone (`RowRef::read_need`).
    pub(super) fn row_need(self, id: u32, need: u64) -> RowRef<'a> {
        match self { Rows::In(r) => r.at(id as usize).read_need(need), Rows::Comp(r) => RowRef::Rows(&r.data, id, r.k), Rows::Source(v) => RowRef::Source(v, id as usize).read_need(need) }
    }
    /// Calls `f` on each candidate and its row (`row_need`) until it returns true; returns whether one did. A
    /// scan of a whole view (a range of its rows) reads them in one walk (`Source::for_rows_in`): a view of the
    /// tape then finds each row's node, id and parent as it walks, where a row at a time is a select, a granule
    /// search and a parent search (decision 0353 step 2).
    ///
    /// A probe read as found (`Cands::Stream`) gives each match to `f` as the source finds it, and keeps the matches in
    /// the step's list (`last`) for its next probe of the same key; where the source refuses the read, its ids.
    pub(super) fn each(self, cands: Cands<'_>, need: u64, last: &mut LastProbe, mut f: impl FnMut(u32, RowRef<'a>) -> bool) -> bool {
        if last.keys_seen.is_none() {
            return self.each_found(cands, need, last, f);
        }
        // Measured (`repeats_on`): the candidates the ask read, for its class.
        let mut n = 0u64;
        let scan = last.keys_seen.as_deref().is_some_and(|ks| ks.scan);
        let mut ids: Vec<u32> = Vec::new();
        let r = self.each_found(cands, need, last, |id, row| {
            n += 1;
            if scan { ids.push(id) }
            f(id, row)
        });
        note_cands(Some(&mut *last), n);
        if let Some(ks) = last.keys_seen.as_deref_mut() {
            for id in ids { ks.row(id) }
        }
        r
    }

    fn each_found(self, cands: Cands<'_>, need: u64, last: &mut LastProbe, mut f: impl FnMut(u32, RowRef<'a>) -> bool) -> bool {
        if let Cands::Stream(s) = cands {
            // A lone match is kept as itself; the step's list (the probe before's, where nothing holds it now) from
            // a second match on, as `View::find_read` keeps them.
            let mut list = last.spare.take().filter(|l| Arc::strong_count(l) == 1);
            let (mut first, mut n, mut hit) = (None, 0usize, false);
            // Its rows as the source lists them, checked where the run checks (`check_listed`): ascending.
            let (listed, mut prev) = (last.settings().listed, None::<u32>);
            let read = s.view.read_each(&s, need, &mut last.cursor, &mut |id, vals| {
                if listed {
                    if let Some(p) = prev && id < p {
                        listing_violated(s.view.of().unwrap_or("?view"), "lookup_read_at", p, id);
                    }
                    prev = Some(id);
                }
                n += 1;
                if n == 1 {
                    first = Some((id, vals));
                } else {
                    let rows = Arc::get_mut(list.get_or_insert_with(|| Arc::new(Vec::new()))).expect("the step's own list");
                    if n == 2 {
                        rows.clear();
                        rows.extend(first);
                    }
                    rows.push((id, vals));
                }
                if !hit {
                    hit = f(id, RowRef::Read(vals, id as usize));
                }
            });
            let answer = if read {
                match (n, first) {
                    (0, _) | (_, None) => { last.spare = list; Found::None }
                    (1, Some(one)) => { last.spare = list; Found::One(one) }
                    _ => Found::Many(list.expect("a list of several matches")),
                }
            } else {
                last.spare = list;
                let mut ids = last.ids();
                s.view.find_keyed_into(s.cols, &s.key[..s.len], s.lead, Arc::get_mut(&mut ids).expect("the step's own list"));
                if listed {
                    check_listed(s.view, "lookup", None, ids.iter().copied());
                }
                hit = ids.iter().any(|&id| f(id, self.row_need(id, need)));
                if let Some((_, q)) = &mut last.memo { Probed::put(q, Probed::Ids(ids), &mut last.spare_ids); }
                return hit;
            };
            if let Some((_, q)) = &mut last.memo { Probed::put(q, Probed::Read(answer, need), &mut last.spare_ids); }
            return hit;
        }
        if let (Rows::In(r), &Cands::Range(lo, hi)) = (self, &cands)
            && hi - lo >= WALK_SCAN
            && let Some(v) = &r.view
            && v.ids.is_none()
            && v.cols.len() <= READ
        {
            let (mut cols, mut at, mut m) = ([0usize; READ], [0usize; READ], 0);
            for c in 0..v.cols.len() {
                if need >> c & 1 != 0 {
                    cols[m] = v.cols[c];
                    at[m] = c;
                    m += 1;
                }
            }
            let mut hit = false;
            v.src.for_rows_in(lo as usize..hi as usize, &cols[..m], &mut |row, got| {
                let mut vals = [0i64; READ];
                for j in 0..m {
                    vals[at[j]] = got[j];
                }
                hit = f(row as u32, RowRef::Read(vals, row));
                !hit
            });
            return hit;
        }
        if let Cands::Read(rows) = cands {
            return rows.rows().iter().any(|&(id, vals)| f(id, RowRef::Read(vals, id as usize)));
        }
        cands.any(|id| f(id, self.row_need(id, need)))
    }
    /// A row deleted in place (`Rel::based`), which no step reads.
    #[inline]
    pub(super) fn dead(self, id: u32) -> bool {
        match self { Rows::In(r) => is_dead(&r.dead, id), Rows::Comp(r) => r.dead(id), Rows::Source(_) => false }
    }
}

/// A view's source's rows `ids` as its lookup `read` listed them, checked against the order the `Source` interface
/// states for them (`ProbeSettings::listed`, `RERAIL_ORDER_VERIFY`; the Class Executor plan, §4): ascending, or where
/// `by` is a source column (a range lookup by value, `RangeListing::Value`), on its values, ties ascending. A row out
/// of that order is a violation (`listing_violated`), said once.
pub(super) fn check_listed(v: &View, read: &str, by: Option<usize>, ids: impl IntoIterator<Item = u32>) {
    let mut last: Option<(i64, u32)> = None;
    for r in ids {
        let k = by.map_or(0, |c| v.src.value(r as usize, c));
        if let Some(l) = last && (k, r) < l {
            listing_violated(v.of().unwrap_or("?view"), read, l.1, r);
            return;
        }
        last = Some((k, r));
    }
}

/// `stream`: the caller reads the candidates through `Rows::each`, which reads a view's probe as the source finds its
/// rows (`Cands::Stream`); else a read probe's rows are listed first (`Cands::Read`).
/// A probe of `v` by `cols` (`key`) read into the step as found (`Cands::Stream`), by column `lead`: the memo is its
/// key, pending, until `Rows::each` reads it.
fn stream_probe<'a>(v: &'a View, cols: &'a [usize], lead: usize, key: &[i64], last: &mut LastProbe) -> Cands<'a> {
    let mut k = [0i64; STREAM_KEY];
    k[..key.len()].copy_from_slice(key);
    match &mut last.memo {
        Some((mk, q)) => {
            mk.clear();
            mk.extend_from_slice(key);
            Probed::put(q, Probed::Pending, &mut last.spare_ids);
        }
        None => last.memo = Some((key.iter().copied().collect(), Probed::Pending)),
    }
    Cands::Stream(Stream { view: v, cols, lead, key: k, len: key.len() })
}

/// The key columns a probe of `src` (by its key columns, all bound) matches exactly, which its rows need not be read
/// or checked for:
/// - a view's: the sorted index's column, a lookup on one key column, every column of a composite lookup. A view's
///   column may be a search on the tape (decision 0353 step 2: a node's parent). Where the probe is a membership test
///   (`membership`: the caller reads nothing else), a view's test by several columns (`View::tests_keys`) compares
///   every key there.
/// - an order's (a derived input's own, or a kept chain, `Csr::runs`): its leading columns that are key columns. Its
///   search compared each row it finds on them (`Index::find_at`), and the step read and compared them again: a
///   sealed chunk's decode a column a candidate (t56 step 7).
pub(super) fn exact_cols(j: &JoinRule, src: &Src, membership: bool) -> u64 {
    let Src::In(rel, ix) = src else { return 0 };
    let (rel, ix) = j.src_in(rel, ix);
    // A probe by value (`candidates`) gives the key's rows alone.
    if ix.by_value_kind() && ix.by_value(rel, 0, &mut 0).is_some() {
        return 1 << ix.cols[0];
    }
    // The bitmap form's candidates hold each bitmapped column's value.
    if !ix.value_bits.is_empty() {
        return ix.value_bits.iter().fold(0, |m, &(at, _)| m | 1 << ix.cols[at]);
    }
    if let Some(index) = ix.runs(rel) {
        return index.key_cols()[..index.served(|c| ix.cols.contains(c))].iter().fold(0, |m, &c| m | 1 << c);
    }
    if rel.view.is_none() {
        0
    } else if ix.composite {
        ix.cols.iter().fold(0, |m, &c| m | 1 << c)
    } else if ix.sorted || (ix.source && ix.cols.len() == 1) {
        1 << ix.cols[ix.lead]
    } else if ix.source && membership && rel.view.as_ref().is_some_and(|v| v.keys_tested(&ix.cols)) {
        ix.cols.iter().fold(0, |m, &c| m | 1 << c)
    } else {
        0
    }
}

/// A test of a derived input by one bound column (decision 0694 step 1): whether its rows hold `v` there, read in its
/// node-keyed index (one group found, `hint` the last, and one bit), not by probing an index and reading candidates.
/// `None` when the input has no such index (`Csr::node_bits_has`): the step probes as before.
pub(super) fn node_bits_test(j: &JoinRule, src: &Src, keys: &[(usize, Key)], tests: &[(usize, usize)], v: i64, hint: &mut u32) -> Option<bool> {
    let _kind = rerail_prof::work::doing(rerail_prof::work::DERIVED);
    let Src::In(rel, ix) = src else { return None };
    if keys.len() != 1 || !tests.is_empty() {
        return None;
    }
    let (rel, ix) = j.src_in(rel, ix);
    if ix.cols.len() != 1 || ix.cols[0] != keys[0].0 {
        return None;
    }
    ix.node_bits_has(rel, v, hint)
}

/// Whether the prepare of a filter by a view's constant is read (`access::Kind::ValueBits`): `RERAIL_VALUE_BITS=off`
/// reads the views' rows by node as before (a measurement aid).
pub(super) fn value_bits_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_VALUE_BITS").map_or(true, |v| v != "off"))
}

/// A view's test of a bound node against a constant (`kind(n, K)`): the source's columns of the bound node and of the
/// constant, and the constant, where the view is unfiltered. The source says whether it keeps bits for them
/// (`Source::value_bits`: the node column its own).
pub(super) fn value_bits_need(j: &JoinRule, src: &Src, keys: &[(usize, Key)], tests: &[(usize, usize)]) -> Option<(usize, usize, i64)> {
    let Src::In(rel, ix) = src else { return None };
    if keys.len() != 2 || !tests.is_empty() {
        return None;
    }
    let (rel, _) = j.src_in(rel, ix);
    let v = rel.view.as_ref()?;
    if v.ids.is_some() || !v.eqs.is_empty() {
        return None;
    }
    let (node, (col, k)) = match (keys[0], keys[1]) {
        ((a, Key::Slot(_)), (b, Key::Const(k))) | ((b, Key::Const(k)), (a, Key::Slot(_))) => (a, (b, k)),
        _ => return None,
    };
    Some((v.cols[node], v.cols[col], k))
}

/// The apply of a filter by a view's constant (prepare and apply): the bit of the step's bound node in the bits the
/// view's source built ahead for the constant (`Source::build_value_bits`), no row of the view read. `seen` is the
/// walk's for the step: the bits' chunk found at its first test (`Some(None)`: none, the row is read as before).
/// `None` where the step has no bits.
#[inline]
pub(super) fn value_bits_test(j: &JoinRule, src: &Src, keys: &[(usize, Key)], tests: &[(usize, usize)], slots: &[i64], seen: &mut Option<Option<crate::code_rule_dsl::facts::vtab::ValueBits>>, hint: &mut u32) -> Option<bool> {
    if seen.is_none() {
        let b = value_bits_on().then(|| value_bits_of(j, src, keys, tests)).flatten();
        if crate::code_rule_dsl::prof::on() && value_bits_need(j, src, keys, tests).is_some() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("view bits: a walk's step {}", match &b { Some(b) if b.others.is_empty() => "found", Some(_) => "found, beside parts", None => "found none" }), 1);
        }
        *seen = Some(b);
    }
    let bits = seen.as_ref()?.as_ref()?;
    let n = keys.iter().find_map(|&(_, k)| match k { Key::Slot(s) => Some(slots[s]), Key::Const(_) => None })?;
    bit_of(bits, n, hint)
}

/// A fused chunk's view test's bits (`ViewTest::bits`): those `src` built for its node column `node`, column `col`
/// and constant `k`, found once a walk, as the walker finds a step's (`value_bits_test`).
pub(super) fn view_bits(src: &dyn crate::code_rule_dsl::facts::vtab::Source, node: usize, col: usize, k: i64) -> Option<crate::code_rule_dsl::facts::vtab::ValueBits> {
    let b = (value_bits_on() && src.value_bits_gen() != 0).then(|| src.value_bits(node, col, k)).flatten();
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("view bits: a fused chunk's test {}", if b.is_some() { "found" } else { "found none" }), 1);
    }
    b
}

/// Node `n`'s bit in `bits`, for the walker's step (`value_bits_test`) and a fused chunk's view test (`Fused::run`).
/// `None` for a node of a document a part holds rows of: read as without the bits.
#[inline]
pub(super) fn bit_of(bits: &crate::code_rule_dsl::facts::vtab::ValueBits, n: i64, hint: &mut u32) -> Option<bool> {
    if (!bits.others.is_empty() || !bits.other_cells.is_empty()) && bits.is_other(n) {
        return None;
    }
    #[cfg(any(test, feature = "test-hooks"))]
    VALUE_BIT_TESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("view bits: tests"), 1);
    }
    // SAFETY: a chunk the source built and keeps in its block while it lives (`Source::value_bits`), which the walk's
    // join holds.
    Some(unsafe { rerail_blocks::relation::NodeIndex::in_chunk(bits.bits) }.has(n, hint))
}

/// The bits of `value_bits_need`'s constant, where the source has built them.
fn value_bits_of(j: &JoinRule, src: &Src, keys: &[(usize, Key)], tests: &[(usize, usize)]) -> Option<crate::code_rule_dsl::facts::vtab::ValueBits> {
    let (node, col, k) = value_bits_need(j, src, keys, tests)?;
    let Src::In(rel, ix) = src else { return None };
    let v = j.src_in(rel, ix).0.view.as_ref()?;
    if v.src.value_bits_gen() == 0 {
        return None;
    }
    v.src.value_bits(node, col, k)
}

/// Tests: the view tests answered by a bit (`value_bits_test`).
#[cfg(any(test, feature = "test-hooks"))]
pub(super) static VALUE_BIT_TESTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Tests: the view tests a bit has answered in this process.
#[cfg(any(test, feature = "test-hooks"))]
pub fn value_bit_tests_for_tests() -> u64 {
    VALUE_BIT_TESTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A membership test of a derived input by several bound columns (decision 0706 E2): whether the filter the level's
/// build ahead made rejects `key` (the step's keys' values): then no row holds it, and the step reads none.
pub(super) fn filter_rejects(j: &JoinRule, src: &Src, keys: &[(usize, Key)], tests: &[(usize, usize)], key: &[i64]) -> bool {
    let Src::In(rel, ix) = src else { return false };
    if keys.len() < 2 || !tests.is_empty() {
        return false;
    }
    let (rel, ix) = j.src_in(rel, ix);
    ix.cols.len() == keys.len() && ix.cols.iter().zip(keys).all(|(&c, &(k, _))| c == k) && ix.filter_rejects(rel, key)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn candidates<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store, key: &[i64], keys: &[(usize, Key)], hints: &mut [u32; runs::HINTS], last: &mut LastProbe, need: u64, within: Within, stream: bool) -> (Rows<'a>, Cands<'a>) {
    if !spike_walk::on() || !matches!(src, Src::In(..)) || keys.is_empty() {
        return candidates_of(j, src, store, key, keys, hints, last, need, within, stream);
    }
    let t0 = std::time::Instant::now();
    let out = candidates_of(j, src, store, key, keys, hints, last, need, within, stream);
    let (rel, ix) = match src { Src::In(r, x) => j.src_in(r, x), _ => unreachable!() };
    let form = if ix.blocked() { 0 } else if ix.ordered.is_some() { 1 } else if ix.chain.is_some() { 2 } else if !ix.value_bits.is_empty() { 3 } else { 4 };
    spike_walk::add(form + if rel.view.is_some() { 5 } else { 0 }, t0.elapsed().as_nanos() as u64);
    out
}

/// A spike (`RERAIL_SPIKE_INDEX`): the walk's probes of an input by the index it reads (a block hash index, an order a
/// reader made, a kept chain, value bitmaps, other; a derived input's, then a view's): probes, ns, printed every 2^18
/// probes as `O125 walk probes`, the last line the run's.
mod spike_walk {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    const FORMS: [&str; 10] = ["block", "order", "chain", "bits", "other", "view block", "view order", "view chain", "view bits", "view other"];
    static T: [[AtomicU64; 2]; 10] = [const { [const { AtomicU64::new(0) }; 2] }; 10];
    static N: AtomicU64 = AtomicU64::new(0);
    /// An order's search alone (`find_at`, within `candidates`), an order made at open and a kept chain: searches,
    /// ns, candidates, the relation's rows, the columns its prints are of.
    static LOOKUP: [[AtomicU64; 5]; 2] = [const { [const { AtomicU64::new(0) }; 5] }; 2];
    pub(super) fn lookup(chain: usize, ns: u64, cands: u64, rows: u64, printed: u64) {
        for (t, v) in LOOKUP[chain].iter().zip([1, ns, cands, rows, printed]) {
            t.fetch_add(v, Relaxed);
        }
    }
    pub(super) fn on() -> bool {
        static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
        *ON
    }
    pub(super) fn add(form: usize, ns: u64) {
        T[form][0].fetch_add(1, Relaxed);
        T[form][1].fetch_add(ns, Relaxed);
        if N.fetch_add(1, Relaxed).trailing_zeros() >= 18 {
            let line: Vec<String> = FORMS.iter().zip(&T).filter(|(_, t)| t[0].load(Relaxed) > 0).map(|(f, t)| format!("{f} {} {}", t[0].load(Relaxed), t[1].load(Relaxed))).collect();
            eprintln!("O125 walk probes (probes ns): {} || an order's search, made at open | a chain (searches ns candidates rows printed): {}", line.join(" | "), LOOKUP.iter().map(|l| l.iter().map(|t| t.load(Relaxed).to_string()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn candidates_of<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store, key: &[i64], keys: &[(usize, Key)], hints: &mut [u32; runs::HINTS], last: &mut LastProbe, need: u64, within: Within, stream: bool) -> (Rows<'a>, Cands<'a>) {
    let _kind = rerail_prof::work::doing(rerail_prof::work::PROBE);
    // SPIKE (`RERAIL_ANSWERS`): a held relation's candidates by key, kept by the step (`answers::Table`); the key's
    // first ask searches and keeps them.
    if last.answers.on()
        && let Src::In(r, x) = src
        && !key.is_empty()
        && within.is_none()
        && j.src_in(r, x).0.view.is_none()
    {
        let rel = j.src_in(r, x).0;
        note_ask(last, key, within);
        let stamp = answers::Stamp::of(rel);
        if let Some(a) = last.answers.get(stamp, key) {
            return (Rows::In(rel), Cands::Shared(a));
        }
        let (rows, cands) = searched(j, src, store, key, keys, hints, last, need, within, stream);
        let mut ids = Vector::new();
        cands.any(|id| { ids.push(id); false });
        if ids.len() > answers::MOST {
            last.answers.too_many();
            return (rows, Cands::Owned(ids));
        }
        let a = Arc::new(ids);
        last.answers.put(key, a.clone());
        return (rows, Cands::Shared(a));
    }
    note_ask(last, key, within);
    searched(j, src, store, key, keys, hints, last, need, within, stream)
}

/// Measured (`repeats_on`): an ask of step state `last` by `key` within `within`.
fn note_ask(last: &mut LastProbe, key: &[i64], within: Within) {
    // Measured (`repeats_on`): the ask's key against the step's earlier ones; a range's bounds are part of it. A scan
    // (no key), within a range or not, is classed by the rows it reads (`KeysSeen::row`): its runs read other rows.
    if let Some(ks) = last.keys_seen.as_deref_mut() {
        match within {
            Some((c, lo, hi)) if !key.is_empty() => {
                let w = [c as i64, lo.map_or(i64::MIN, |x| x.0), lo.map_or(0, |x| x.1 as i64), hi.map_or(i64::MAX, |x| x.0), hi.map_or(0, |x| x.1 as i64)];
                ks.key(&key.iter().copied().chain(w).collect::<Vec<i64>>());
            }
            _ => ks.key(key),
        }
    }
}

/// `candidates`, searched.
#[allow(clippy::too_many_arguments)]
fn searched<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store, key: &[i64], keys: &[(usize, Key)], hints: &mut [u32; runs::HINTS], last: &mut LastProbe, need: u64, within: Within, stream: bool) -> (Rows<'a>, Cands<'a>) {
    match src {
        Src::In(rel, ix) => {
            let (rel, ix) = j.src_in(rel, ix);
            let settings = last.settings();
            if settings.noted && !keys.is_empty() { probed::note(rel.name.get().map_or("?input", String::as_str), ix.cols.iter().copied()); }
            if keys.is_empty() {
                // A range of a column read alone, where its order is the range's column (`index_then`): the range's
                // rows, two searches a run, none walked (a document's nodes, `Ranged::doc`).
                if let Some((c, lo, hi)) = within
                    && ix.then == Some(c)
                    && let Some(index) = ix.runs(rel)
                {
                    let found = index.find_at(&rel.rows, rel.k, &[], None, hints).within(&rel.rows, rel.k, c, lo, hi);
                    return (Rows::In(rel), Cands::Runs(found));
                }
                scan_within(Rows::In(rel), 0, rel.len() as u32, within)
            }
            // A one-column key's rows by its value-keyed index (the shape kernel's keyed read): found by position,
            // each probe walking on from where the last ended, not by searching the runs' tagged order.
            else if keys.len() == 1 && ix.by_value_kind()
                && let Some(ids) = ix.by_value(rel, key[0], &mut hints[0])
            {
                (Rows::In(rel), Cands::Slice(ids))
            }
            // The bitmap form: the rows holding each bitmapped column's value, the other key columns checked by the step.
            else if !ix.value_bits.is_empty() {
                let mut keyed = [(&*ix.value_bits[0].1, 0i64); MAX_KEY];
                for (j, (at, b)) in ix.value_bits.iter().enumerate() {
                    keyed[j] = (&**b, key[*at]);
                }
                (Rows::In(rel), Cands::Bits(bitmaps::holding(&keyed[..ix.value_bits.len()])))
            }
            else if let Some(index) = ix.runs(rel) {
                // An order answering the key's columns, or leading with some of them (`chain_lead`: every key
                // is checked): the key's values in the order's column order.
                let m = index.served(|c| ix.cols.contains(c));
                let mut buf = [0i64; MAX_KEY];
                let at = |c: usize| key[ix.cols.iter().position(|&x| x == c).expect("a key column")];
                let t0 = spike_walk::on().then(std::time::Instant::now);
                let found = index.find_at(&rel.rows, rel.k, permuted(&index.key_cols()[..m], at, &mut buf), None, hints);
                if let Some(t0) = t0 {
                    spike_walk::lookup(usize::from(ix.chain.is_some()), t0.elapsed().as_nanos() as u64, found.len() as u64, rel.len() as u64, index.printed_cols() as u64);
                }
                let found = match within {
                    Some((c, lo, hi)) if m == keys.len() && index.key_cols().get(m) == Some(&c) => {
                        if settings.noted { probed::note(&format!("{} range", rel.name.get().map_or("?input", String::as_str)), std::iter::once(c)); }
                        found.within(&rel.rows, rel.k, c, lo, hi)
                    }
                    _ => found,
                };
                (Rows::In(rel), Cands::Runs(found))
            }
            else if ix.keyed { let r = rel.keyed_rows(key[ix.lead]); (Rows::In(rel), Cands::Range(r.start, r.end)) }
            else if ix.composite && let Some(v) = &rel.view && stream && key.len() <= STREAM_KEY && v.streams(&ix.cols) && need != 0 {
                // A composite probe the view reads as found (a field by its parent and field): streamed by its first
                // column, the others handed to the source as a hint and checked by the step.
                // Led by the column the source looks up most cheaply (a field's parent).
                let lead = (0..ix.cols.len()).min_by(|&a, &b| v.src.lookup_cost(v.cols[ix.cols[a]]).total_cmp(&v.src.lookup_cost(v.cols[ix.cols[b]]))).unwrap_or(0);
                (Rows::Source(v), stream_probe(v, &ix.cols, lead, key, last))
            }
            else if ix.composite && let Some(v) = &rel.view {
                let mut eq = [(0usize, 0i64); MAX_KEY];
                for (j, &c) in ix.cols.iter().enumerate() { eq[j] = (v.cols[c], key[j]); }
                // A step that reads no column of the row (every key exact, `need` 0) asks only whether it is
                // there: a source's test where it has one (`Source::holds`, `within` with both bound). The
                // candidate it gives is never read.
                // `RERAIL_WITHIN_TEST=off` (a measurement aid) probes such a step's rows as before: the
                // run's setting (decision 0442), not the process's.
                let test = || settings.within_test;
                if need == 0 && test() && let Some(h) = v.src.holds(&eq[..ix.cols.len()]) {
                    return (Rows::Source(v), Cands::Range(0, u32::from(h)));
                }
                let rows = v.src.lookup_all(&eq[..ix.cols.len()]).unwrap_or_default();
                if settings.listed {
                    check_listed(v, "lookup_all", None, rows.iter().map(|&r| r as u32));
                }
                (Rows::Source(v), Cands::Owned(rows.into_iter().map(|r| r as u32).collect()))
            }
            else if ix.sorted && let Some(v) = &rel.view {
                // From where the last probe of this step was (`hints`, unused by a source otherwise): probes
                // in the column's order are a merge over it (decision 0456 K7).
                let (c, k) = (v.cols[ix.cols[ix.lead]], key[ix.lead]);
                (Rows::Source(v), match v.src.sorted_range_at(c, k, &mut hints[0]) {
                    Some(r) => Cands::Range(r.start, r.end),
                    None => {
                        let rows = v.src.sorted_rows(c, k).unwrap_or(&[]);
                        if settings.listed {
                            check_listed(v, "sorted_rows", None, rows.iter().copied());
                        }
                        Cands::Slice(rows)
                    }
                })
            }
            else if ix.source && let Some(v) = &rel.view {
                // A membership step's test (`Step::Atom`'s `exact`: every key column, nothing read): whether a row has
                // the key, compared in the source's read; else its rows by the lead, each key checked here.
                // Only a join's step or a test asks so (`stream`): a fold's or a string join's need of 0 reads its rows.
                if stream && need == 0 && v.keys_tested(&ix.cols) {
                    let found = v.tests_keys(&ix.cols, key, ix.lead, &mut last.cursor).unwrap_or_else(|| {
                        let mut hit = false;
                        v.each_keyed(&ix.cols, key, ix.lead, &mut |r| hit = hit || ix.cols.iter().zip(key).all(|(&c, &k)| v.src.value(r as usize, v.cols[c]) == k));
                        hit
                    });
                    return (Rows::Source(v), Cands::Range(0, u32::from(found)));
                }
                let probed = match &mut last.memo {
                    Some((k, p)) if k.as_slice() == key && !matches!(&*p, Probed::Pending) && !matches!(&*p, Probed::Read(_, n) if *n != need) => {
                        last.hits += 1;
                        p.clone()
                    }
                    _ => {
                        // A step's rows are read as the probe finds them, with the columns it reads (none for
                        // a test): a source that reads in place answers without a list of ids; one that does
                        // not gives the ids.
                        // The memo's list, which the probe before's candidates no longer hold, is this probe's.
                        // (Its answer alone is taken: its key's buffer is kept for the next.)
                        if let Some((_, q)) = &mut last.memo
                            && matches!(&*q, Probed::Read(Found::Many(_), _))
                            && let Probed::Read(Found::Many(rows), _) = std::mem::replace(q, Probed::Pending)
                        {
                            last.spare = Some(rows);
                        }
                        // Read into the step as found: the memo is its key, pending, until `Rows::each` reads it.
                        if stream && key.len() <= STREAM_KEY && v.streams(&ix.cols) {
                            return (Rows::Source(v), stream_probe(v, &ix.cols, ix.lead, key, last));
                        }
                        let read = v.find_read(&ix.cols, key, ix.lead, need, &mut last.cursor, &mut last.spare);
                        let p = match read {
                            Some(rows) => {
                                if let (true, Found::Many(list)) = (settings.listed, &rows) {
                                    check_listed(v, "lookup_read_at", None, list.iter().map(|&(r, _)| r));
                                }
                                Probed::Read(rows, need)
                            }
                            None => {
                                let mut ids = last.ids();
                                v.find_keyed_into(&ix.cols, key, ix.lead, Arc::get_mut(&mut ids).expect("the step's own list"));
                                if settings.listed {
                                    check_listed(v, "lookup", None, ids.iter().copied());
                                }
                                Probed::Ids(ids)
                            }
                        };
                        match &mut last.memo {
                            Some((k, q)) => {
                                k.clear();
                                k.extend_from_slice(key);
                                Probed::put(q, p.clone(), &mut last.spare_ids);
                            }
                            None => last.memo = Some((key.iter().copied().collect(), p.clone())),
                        }
                        p
                    }
                };
                match probed {
                    Probed::Ids(ids) => (Rows::Source(v), Cands::Shared(ids)),
                    Probed::Read(rows, _) => (Rows::Source(v), Cands::Read(rows)),
                    Probed::Pending => unreachable!("a pending probe is no memo's answer"),
                }
            }
            else { (Rows::In(rel), Cands::Slice(ix.get(rel, key))) }
        }
        Src::FullMulti(r, cols) => {
            let rel = &store.rels[*r];
            if last.settings().noted { probed::note(&rel.table, cols.iter().copied()); }
            (Rows::Comp(rel), rel.probe_at(cols, key, false, hints, within).0)
        }
        Src::Delta(r) | Src::Full(r) => {
            let rel = &store.rels[*r];
            let delta = matches!(src, Src::Delta(_));
            if keys.is_empty() {
                // A range of a column (a document's nodes, `Ranged::doc`) read in an order that leads with it.
                if let Some((cands, _)) = rel.scan_within(delta, hints, within) {
                    return (Rows::Comp(rel), cands);
                }
                (Rows::Comp(rel), if delta { Cands::Range(rel.lo as u32, rel.hi as u32) } else { Cands::Range(0, rel.n as u32) })
            } else {
                if last.settings().noted { probed::note(&if delta { format!("{}+delta", rel.table) } else { rel.table.clone() }, keys.iter().map(|&(c, _)| c)); }
                let mut cols = [0usize; MAX_KEY];
                for (j, &(c, _)) in keys.iter().enumerate() { cols[j] = c; }
                (Rows::Comp(rel), rel.probe_at(&cols[..keys.len()], key, delta, hints, within).0)
            }
        }
}
}

/// A first scan's rows `lo..hi` of an input, those whose column `c` lies in the range: where they are in `c`'s
/// order, two searches; where the input is a view whose source reads a range of that column (`range_lookup`, the
/// node views' own column), the source's rows in it, listed as its `range_indexed` states (`listing_of`). No row
/// outside it is walked; the comparisons stay as filters.
/// `rr_ann_node(n) :- kind(n, _), n >= a, n < b` read all of `kind` (4.46 M rows) for the annotations' 2,454.
pub(super) fn scan_within<'a>(rows: Rows<'a>, lo: u32, hi: u32, within: Within) -> (Rows<'a>, Cands<'a>) {
    let (Some((c, a, b)), Rows::In(r)) = (within, rows) else { return (rows, Cands::Range(lo, hi)) };
    if hi <= lo {
        return (rows, Cands::Range(lo, hi));
    }
    // Its recorded order (`InRel::orders`: a view's, its rows as they are laid).
    if r.orders().within(&[c], lo, hi) == [(lo, hi)] {
        let at = |p: usize| rows.row(p as u32).at(c);
        let s = a.map_or(lo as usize, |(x, eq)| rerail_blocks::order::split_at_pos(lo as usize, hi as usize, |p| if eq { at(p) < x } else { at(p) <= x }));
        let e = b.map_or(hi as usize, |(x, eq)| rerail_blocks::order::split_at_pos(s, hi as usize, |p| if eq { at(p) <= x } else { at(p) < x }));
        return (rows, Cands::Range(s as u32, e.max(s) as u32));
    }
    if (lo, hi) == (0, r.len() as u32)
        && let Some(v) = &r.view
        && v.ids.is_none()
        && v.eqs.is_empty()
        && let Some(listing) = v.src.range_indexed(v.cols[c])
        && let Some(ids) = v.src.range_lookup(v.cols[c], a, b)
    {
        if cfg!(debug_assertions) || order_verify() {
            let by = (listing == crate::code_rule_dsl::facts::vtab::RangeListing::Value).then_some(v.cols[c]);
            check_listed(v, "range_lookup", by, ids.iter().map(|&i| i as u32));
        }
        return (Rows::Source(v), Cands::Owned(ids.into_iter().map(|i| i as u32).collect()));
    }
    (rows, Cands::Range(lo, hi))
}

/// A probe's state kept from one row's test to the next: the key's buffer, the index runs' hints, the last probe.
#[derive(Default)]
pub(super) struct Asked {
    key: rerail_blocks::vector::Vector<i64>,
    /// The test's view bits by its constant, found at its first test (`value_bits_test`).
    bits: Option<Option<crate::code_rule_dsl::facts::vtab::ValueBits>>,
    hints: [u32; runs::HINTS],
    last: LastProbe,
    /// Measured (`repeats_on`): its step's asks against its earlier ones (`KeysSeen`).
    keys_seen: Option<Box<KeysSeen>>,
    /// SPIKE (`RERAIL_LOOKS=on`): the step's lookups' answers by key (`look`).
    looks: answers::Table<answers::Look>,
}

impl Asked {
    /// Measured (`repeats_on`): its step's `KeysSeen`, made at its first ask (`step`, one of `j`'s steps).
    fn measured(&mut self, j: &JoinRule, step: &Step) -> Option<&mut KeysSeen> {
        if !repeats_on() { return None }
        if self.keys_seen.is_none() {
            self.keys_seen = j.steps.iter().position(|s| std::ptr::eq(s, step)).and_then(|at| KeysSeen::of(j, at));
        }
        self.keys_seen.as_deref_mut()
    }
}

/// A test (an atom of an input that binds nothing) asked as the index's probe alone, `slots` the row's values: whether
/// a row matches its keys and its column pairs. The join's step for it (`enter`'s `Step::Atom`, a test) does the same
/// inside a walk, with the walk's frames around it (decision 0561, "a test asked directly").
pub(super) fn holds(j: &JoinRule, step: &Step, store: &Store, slots: &[i64], asked: &mut Asked) -> bool {
    let _kind = rerail_prof::work::doing(rerail_prof::work::TEST);
    let Step::Atom { src, keys, tests, binds, .. } = step else { unreachable!("a test is an atom") };
    debug_assert!(binds.is_empty(), "a test binds nothing");
    let val = |k: Key| match k {
        Key::Slot(s) => slots[s],
        Key::Const(c) => c,
    };
    if let Some(found) = value_bits_test(j, src, keys, tests, slots, &mut asked.bits, &mut asked.hints[0]) {
        return found;
    }
    asked.key.clear();
    asked.key.extend(keys.iter().map(|&(_, k)| val(k)));
    if repeats_on() {
        let key = std::mem::take(&mut asked.key);
        if let Some(ks) = asked.measured(j, step) { ks.key(&key) }
        asked.key = key;
    }
    if let Some(found) = node_bits_test(j, src, keys, tests, asked.key.first().copied().unwrap_or(0), &mut asked.hints[0]) {
        return found;
    }
    if filter_rejects(j, src, keys, tests, &asked.key) {
        return false;
    }
    // As the join's step: the key columns the probe matched exactly, which its rows need not be checked for.
    let exact: u64 = if keys.is_empty() { 0 } else { exact_cols(j, src, tests.is_empty()) };
    let need: u64 = keys.iter().filter(|&&(c, _)| exact >> c & 1 == 0).fold(0u64, |m, &(c, _)| m | 1 << c) | tests.iter().fold(0u64, |m, &(c, c0)| m | 1 << c | 1 << c0);
    // A whole key of a derived input's index: its sorted hash's candidates (t50 step 5), each checked against its row.
    if let Src::In(rel, ix) = src
        && !keys.is_empty()
        && sorted_hash_on()
    {
        let (rel, ix) = j.src_in(rel, ix);
        if rel.view.is_none() && keys.len() == ix.cols.len() && ix.runs_kind() {
            let h = super::sorted_hash::hash_key(ix.cols.iter().map(|&c| keys.iter().find(|&&(kc, _)| kc == c).map_or(i64::MIN, |&(_, k)| val(k))));
            return ix.hashed(rel).candidates(h).iter().any(|&id| {
                let row = rel.at(id as usize);
                !is_dead(&rel.dead, id) && keys.iter().all(|&(c, k)| row.at(c) == val(k)) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
            });
        }
    }
    let (rows, cands) = candidates(j, src, store, &asked.key, keys, &mut asked.hints, &mut asked.last, need, None, true);
    rows.each(cands, need, &mut asked.last, |id, row| {
        !rows.dead(id) && keys.iter().all(|&(c, k)| exact >> c & 1 != 0 || row.at(c) == val(k)) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
    })
}

/// A fused test or lookup (`rowcode::Test`, step `step`) asked of every row of a chunk still `alive` at once, where
/// its one key column is read by value: a loop over the key's column, not a probe a row. Its forms:
/// - a test of a derived input (binds nothing): the input's node-keyed bit of each value (`Csr::node_bits_has`);
/// - a lookup of a derived input: each value's row by its value-keyed index (`Csr::by_value`, at most one live row);
/// - else a derived input by its whole key, by hash (`ask_derived_chunk`);
///
/// A row that passes gets 1 in column `verdict` and a lookup's values in `looks`' columns; one that fails is cleared
/// in `alive`. Returns the rows it found no row for and those it found one for; `None` (nothing written) where the
/// step has no such read: the caller asks row by row.
pub(super) fn ask_chunk(j: &JoinRule, step: &Step, test: &rowcode::Test, chunk: &mut rowcode::Ask<'_>, asked: &mut Asked) -> Option<(u64, u64)> {
    let Step::Atom { src: Src::In(rel, ix), keys, tests, binds, neg } = step else { return None };
    if let Some(ks) = asked.measured(j, step) { ks.chunk() }
    // A test of a bound node against a constant (`kind(n, K)`) over a view: its bit in the bits the source built
    // ahead, as a row's test reads it (`value_bits_test`, decision 0723 step 1), no row of the view read.
    if j.src_in(rel, ix).0.view.is_some()
        && binds.is_empty()
        && let Some(found) = ask_view_bits_chunk(j, step, keys, tests, *neg, test, chunk.columns, chunk.alive, chunk.rows, chunk.verdict, asked)
    {
        return Some(found);
    }
    let one_key = match keys.as_slice() {
        [(col, Key::Slot(s))] if tests.is_empty() => Some((col, s)),
        _ => None,
    };
    let (rel0, ix0) = j.src_in(rel, ix);
    let _kind = rerail_prof::work::doing(rerail_prof::work::DERIVED);
    let Some((col, s)) = one_key else { return ask_derived_chunk(rel0, ix0, step, test, chunk, asked.keys_seen.as_deref_mut()) };
    // The key's values: a column of the chunk (a test fused so reads the row, `rowcode::fused`).
    let kc = test.slots.iter().find_map(|&(x, b)| match b { rowcode::Bind::Column(k) if x == *s => Some(k), _ => None })?;
    let (rel, ix) = j.src_in(rel, ix);
    let lookup = !binds.is_empty();
    let hint = &mut asked.hints[0];
    let (n, verdict, looks) = (chunk.rows, chunk.verdict, chunk.looks);
    let (mut none, mut one) = (0u64, 0u64);
    // Each alive row's verdict from `found(v)`, its look columns from `got` (input column `c`'s value).
    let mut each = |columns: &mut [Vector<i64>], alive: &mut [u64], seen: Option<&mut KeysSeen>, found: &mut dyn FnMut(i64, &mut [i64; super::READ]) -> bool| {
        let mut got = [0i64; super::READ];
        let mut seen = seen;
        for r in 0..n {
            if alive[r / 64] >> (r % 64) & 1 == 0 {
                continue;
            }
            if let Some(ks) = seen.as_deref_mut() { ks.key(&[columns[kc][r]]) }
            let hit = found(columns[kc][r], &mut got);
            if hit { one += 1 } else { none += 1 }
            if hit != *neg {
                columns[verdict][r] = 1;
                for &(k, c) in looks {
                    columns[k][r] = got[c];
                }
            } else {
                alive[r / 64] &= !(1u64 << (r % 64));
            }
        }
    };
    match &rel.view {
        None if ix.cols.len() != 1 || ix.cols[0] != *col => return ask_derived_chunk(rel, ix, step, test, chunk, asked.keys_seen.as_deref_mut()),
        None if !lookup => {
            if ix.node_bits_has(rel, 0, &mut 0).is_none() {
                return ask_derived_chunk(rel, ix, step, test, chunk, asked.keys_seen.as_deref_mut());
            }
            run_counts().chunk_asks[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            each(chunk.columns, chunk.alive, asked.keys_seen.as_deref_mut(), &mut |v, _| ix.node_bits_has(rel, v, hint).unwrap_or(false));
        }
        None => {
            if rel.k > super::READ || !ix.by_value_kind() || ix.by_value(rel, 0, &mut 0).is_none() {
                return ask_derived_chunk(rel, ix, step, test, chunk, asked.keys_seen.as_deref_mut());
            }
            run_counts().chunk_asks[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            each(chunk.columns, chunk.alive, asked.keys_seen.as_deref_mut(), &mut |v, got| {
                let Some(&id) = ix.by_value(rel, v, hint).and_then(|ids| ids.first()) else { return false };
                let row = rel.at(id as usize);
                for (c, o) in got.iter_mut().enumerate().take(rel.k) {
                    *o = row.at(c);
                }
                true
            });
        }
        // A view's lookup is its source's own-row read a chunk at a time (`rowcode::ViewTest`, decision A), not here.
        Some(_) => return None,
    }
    Some((none, one))
}

/// A chunk's alive words cleared past its `n` rows (its last word's high bits): a pass over their bits reads rows
/// `0..n` alone, as a loop to `n` does.
#[inline]
fn chunk_rows_only(alive: &mut [u64], n: usize) {
    if !n.is_multiple_of(64) && let Some(w) = alive.get_mut(n / 64) {
        *w &= (1u64 << (n % 64)) - 1;
    }
}

/// `ask_chunk` of a derived input by its whole key (every column of an index `ix`, from the chunk's columns, its
/// parameters or constants): its keys hashed, a pass over each word of the chunk; their candidates found at once, by
/// the input's sorted hash (`SortedHash::candidates_word`, the index a walk's test reads) or by its block's hashed
/// index (`Relation::group`); each candidate checked against its row, a lookup's values written from it.
fn ask_derived_chunk(rel: &InRel, ix: &Csr, step: &Step, test: &rowcode::Test, chunk: &mut rowcode::Ask<'_>, mut seen: Option<&mut KeysSeen>) -> Option<(u64, u64)> {
    let _kind = rerail_prof::work::doing(rerail_prof::work::DERIVED);
    let Step::Atom { keys, tests, binds, neg, .. } = step else { return None };
    let (neg, lookup) = (*neg, !binds.is_empty());
    let (columns, alive, params) = (&mut *chunk.columns, &mut *chunk.alive, chunk.params);
    let (n, verdict, looks) = (chunk.rows, chunk.verdict, chunk.looks);
    if rel.view.is_some() || keys.is_empty() || keys.len() != ix.cols.len() || keys.len() > MAX_KEY || n > rowcode::CHUNK || (lookup && rel.k > super::READ) {
        return None;
    }
    let sorted = ix.runs_kind() && sorted_hash_on();
    let block = if sorted { None } else { ix.block_of(rel) };
    if !sorted && block.is_none() {
        return None;
    }
    // Each key's value in the chunk, in the index's column order: one of its columns, else one value for the chunk.
    let mut by = [(false, 0i64); MAX_KEY];
    for (o, &c) in by.iter_mut().zip(ix.cols.iter()) {
        let &(_, k) = keys.iter().find(|&&(kc, _)| kc == c)?;
        *o = match k {
            Key::Const(v) => (false, v),
            Key::Slot(s) => match test.slots.iter().find(|&&(x, _)| x == s)?.1 {
                rowcode::Bind::Column(k) => (true, k as i64),
                rowcode::Bind::Param(p) => (false, params[p]),
            },
        };
    }
    let by = &by[..keys.len()];
    let value = |columns: &[Vector<i64>], q: usize, r: usize| if by[q].0 { columns[by[q].1 as usize][r] } else { by[q].1 };
    let hash = if sorted { Some(ix.hashed(rel)) } else { None };
    chunk_rows_only(alive, n);
    run_counts().chunk_asks[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (mut none, mut one) = (0u64, 0u64);
    let (mut hs, mut found) = ([0u64; 64], [(0u32, 0u32); 64]);
    // SPIKE (`RERAIL_CHUNK_SHARE=on`): a row whose key an earlier row of the chunk asked takes that row's answer
    // (`first`: each key's first row by its hash; `answer`: a first row's hit), searched once a chunk.
    let share = answers::chunk_share();
    thread_local!(static FIRST: std::cell::RefCell<rustc_hash::FxHashMap<u64, u32>> = Default::default());
    let mut answer: [Option<u32>; rowcode::CHUNK] = [None; rowcode::CHUNK];
    let mut shared = 0u64;
    FIRST.with_borrow_mut(|first| {
    first.clear();
    for (w, slot) in alive.iter_mut().enumerate().take(n.div_ceil(64)) {
        let (base, live) = (w * 64, *slot);
        let mut m = live;
        while m != 0 {
            let r = m.trailing_zeros() as usize;
            m &= m - 1;
            hs[r] = if sorted {
                super::sorted_hash::hash_key((0..by.len()).map(|q| value(columns, q, base + r)))
            } else {
                (0..by.len()).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, value(columns, q, base + r)))
            };
        }
        // The rows whose key an earlier row asked (`dup`, each with that row in `from`): not searched.
        let (mut dup, mut from) = (0u64, [0u32; 64]);
        if share {
            let mut m = live;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                let r = base + b;
                match first.entry(hs[b]) {
                    std::collections::hash_map::Entry::Vacant(e) => { e.insert(r as u32); }
                    std::collections::hash_map::Entry::Occupied(e) => {
                        let r0 = *e.get() as usize;
                        if (0..by.len()).all(|q| value(columns, q, r) == value(columns, q, r0)) {
                            dup |= 1 << b;
                            from[b] = r0 as u32;
                        }
                    }
                }
            }
        }
        let search = live & !dup;
        if let Some(h) = hash {
            h.candidates_word(&hs, search, &mut found);
        }
        let (mut pass, mut m) = (0u64, search);
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let r = base + b;
            let cands: &[u32] = match (hash, block) {
                (Some(h), _) => h.ids(found[b]),
                (None, Some((ib, i))) => ib.relation().group(*i, hs[b]),
                (None, None) => &[],
            };
            if let Some(ks) = seen.as_deref_mut() {
                ks.hashed(hs[b]);
                ks.cands(cands.len() as u64);
            }
            let hit = cands.iter().copied().find(|&id| {
                if is_dead(&rel.dead, id) {
                    return false;
                }
                let row = rel.at(id as usize);
                ix.cols.iter().enumerate().all(|(q, &c)| row.at(c) == value(columns, q, r)) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
            });
            answer[r] = hit;
            if hit.is_some() { one += 1 } else { none += 1 }
            if hit.is_some() != neg {
                pass |= 1 << b;
                columns[verdict][r] = 1;
                if let Some(id) = hit && lookup {
                    let row = rel.at(id as usize);
                    for &(k, c) in looks {
                        columns[k][r] = row.at(c);
                    }
                }
            }
        }
        // A shared row: its first row's answer, and its looked-up values copied from that row.
        let mut m = dup;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let (r, r0) = (base + b, from[b] as usize);
            if let Some(ks) = seen.as_deref_mut() {
                ks.hashed(hs[b]);
            }
            let hit = answer[r0];
            answer[r] = hit;
            shared += 1;
            if hit.is_some() { one += 1 } else { none += 1 }
            if hit.is_some() != neg {
                pass |= 1 << b;
                columns[verdict][r] = 1;
                if hit.is_some() && lookup {
                    for &(k, _) in looks {
                        columns[k][r] = columns[k][r0];
                    }
                }
            }
        }
        *slot = pass;
    }
    });
    if share {
        crate::code_rule_dsl::prof::count("chunk share: rows asked", (one + none) as usize);
        crate::code_rule_dsl::prof::count("chunk share: rows answered by an earlier row", shared as usize);
    }
    Some((none, one))
}

/// `ask_chunk` of a view's test by a constant (`value_bits_need`) where its source built the constant's bits: each row's
/// bound node's bit, a loop over the chunk's column (`value_bits_test`'s, a row at a time). `None` where the step has no
/// bits, the node is no column of the chunk, or a part holds rows of documents beside the bits (`others`): the caller
/// reads the rows.
#[allow(clippy::too_many_arguments)]
fn ask_view_bits_chunk(j: &JoinRule, step: &Step, keys: &[(usize, Key)], tests: &[(usize, usize)], neg: bool, test: &rowcode::Test, columns: &mut [Vector<i64>], alive: &mut [u64], n: usize, verdict: usize, asked: &mut Asked) -> Option<(u64, u64)> {
    let Step::Atom { src, .. } = step else { return None };
    if !value_bits_on() || n > rowcode::CHUNK {
        return None;
    }
    if asked.bits.is_none() {
        asked.bits = Some(value_bits_of(j, src, keys, tests));
    }
    let bits = asked.bits.as_ref()?.as_ref()?;
    if !bits.others.is_empty() {
        return None;
    }
    let s = keys.iter().find_map(|&(_, k)| match k { Key::Slot(s) => Some(s), Key::Const(_) => None })?;
    let kc = test.slots.iter().find_map(|&(x, b)| match b { rowcode::Bind::Column(c) if x == s => Some(c), _ => None })?;
    // SAFETY: a chunk the source built and keeps in its block while it lives (`Source::value_bits`), which the walk's
    // join holds.
    let index = unsafe { rerail_blocks::relation::NodeIndex::in_chunk(bits.bits) };
    chunk_rows_only(alive, n);
    let hint = &mut asked.hints[0];
    let (mut none, mut one) = (0u64, 0u64);
    for (w, word) in alive.iter_mut().enumerate().take(n.div_ceil(64)) {
        let mut m = *word;
        while m != 0 {
            let r = w * 64 + m.trailing_zeros() as usize;
            m &= m - 1;
            let has = index.has(columns[kc][r], hint);
            if has { one += 1 } else { none += 1 }
            if has != neg {
                columns[verdict][r] = 1;
            } else {
                *word &= !(1u64 << (r % 64));
            }
        }
    }
    #[cfg(any(test, feature = "test-hooks"))]
    VALUE_BIT_TESTS.fetch_add(none + one, std::sync::atomic::Ordering::Relaxed);
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("view bits: tests"), (none + one) as usize);
    }
    Some((none, one))
}

/// Why `ask_chunk` has no read of a step (profiled, `setfix::SHAPES` 27..31): its names.
pub const CHUNK_REFUSALS: [&str; 4] = ["other", "view", "derived_part_key", "derived_no_index"];

/// The reason (`CHUNK_REFUSALS`) a step's chunk ask fell back to row by row, by `ask_chunk`'s and
/// `ask_derived_chunk`'s conditions in turn. A view is never asked here: its fused tests are its source's own-row
/// read (`rowcode::ViewTest`, decision A), and any other is asked row by row.
pub(super) fn chunk_refusal(j: &JoinRule, step: &Step) -> usize {
    let Step::Atom { src: Src::In(rel, ix), keys, .. } = step else { return 0 };
    let (rel, ix) = j.src_in(rel, ix);
    match &rel.view {
        Some(_) => 1,
        None if keys.is_empty() || keys.len() != ix.cols.len() => 2,
        None => 3,
    }
}

/// A lookup's row a fused chunk could not ask at once (a derived input's, `rowcode::Test::reads`, where `ask_chunk`
/// has no read) or its batch could not read (`rowcode::ViewTest::looks`, `found` 2: a values part's node), `slots`
/// the row's values: whether its one row is there and holds its keys and tests, its values of the
/// columns it binds in `out` (by column), probed, its first matching row's.
pub(super) fn look(j: &JoinRule, step: &Step, store: &Store, slots: &[i64], asked: &mut Asked, out: &mut [i64]) -> bool {
    let _kind = rerail_prof::work::doing(rerail_prof::work::TEST);
    let Step::Atom { src, keys, tests, binds, .. } = step else { unreachable!("a lookup is an atom") };
    // A lookup that binds nothing is a test: a bit, where the view's bits by its constant are built.
    if binds.is_empty() && let Some(found) = value_bits_test(j, src, keys, tests, slots, &mut asked.bits, &mut asked.hints[0]) {
        return found;
    }
    let val = |k: Key| match k {
        Key::Slot(s) => slots[s],
        Key::Const(c) => c,
    };
    asked.key.clear();
    asked.key.extend(keys.iter().map(|&(_, k)| val(k)));
    if repeats_on() {
        let key = std::mem::take(&mut asked.key);
        if let Some(ks) = asked.measured(j, step) { ks.key(&key) }
        asked.key = key;
    }
    let need = binds.iter().fold(0u64, |m, &(c, _)| m | 1 << c) | keys.iter().fold(0u64, |m, &(c, _)| m | 1 << c) | tests.iter().fold(0u64, |m, &(c, c0)| m | 1 << c | 1 << c0);
    if let Src::In(rel, _) = src && j.bound(rel).view.is_some() {
        super::run_counts().keyed_looks.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    // SPIKE (`RERAIL_ANSWERS`, with `RERAIL_LOOKS=on`): the step's answers by key (`answers::Look`), kept in its own
    // table: a key asked again binds what its first ask bound, no row searched or read. Else its candidates' table
    // (`candidates`, `answers::Ids`).
    if answers::mode() != answers::Mode::Off && !asked.last.answers.on()
        && let Some(at) = j.steps.iter().position(|s| std::ptr::eq(s, step))
        && table_step(j, at)
    {
        asked.last.answers = answers::Table::of(&j.answers[at]);
        if answers::looks() { asked.looks = answers::Table::of(&j.looks[at]); }
    }
    let stamp = match src { Src::In(r, x) if asked.looks.on() && j.src_in(r, x).0.view.is_none() => Some(answers::Stamp::of(j.src_in(r, x).0)), _ => None };
    if let Some(stamp) = stamp && let Some(a) = asked.looks.get(stamp, &asked.key) {
        let Some(vals) = a else { return false };
        for (&(c, _), &v) in binds.iter().zip(vals.iter()) {
            out[c] = v;
        }
        return true;
    }
    let (rows, cands) = candidates(j, src, store, &asked.key, keys, &mut asked.hints, &mut asked.last, need, None, true);
    let mut found = false;
    rows.each(cands, need, &mut asked.last, |id, r| {
        if rows.dead(id) || !keys.iter().all(|&(c, k)| r.at(c) == val(k)) || !tests.iter().all(|&(c, c0)| r.at(c) == r.at(c0)) {
            return false;
        }
        for &(c, _) in binds {
            out[c] = r.at(c);
        }
        found = true;
        true
    });
    if stamp.is_some() {
        let a: answers::Look = found.then(|| binds.iter().map(|&(c, _)| out[c]).collect());
        asked.looks.put(&asked.key.clone(), a);
    }
    found
}

/// Whether a test of one node column reads its node-keyed index: `RERAIL_NODE_BITS=off` (a measurement aid, the
/// run's setting) probes as before.
pub(super) fn node_bits_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_NODE_BITS").map_or(true, |v| v != "off"))
}

/// Whether a one-column probe of a derived input reads its value-keyed rows index (`Csr::by_value`):
/// `RERAIL_BY_VALUE=off` (a measurement aid, the run's setting) probes as before.
pub(super) fn by_value_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_BY_VALUE").map_or(true, |v| v != "off"))
}

/// Whether a test of a derived input's whole key asks its sorted hash: `RERAIL_SORTED_HASH=off` (a measurement aid,
/// the run's setting) asks its index runs, as before.
pub(super) fn sorted_hash_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SORTED_HASH").map_or(true, |v| v != "off"))
}
