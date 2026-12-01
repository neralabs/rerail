//! The walk's site of a join's class (the "Drop-in Join Classes" design, step 2): a class read where setfix's walk
//! reads, and written where it writes, in its place at the top of `run_join_in_each_unframed`.
//!
//! - Its relations are the walk's: a component relation's rows (its delta's `lo..hi`, or all), an input's, read where
//!   they lie (`Rows`), their dead rows (a component's level cap with them) skipped.
//! - Its orders are the walk's probes (`cands::candidates`: the relation's orders, an input's index, each probe from
//!   where the step's last ended), each candidate's keys checked as the walk checks them.
//! - Its rows go where `emit_head` puts them: its terms (a `@cat` interned through the walk's `Interner`), into
//!   `collect`, or offered to the head's fresh rows under the width cap (decision 0462), `emitted` counted.
//! - It adds to `JoinRule::counts` as the walk does (each step's bindings in and out), returns the head rows it made,
//!   and under a budget (decision 0206) spends it a chunk of first-step rows at a time, handing back the rows a cut
//!   left in the walk's form (`Rows0`). Profiled, its parts' CPU goes into `JoinRule::step_ns` by the walk's clock
//!   (`StepClock`), each part's at its step. It passes over no row (the walk's factoring, `failed`), so adds none to
//!   `passed_over`.
//! - Its entries are the walk's: preset slots, a binding for each value (`each`), collected or not, and a level's
//!   pairs (`run_pairs`).
//! - A view's rows are read through the view (`Rows::In`), a range of them in one walk of its source, and a view's
//!   probe's rows where the probe found them (its source's, `SOURCE`).
//!
//! A rule's class is chosen once (`JoinRule::class`): its steps as parts (`plan`), where a class of them is built. A
//! rule with none is walked.

use super::cands::{self, Rows};
use super::class_text::{TextPart, TextPlan, WalkTexts};
use super::*;
use rerail_join_classes::chunk::{CHUNK, Chunk};
use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::few::Few;
use rerail_join_classes::parts::{AggSetup, EmitSetup, FilterSetup, KEYS, Keys, MapSetup, Pairs, ProbeSetup, SCAN_COLS, STEPS_MOST, ScanSetup, Val};
use rerail_join_classes::rowprog::{Preset, RCOLS, Read, RowProg, Src as From, plain_record};
use rerail_join_classes::site::Site;
use rerail_join_classes::view::{ViewSetup, WKey, WitnessSetup};
use rerail_ukl_rust::join_program::Stage as Record;
use std::cell::{Cell, RefCell};

/// The walk's site.
pub(super) struct SetfixSite;

/// A relation a part reads: its rows `lo..lo + n` where they lie (a scan's), or the rows `ids` (a first step's
/// candidates of its key, or a cut's rows left); a probe's reads rows by id (`lo` 0).
#[derive(Clone, Copy)]
pub(super) struct Held<'a> {
    rows: Rows<'a>,
    lo: u32,
    n: u32,
    /// The rows' ids, where a list: its first and its length (the caller's list, which lives while the class runs:
    /// a window of it is set as each window runs, the parts set up once).
    ids: Option<(*const u32, u32)>,
    /// A level's pairs' left rows (`run_pairs`): column `PAIR` is the row's place in the list, the group of pairs
    /// the second step reads for it.
    pairs: bool,
    _rows: core::marker::PhantomData<&'a [u32]>,
}

/// The column of a pairs' left row (`Held::pairs`) that holds its place: no column of the relation.
const PAIR: usize = usize::MAX - 1;

/// An id of a view's source row (`Rows::Source`), as a view's probe gives it (`cands::candidates`): read through the
/// view's source, not the view.
const SOURCE: u32 = 1 << 31;

impl<'a> Held<'a> {
    fn of(rows: Rows<'a>) -> Held<'a> {
        Held { rows, lo: 0, n: 0, ids: None, pairs: false, _rows: core::marker::PhantomData }
    }

    #[inline(always)]
    fn id(&self, p: u32) -> u32 {
        match self.ids {
            // SAFETY: `p` is below the list's length (`Site::len`), and the list lives while the class runs.
            Some((ids, _)) => unsafe { *ids.add(p as usize) },
            None => self.lo + p,
        }
    }
}

/// Row `id`'s column `c`, where it lies: a view's source row (`SOURCE`) through the view's source.
#[inline(always)]
fn value(rows: Rows<'_>, id: u32, c: usize) -> i64 {
    match rows {
        Rows::Comp(r) => r.value(id as usize, c),
        Rows::In(r) if r.view.is_none() => r.rows.get(id, c),
        Rows::In(r) if id & SOURCE != 0 => Rows::Source(r.view.as_ref().expect("a view")).row(id & !SOURCE).at(c),
        _ => rows.row(id).at(c),
    }
}

/// A probe's candidate `id` of `rows` as the probe's relation names it: a view's source row tagged (`SOURCE`).
#[inline(always)]
fn tagged(rows: Rows<'_>, id: u32) -> u32 {
    debug_assert!(id & SOURCE == 0, "a row id past 2^31");
    if matches!(rows, Rows::Source(_)) { id | SOURCE } else { id }
}

/// A probe's order: the walk's probe of its step (`cands::candidates`), with the step's probe state.
pub(super) struct Order<'a> {
    j: &'a JoinRule,
    src: &'a Src,
    store: &'a Store,
    keys: &'a [(usize, Key)],
    /// The step's range (`JoinRule::ranges`), read as the walk's probe reads it (`Ranged::within`): its ends bound by
    /// slots are the probe's keys after the step's own (`range_keys`).
    range: Option<Ranged>,
    state: RefCell<(Box<LastProbe>, [u32; runs::HINTS])>,
    /// The step's tests of its own columns, and whether the step only tests its keys are held (negated, or binding
    /// nothing; neither fused nor ranged): then asked as the walk asks it, of its node-keyed index's bit or its
    /// membership filter first (`cands::node_bits_test`, `cands::filter_rejects`).
    tests: &'a [(usize, usize)],
    test_only: bool,
    /// The key columns its probe matches exactly (`cands::exact_cols`), not checked again.
    exact: u64,
    /// The step's read resolved once for a chunk's keys at a time (`Fast`), and its place in a value-keyed index.
    fast: Fast<'a>,
    fast_hint: Cell<u32>,
    /// A level's pairs (`run_pairs`), at the second step: each left row's group of right rows (`rids[at[g]..at[g +
    /// 1]]`, `g` the key after the step's own), in place of a probe.
    pairs: Option<RefCell<Groups>>,
    /// The step's columns the rule reads past its keys (its binds' and tests'), where two candidates equal on them
    /// make the same bindings and the head is a set no step counts into: a candidate equal on them to the one before
    /// it of its key is passed over (`Fast::Group`). Empty: every candidate is taken. `reads`: every column the step
    /// reads (its keys' too), so a relation of no other column has no repeats to pass over.
    repeat: Few<usize, KEYS>,
    reads: u64,
}

std::thread_local! {
    /// Candidates passed over as repeats on the columns their rules read (`Order::repeat`), by the classes this
    /// thread ran: a run's own (`check` reads it of the class it ran), not another test's in the same process.
    static REPEATS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The candidates passed over as repeats since the last take: a run whose class passed some makes fewer rows at its
/// later steps than the walk, whose counts are then not the class's.
pub fn take_repeats() -> u64 {
    REPEATS.replace(0)
}

/// A probe step's read, resolved once for its run (`Order::fast_of`), where its keys are its index's whole key and
/// nothing narrows it (no range, no level's pairs): a chunk's keys then read it in one loop, not each through the
/// walk's probe (`cands::candidates`).
pub(super) enum Fast<'a> {
    No,
    /// A one-column key's rows by the input's value-keyed index (`Csr::by_value_index`).
    ByValue(rerail_blocks::relation::NodeIndex<'a>, &'a InRel),
    /// A key's rows by an order on exactly its columns (`Csr::runs`): the key's value for each of the order's columns
    /// (`perm`, its place in the step's keys).
    Runs(&'a Index, &'a InRel, [u8; KEYS]),
    /// A view's source tested for a key (`View::tests_keys`): the view's key columns and the one it looks up by.
    Member(&'a View, &'a [usize], usize),
    /// A key's candidates by the hashed index in the input's block (`Csr::get`): its bucket's rows, each checked
    /// against the key. A chunk's keys hashed in one pass, then each bucket read.
    Group(&'a Csr, &'a InRel),
}

impl<'a> Order<'a> {
    /// Step `src`'s read by `keys` (all bound, `nk` of them), resolved once (`Fast`).
    fn fast_of(j: &'a JoinRule, src: &'a Src, keys: &[(usize, Key)]) -> Fast<'a> {
        let Src::In(r, x) = src else { return Fast::No };
        let (rel, ix) = j.src_in(r, x);
        let nk = keys.len();
        if nk == 0 || nk > KEYS || ix.cols.len() != nk || !ix.cols.iter().zip(keys).all(|(&c, &(k, _))| c == k) {
            return Fast::No;
        }
        if rel.view.is_none() {
            if nk == 1 && let Some(ni) = ix.by_value_index(rel) {
                return Fast::ByValue(ni, rel);
            }
            if let Some(index) = ix.runs(rel) && index.cols.len() >= nk && index.cols[..nk].iter().all(|c| ix.cols.contains(c)) {
                let mut perm = [0u8; KEYS];
                for (i, c) in index.cols[..nk].iter().enumerate() {
                    perm[i] = ix.cols.iter().position(|x| x == c).expect("a key column") as u8;
                }
                return Fast::Runs(index, rel, perm);
            }
            // The walk's last resort for an input (`cands::candidates`): its block's hashed index.
            if !ix.keyed && ix.block.is_some() {
                return Fast::Group(ix, rel);
            }
            return Fast::No;
        }
        match rel.view.as_ref() {
            Some(v) if ix.source && !ix.composite && !ix.sorted && v.keys_tested(&ix.cols) => Fast::Member(v, &ix.cols, ix.lead),
            _ => Fast::No,
        }
    }
}

impl Order<'_> {
    /// The matches of a binding's keys `kv` (the step's, then its range's ends bound by slots), as the walk's probe
    /// gives them: each live candidate whose key columns `cols` hold its keys, its id (a view's source row tagged), to
    /// `f` until it returns false.
    fn probe(&self, kv: &[i64], cols: &[usize], mut f: impl FnMut(u32) -> bool) {
        let mut st = self.state.borrow_mut();
        let (last, hints) = &mut *st;
        let nk = self.keys.len();
        let key = &kv[..nk];
        let mut ends = [0i64; SLOTS];
        let within: Within = self.range.and_then(|r| {
            let mut e = nk;
            for end in [r.lo, r.hi].into_iter().flatten() {
                if let (Key::Slot(s), _) = end {
                    ends[s] = kv[e];
                    e += 1;
                }
            }
            r.within(&ends, self.j.cells.as_deref())
        });
        if self.test_only {
            // A row whose key is held (none of its columns read past it): its place any.
            if let Some(found) = cands::node_bits_test(self.j, self.src, self.keys, self.tests, key.first().copied().unwrap_or(0), &mut hints[0]) {
                if found {
                    f(0);
                }
                return;
            }
            if cands::filter_rejects(self.j, self.src, self.keys, self.tests, key) {
                return;
            }
        }
        let (rows, found) = cands::candidates(self.j, self.src, self.store, key, self.keys, hints, last, u64::MAX, within, false);
        let exact = self.exact;
        found.any(|id| {
            if rows.dead(id) || !(0..nk).all(|i| exact >> cols[i] & 1 != 0 || value(rows, id, cols[i]) == key[i]) {
                return false;
            }
            !f(tagged(rows, id))
        });
    }
}


/// A view as the walk reads it (`Site::View`, a view part's reader): a probe's matches through its step's order
/// (`Order::probe`), a scan's rows its first step's (`Held`, each window's as it runs), each its step's tests held;
/// a match's column read where the view lies (`value`).
pub(super) struct SetfixView<'a> {
    rows: Rows<'a>,
    held: Cell<Held<'a>>,
    order: Option<&'a Order<'a>>,
    /// The probe's key columns (the step's), then none for its range's ends.
    cols: Few<usize, KEYS>,
    tests: &'a [(usize, usize)],
}

impl SetfixView<'_> {
    #[inline(always)]
    fn tested(&self, id: u32) -> bool {
        self.tests.iter().all(|&(a, b)| value(self.rows, id, a) == value(self.rows, id, b))
    }
}

impl rerail_join_classes::view::ViewRead for SetfixView<'_> {
    fn each(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        let o = self.order.expect("a view probe's order");
        let n = self.cols.len() + o.range.map_or(0, |r| [r.lo, r.hi].iter().flatten().filter(|e| matches!(e.0, Key::Slot(_))).count());
        o.probe(&kv[..n], &self.cols, |id| !self.tested(id) || f(id));
    }

    fn scan(&self, _kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        let h = self.held.get();
        for p in 0..SetfixSite::len(h) as u32 {
            let id = h.id(p);
            if h.rows.dead(id) || !self.tested(id) {
                continue;
            }
            if !f(id) {
                return;
            }
        }
    }

    #[inline(always)]
    fn get(&self, r: u32, col: u32) -> i64 {
        value(self.rows, r, col as usize)
    }
}

/// A window of a level's pairs (`run_pairs`): its left rows' ids, each one's right rows from `at[g]` to `at[g + 1]`.
#[derive(Default)]
struct Groups {
    left: Vec<u32>,
    at: Vec<u32>,
    rids: Vec<u32>,
}

/// A probe's keys: the step's, then its range's ends bound by slots (`Order::range`), each its slot's value, at no
/// column of the relation (`END`).
const END: usize = usize::MAX;

fn probe_keys(keys: &[(usize, Key)], range: Option<Ranged>, bound: &[(usize, i64)]) -> Few<(Val, usize), KEYS> {
    let mut out: Few<(Val, usize), KEYS> = keys.iter().map(|&(c, key)| (val(key, bound), c)).collect();
    for end in range.iter().flat_map(|r| [r.lo, r.hi]).flatten() {
        if let (Key::Slot(_), _) = end {
            out.push((val(end.0, bound), END));
        }
    }
    out
}

/// Where a class's rows go: as `emit_head` puts them.
pub(super) struct Sink<'a> {
    j: &'a JoinRule,
    /// Each head `cat` made by a part (its term, its slot: `Plan::head_cats`).
    cats: &'a [(usize, usize)],
    head: usize,
    store: &'a Store,
    cap: usize,
    out: RefCell<Out>,
}

/// Its writers, the walk's, borrowed for the class's call (`run_class`), which outlives every use: held as pointers so
/// that a part's sink (`&Sink`) is as long-lived as any borrow of it.
struct Out {
    syms: *mut Interner,
    fresh: *mut [Fresh],
    collect: Option<*mut Vector<i64>>,
    /// The head rows made (`emit_head`'s `n`), and the error that stopped it (the width cap's).
    n: u64,
    error: Option<Error>,
    row: Vector<i64>,
    /// A chunk's head rows, offered together (`Fresh::offer_batch`).
    rows: Vector<i64>,
    /// Slots preset by the caller (or a value of `each`): the head reads them as they are.
    preset: Vec<(usize, i64)>,
    /// The head's terms as a chunk reads them (`emit`'s, kept for the next).
    terms: Vec<HeadTerm>,
}

impl Site for SetfixSite {
    type Rel<'a> = Held<'a>;
    type Order<'a> = &'a Order<'a>;
    type Sink<'a> = &'a Sink<'a>;
    type View<'a> = SetfixView<'a>;
    type Texts<'a> = &'a super::class_text::WalkTexts<'a>;
    type Test<'a> = super::class_text::WalkTest<'a>;

    #[inline(always)]
    fn len(r: Held<'_>) -> usize {
        match r.ids {
            Some((_, n)) => n as usize,
            None => r.n as usize,
        }
    }

    /// Its dead rows' bits, places `64 k..`: a component relation's (with its level cap) or an input's.
    fn dead(r: Held<'_>, k: usize) -> u64 {
        let first = 64 * k as u32;
        let n = (Self::len(r) as u32).saturating_sub(first).min(64);
        let bits = match (r.rows, r.ids) {
            (Rows::In(rel), None) if rel.view.is_none() => Some(&rel.dead[..]),
            (Rows::Comp(rel), None) if rel.cap == u32::MAX => Some(&rel.dead[..]),
            _ => None,
        };
        if let Some(bits) = bits {
            // The word of rows `lo + first..`, from the two words it straddles.
            let at = (r.lo + first) as usize;
            let (w, s) = (at / 64, at % 64);
            let lo = bits.get(w).copied().unwrap_or(0) >> s;
            let hi = if s == 0 { 0 } else { bits.get(w + 1).copied().unwrap_or(0) << (64 - s) };
            return lo | hi;
        }
        (0..n).fold(0u64, |m, i| m | u64::from(r.rows.dead(r.id(first + i))) << i)
    }

    fn read_range(r: Held<'_>, col: usize, from: u32, out: &mut [i64]) {
        if col == PAIR {
            for (i, x) in out.iter_mut().enumerate() {
                *x = i64::from(from) + i as i64;
            }
            return;
        }
        match (r.rows, r.ids) {
            // A view's range in one walk of its source (`Source::for_rows_in`), as the walk reads a view's scan.
            (Rows::In(rel), None) if let Some(v) = &rel.view && v.ids.is_none() => {
                let lo = (r.lo + from) as usize;
                v.src.for_rows_in(lo..lo + out.len(), &[v.cols[col]], &mut |row, got| {
                    out[row - lo] = got[0];
                    true
                });
            }
            (Rows::Comp(rel), None) => rel.data.read_range(col, r.lo + from, out),
            (Rows::In(rel), None) if rel.view.is_none() => rel.rows.read_range(col, r.lo + from, out),
            // A list of ids (a scan's rows in an order, `Held::ids`): gathered a batch at a time where they lie, not a
            // `value` each.
            (Rows::Comp(_) | Rows::In(_), Some(_)) if !matches!(r.rows, Rows::In(rel) if rel.view.is_some()) => {
                let mut ids = [0u32; 256];
                for (b, os) in out.chunks_mut(ids.len()).enumerate() {
                    let at = from + (b * ids.len()) as u32;
                    for (j, x) in ids[..os.len()].iter_mut().enumerate() {
                        *x = r.id(at + j as u32);
                    }
                    match r.rows {
                        Rows::Comp(rel) => rel.data.gather(col, &ids[..os.len()], os),
                        Rows::In(rel) => rel.rows.gather(col, &ids[..os.len()], os),
                        Rows::Source(_) => unreachable!("matched a relation's rows"),
                    }
                }
            }
            _ => {
                for (i, x) in out.iter_mut().enumerate() {
                    *x = value(r.rows, r.id(from + i as u32), col);
                }
            }
        }
    }

    #[inline(always)]
    fn get(r: Held<'_>, row: u32, col: usize) -> i64 {
        if col == PAIR {
            return i64::from(row);
        }
        value(r.rows, r.id(row), col)
    }

    /// An input's matches read a batch at a time where they lie (`Rows::gather`: a part, a chunk and a column's
    /// kind resolved once a run of them); the rest as `get` reads each.
    fn gather(r: Held<'_>, rows: &[(u16, u32)], col: usize, out: &mut [i64]) {
        match r.rows {
            Rows::In(rel) if rel.view.is_none() && col != PAIR => {
                let mut ids = [0u32; 256];
                for (rs, os) in rows.chunks(ids.len()).zip(out.chunks_mut(ids.len())) {
                    for (x, &(_, p)) in ids.iter_mut().zip(rs) {
                        *x = r.id(p);
                    }
                    rel.rows.gather(col, &ids[..rs.len()], os);
                }
            }
            // A relation of the component's: its rows where they lie, gathered the same way (each was a `get`).
            Rows::Comp(rel) if col != PAIR => {
                let mut ids = [0u32; 256];
                for (rs, os) in rows.chunks(ids.len()).zip(out.chunks_mut(ids.len())) {
                    for (x, &(_, p)) in ids.iter_mut().zip(rs) {
                        *x = r.id(p);
                    }
                    rel.data.gather(col, &ids[..rs.len()], os);
                }
            }
            _ => {
                for (o, &(_, p)) in out.iter_mut().zip(rows) {
                    *o = Self::get(r, p, col);
                }
            }
        }
    }

    /// Each key's candidates as the walk's probe gives them, the dead ones skipped and each key column checked (a
    /// probe's candidates may lead with some of its key, or hold rows in no order yet).
    fn find<F: FnMut(&mut Pairs)>(_r: Held<'_>, o: &Order<'_>, cols: &[usize], kv: &Keys, at: &[u16], first: bool, pairs: &mut Pairs, full: &mut F) {
        let cols = &cols[..o.keys.len()];
        if let Some(g) = &o.pairs {
            // A pair's right rows, checked as the walk checks them (dead, the step's keys; its tests are the part's).
            let g = g.borrow();
            let Src::In(r, _) = o.src else { unreachable!("pairs of an input") };
            let rows = Rows::In(o.j.bound(r));
            let nk = o.keys.len();
            for (j, &p) in at.iter().enumerate() {
                let k = kv.get(nk, j) as usize;
                for &id in &g.rids[g.at[k] as usize..g.at[k + 1] as usize] {
                    if rows.dead(id) || !(0..nk).all(|i| value(rows, id, cols[i]) == kv.get(i, j)) {
                        continue;
                    }
                    pairs.push((p, id));
                    if pairs.is_full() {
                        full(pairs);
                    }
                    if first {
                        break;
                    }
                }
            }
            return;
        }
        let nk = o.keys.len();
        // A candidate equal on the columns the rule reads to the one taken before it for its binding makes the same
        // bindings (`Order::repeat`): passed over. The hashed index's probe (`Fast::Group`) tests a batch at a time.
        // The rows read only where a repeat may be passed over (a probe of a store's relations reads them there).
        let skips = !first && !o.repeat.is_empty() && !matches!(o.fast, Fast::Group(..));
        let orows = skips.then(|| candidates_of_src(o.j, o.src, o.store).0);
        let width = match orows { Some(Rows::In(r)) => r.k, Some(Rows::Comp(r)) => r.k, _ => 0 };
        let repeat: &[usize] = if skips && (o.reads.count_ones() as usize) < width { &o.repeat[..] } else { &[] };
        let mut prev: Option<(u16, [i64; KEYS])> = None;
        let mut push = |pairs: &mut Pairs, p: u16, id: u32| {
            if !repeat.is_empty() {
                let mut vals = [0i64; KEYS];
                for (v, &c) in vals.iter_mut().zip(repeat) {
                    *v = value(orows.expect("rows read where repeats are passed over"), id, c);
                }
                if prev.is_some_and(|(q, w)| q == p && w == vals) {
                    REPEATS.set(REPEATS.get() + 1);
                    return;
                }
                prev = Some((p, vals));
            }
            pairs.push((p, id));
            if pairs.is_full() {
                full(pairs);
            }
        };
        match &o.fast {
            // A one-column key's rows by its value-keyed index, resolved once: a key's rows are its place's slice.
            Fast::ByValue(ni, rel) => {
                let mut hint = o.fast_hint.get();
                let k = kv.col(0);
                for (j, &p) in at.iter().enumerate() {
                    for &id in ni.rows(k[j], &mut hint) {
                        if is_dead(&rel.dead, id) {
                            continue;
                        }
                        push(pairs, p, id);
                        if first {
                            break;
                        }
                    }
                }
                o.fast_hint.set(hint);
                return;
            }
            // A key's rows by an order on exactly its columns: each run searched from where the last key ended in it
            // (the keys come sorted), a key equal to the last answered as it was where only its being held is asked.
            Fast::Runs(index, rel, perm) => {
                let mut st = o.state.borrow_mut();
                let hints = &mut st.1;
                let mut key = [0i64; KEYS];
                let mut last = [0i64; KEYS];
                let mut had: Option<bool> = None;
                for (j, &p) in at.iter().enumerate() {
                    for (i, k) in key[..nk].iter_mut().enumerate() {
                        *k = kv.get(perm[i] as usize, j);
                    }
                    if first && let Some(h) = had && key[..nk] == last[..nk] {
                        if h {
                            push(pairs, p, 0);
                        }
                        continue;
                    }
                    let found = index.find_at(&rel.rows, rel.k, &key[..nk], None, hints);
                    let mut hit = false;
                    'parts: for part in found.parts() {
                        for id in part.iter() {
                            if is_dead(&rel.dead, id) {
                                continue;
                            }
                            hit = true;
                            push(pairs, p, id);
                            if first {
                                break 'parts;
                            }
                        }
                    }
                    last[..nk].copy_from_slice(&key[..nk]);
                    had = Some(hit);
                }
                return;
            }
            // Whether a view's source holds a key, where nothing of its row is read (`first`): the source's own test.
            Fast::Member(v, icols, lead) if first => {
                let mut st = o.state.borrow_mut();
                let cursor = &mut st.0.cursor;
                let mut key = [0i64; KEYS];
                for (j, &p) in at.iter().enumerate() {
                    for (i, k) in key[..nk].iter_mut().enumerate() {
                        *k = kv.get(i, j);
                    }
                    let held = v.tests_keys(icols, &key[..nk], *lead, cursor).unwrap_or_else(|| {
                        let mut hit = false;
                        v.each_keyed(icols, &key[..nk], *lead, &mut |r| hit = hit || icols.iter().zip(&key[..nk]).all(|(&c, &k)| v.src.value(r as usize, v.cols[c]) == k));
                        hit
                    });
                    if held {
                        push(pairs, p, 0);
                    }
                }
                return;
            }
            Fast::Group(ix, rel) => {
                let Some((ib, gi)) = ix.block.as_ref() else { unreachable!("a hashed index in its block") };
                let index = ib.relation();
                let n = at.len();
                // The chunk's keys' hashes, a key column at a time (`Csr::get`'s fold).
                let mut h = [rerail_blocks::SEED; CHUNK];
                for i in 0..nk {
                    for (x, &v) in h[..n].iter_mut().zip(kv.col(i)) {
                        *x = rerail_blocks::mix(*x, v);
                    }
                }
                // The key columns a bucket's rows may differ in (those the index is not exact on).
                let exact = o.exact;
                let mut test: Few<usize, KEYS> = Few::new();
                for (i, &c) in cols.iter().enumerate().take(nk) {
                    if exact >> c & 1 == 0 {
                        test.push(i);
                    }
                }
                let rows = &rel.rows;
                // The chunk's candidates, `CANDS` at a time, by the index's marks (decision 0671): a place whose tag is
                // not the key's holds another key and is passed over unread; a place marked `MARK_SAME` holds the key
                // of the place of its tag before it, so has its verdict. The rest (a key's first place in its bucket)
                // are compared: each tested column read for them all at once (`Rows::gather`), then the survivors
                // given in order (a row's first alone where `first`).
                const CANDS: usize = 512;
                struct Batch {
                    cj: [u16; CANDS],
                    ci: [u32; CANDS],
                    need: [bool; CANDS],
                    m: usize,
                    /// The verdict of the last place compared or inherited (a `MARK_SAME` place's).
                    carry: bool,
                    last: Option<u16>,
                    /// The last candidate taken: its key's place, and its values of the repeat columns.
                    prev: Option<(u16, [i64; KEYS])>,
                }
                let tested = !test.is_empty();
                // Repeats passed over: on the columns the rule reads past the keys, where the relation has others.
                let repeat = if !first && !o.repeat.is_empty() && (o.reads.count_ones() as usize) < rel.k { &o.repeat[..] } else { &[][..] };
                let mut bt = Batch { cj: [0; CANDS], ci: [0; CANDS], need: [false; CANDS], m: 0, carry: false, last: None, prev: None };
                let mut flush = |bt: &mut Batch, pairs: &mut _| {
                    let m = bt.m;
                    // The places compared: their ids, and each one's verdict.
                    let mut vid = [0u32; CANDS];
                    let mut same = [true; CANDS];
                    let mut nv = 0;
                    for t in 0..m {
                        if bt.need[t] {
                            vid[nv] = bt.ci[t];
                            nv += 1;
                        }
                    }
                    if nv > 0 {
                        let mut vals = [0i64; CANDS];
                        let mut vj = [0u16; CANDS];
                        let mut v = 0;
                        for t in 0..m {
                            if bt.need[t] {
                                vj[v] = bt.cj[t];
                                v += 1;
                            }
                        }
                        for &i in test.iter() {
                            rows.gather(cols[i], &vid[..nv], &mut vals[..nv]);
                            let want = kv.col(i);
                            for v in 0..nv {
                                same[v] &= vals[v] == want[vj[v] as usize];
                            }
                        }
                    }
                    let mut v = 0;
                    let mut keep = [0u16; CANDS];
                    let mut nk = 0;
                    for t in 0..m {
                        // No key column to compare (the index is exact on them all): every place holds the key.
                        let key = if !tested {
                            true
                        } else if bt.need[t] {
                            v += 1;
                            same[v - 1]
                        } else {
                            bt.carry
                        };
                        bt.carry = key;
                        let (j, id) = (bt.cj[t], bt.ci[t]);
                        if !key || is_dead(&rel.dead, id) || (first && bt.last == Some(j)) {
                            continue;
                        }
                        bt.last = Some(j);
                        keep[nk] = t as u16;
                        nk += 1;
                    }
                    // A kept candidate equal on the repeat columns to the one taken before it of its key makes the
                    // same bindings: passed over. Each column read for them all at once.
                    let mut dup = [false; CANDS];
                    if !repeat.is_empty() && nk > 0 {
                        let mut kid = [0u32; CANDS];
                        for s in 0..nk {
                            kid[s] = bt.ci[keep[s] as usize];
                        }
                        let mut vals = [0i64; CANDS];
                        let prev = bt.prev;
                        let mut last_vals = [0i64; KEYS];
                        for s in 0..nk {
                            let j = bt.cj[keep[s] as usize];
                            dup[s] = if s == 0 { prev.is_some_and(|p| p.0 == j) } else { bt.cj[keep[s - 1] as usize] == j };
                        }
                        for (ci, &c) in repeat.iter().enumerate() {
                            rows.gather(c, &kid[..nk], &mut vals[..nk]);
                            dup[0] &= prev.is_some_and(|p| p.1[ci] == vals[0]);
                            for s in 1..nk {
                                dup[s] &= vals[s] == vals[s - 1];
                            }
                            last_vals[ci] = vals[nk - 1];
                        }
                        bt.prev = Some((bt.cj[keep[nk - 1] as usize], last_vals));
                        let skipped = dup[..nk].iter().filter(|&&d| d).count();
                        if skipped > 0 {
                            REPEATS.set(REPEATS.get() + skipped as u64);
                        }
                    }
                    for s in 0..nk {
                        if !dup[s] {
                            let t = keep[s] as usize;
                            push(pairs, at[bt.cj[t] as usize], bt.ci[t]);
                        }
                    }
                    bt.m = 0;
                };
                let buckets = index.buckets_marked(*gi);
                for (j, &hj) in h[..n].iter().enumerate() {
                    let (ids, marks) = buckets.group(hj);
                    let tag = rerail_blocks::relation::mark_tag(hj);
                    let marked = marks.len() == ids.len();
                    for (t, &id) in ids.iter().enumerate() {
                        let need = if marked {
                            let mk = marks[t];
                            if mk & !rerail_blocks::relation::MARK_SAME != tag {
                                continue;
                            }
                            tested && mk & rerail_blocks::relation::MARK_SAME == 0
                        } else {
                            tested
                        };
                        if bt.m == CANDS {
                            flush(&mut bt, pairs);
                        }
                        bt.cj[bt.m] = j as u16;
                        bt.ci[bt.m] = id;
                        bt.need[bt.m] = need;
                        bt.m += 1;
                    }
                }
                flush(&mut bt, pairs);
                return;
            }
            _ => {}
        }
        let mut key = [0i64; KEYS];
        for (j, &p) in at.iter().enumerate() {
            for (i, k) in key[..kv.len()].iter_mut().enumerate() {
                *k = kv.get(i, j);
            }
            o.probe(&key[..kv.len()], &cols[..nk], |id| {
                push(pairs, p, id);
                !first
            });
        }
    }

    /// Its live rows' head rows, as `emit_head` makes them; none past an error (the walk stops at one).
    fn emit<const S: usize>(s: &&Sink<'_>, _slots: &[usize], c: &Chunk<S>, at: &[u16], n: usize) {
        let s: &Sink<'_> = s;
        let mut o = s.out.borrow_mut();
        let o = &mut *o;
        // SAFETY: the writers `run_class` borrowed for the call (`Out`); only the sink reads them meanwhile.
        let (syms, fresh) = unsafe { (&mut *o.syms, &mut *o.fresh) };
        // Each head term's value resolved once for the chunk: a chunk column, a constant (a preset slot's too), or a
        // cat of two such; then each row is its terms read, no search a row.
        let val = |k: usize| o.preset.iter().find(|p| p.0 == k).map_or(HeadVal::Col(k), |p| HeadVal::Const(p.1));
        let mut terms = std::mem::take(&mut o.terms);
        terms.clear();
        for (i, t) in s.j.out.iter().enumerate() {
            terms.push(match t {
                _ if let Some(&(_, x)) = s.cats.iter().find(|c| c.0 == i) => HeadTerm::Val(val(x)),
                Term::Slot(k) => HeadTerm::Val(val(*k)),
                Term::Const(v) => HeadTerm::Val(HeadVal::Const(*v)),
                Term::Cat(a, b) => HeadTerm::Cat(val(*a), val(*b)),
            });
        }
        let get = |h: HeadVal, r: usize| match h {
            HeadVal::Col(k) => c.cols[k][r],
            HeadVal::Const(v) => v,
        };
        let mut row = std::mem::take(&mut o.row);
        row.clear();
        row.resize(terms.len(), 0);
        // The head's relation, read only where rows are offered to it: a collected head's rows go to the collector,
        // and a collecting run's store may hold no relation of its head.
        let rel = || &s.store.rels[s.head];
        let mut rows = std::mem::take(&mut o.rows);
        rows.clear();
        // A head of no terms: its one row offered alone (a batch of rows of no values has no rows to count).
        if terms.is_empty() && o.collect.is_none() && o.error.is_none() && n > 0 {
            o.n += n as u64;
            let rel = rel();
            if fresh[s.head].n + rel.n >= s.cap {
                o.error = Some(super::super::width::too_wide(&rel.table, s.cap));
            } else {
                fresh[s.head].emitted += n as u64;
                for _ in 0..n {
                    fresh[s.head].offer(&row, rel);
                }
            }
        } else if o.error.is_none() {
            for &r in &at[..n] {
                let r = r as usize;
                for (x, t) in row.iter_mut().zip(terms.iter()) {
                    *x = match *t {
                        HeadTerm::Val(h) => get(h, r),
                        HeadTerm::Cat(a, b) => cat(syms, get(a, r), get(b, r)),
                    };
                }
                o.n += 1;
                if let Some(out) = o.collect {
                    // SAFETY: as the writers'.
                    unsafe { &mut *out }.extend_from_slice(&row);
                } else {
                    rows.extend_from_slice(&row);
                }
            }
        }
        if !rows.is_empty() {
            let f = &mut fresh[s.head];
            f.emitted += (rows.len() / row.len().max(1)) as u64;
            let rel = rel();
            if !f.offer_batch(&rows, rel, s.cap) {
                o.error = Some(super::super::width::too_wide(&rel.table, s.cap));
            }
        }
        o.rows = rows;
        o.row = row;
        o.terms = terms;
    }
}

/// A head term's value for a chunk's rows (`SetfixSite::emit`): a slot's column, or a constant.
#[derive(Clone, Copy)]
enum HeadVal {
    Col(usize),
    Const(i64),
}

/// A head term, resolved once a chunk: a value, or the cat of two.
#[derive(Clone, Copy)]
enum HeadTerm {
    Val(HeadVal),
    Cat(HeadVal, HeadVal),
}

/// How the walk's joins run (`RERAIL_SETFIX_CLASSES`): walked (`off`, the default while the design's step 4 has not
/// priced the classes), by their class where one fits (`on`), or both, each class held to the walk (`check`: a
/// difference panics, naming the rule).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Off,
    On,
    Check,
}

/// A test's mode, over the run's (0: the run's; 1 off, 2 on, 3 check): a test's, or the relational lab's switch
/// between the walk and the classes (`set_mode`). A test runs in a process of its own.
#[cfg(any(test, feature = "test-hooks"))]
pub(super) static TEST_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Sets the mode over the run's (`TEST_MODE`): the relational lab's walk (1) or classes (2), the run's again (0).
#[cfg(any(test, feature = "test-hooks"))]
pub fn set_mode(m: u8) {
    TEST_MODE.store(m, std::sync::atomic::Ordering::Relaxed);
}

/// Each class a check held to the walk since the last take (`take_checked`): its parts' names.
#[cfg(any(test, feature = "test-hooks"))]
static CHECKED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The classes checks held to the walk since the last take, each its parts' names by commas (a test's).
#[cfg(any(test, feature = "test-hooks"))]
pub fn take_checked() -> Vec<String> {
    core::mem::take(&mut *CHECKED.lock().unwrap())
}

thread_local! {
    /// A check's walk running (`check`): it, and every join it runs, walked.
    static WALK_ONLY: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn mode() -> Mode {
    if WALK_ONLY.with(Cell::get) {
        return Mode::Off;
    }
    #[cfg(any(test, feature = "test-hooks"))]
    match TEST_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => return Mode::Off,
        2 => return Mode::On,
        3 => return Mode::Check,
        _ => {}
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_SETFIX_CLASSES").as_deref() {
        Ok("on") => Mode::On,
        Ok("check") => Mode::Check,
        _ => Mode::Off,
    })
}

/// A step's part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Scan,
    Probe,
    Semi,
    Anti,
    Filter,
    Map,
    /// An atom of a view (or the first, by constants alone), read through the view (`SetfixView`) as the device's
    /// stage reads it through its reader: a scan, a join, a semi- and an anti-join.
    ViewScan,
    ViewJoin,
    ViewSemi,
    ViewAnti,
    /// An aggregate (`Step::Scalar`): each binding's matches folded where they lie, its value bound or tested.
    Agg,
    /// The rest of the body as one witness per binding (`residence::witness_at`, the device's own choice): its first
    /// atom's matches, each kept where its probes after hold, until one does.
    Witness,
    /// A text step's part (`PlanPart::text`), as the device's text stage of it (`class_text`).
    Text,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan => "Scan",
            Kind::Probe => "Probe",
            Kind::Semi => "Semi",
            Kind::Anti => "Anti",
            Kind::Filter => "Filter",
            Kind::Map => "Map",
            Kind::ViewScan => "ViewScan",
            Kind::ViewJoin => "ViewJoin",
            Kind::ViewSemi => "ViewSemi",
            Kind::ViewAnti => "ViewAnti",
            Kind::Witness => "Witness",
            Kind::Agg => "Agg",
            Kind::Text => "Text",
        }
    }
}

/// A rule's class: its parts, in order (the first a scan), or why it has none.
#[derive(Clone)]
pub struct Plan {
    parts: Vec<PlanPart>,
    /// Each head text the device makes after the steps (a `cat`, a name into a column of made texts: a `MadeText` of no
    /// step): its term, its slot.
    head_cats: Vec<(usize, usize)>,
    /// The slots its parts write: the rule's, then its texts' (`TextPlan::extra`).
    slots: usize,
}

/// A part of a rule's class: its kind, the step it reads (`step`), the steps after it fused into its row program
/// (`fused`, as the device's stage fuses them: `JoinRule::program_fusion`), and its program's stage record (`rec`: a
/// fused atom's, an atom's binds and tests, an aggregate's tests, a comparison's; none for a map or a witness).
#[derive(Clone)]
struct PlanPart {
    kind: Kind,
    step: usize,
    fused: usize,
    rec: Option<Rec>,
    /// A text part's form (`Kind::Text`), and whether it is one its step's part made besides (the device's stage of
    /// no step: a compared text's, made into a slot past the rule's), which counts no step.
    text: Option<TextPart>,
    besides: bool,
}

/// A part's stage record, as the device's stage's is written (`rowcode::encode_program`, `rowprog::plain_record`), its
/// part's program read where it lies (`class::record_prog`): made once with its rule's class.
struct Rec(Box<Record>);

// SAFETY: its pointers are null (its encoder writes none): it holds nothing another thread could see changed.
unsafe impl Send for Rec {}
// SAFETY: as `Send`'s; it is never written once made.
unsafe impl Sync for Rec {}

impl Clone for Rec {
    fn clone(&self) -> Self {
        // SAFETY: a record is plain integers and null pointers, nothing it owns: its bytes are another.
        Rec(Box::new(unsafe { core::ptr::read(&*self.0) }))
    }
}

impl std::fmt::Debug for Plan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.names()).finish()
    }
}

impl Plan {
    /// Its chain's parts' names, as the class catalogue names them.
    pub fn names(&self) -> Vec<&'static str> {
        self.parts.iter().map(|p| p.text.map_or(p.kind.name(), |t| t.name())).collect()
    }
}

/// The class of `j`'s steps, walked with a cut at the tail (`cut`: a walk that does not collect, `tail`) or not:
/// each step a part, its chain one a class is built of. `Err`: why it has none.
/// `j`'s chain of parts as the class catalogue names them (`plan`, walked without a cut), or why it has none: what a
/// device run of `j` must name its own (`class::shape_name`).
pub fn class_names(j: &JoinRule) -> std::result::Result<Vec<&'static str>, String> {
    plan_of(j, false).map(|p| p.names())
}

pub(super) fn plan(j: &JoinRule, cut: bool) -> std::result::Result<Plan, String> {
    // A witness keeps a binding once: a walk that collects makes a row of each of its tail's matches.
    // A witness keeps a binding once: a walk that collects makes a row of each of its tail's matches. A witness's
    // first atom probes by its keys: never a class's first part (a scan).
    let p = plan_of(j, cut).and_then(|p| match p.parts.iter().position(|p| p.kind == Kind::Witness) {
        Some(0) => Err("a witness first".to_owned()),
        Some(_) if !cut => Err("a witness, its rows collected".to_owned()),
        _ => Ok(p),
    });
    // A bound sum past 64 bits is held exact by the walk until a step or the head reads it (then an error): its
    // class's fold, which drops the binding and errs, is the walk's where the next reads it at once.
    let p = p.and_then(|p| {
        let held = p.parts.iter().find(|pp| {
            let Step::Scalar { kind, out, bind: true, .. } = &j.steps[pp.step] else { return false };
            let read_next = match j.steps.get(pp.step + 1) {
                Some(next) => next.observes(*out),
                None => j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == *out) || matches!(*t, Term::Cat(a, b) if a == *out || b == *out)),
            };
            *kind == crate::code_rule_dsl::logic::analysis::scalars::Kind::Sum && !read_next
        });
        match held {
            Some(_) => Err("a bound sum read past the next step".to_owned()),
            None => Ok(p),
        }
    });
    #[cfg(test)]
    if let Err(why) = &p && !why.starts_with(rerail_join_classes::class::UNBUILT) {
        PLANNED.lock().unwrap().insert(format!("unfit {why}"));
    }
    p
}

fn plan_of(j: &JoinRule, cut: bool) -> std::result::Result<Plan, String> {
    let n = j.steps.len();
    if n == 0 {
        return Err("no steps".to_owned());
    }
    if j.nslots > SLOTS {
        return Err(format!("{} slots past a class's {SLOTS}", j.nslots));
    }
    let cut_from = if cut { tail(j) } else { usize::MAX };
    let mut parts: Vec<PlanPart> = Vec::with_capacity(n);
    // The texts the steps hold and make, as the device's compile carries them (`class_text`).
    let mut tp = TextPlan::new(j);
    let mut i = 0;
    while i < n {
        let st = &j.steps[i];
        // The rest as one witness per binding, where the device's plan takes it (`witness_at`); not where an atom is
        // keyed by a made text, which the device compares as a text.
        let made_key = |s: &Step| matches!(s, Step::Atom { keys, .. } if keys.iter().any(|(_, k)| matches!(k, Key::Slot(x) if tp.is_text(*x))));
        if !j.steps[i..].iter().any(made_key) && super::residence::witness_at(j, i) {
            parts.push(PlanPart { kind: Kind::Witness, step: i, fused: n - i - 1, rec: None, text: None, besides: false });
            break;
        }
        // A text step, as the device's text stages of it (`TextPlan::step`): its parts, the last the one that counts
        // the step.
        let prev = parts.last().and_then(|p| p.text);
        let mut texts = Vec::new();
        if let Some(r) = tp.step(j, i, prev, &mut texts) {
            r?;
            let last = texts.len().saturating_sub(1);
            for (k, t) in texts.into_iter().enumerate() {
                parts.push(PlanPart { kind: Kind::Text, step: i, fused: 0, rec: None, text: Some(t), besides: k < last });
            }
            i += 1;
            continue;
        }
        // A text test's relation keyed by a symbol an input relation's column bound: the symbol's verdict
        // (`TextTest`), its rows never read.
        if let Step::Atom { src: Src::In(rel, _), neg, keys, binds, tests } = st
            && binds.is_empty()
            && tests.is_empty()
            && let [(0, Key::Slot(x))] = keys.as_slice()
            && tp.is_origin(*x)
            && j.bound(rel).view.as_ref().and_then(|v| v.src.text_matcher()).is_some()
        {
            let t = TextPart::Test { x: rerail_join_classes::text::Opnd::Sym(Val::Slot(*x)), want: !*neg, verdict: true, by: super::class_text::TestBy::Rel(i) };
            parts.push(PlanPart { kind: Kind::Text, step: i, fused: 0, rec: None, text: Some(t), besides: false });
            i += 1;
            continue;
        }
        let kind = match st {
            Step::Atom { src, neg, binds, keys, tests, .. } => {
                tp.atom(j, st)?;
                // A part's setup holds its step's record in place, as far as a stage record's fields go: binds (one
                // more a level's pairs'), tests, keys (and its range's ends and pairs' group), the columns read.
                if binds.len() > 15 || tests.len() > 8 || keys.len() + 3 > KEYS || binds.len() + 2 * tests.len() > SCAN_COLS {
                    return Err(format!("a step of {} binds, {} tests and {} keys, past a part's", binds.len(), tests.len(), keys.len()));
                }
                match src {
                    Src::Delta(_) | Src::Full(_) | Src::In(..) => {}
                    Src::FullMulti(..) if i > 0 => {}
                    Src::FullMulti(..) => return Err("a first step of a relation's orders by several key sets".to_owned()),
                }
                if i == 0 {
                    // A first step that binds nothing is a test (one row on, the walk's `exists`); one past the tail's
                    // first ends at its first row made.
                    if *neg || binds.is_empty() {
                        return Err("a first step that binds nothing".to_owned());
                    }
                    if cut_from == 0 {
                        return Err("a first step past the tail's first".to_owned());
                    }
                    Kind::Scan
                } else if *neg {
                    Kind::Anti
                } else if binds.is_empty() {
                    Kind::Semi
                } else if i >= cut_from {
                    // Past the tail's first step, the walk ends a step's loop at the first row made: the last step's
                    // is a semi-join. One before it, looping on until the rest holds, counts as no part does.
                    if i + 1 != n {
                        return Err("a joined step past the tail's first, not the last".to_owned());
                    }
                    Kind::Semi
                } else {
                    Kind::Probe
                }
            }
            // An aggregate, as the device's stage folds it: of keys (at most a record's), not first, unbounded
            // (decision 0511), a count, sum, least or most.
            Step::Scalar { keys, tests, kind, bound, .. } => {
                use crate::code_rule_dsl::logic::analysis::scalars::Kind as K;
                if i == 0 || keys.is_empty() || bound.is_some() || keys.len() + 3 > KEYS || tests.len() > 8 || !matches!(kind, K::Count | K::Sum | K::Min | K::Max) {
                    return Err(format!("a step {}", shape_token(st)));
                }
                Kind::Agg
            }
            Step::Eq { .. } | Step::Ne { .. } | Step::Lt { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } | Step::Let { .. } => {
                if i == 0 {
                    return Err("a first step not an atom".to_owned());
                }
                if mapped(st) { Kind::Map } else { Kind::Filter }
            }
            _ => return Err(format!("a step {}", shape_token(st))),
        };
        // An atom read through its view, as the device's stage reads it through its reader (`Run::bind_records`): a
        // view's (an axis's too), or the first step's by constants alone.
        let kind = match (kind, st) {
            (Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti, Step::Atom { src, keys, binds, .. }) if viewed(j, i, kind, src, keys, binds) => match kind {
                Kind::Scan => Kind::ViewScan,
                Kind::Probe => Kind::ViewJoin,
                Kind::Semi => Kind::ViewSemi,
                _ => Kind::ViewAnti,
            },
            _ => kind,
        };
        // A probe, semi- or anti-join by no keys (past the first step): the device's stage of it no class's part.
        if matches!(kind, Kind::Probe | Kind::Semi | Kind::Anti) && matches!(st, Step::Atom { keys, .. } if keys.is_empty()) {
            return Err("a probe of no keys".to_owned());
        }
        // A joined atom's filters after it, fused into its row program as the device's stage fuses them; every other
        // part's program a record too (its binds and tests, a comparison's operation), made once with its plan and
        // read where it lies (`class::record_prog`).
        let (fused, rec) = match (kind, st) {
            (Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin, Step::Atom { tests, .. }) if !tp.unfused(st) && let Some(f) = j.program_fusion(i) => {
                // SAFETY: a record is plain integers and null pointers: all zeros is one, of no keys, binds or tests.
                let mut d: Box<Record> = Box::new(unsafe { core::mem::zeroed() });
                rowcode::encode_program(&mut d, &f, rerail_ukl_rust::join_program::rec::RIGHT)?;
                rowcode::encode_binds(&mut d, &f, false);
                for (k, &(a, b)) in tests.iter().enumerate() {
                    d.test_a[k] = a as u32;
                    d.test_b[k] = b as u32;
                }
                d.ntests = tests.len() as u32;
                (f.steps, Some(Rec(d)))
            }
            (_, Step::Atom { binds, tests, .. }) if kind != Kind::Witness => {
                let exists = matches!(kind, Kind::Semi | Kind::Anti | Kind::ViewSemi | Kind::ViewAnti);
                let viewed = matches!(kind, Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti);
                if binds.iter().map(|b| b.0).chain(tests.iter().flat_map(|t| [t.0, t.1])).any(|c| c >= RCOLS) {
                    return Err(format!("a step of a column past a part's {RCOLS}"));
                }
                (0, Some(Rec(Box::new(plain_record(if exists { &[] } else { binds }, if viewed { &[] } else { tests })))))
            }
            (_, Step::Scalar { tests, col, .. }) => {
                if tests.iter().flat_map(|t| [t.0, t.1]).chain(*col).any(|c| c >= RCOLS) {
                    return Err(format!("a step of a column past a part's {RCOLS}"));
                }
                (0, Some(Rec(Box::new(plain_record(&[], tests)))))
            }
            (Kind::Filter, _) => {
                // The filters from here as the device's filter stage fuses them (`rowcode::fused`, a `let` after them
                // too): every slot bound so far a column of its own (`LEFT`).
                // Up to the first step that reads a held or made text (a text part's).
                let slots: Vec<(usize, usize)> = (0..j.nslots).filter(|&x| !tp.deferred.contains_key(&x) && j.steps[..i].iter().any(|b| super::residence::binds_slot(b, x))).map(|x| (x, x)).collect();
                let stop = (i..n).find(|&k| (0..tp.extra).any(|x| tp.is_text(x) && j.steps[k].mentions(x))).unwrap_or(n);
                let f = rowcode::fused(&slots, &j.steps[i..stop], false, &[]).filter(|f| f.steps >= 1).ok_or_else(|| format!("a step {} of no row program", shape_token(st)))?;
                // SAFETY: a record is plain integers and null pointers: all zeros is one, of no keys, binds or tests.
                let mut d: Box<Record> = Box::new(unsafe { core::mem::zeroed() });
                rowcode::encode_program(&mut d, &f, rerail_ukl_rust::join_program::rec::LEFT)?;
                rowcode::encode_binds(&mut d, &f, true);
                (f.steps - 1, Some(Rec(d)))
            }
            (Kind::Map, _) => {
                // Consecutive binds of slots, one map as the device's (each reading the slots as those before it left
                // them), a record's binds at most.
                let more = j.steps[i + 1..].iter().take(rerail_ukl_rust::join_program::rec::MAX_BINDS - 1).take_while(|s| mapped(s)).count();
                (more, None)
            }
            _ => (0, None),
        };
        match kind {
            Kind::Map => {
                for m in &j.steps[i..=i + fused] {
                    tp.map(m)?;
                }
            }
            Kind::Agg | Kind::Filter => tp.bound_by(j, i, i + fused),
            _ => {}
        }
        parts.push(PlanPart { kind, step: i, fused, rec, text: None, besides: false });
        i += 1 + fused;
    }
    // A part a stage: as many as the device's run holds (`class::each_spec`).
    if parts.len() + 1 > STEPS_MOST {
        return Err(format!("{} parts, past a class's {}", parts.len(), STEPS_MOST - 1));
    }
    // A slot past the chunk's columns.
    let past = |s: usize| s >= SLOTS;
    if j.out.iter().any(|t| match *t { Term::Slot(s) => past(s), Term::Cat(a, b) => past(a) || past(b), Term::Const(_) => false }) {
        return Err("a head slot past a class's".to_owned());
    }
    // A head `cat`, made after the steps into a slot of its own, as the device's (a stage of no step).
    let mut head_cats = Vec::new();
    for (c, t) in j.out.iter().enumerate() {
        let to = tp.extra;
        let made = match *t {
            _ if let Some(m) = tp.head_text(j, c, to) => m?,
            Term::Cat(a, b) => tp.head_cat(a, b, to)?,
            _ => continue,
        };
        tp.extra += 1;
        parts.push(PlanPart { kind: Kind::Text, step: n - 1, fused: 0, rec: None, text: Some(made), besides: true });
        head_cats.push((c, to));
    }
    if tp.extra > SLOTS {
        return Err(format!("{} slots with its texts', past a class's {SLOTS}", tp.extra));
    }
    // A substring is read by the test after it alone (`SubText`).
    for (k, p) in parts.iter().enumerate() {
        if let Some(TextPart::Sub { to, .. }) = p.text
            && !matches!(parts.get(k + 1).and_then(|q| q.text), Some(TextPart::Is { range, made: false, .. }) if range == to)
        {
            return Err("a substring read otherwise than by the text test after it".to_owned());
        }
    }
    let plan = Plan { parts, head_cats, slots: tp.extra };
    let names = plan.names();
    #[cfg(test)]
    PLANNED.lock().unwrap().insert(if rerail_join_classes::class::built(&names) { names.join(",") } else { format!("unbuilt {}", names.join(",")) });
    if !rerail_join_classes::class::built(&names) {
        return Err(format!("{}{}", rerail_join_classes::class::UNBUILT, names.join(",")));
    }
    Ok(plan)
}

/// Whether step `i`'s atom (its part `kind`, its source `src`, keys `keys` and binds `binds`) is read through its
/// view, as the device's stage reads it (`Run::bind_records`): its relation read through its view's reader
/// (`residence`, the device's own choice; an axis's walk is one), or the first step's, a join, by constants alone
/// (`class::first_by_consts`).
fn viewed(j: &JoinRule, i: usize, kind: Kind, src: &Src, keys: &[(usize, Key)], binds: &[(usize, usize)]) -> bool {
    let first_by_consts = i == 0 && kind == Kind::Scan && !binds.is_empty() && !keys.is_empty() && keys.iter().all(|k| matches!(k.1, Key::Const(_)));
    first_by_consts
        || match src {
            Src::In(rel, _) => {
                let cols: Few<usize, KEYS> = keys.iter().map(|&(c, _)| c).collect();
                super::residence::through_view(j.bound(rel), &cols, true)
            }
            _ => false,
        }
}

/// A test's rules' chains, as planned (those of no class built named so).
#[cfg(test)]
pub(super) static PLANNED: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());

/// Whether `st` is a map's (a bind of a slot to a slot's value, or its document's: the device's map stage).
fn mapped(st: &Step) -> bool {
    matches!(st, Step::Let { .. } | Step::DocOf { bind: true, .. })
}

/// A map's binds: each of its steps' (`mapped`), its value read as a part reads it, its slot.
fn map_binds(steps: &[Step], bound: &[(usize, i64)]) -> Few<(Read, usize), 16> {
    let read = |k: Key, doc: bool| Read { src: match val(k, bound) { Val::Slot(s) => From::Slot(s), Val::Const(c) => From::Const(c) }, doc };
    steps
        .iter()
        .map(|st| match *st {
            Step::Let { a, b } => (read(b, false), a),
            Step::DocOf { out, n, .. } => (read(n, true), out),
            _ => unreachable!("a map's step (`mapped`)"),
        })
        .collect()
}

/// A key's value as a part reads it: a slot's (a preset one's value), or a constant.
fn val(k: Key, preset: &[(usize, i64)]) -> Val {
    match k {
        Key::Const(c) => Val::Const(c),
        Key::Slot(s) => match preset.iter().find(|p| p.0 == s) {
            Some(&(_, v)) => Val::Const(v),
            None => Val::Slot(s),
        },
    }
}

/// A part's row program: its plan's record (`PlanPart::rec`) read where it lies, its relation's columns after its
/// keys' (`keyed`), each slot `pre` presets read as its value.
fn prog_of<'r>(r: &'r Rec, keyed: &[usize], pre: &'r Preset) -> (Few<usize, SCAN_COLS>, RowProg<'r>) {
    let (cols, p) = rerail_join_classes::class::record_prog(&r.0, keyed).expect("a part's record, as its plan checked it");
    (cols, p.with_preset(pre))
}

/// Whether each rule's class fit is printed (`RERAIL_CLASS_FIT=1`).
fn fit_trace() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_CLASS_FIT").is_some())
}

/// A rule with a class that a call gave to the walk, printed once a rule and reason (`RERAIL_CLASS_FIT=1`).
fn refused(j: &JoinRule, why: &'static str) {
    if !fit_trace() {
        return;
    }
    static SEEN: std::sync::Mutex<Vec<(usize, &'static str)>> = std::sync::Mutex::new(Vec::new());
    let key = (std::ptr::from_ref(j) as usize, why);
    let mut seen = SEEN.lock().unwrap();
    if !seen.contains(&key) {
        seen.push(key);
        eprintln!("class fit: {}: WALKED at this call: {why}", super::shape_key(j));
    }
}

/// What a class run of a join returned: its head rows, and whether it ran (`None`: the walk goes on).
pub(super) type Ran = Option<Result<u64>>;

/// The join `j` by its class, where it has one and the entry is one a class takes: the walk's arguments, its head
/// rows made (`None`: the walk runs it).
#[allow(clippy::too_many_arguments)]
pub(super) fn run(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: &mut Option<&mut Vector<i64>>,
                  paired: Option<&level::Paired>, each: &mut Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limit: &mut Option<Limit>, limited: &mut Option<&mut Limited>) -> Ran {
    let m = mode();
    if m == Mode::Off {
        return None;
    }
    // A level's pairs, where the walk reads them: its first two steps inputs' atoms, not for each value.
    let paired = paired.filter(|_| each.is_none() && matches!((j.steps.first(), j.steps.get(1)), (Some(Step::Atom { src: Src::In(..), .. }), Some(Step::Atom { src: Src::In(..), .. }))));
    let cut = collect.is_none();
    let plan = match j.class[usize::from(cut)].get_or_init(|| {
        let p = plan(j, cut);
        // `RERAIL_CLASS_FIT=1`: each rule's class or why it has none, once, as its plan is made (the rule alone
        // decides it).
        if fit_trace() {
            eprintln!("class fit: {} [{}]: {}", super::shape_key(j), if cut { "cut" } else { "collect" }, p.as_ref().map_or_else(|why| format!("NONE: {why}"), |_| "class".to_owned()));
        }
        p
    }) {
        Ok(p) => p,
        Err(why) => {
            if crate::code_rule_dsl::prof::on() {
                crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class unfit: {why}"), 1);
            }
            return None;
        }
    };
    // A text part that reads a slot by its place, the slot preset: the walk's (a part's chunk holds no preset slot).
    let ys = each.as_ref().map_or(&[][..], |e| e.0);
    if plan.parts.iter().filter_map(|p| p.text).flat_map(|t| t.placed()).flatten().any(|x| preset.iter().any(|p| p.0 == x) || ys.contains(&x)) {
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class unfit: a text part of a preset slot"), 1);
        }
        refused(j, "a text part of a preset slot");
        return None;
    }
    // The pairs' second step a probe (the walk takes each pair on, none ending its loop), and a slot for the left
    // row's place (`PAIR`).
    if paired.is_some() && (plan.parts.get(1).is_none_or(|p| p.kind != Kind::Probe || p.step != 1) || plan.slots >= SLOTS) {
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class unfit: a level's pairs, the second step no probe"), 1);
        }
        refused(j, "a level's pairs, the second step no probe");
        return None;
    }
    // Rows restricted at a step past the first (a cut's, read where another order reads them) are the walk's.
    if limit.as_ref().and_then(|l| l.only.as_ref()).is_some_and(|o| o.0 != 0) {
        refused(j, "rows restricted at a step past the first");
        return None;
    }
    // The walk's screen (decision 0488, `join_filter`), chosen as the walk chooses it: a screen of the first step's
    // rows (`Screening::select`) is the class's too; one asked a binding at a time (a negated probe's, or past a first
    // step with a key) is the walk's, its statistics with it.
    let screen = if limit.is_none() && each.is_none() && paired.is_none() && preset.is_empty() { join_filter::JoinFilter::choose(j, store) } else { None };
    if let Some(f) = &screen
        && (f.scan_col().is_none() || !matches!(&j.steps[0], Step::Atom { keys, .. } if keys.is_empty()))
    {
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class unfit: a screen asked a binding at a time"), 1);
        }
        refused(j, "a screen asked a binding at a time");
        return None;
    }
    if m == Mode::Check {
        return check(j, plan, head, store, syms, fresh, preset, collect, paired, each, limit.take(), limited, screen.as_ref());
    }
    let limit = limit.take();
    Some(run_class(j, plan, head, store, syms, fresh, preset, collect.as_deref_mut(), paired, each, limit, limited, screen.as_ref(), None))
}

/// Each probe's keys and each comparison's sides as `bound` holds the slots it presets (a value of `each`).
fn patch<'r>(parts: &mut [Part<'r, SetfixSite>], plan: &'r Plan, j: &'r JoinRule, texts: &'r WalkTexts<'r>, bound: &[(usize, i64)], pre: &Preset) {
    for &(x, v) in bound {
        pre.set(x, Some(v));
    }
    for (part, pp) in parts.iter_mut().zip(&plan.parts) {
        let st = &j.steps[pp.step];
        if let Some(t) = &pp.text {
            *part = t.part(j, texts, bound);
            continue;
        }
        match (part, st) {
            (Part::Agg(a), Step::Scalar { keys, .. }) => {
                for (x, y) in a.probe.keys.iter_mut().zip(&probe_keys(keys, None, bound)) {
                    x.0 = y.0;
                }
            }
            (Part::Probe(s) | Part::Semi(s) | Part::Anti(s), Step::Atom { keys, .. }) => {
                let keys = probe_keys(keys, s.order.range, bound);
                for (x, y) in s.keys.iter_mut().zip(&keys) {
                    x.0 = y.0;
                }
            }
            (Part::ViewJoin(v) | Part::ViewSemi(v) | Part::ViewAnti(v), Step::Atom { keys, .. }) => {
                let range = v.reader().order.and_then(|o| o.range);
                for (x, y) in v.keys_mut().iter_mut().zip(probe_keys(keys, range, bound).iter()) {
                    *x = y.0;
                }
            }
            (Part::Witness(w), Step::Atom { keys, binds, .. }) => {
                let range = j.ranges.get(pp.step).copied().flatten();
                for (x, y) in w.keys_mut().iter_mut().zip(probe_keys(keys, range, bound).iter()) {
                    *x = y.0;
                }
                w.set_probe_keys(|m| witness_keys(j, pp.step, binds, pp.step + 1 + m, bound));
            }
            (Part::Map(m), _) => m.binds = map_binds(&j.steps[pp.step..=pp.step + pp.fused], bound),
            _ => {}
        }
    }
}

/// `run`, its counts (in and out per step) into `counts_into` where given (a check's), else into the join's.
#[allow(clippy::too_many_arguments)]
fn run_class(j: &JoinRule, plan: &Plan, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>,
             paired: Option<&level::Paired>, each: &mut Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limit: Option<Limit>, limited: &mut Option<&mut Limited>,
             screen: Option<&join_filter::JoinFilter>, counts_into: Option<&mut Vec<[u64; 2]>>) -> Result<u64> {
    let uncollected = collect.is_none();
    let mut screening = join_filter::Screening::default();
    let t0 = crate::code_rule_dsl::prof::on().then(Instant::now);
    let nsteps = j.steps.len();
    let Step::Atom { src: src0, keys: keys0, binds: binds0, .. } = &j.steps[0] else { unreachable!("a class's first step is an atom") };
    let (budget, only) = match limit {
        Some(l) => (l.budget, l.only.map(|o| o.1)),
        None => (u64::MAX, None),
    };

    let syms: *mut Interner = syms;
    // The rule's texts, as its text parts read and make them: through the walk's interner (the sink's too), its
    // nodes' texts through its binding of the long-text nodes.
    let nodes = j.steps.iter().find_map(|st| match st {
        Step::Func { name, texts, .. } if *name == "rr_node_text_any" => texts.as_ref().map(|h| &**j.bound(h)),
        _ => None,
    });
    let interned: Few<usize, 8> = plan.head_cats.iter().map(|c| c.1).collect();
    let texts = WalkTexts::new(j, syms, nodes, &interned);
    let sink = Sink {
        j,
        cats: &plan.head_cats,
        head,
        store,
        cap: super::super::width::Limits::here().cap,
        out: RefCell::new(Out { syms, fresh, collect: collect.map(|c| c as *mut Vector<i64>), n: 0, error: None, row: Vector::new(), rows: Vector::new(), preset: preset.to_vec(), terms: Vec::new() }),
    };
    // The bindings' slots: the caller's preset, then each value of `each` in turn (into the same collect vector).
    let mut each = each.take();
    let ys: Vec<usize> = each.as_ref().map_or_else(Vec::new, |e| e.0.to_vec());
    let mut vals = vec![0i64; ys.len()];
    let mut bound: Vec<(usize, i64)> = preset.to_vec();
    bound.extend(ys.iter().map(|&y| (y, 0)));
    let (rows0, cands0) = candidates_of_src(j, src0, store);
    // The slots preset (the caller's, then each value of `each`), read by the parts' programs where they are.
    let pre = Preset::default();
    for &(x, v) in &bound {
        pre.set(x, Some(v));
    }
    fn rec(pp: &PlanPart) -> &Rec {
        pp.rec.as_ref().expect("a part's record (its plan's)")
    }
    // The parts, set up once: a binding's values put into their keys and comparisons as each binding comes
    // (`patch`), the first step's rows each window's.
    // Whether a repeat of a binding makes nothing new: the head a set, and no step that folds or counts the rows it
    // reads (an aggregate's, a string join's), no rows collected for a caller.
    let sets_only = uncollected && store.rels.get(head).is_some_and(|r| r.lat.is_none()) && paired.is_none()
        && !j.steps.iter().any(|st| matches!(st, Step::Scalar { .. } | Step::StrJoin { .. }));
    let orders: Vec<Option<Order<'_>>> = j
        .steps
        .iter()
        .enumerate()
        .map(|(i, st)| match st {
            // An aggregate's probe: no range (the walk's fold reads every match).
            Step::Scalar { src, keys, .. } if i > 0 => Some(Order { j, src, store, keys, range: None, state: RefCell::new((LastProbe::for_steps(1).pop().flatten().expect("a probe state"), [0; runs::HINTS])), tests: &[], test_only: false, exact: 0, fast: Fast::No, fast_hint: Cell::new(0), pairs: None, repeat: Few::new(), reads: 0 }),
            Step::Atom { src, keys, binds, tests, neg } if i > 0 => {
                let pairs = i == 1 && paired.is_some();
                let range = if pairs { None } else { j.ranges.get(i).copied().flatten() };
                // As the walk asks it (`run_join_in_each_unframed`'s atom): a test of its keys alone, and the columns
                // its probe matches exactly. Not a membership's (every key column, where the walk streams the test,
                // `need` 0): the probe here reads its candidates (`candidates`, not streamed), a view's found by its
                // lead alone.
                let plain = j.fused_at(i).is_none() && range.is_none() && !pairs;
                let test_only = plain && (*neg || binds.is_empty());
                let exact = if keys.is_empty() || pairs { 0 } else { cands::exact_cols(j, src, false) };
                // The step's read, whatever the walk fuses after it (the class runs those filters as its own parts).
                let fast = if range.is_none() && !pairs { Order::fast_of(j, src, keys) } else { Fast::No };
                let mut repeat = Few::new();
                // A bound column is read where a later step or the head reads its slot (`_`'s slot none reads).
                let used = |x: usize| j.steps[i + 1..].iter().any(|t| t.mentions(x)) || j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x) || matches!(*t, Term::Cat(a, b) if a == x || b == x));
                let read_binds = || binds.iter().filter(|b| used(b.1)).map(|b| b.0);
                let reads = keys.iter().map(|k| k.0).chain(read_binds()).chain(tests.iter().flat_map(|t| [t.0, t.1])).fold(0u64, |m, c| m | 1 << c);
                // A filter the walk fuses after the step is a part of the class's own, reading slots (`used` counts it).
                if range.is_none() && !pairs && !binds.is_empty() && !*neg && sets_only {
                    for c in read_binds().chain(tests.iter().flat_map(|t| [t.0, t.1])) {
                        if !repeat.contains(&c) && !keys.iter().any(|k| k.0 == c) && repeat.len() < KEYS {
                            repeat.push(c);
                        }
                    }
                }
                if fit_trace() {
                    eprintln!("class fit: {} step {i}: repeat columns {:?}, read {reads:#b} (plain {plain}, test only {test_only}, sets only {sets_only}), binds {binds:?}, keys {:?}", super::shape_key(j), &repeat[..], keys.iter().map(|k| k.0).collect::<Vec<_>>());
                }
                Some(Order { j, src, store, keys, range, state: RefCell::new((LastProbe::for_steps(1).pop().flatten().expect("a probe state"), [0; runs::HINTS])), tests, test_only, exact, fast, fast_hint: Cell::new(0), pairs: pairs.then(Default::default), repeat, reads })
            }
            _ => None,
        })
        .collect();
    // Each part set up straight into its place on this call's stack (a part is a kilobyte or so: `collect` would
    // return the whole room by value).
    let mut parts: Few<Part<'_, SetfixSite>, STEPS_MOST> = Few::new();
    for pp in &plan.parts {
        parts.push({
            let (i, st, k) = (pp.step, &j.steps[pp.step], pp.kind);
            match (st, k) {
                (_, Kind::Text) => pp.text.as_ref().expect("a text part's form").part(j, &texts, &bound),
                (Step::Atom { .. }, Kind::Scan) => {
                    let (mut cols, mut p) = prog_of(rec(pp), &[], &pre);
                    if paired.is_some() {
                        // The left row's place, a column of its own (`PAIR`), into the slot past the rule's.
                        cols.push(PAIR);
                        p = p.with_extra(cols.len() - 1, j.nslots);
                    }
                    Part::Scan(ScanSetup::new(Held::of(rows0), &cols, p))
                }
                (Step::Atom { src, keys, tests, .. }, Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti) => {
                    let first = k == Kind::ViewScan;
                    let o = if first { None } else { orders[i].as_ref() };
                    let (rows, _) = if first { (rows0, cands0.clone()) } else { candidates_of_src(j, src, store) };
                    let vkeys: Few<Val, 8> = match o {
                        Some(o) => probe_keys(keys, o.range, &bound).iter().map(|k| k.0).collect(),
                        None => Few::new(),
                    };
                    let (cols, p) = prog_of(rec(pp), &[], &pre);
                    let reader = SetfixView { rows, held: Cell::new(Held::of(rows0)), order: o, cols: keys.iter().map(|&(c, _)| c).collect(), tests };
                    let v = ViewSetup::of(reader, &vkeys, &cols, p, &(0..SLOTS).collect::<Few<usize, SLOTS>>());
                    match k {
                        Kind::ViewScan => Part::ViewScan(v),
                        Kind::ViewJoin => Part::ViewJoin(v),
                        Kind::ViewSemi => Part::ViewSemi(v),
                        _ => Part::ViewAnti(v),
                    }
                }
                (Step::Atom { src, keys, binds, tests, .. }, Kind::Witness) => {
                    let view = |m: usize| {
                        let Step::Atom { src, keys, tests, .. } = &j.steps[m] else { unreachable!("a witness's atoms (`witness_at`)") };
                        let o = orders[m].as_ref();
                        SetfixView { rows: candidates_of_src(j, src, store).0, held: Cell::new(Held::of(rows0)), order: o, cols: keys.iter().map(|&(c, _)| c).collect(), tests }
                    };
                    let range = orders[i].as_ref().and_then(|o| o.range);
                    let vkeys: Few<Val, 8> = probe_keys(keys, range, &bound).iter().map(|k| k.0).collect();
                    let _ = (src, tests);
                    let probes = (i + 1..nsteps).map(|m| (view(m), witness_keys(j, i, binds, m, &bound), matches!(j.steps[m], Step::Atom { neg: true, .. })));
                    Part::Witness(WitnessSetup::of(view(i), &vkeys, probes.collect::<Vec<_>>()))
                }
                (Step::Atom { src, keys, .. }, _) => {
                    let o = orders[i].as_ref().expect("an atom's order");
                    let (rows, _) = candidates_of_src(j, src, store);
                    let mut keys = probe_keys(keys, o.range, &bound);
                    if o.pairs.is_some() {
                        keys.push((Val::Slot(j.nslots), END));
                    }
                    let (cols, p) = prog_of(rec(pp), &keyed(&keys), &pre);
                    let s = ProbeSetup::new(Held::of(rows), o, &keys, &cols, p);
                    match k {
                        Kind::Probe => Part::Probe(s),
                        Kind::Semi => Part::Semi(s),
                        _ => Part::Anti(s),
                    }
                }
                (Step::Scalar { src, keys, col, kind, out, bind, .. }, Kind::Agg) => {
                    use crate::code_rule_dsl::logic::analysis::scalars::Kind as K;
                    let o = orders[i].as_ref().expect("an aggregate's order");
                    let keys = probe_keys(keys, None, &bound);
                    let (mut cols, p) = prog_of(rec(pp), &keyed(&keys), &pre);
                    // The folded column, read after the keys' and the tests' (`ProbeSetup::at`).
                    let col = col.map(|c| {
                        keys.len()
                            + cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                                cols.push(c);
                                cols.len() - 1
                            })
                    });
                    let kind = match kind {
                        K::Count => 0,
                        K::Sum => 1,
                        K::Min => 2,
                        _ => 3,
                    };
                    Part::Agg(AggSetup { probe: ProbeSetup::new(Held::of(candidates_of_src(j, src, store).0), o, &keys, &cols, p), kind, col, bind: *bind, slot: *out, over: Default::default() })
                }
                (_, Kind::Filter) => Part::Filter(FilterSetup::new(prog_of(rec(pp), &[], &pre).1)),
                // `a = b`: the slot set to the value, every row (the walk's `Let`).
                (_, Kind::Map) => Part::Map(MapSetup { binds: map_binds(&j.steps[pp.step..=pp.step + pp.fused], &bound) }),
                _ => unreachable!("a planned step"),
            }
        });
    }
    // Each fused part's passed counts so far (`Part::passed`, a run's): its steps' rows out are their growth.
    let mut seen: Vec<Few<u64, { rerail_join_classes::parts::PASSED }>> = vec![Few::new(); plan.parts.len()];
    let emit = EmitSetup::<'_, SetfixSite> { slots: Few::new(), out: &sink };
    // Profiled: each part's CPU into the join's (`JoinRule::step_ns`), as the walk's clock charges its steps.
    let clock = Timed(StepClock::start(j, store.rels.get(head).map_or("", |r| &*r.table)).map(RefCell::new));
    let of = RowsOf::of(j, src0);
    let mut work = 0u64;
    let mut walk_counts = vec![[0u64; 2]; nsteps];
    let mut stop = false;
    let mut total = 0u64;
    let mut left: Option<Vec<u32>> = None;
    // The first step's rows where they are a list (its key's candidates, a cut's rows left): this call's scratch.
    let mut ids: Vector<u32> = Vector::new();
    let mut hints = [0u32; runs::HINTS];
    let mut last = LastProbe::for_steps(1).pop().flatten().expect("a probe state");
    if let Some(p) = paired {
        run_pairs(p, plan, &mut parts, &mut seen, orders[1].as_ref().expect("the pairs' second step"), rows0, &clock, &emit, &sink, &mut walk_counts, &mut work);
    }
    while paired.is_none() {
        if let Some((_, next)) = &mut each {
            // SAFETY: the collect vector `collect` holds, borrowed for this call; nothing else reads it meanwhile.
            let out = unsafe { &mut *sink.out.borrow().collect.expect("a join run for each value collects") };
            if !next(out, &mut vals) {
                break;
            }
            out.clear();
            for (b, &v) in bound[preset.len()..].iter_mut().zip(&vals) {
                b.1 = v;
            }
            sink.out.borrow_mut().preset.clone_from(&bound);
            patch(&mut parts, plan, j, &texts, &bound, &pre);
        }
        walk_counts[0][0] += 1;
        work += 1;
        // The first step's rows: its range where its key is none, else its key's candidates (a constant's, or the
        // binding's); a cut's rows left, those alone, in the order the cut left them.
        // Its rows as the walk's first step reads them (`cands::candidates`): its range read where an order (or the
        // input's own order) reads it, its key's candidates.
        let mut key = [0i64; KEYS];
        for (k, &(_, v)) in key.iter_mut().zip(keys0.iter()) {
            *k = match val(v, &bound) { Val::Const(c) => c, Val::Slot(s) => unreachable!("slot {s} of a first step's key unbound") };
        }
        let key = &key[..keys0.len()];
        let within: Within = j.ranges.first().copied().flatten().and_then(|r| {
            let mut slots = [0i64; SLOTS];
            for &(s, v) in &bound {
                if s < SLOTS {
                    slots[s] = v;
                }
            }
            r.within(&slots, j.cells.as_deref())
        });
        let (rows, found) = if keys0.is_empty() && within.is_none() { (rows0, cands0.clone()) } else { cands::candidates(j, src0, store, key, keys0, &mut hints, &mut last, u64::MAX, within, false) };
        // A range read as the walk's first step reads it: in the next step's key order (`scan_order`), so that the
        // next step's probes come sorted, each from where the last ended; a cut's rows left (`only`'s order) put in
        // that order too, where they are not in it already. A delta's rows are then those `only` holds.
        let range = match found { Cands::Range(lo, hi) if keys0.is_empty() => Some((lo, hi)), _ => None };
        let left_order = only.as_ref().and_then(|o| o.order.as_deref());
        let ordered: Option<Vector<u32>> = match (range, left_order) {
            (Some((lo, hi)), Some(order)) => {
                let inside: Vector<u32> = order.iter().copied().filter(|id| (lo..hi).contains(id)).collect();
                Some(super::scan_order(j, store, 0, rows, &found, binds0, Some(&inside), None).unwrap_or(inside))
            }
            (Some(_), None) => super::scan_order(j, store, 0, rows, &found, binds0, None, None),
            _ => None,
        };
        let listed = ordered.is_some() || !keys0.is_empty() || only.is_some() || screen.is_some() || range.is_none();
        let (lo, n) = match (range, listed) {
            (Some((lo, hi)), false) => (lo, hi - lo),
            _ => (0, 0),
        };
        if listed {
            ids.clear();
            let keep = |id: u32| !rows.dead(id) && only.as_ref().is_none_or(|o| o.has(id)) && keys0.iter().zip(key).all(|(&(c, _), &v)| value(rows, id, c) == v);
            match &ordered {
                Some(order) => ids.extend(order.iter().copied().filter(|&id| keep(id))),
                None => {
                    found.any(|id| {
                        if keep(id) {
                            ids.push(id);
                        }
                        false
                    });
                }
            }
            // Screened (the walk's `Screening::select`): the rows whose key the screened step's filter may hold.
            if let Some(c) = screen.and_then(join_filter::JoinFilter::scan_col) {
                let f = screen.expect("a screen");
                let kept = screening.select(f, ids.iter().copied(), |id| value(rows, id, c));
                ids.clear();
                ids.extend_from_slice(&kept);
            }
        }
        let (lo, n) = if listed { (0, ids.len() as u32) } else { (lo, n) };
        total += u64::from(n);
        // A window of first-step rows at a time under a budget (each a chunk), else all at once.
        let window = if budget == u64::MAX { n.max(1) } else { CHUNK as u32 };
        let mut at = 0u32;
        while at < n {
            let w = (n - at).min(window);
            // The rows the first step's read gave (a view's probe may give its source's).
            let window = if listed { Held { rows, lo: 0, n: w, ids: Some((ids[at as usize..].as_ptr(), w)), pairs: false, _rows: core::marker::PhantomData } } else { Held { rows, lo: lo + at, n: w, ids: None, pairs: false, _rows: core::marker::PhantomData } };
            match &mut parts[0] {
                Part::Scan(s) => s.rel = window,
                Part::ViewScan(v) => v.reader().held.set(window),
                _ => unreachable!("a class's first part a scan"),
            }
            let counts: [Cell<u64>; STEPS_MOST] = Default::default();
            if !rerail_join_classes::classes::run(&parts, &counts, &clock, &emit) {
                unreachable!("a planned chain's class is built");
            }
            work += step_counts(plan, &parts, &counts, &mut seen, &mut walk_counts);
            at += w;
            // A sum past 64 bits: the walk's error, where its binding is read (`plan`).
            if parts.iter().any(|p| matches!(p, Part::Agg(a) if a.over.get())) {
                let mut o = sink.out.borrow_mut();
                o.error.get_or_insert_with(|| super::super::aggregation::sum_value(i128::from(i64::MAX) + 1).expect_err("a sum past 64 bits"));
            }
            if sink.out.borrow().error.is_some() {
                stop = true;
                break;
            }
            if work > budget && at < n {
                stop = true;
                left = Some(if listed { ids[at as usize..].to_vec() } else { (lo + at..lo + n).collect() });
                break;
            }
        }
        if each.is_none() || stop {
            break;
        }
    }
    drop(parts);
    if let Some(f) = screen {
        f.record(&screening);
    }
    if let Some(c) = clock.0 {
        c.into_inner().end(j);
    }
    match counts_into {
        Some(c) => *c = walk_counts,
        None => {
            for (c, w) in j.counts.iter().zip(&walk_counts) {
                c[0].add(w[0]);
                c[1].add(w[1]);
            }
        }
    }
    if budget != u64::MAX {
        let left = left.map(|l| Some(Rows0::left(of, &l)));
        let done = match &left {
            Some(Some(l)) => total - l.n.min(total),
            _ => total,
        };
        if let Some(l) = limited {
            l.spent = Some(Spent { work, left, done, led: true });
        }
    }
    let out = sink.out.into_inner();
    if let Some(t) = t0 {
        use crate::code_rule_dsl::prof::count_named_args as c;
        c(format_args!("setfix.class: calls"), 1);
        c(format_args!("setfix.class: us"), t.elapsed().as_micros() as usize);
        c(format_args!("setfix.class: steps entered"), work as usize);
        c(format_args!("setfix.class: head rows"), out.n as usize);
    }
    match out.error {
        Some(e) => Err(e),
        None => Ok(out.n),
    }
}

/// The walk's clock (`StepClock`) as a class's (`Clock`): the class's places are the walk's (its steps, then the
/// head's rows made).
struct Timed(Option<RefCell<Box<StepClock>>>);

impl rerail_join_classes::parts::Clock for Timed {
    #[inline(always)]
    fn to(&self, k: usize) -> usize {
        self.0.as_ref().map_or(0, |c| c.borrow_mut().to(k))
    }
}

/// A run's rows out of each part (`counts`, a call of the class) as the walk's steps' counts (in and out), into
/// `walk_counts`: a part's its step's, a fused part's each of its steps' (its passed counts, as the device's stage
/// counts them: the matches, then each fused step's, `seen` the counts so far); the steps entered, the work.
fn step_counts(plan: &Plan, parts: &[Part<'_, SetfixSite>], counts: &[Cell<u64>; STEPS_MOST], seen: &mut [Few<u64, { rerail_join_classes::parts::PASSED }>], walk_counts: &mut [[u64; 2]]) -> u64 {
    let nsteps = walk_counts.len();
    let mut work = 0;
    let mut add = |at: usize, c: u64| {
        walk_counts[at][1] += c;
        if at + 1 < nsteps {
            walk_counts[at + 1][0] += c;
        }
        work += c;
    };
    for (k, pp) in plan.parts.iter().enumerate() {
        // A part made besides its step's (a compared text's, a head's `cat`): no step's.
        if pp.besides {
            continue;
        }
        if pp.fused == 0 || pp.kind == Kind::Map {
            // A map passes every row: each of its steps' rows out are the part's.
            for m in 0..=pp.fused {
                add(pp.step + m, counts[k].get());
            }
            continue;
        }
        // A fused atom's counters are its matches, then each filter's passed; a filter part's, its rows in, then each
        // of its steps' passed.
        let from = usize::from(pp.kind == Kind::Filter);
        let now = parts[k].passed();
        let was = &seen[k];
        for m in 0..=pp.fused {
            add(pp.step + m, now.get(from + m).copied().unwrap_or(0) - was.get(from + m).copied().unwrap_or(0));
        }
        seen[k] = now;
    }
    work
}

/// A witness's probe's keys (step `m`'s, of a witness at step `i` whose first atom binds `binds`), as its stage's
/// record holds them (`witness_stage`): a constant, or a slot `bound` presets, as its value; a slot bound before `i`
/// as its slot; one the first atom binds as its candidate's column; then its range's ends bound by slots (as the
/// walk's probe reads them, `Order::range`).
fn witness_keys(j: &JoinRule, i: usize, binds: &[(usize, usize)], m: usize, bound: &[(usize, i64)]) -> Few<WKey, 8> {
    let Step::Atom { keys, .. } = &j.steps[m] else { unreachable!("a witness's atoms") };
    let key = |k: Key| match val(k, bound) {
        Val::Const(v) => WKey::Const(v),
        Val::Slot(s) if j.steps[..i].iter().any(|st| super::residence::binds_slot(st, s)) => WKey::Slot(s),
        Val::Slot(s) => WKey::Col(binds.iter().find(|&&(_, x)| x == s).expect("a witness's key bound before it or by its first atom (`witness_at`)").0 as u32),
    };
    let ends = j.ranges.get(m).copied().flatten().into_iter().flat_map(|r| [r.lo, r.hi]).flatten().filter(|e| matches!(e.0, Key::Slot(_))).map(|e| e.0);
    keys.iter().map(|&(_, k)| k).chain(ends).map(key).collect()
}

/// A probe's keys' relation columns, in order (a fused part's program reads its columns after them).
fn keyed(keys: &[(Val, usize)]) -> Few<usize, KEYS> {
    keys.iter().map(|&(_, c)| c).collect()
}

#[allow(clippy::too_many_arguments)]
fn run_pairs<'a>(p: &level::Paired, plan: &Plan, parts: &mut [Part<'a, SetfixSite>], seen: &mut [Few<u64, { rerail_join_classes::parts::PASSED }>], o: &Order<'_>, rows0: Rows<'a>, clock: &Timed, emit: &EmitSetup<'_, SetfixSite>, sink: &Sink<'_>,
                 walk_counts: &mut [[u64; 2]], work: &mut u64) {
    let g = o.pairs.as_ref().expect("the pairs' step");
    walk_counts[0][0] += 1;
    *work += 1;
    let mut it = p.pairs.iter().peekable();
    let mut last = u32::MAX;
    loop {
        let (left, n) = {
            let mut w = g.borrow_mut();
            let w = &mut *w;
            w.left.clear();
            w.at.clear();
            w.rids.clear();
            while let Some(&(li, rid)) = it.peek() {
                if li != last {
                    if w.left.len() == CHUNK {
                        break;
                    }
                    last = li;
                    w.at.push(w.rids.len() as u32);
                    w.left.push(p.lids[li as usize]);
                }
                w.rids.push(rid);
                it.next();
            }
            w.at.push(w.rids.len() as u32);
            (w.left.as_ptr(), w.left.len() as u32)
        };
        if n == 0 {
            return;
        }
        if let Part::Scan(s) = &mut parts[0] {
            // SAFETY: the window's list, unchanged while the class runs it (`find` reads it, borrowed).
            s.rel = Held { rows: rows0, lo: 0, n, ids: Some((left, n)), pairs: true, _rows: core::marker::PhantomData };
        }
        let counts: [Cell<u64>; STEPS_MOST] = Default::default();
        if !rerail_join_classes::classes::run(parts, &counts, clock, emit) {
            unreachable!("a planned chain's class is built");
        }
        *work += step_counts(plan, parts, &counts, seen, walk_counts);
        if sink.out.borrow().error.is_some() {
            return;
        }
    }
}

/// A step's relation as the walk reads it, with its rows (`candidates_of`'s, the first step's range).
fn candidates_of_src<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store) -> (Rows<'a>, Cands<'a>) {
    match src {
        Src::In(rel, _) => {
            let rel = j.bound(rel);
            (Rows::In(rel), Cands::Range(0, rel.len() as u32))
        }
        Src::Delta(r) => {
            let rel = &store.rels[*r];
            (Rows::Comp(rel), Cands::Range(rel.lo as u32, rel.hi as u32))
        }
        Src::Full(r) => {
            let rel = &store.rels[*r];
            (Rows::Comp(rel), Cands::Range(0, rel.n as u32))
        }
        // As the walk's `candidates_of`: a scan of no key reads none.
        Src::FullMulti(r, _) => (Rows::Comp(&store.rels[*r]), Cands::Owned(Vector::new())),
    }
}

/// `check`: the class into rows of its own, then the walk as it is, the run's (its budget its own): their head rows
/// (as sets, past the relation's own), their counts and their rows made must agree. Under a budget the class runs
/// unlimited over the same rows (`only`), held to the walk where the walk was not cut. For each value (`each`), the
/// class makes each binding's rows, then the walk is run on each binding, its rows held to the class's.
#[allow(clippy::too_many_arguments)]
fn check(j: &JoinRule, plan: &Plan, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: &mut Option<&mut Vector<i64>>, paired: Option<&level::Paired>,
         each: &mut Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limit: Option<Limit>, limited: &mut Option<&mut Limited>, screen: Option<&join_filter::JoinFilter>) -> Ran {
    let what = |n: &str| format!("setfix class {} of {} ({}): {n}", plan.names().join(","), store.rels.get(head).map_or("-", |r| r.table.as_str()), shape_key(j));
    let k = j.out.len().max(1);
    let rows_of_flat = |v: &[i64]| -> Vec<Vec<i64>> { v.chunks(k).map(<[i64]>::to_vec).collect() };
    let before: Vec<[u64; 2]> = j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect();
    let walk_counts = |before: &[[u64; 2]]| -> Vec<[u64; 2]> { j.counts.iter().zip(before).map(|(c, b)| [c[0].get() - b[0], c[1].get() - b[1]]).collect() };
    if let Some((ys, next)) = each.take() {
        // The class drives the bindings (its rows each one's, handed on), each binding and its rows logged.
        let mut log: Vec<(Vec<i64>, Vec<i64>)> = Vec::new();
        let mut logging = |out: &mut Vector<i64>, vals: &mut [i64]| -> bool {
            if let Some(l) = log.last_mut() {
                l.1 = out.to_vec();
            }
            let more = next(out, vals);
            if more {
                log.push((vals.to_vec(), Vec::new()));
            }
            more
        };
        let mut counts = Vec::new();
        let mut e: Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)> = Some((ys, &mut logging));
        let ran = run_class(j, plan, head, store, syms, fresh, preset, collect.as_deref_mut(), None, &mut e, None, &mut None, None, Some(&mut counts));
        let n = match ran {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };
        let before: Vec<[u64; 2]> = j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect();
        let mut wn = 0;
        WALK_ONLY.with(|w| w.set(true));
        for (vals, class) in &log {
            let mut bound = preset.to_vec();
            bound.extend(ys.iter().copied().zip(vals.iter().copied()));
            let mut v: Vector<i64> = Vector::new();
            let walked = run_join_in_each_unframed(j, head, store, syms, fresh, &bound, Some(&mut v), None, None, None);
            let Ok(m) = walked else {
                WALK_ONLY.with(|w| w.set(false));
                return Some(walked);
            };
            wn += m;
            assert_eq!(rows_of_flat(class), rows_of_flat(&v), "{}", what(&format!("rows collected for the binding {vals:?}")));
        }
        WALK_ONLY.with(|w| w.set(false));
        // The walk's counts are the check's alone: the class counted the run's.
        let wc = walk_counts(&before);
        for (c, b) in j.counts.iter().zip(&before) {
            c[0].set(b[0]);
            c[1].set(b[1]);
        }
        for (c, w) in j.counts.iter().zip(&counts) {
            c[0].add(w[0]);
            c[1].add(w[1]);
        }
        assert_eq!(n, wn, "{}", what("head rows made"));
        // An input the class's run found empty is known so to the walk after it, which then enters nothing
        // (`reads_empty_input`): no counts to hold the class's to.
        if !super::reads_empty_input(j) {
            assert_eq!(counts, wc, "{}", what("counts"));
        }
        crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class checked: {} (for each value)", plan.names().join(",")), 1);
        return Some(Ok(n));
    }
    let mut mine: Vec<Fresh> = fresh.iter().map(|f| if f.spans.is_empty() && f.placed.is_empty() && f.map.is_none() { f.clone() } else { Fresh::default() }).collect();
    let emitted0 = fresh.get(head).map_or(0, |f| f.emitted);
    for f in &mut mine {
        f.emitted = 0;
    }
    let mut rows: Vector<i64> = Vector::new();
    let mut counts = Vec::new();
    // Unlimited, over the rows the walk may read.
    let only = limit.as_ref().and_then(|l| l.only.clone());
    let unlimited = only.map(|o| Limit { budget: u64::MAX, only: Some(o) });
    take_repeats();
    let ran = run_class(j, plan, head, store, syms, &mut mine, preset, collect.is_some().then_some(&mut rows), paired, &mut None, unlimited, &mut None, screen, Some(&mut counts));
    // Candidates passed over as repeats (`Order::repeat`): the class made fewer bindings than the walk past them, so
    // its rows made and its counts are not the walk's; the rows it wrote are.
    let repeats = take_repeats() > 0;
    let Ok(n) = ran else { return None };
    let had = fresh.get(head).map(rows_of).unwrap_or_default();
    let from = collect.as_ref().map_or(0, |c| c.len());
    // The walk, the run's: its limit handed back to it.
    let budgeted = limit.is_some();
    if let Some(l) = limited.as_deref_mut() {
        l.limit = limit;
    }
    WALK_ONLY.with(|w| w.set(true));
    let walked = run_join_in_each_unframed(j, head, store, syms, fresh, preset, collect.as_deref_mut(), paired, None, limited.as_deref_mut());
    WALK_ONLY.with(|w| w.set(false));
    let wc = walk_counts(&before);
    let Ok(wn) = walked else { return Some(walked) };
    // A cut walk made only some of the rows: nothing to hold the class to.
    if budgeted && limited.as_ref().and_then(|l| l.spent.as_ref()).is_some_and(|s| s.left.is_some()) {
        crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class check skipped: the walk cut"), 1);
        return Some(Ok(wn));
    }
    if !repeats {
        assert_eq!(n, wn, "{}", what("head rows made"));
    }
    // An input the class's run found empty is known so to the walk after it, which then enters nothing
    // (`reads_empty_input`): no counts to hold the class's to.
    if !super::reads_empty_input(j) && !repeats {
        assert_eq!(counts, wc, "{}", what("counts"));
    }
    match collect {
        Some(c) => assert_eq!(rows_of_flat(&rows), rows_of_flat(&c[from..]), "{}", what("rows collected")),
        None => {
            let rel = &store.rels[head];
            let set = |v: &[i64]| -> std::collections::BTreeSet<Vec<i64>> { v.chunks(k).map(<[i64]>::to_vec).filter(|r| !rel.contains(r)).collect() };
            let mut class = set(&rows_of(&mine[head]));
            class.extend(set(&had));
            let walk = set(&rows_of(&fresh[head]));
            assert_eq!(class, walk, "{}", what("head rows"));
            if !repeats {
                assert_eq!(mine[head].emitted, fresh[head].emitted - emitted0, "{}", what("rows emitted"));
            }
        }
    }
    crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class checked: {}{}", plan.names().join(","), if paired.is_some() { " (pairs)" } else { "" }), 1);
    #[cfg(any(test, feature = "test-hooks"))]
    CHECKED.lock().unwrap().push(plan.names().join(","));
    Some(Ok(wn))
}

/// A fresh set's rows, flat (a check's comparison).
fn rows_of(f: &Fresh) -> Vec<i64> {
    let Some(slots) = f.slots() else { return Vec::new() };
    let k = slots.room.k();
    f.live_from(0).into_iter().flat_map(|q| slots.row(q, k).to_vec()).collect()
}
