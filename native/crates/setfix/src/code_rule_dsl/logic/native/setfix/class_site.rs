//! Setfix's site for join classes (the design "Drop-in Join Classes", step 2): a join rule whose shape has a class
//! runs that class over setfix's own data in place of its walk (`run_join_in_each_unframed`). Its rows are read
//! where the store holds them: a relation's segments, a delta's `lo..hi`, its dead rows skipped. Its probes go
//! through the relation's own orders (`Index::find_at`, each run searched from where the last key ended). Its head
//! rows are offered to the head's fresh rows as the walk's `emit_head` offers them, under the same width cap.
//!
//! The class is chosen once a rule (`JoinRule::class`), from its steps: a rule of another shape walks.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::text::{Book, FuncCall, FuncInto, FuncOut, FuncSetup, MadeTextSetup, Make, Opnd, TextIsSetup, TextOpSetup, Texts};
use rerail_join_classes::view::{NodeBytes, NodeTextSetup, ViewSetup, WKey, WitnessSetup};
use rerail_join_classes::parts::{AggSetup, At, EmitSetup, FilterSetup, MapSetup, ProbeSetup, Probed, RelRows, STEPS_MOST, ScanSetup, Sink, Site, Val};
use rerail_join_classes::rowprog::{Bind, Read, RowProg, Src as Col};
use rerail_join_classes::{CHUNK, Chunk};

use super::*;
use crate::code_rule_dsl::facts::rows::Rows as FactRows;

/// Setfix's walk's site: a relation's rows as the store holds them (`Scanned`), its orders (`Ordered`), and the
/// head's fresh rows (`Heads`).
pub(super) struct SetfixSite;

impl Site for SetfixSite {
    type Rows<'a> = Scanned<'a>;
    type Probed<'a> = Ordered<'a>;
    type Sink<'a> = Heads<'a>;
    type View<'a> = Viewed<'a>;
}

/// A view's rows as setfix reads them for a view's part (`ViewRead`): the walk's probe of them (`Ordered`), each
/// candidate checked against the keys (the probe's first columns) and the atom's tests, as the walk checks them.
pub(super) struct Viewed<'a> {
    probed: Ordered<'a>,
    nkeys: usize,
    /// A first step's range's ends (`Range`, after the keys), its constants.
    ends: Vec<i64>,
    /// The atom's tests, as places of the probe's columns.
    tests: Vec<(usize, usize)>,
    kv: RefCell<Vec<i64>>,
    spans: RefCell<Vec<(u16, u32, u32)>>,
    /// The candidates its probe gave (a profile's), each checked against the keys and tests.
    walked: Cell<u64>,
    /// A scan's rows read as found (`scan_found`): each row's values (the view's columns, `.2` a row) at its place
    /// in `.1` by its source row, which `get` reads; none, `get` reads the source.
    scanned: RefCell<Option<(rustc_hash::FxHashMap<u32, u32>, Vec<i64>, usize)>>,
}

impl Viewed<'_> {
    /// A scan of a view by its keys (`ViewRead::scan`, a `ViewScan`'s, its keys constants) read as the walk's lookup
    /// reads it: each key's rows with their values at once (`View::find_read`, the source's `lookup_read`), kept for
    /// `get`, each checked as `rows` checks it. False where the probe is no view's by its keys or the source reads no
    /// rows as found. Listed and then each value read alone (`rows`, `get` a source call a value), `rf_site`'s
    /// `kind(c, K)` was 0.18 s against the walk's 0.12 for its 530,039 rows.
    fn scan_found(&self, kv: &[i64; 8], f: &mut impl FnMut(u32) -> bool) -> bool {
        let Form::Source(v, icols, lead, ..) = &self.probed.form else { return false };
        let nk = self.nkeys;
        if !self.ends.is_empty() || icols.len() != nk || v.cols.len() > READ {
            return false;
        }
        let pcols = &self.probed.cols;
        let mut key = [0i64; MAX_KEY];
        for (k, &c) in key.iter_mut().zip(icols.iter()) {
            let Some(q) = pcols[..nk].iter().position(|&x| x == c) else { return false };
            *k = kv[q];
        }
        let w = v.cols.len();
        let need = if w == 64 { u64::MAX } else { (1u64 << w) - 1 };
        let mut cursor = crate::code_rule_dsl::facts::vtab::ProbeCursor::default();
        let mut spare = None;
        let Some(found) = v.find_read(icols, &key[..nk], *lead, need, &mut cursor, &mut spare) else { return false };
        let mut scanned = self.scanned.borrow_mut();
        let (at, vals, _) = scanned.get_or_insert_with(|| (Default::default(), Vec::new(), w));
        at.clear();
        vals.clear();
        let rows = found.rows();
        self.walked.set(self.walked.get() + rows.len() as u64);
        for &(row, ref got) in rows {
            let hit = (0..nk).all(|q| got[pcols[q]] == kv[q]) && self.tests.iter().all(|&(a, b)| got[pcols[a]] == got[pcols[b]]);
            if !hit {
                continue;
            }
            at.insert(row, (vals.len() / w) as u32);
            vals.extend_from_slice(&got[..w]);
        }
        let order: Vec<u32> = rows.iter().map(|r| r.0).filter(|r| at.contains_key(r)).collect();
        drop(scanned);
        for r in order {
            if !f(r) {
                break;
            }
        }
        true
    }

    fn rows(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        let mut buf = self.kv.borrow_mut();
        buf.resize((self.nkeys + self.ends.len()).max(1) * CHUNK, 0);
        for (q, &v) in kv[..self.nkeys].iter().chain(&self.ends).enumerate() {
            buf[q * CHUNK] = v;
        }
        let mut spans = self.spans.borrow_mut();
        spans.clear();
        if !self.probed.empty() {
            self.probed.spans(self.nkeys, &buf, 1, &mut spans);
        }
        for &(_, lo, hi) in spans.iter() {
            self.walked.set(self.walked.get() + u64::from(hi - lo));
            for id in lo..hi {
                let hit = (0..self.nkeys).all(|q| self.probed.at(id, q) == kv[q]) && self.tests.iter().all(|&(a, b)| self.probed.at(id, a) == self.probed.at(id, b));
                if hit && !f(id) {
                    return;
                }
            }
        }
    }
}

impl Viewed<'_> {
    /// `rows`, of a chunk's `nd` keys (`kvs`: key column by key column, `CHUNK` a column) in one probe: each key's rows,
    /// the keys in order, while `f` returns true for that key.
    fn rows_of_keys(&self, kvs: &[i64], nk: usize, nd: usize, mut f: impl FnMut(usize, u32) -> bool) {
        debug_assert_eq!(nk, self.nkeys, "a view part's keys are its reader's");
        let mut spans = self.spans.borrow_mut();
        spans.clear();
        if self.probed.empty() || nd == 0 {
            return;
        }
        if self.ends.is_empty() {
            self.probed.spans(nk, kvs, nd, &mut spans);
        } else {
            // A range's ends after the keys: constants, one value for every key.
            let mut buf = self.kv.borrow_mut();
            buf.resize((nk + self.ends.len()) * CHUNK, 0);
            for q in 0..nk {
                buf[q * CHUNK..q * CHUNK + nd].copy_from_slice(&kvs[q * CHUNK..q * CHUNK + nd]);
            }
            for (e, &v) in self.ends.iter().enumerate() {
                buf[(nk + e) * CHUNK..(nk + e) * CHUNK + nd].fill(v);
            }
            self.probed.spans(nk, &buf, nd, &mut spans);
        }
        // Every form gives a chunk's spans in its keys' order (`Ordered::found`); a key's rows end where `f` says.
        debug_assert!(spans.windows(2).all(|w| w[0].0 <= w[1].0), "a probe's spans in its keys' order");
        let mut done = usize::MAX;
        for &(j, lo, hi) in spans.iter() {
            let j = j as usize;
            if j == done {
                continue;
            }
            self.walked.set(self.walked.get() + u64::from(hi - lo));
            for id in lo..hi {
                let hit = (0..nk).all(|q| self.probed.at(id, q) == kvs[q * CHUNK + j]) && self.tests.iter().all(|&(a, b)| self.probed.at(id, a) == self.probed.at(id, b));
                if hit && !f(j, id) {
                    done = j;
                    break;
                }
            }
        }
    }
}

impl rerail_join_classes::view::ViewRead for Viewed<'_> {
    #[inline(always)]
    unsafe fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        self.rows(kv, f);
    }
    #[inline(always)]
    unsafe fn scan(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        if !self.scan_found(kv, &mut f) {
            *self.scanned.borrow_mut() = None;
            self.rows(kv, f);
        }
    }
    #[inline(always)]
    unsafe fn get(&self, r: u32, col: u32) -> i64 {
        if let Some((at, vals, w)) = self.scanned.borrow().as_ref()
            && let Some(&p) = at.get(&r)
        {
            return vals[p as usize * w + col as usize];
        }
        self.probed.data.get(r, col as usize)
    }
    /// A chunk's keys in one probe (`Ordered::spans` of `nd` keys), not a probe a key: a view's join over a recursive
    /// relation's delta (`rf_in_annot`'s `child` by its parent) probed 1 M keys one a call on `all`, the probe's per-call
    /// checks each time.
    unsafe fn each_keys(&self, kvs: &[i64], nk: usize, nd: usize, f: impl FnMut(usize, u32) -> bool) {
        self.rows_of_keys(kvs, nk, nd, f);
    }
    /// A chunk's keys tested in one probe, as `each_keys` reads them: a witness's negations (`rf_local_rr_dk`'s three)
    /// asked a match at a time cost a probe's per-call checks each.
    unsafe fn exists_keys(&self, kvs: &[i64], nk: usize, n: usize, held: &mut [bool]) {
        held[..n].fill(false);
        self.rows_of_keys(kvs, nk, n, |j, _| {
            held[j] = true;
            false
        });
    }
    #[inline(always)]
    unsafe fn exists(&self, kv: &[i64; 8]) -> bool {
        let mut found = false;
        self.rows(kv, |_| {
            found = true;
            false
        });
        found
    }
}

/// Where a relation's rows lie, read in place (decision 0724): its own rows (a component relation's, an input's), or
/// a view's source's, whose places are the source's rows (a whole view's rows are its source's). A view's rows are read
/// where they lie: a source held as one relation in a block (`Source::in_block`), that relation's columns; a view of a
/// batch's tapes (`Source::host_view`), through its directory on the host (`dir_reads::Rows`); and only a source of
/// neither through its `value`, a call a value.
#[derive(Clone)]
enum Data<'a> {
    Rows(&'a FactRows),
    View(&'a View),
    /// A view's source's relation in a block, and the block its chain's far base lies in (`InBlock::far`), which
    /// its reads take beside its own (`Relation::get_at`): none where it reads only its block (a session's delta over
    /// the kept store's rows continues a base in the store's block).
    Block(&'a View, Rc<(crate::code_rule_dsl::facts::rows::InBlock, Option<Arc<crate::code_rule_dsl::facts::rows::Facts>>)>),
    Tape(&'a View, Rc<TapeRows>),
    /// A view of a relation of setfix's own (`Derived`): its rows where they lie, its live rows' ids where it reads
    /// some (`Derived`'s third).
    Rel(&'a View, &'a FactRows, Option<&'a [u32]>),
    /// A view of a held relation (`held::Held`): its rows where they lie, each column at its slot (a column not held
    /// reads 0), read by its own code, no call a value through the source.
    Held(&'a View, &'a super::held::Held),
    /// A view of a relation of setfix's own that is itself a view of some of another's rows (a version's, `picked`):
    /// its live rows' ids, then the inner view's rows' ids into its source, read where that one's lie (`inner`).
    Through(&'a View, Option<&'a [u32]>, &'a View, Rc<Data<'a>>),
    /// A view of a stored table (`Stored`): each of its columns one array, read where it lies (a column not read
    /// reads 0).
    Stored(&'a View, &'a super::Stored),
    /// The rows a node read that binds found for its chunk (`Form::Own`'s `rows`), its view's columns row-major
    /// (`.1` a row): a place is a row of the batch, not the source's.
    Batch(Rc<RefCell<Vec<i64>>>, usize),
}

/// A view's rows read through its batch's directory (`dir_reads::Rows`), and what keeps the directory.
pub(super) struct TapeRows {
    rows: rerail_reads::dir_reads::Rows<'static>,
    /// Its rows, the source's scanned ones: a row past them is one a lookup made, the source's own (`Data::get`).
    n: u32,
    _keep: Arc<dyn std::any::Any + Send + Sync>,
}

/// A join class's read or probe in place, counted (`SetfixCounts::class_in_place`).
fn counted(what: usize) {
    super::run_counts().class_in_place[what].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

impl<'a> Data<'a> {
    /// View `v`'s rows, read where they lie: its source's relation in a block, else its tapes' directory, else its
    /// source's values.
    fn of_view(v: &'a View) -> Data<'a> {
        // A source whose scan reads more than the rows it gives (a text test, `Source::scan_cost`): its rows are not
        // counted, which would make them (`len` tests every string of the batch, every document made); its values are
        // read through it, the rows its probes found (`a_text_test_bound_by_an_input_is_probed_not_scanned`).
        if v.src.scan_cost() > 1.0 {
            counted(super::CLASS_VALUE);
            return Data::View(v);
        }
        // A source made on lookup is read whole only where a whole read made it (`in_block_made`): its solve for a
        // probe by a few nodes made every node's rows (dead code's `nearest` axes, decision 0724's CPU classes). Its
        // length is not asked: an axis not solvable makes every node's rows to count them (`Within::len`); a block
        // made is its whole.
        if v.src.made_on_lookup() {
            if let Some(b) = v.src.in_block_made() {
                counted(super::CLASS_BLOCK);
                let far = b.far();
                return Data::Block(v, Rc::new((b, far)));
            }
            counted(super::CLASS_VALUE);
            return Data::View(v);
        }
        let n = v.src.len();
        if let Some(b) = v.src.in_block_made().filter(|b| b.rows as usize == n) {
            counted(super::CLASS_BLOCK);
            let far = b.far();
            return Data::Block(v, Rc::new((b, far)));
        }
        if let Some(h) = v.src.host_view().filter(|h| h.rows == n)
            // SAFETY: the directory by its reference, its batch held by `keep` while the rows are read; it and its
            // homes resolved through the host's table (decisions 0740, 0749).
            && let Some(rows) = unsafe { rerail_reads::dir_reads::Rows::new(rerail_blocks::descriptor::host_table().cast(), h.dir, h.kind) }
        {
            counted(super::CLASS_TAPE);
            return Data::Tape(v, Rc::new(TapeRows { rows, n: n as u32, _keep: h.keep }));
        }
        // A relation of setfix's own read as a view: its rows where they lie.
        if let Some(d) = v.src.as_any().and_then(|a| a.downcast_ref::<super::Derived>()) {
            match &d.0.view {
                None => {
                    counted(super::CLASS_BLOCK);
                    return Data::Rel(v, &d.0.rows, d.2.as_deref());
                }
                Some(inner) => return Data::Through(v, d.2.as_deref(), inner, Rc::new(Data::of_view(inner))),
            }
        }
        if let Some(t) = v.src.as_any().and_then(|a| a.downcast_ref::<super::Stored>()) {
            counted(super::CLASS_BLOCK);
            return Data::Stored(v, t);
        }
        if let Some(h) = v.src.as_any().and_then(|a| a.downcast_ref::<super::held::Held>()) {
            counted(super::CLASS_BLOCK);
            return Data::Held(v, h);
        }
        counted(super::CLASS_VALUE);
        // Which sources (the source's own type's, where it names it: `as_any`) are still read a value a call (`RERAIL_PROF`): by their columns, and why.
        crate::code_rule_dsl::prof::count_named_args(
            format_args!("setfix class: view read by values ({}, any {}, {} rows, block {}, host view {}): {}", if v.whole() { "whole" } else { "filtered" }, v.src.as_any().is_some(), n, v.src.in_block_made().map_or("none".to_owned(), |b| b.rows.to_string()), v.src.host_view().map_or("none".to_owned(), |h| h.rows.to_string()), v.src.columns().join(",")),
            1,
        );
        Data::View(v)
    }
    /// Column `c` of the row at place `p`.
    #[inline(always)]
    fn get(&self, p: u32, c: usize) -> i64 {
        match self {
            Data::Rows(r) => r.get(p, c),
            // A row past the source's scanned rows is one its lookup made (`within`'s rows of a node looked up, ids
            // from 2^30 and 2^31): the source's own, read through it, as the walk reads it (`RowRef::Source`). Read in
            // the block, `a_parse_request_asks_only_for_the_strings_its_rule_reads`'s probe of `within` by its outer
            // node read row 2^31 of a block of 2,584.
            Data::Block(v, b) if p >= b.0.rows => v.src.value(p as usize, v.cols[c]),
            Data::Block(v, b) => b.0.relation().get_at(b.1.as_ref().map(|f| f.block.ptr::<u8>(0).cast_const()), p, v.cols[c]),
            Data::Tape(v, t) if p >= t.n => v.src.value(p as usize, v.cols[c]),
            // SAFETY: `p` a row of the view (its source's), its directory held.
            Data::Tape(v, t) => unsafe { t.rows.get(p, v.cols[c] as u32) },
            Data::Rel(v, r, live) => r.get(live.map_or(p, |l| l[p as usize]), v.cols[c]),
            Data::Through(v, live, inner, data) => {
                let r = live.map_or(p, |l| l[p as usize]);
                data.get(inner.ids().map_or(r, |ids| ids[r as usize]), v.cols[c])
            }
            Data::Stored(v, t) => t.col(v.cols[c]).get(p as usize).copied().unwrap_or(0),
            Data::Held(v, h) => <super::held::Held as crate::code_rule_dsl::facts::vtab::Source>::value(h, p as usize, v.cols[c]),
            Data::View(v) => v.src.value(p as usize, v.cols[c]),
            Data::Batch(rows, w) => rows.borrow()[p as usize * w + c],
        }
    }
    /// Column `c` of the rows at places `ps` into `out`: a relation's rows (`Data::Rows`) gathered where they lie
    /// (`Rows::gather`: a part, a chunk and a column's kind resolved once a run of them), the rest as `get` reads each.
    #[inline]
    fn gather(&self, ps: &[u32], c: usize, out: &mut [i64]) {
        match self {
            Data::Rows(r) => r.gather(c, ps, out),
            _ => out.iter_mut().zip(ps).for_each(|(o, &p)| *o = self.get(p, c)),
        }
    }
}

/// Which rows of a relation are dead, as its walk reads them (`cands::Rows::dead`).
#[derive(Clone, Copy)]
enum Dead<'a> {
    /// A component relation's: its dead bits, and its level cap (`Rel::dead`).
    Comp(&'a Rel),
    /// An input's dead bits.
    In(&'a [u64]),
    /// None dead (a view of no dead rows).
    None,
}

impl Dead<'_> {
    #[inline(always)]
    fn of(self, id: u32) -> bool {
        match self {
            Dead::Comp(r) => r.dead(id),
            Dead::In(d) => is_dead(d, id),
            Dead::None => false,
        }
    }
    /// Whether any row is dead (a relation of none reads no bit).
    fn any(self) -> bool {
        match self {
            Dead::Comp(r) => r.ndead > 0 || r.cap != u32::MAX,
            Dead::In(d) => d.iter().any(|&w| w != 0),
            Dead::None => false,
        }
    }
}

/// A source's rows where they lie (a relation's segments), as a scan reads them: its rows `lo..hi` (a delta's, or
/// all), or those of them a cut left (`ids`, in the order to read them). A run reads a window of them at a time
/// (`from..to`, places among them): all at once, or a chunk at a time under a budget.
pub(super) struct Scanned<'a> {
    data: Data<'a>,
    /// The relation's columns the scan reads, and a view's chunk of them read at once (its first place, then a
    /// column of `CHUNK` each): a view's source reads a row's columns together (`Source::for_rows_in`).
    cols: Vec<usize>,
    read: RefCell<ViewChunk>,
    lo: u32,
    hi: u32,
    ids: Option<Vec<u32>>,
    /// Whether `ids` are a view's source's rows, as a probe finds them (`First`, `RangedFirst`: the walk's
    /// `cands::Rows::Source`), read as they are; else places of the view, read through its ids (`View::ids`).
    ids_source: bool,
    from: Cell<u32>,
    to: Cell<u32>,
    dead: Dead<'a>,
    some_dead: bool,
    /// A walk for each value's (`Drive::Each`): the binding's values, read as columns `BIND + k` (its slots bound
    /// by the scan, as the walk presets them).
    bind: Vec<i64>,
    /// A batch of bindings run at once (`Drive::Batch`): each place's binding (`bind_of`), its values `binds`'s row
    /// of that number (`bind.len()` apiece), read as columns `BIND + k` place by place.
    bind_of: Option<Vec<u32>>,
    binds: Vec<i64>,
    /// A level's pairs (`level::Paired`): its places the pairs that pass, each a left row of `data` and a right row
    /// of `pairs.right` (columns `RIGHT + c`).
    pairs: Option<PairRows<'a>>,
}

/// A view's chunk of rows as a scan read it (`Scanned::read_view`): its first place (`NONE_READ` before a read, and
/// after a binding's rows change), its columns `CHUNK` apart; the view's columns it reads, found at its first read;
/// a row's values. All kept from binding to binding: a closure's adjacency runs a class a node (`Drive::Each`), and a
/// chunk's buffer zeroed and its lists made a binding were `rf_in_annot`'s largest cost over the walk's.
#[derive(Default)]
pub(super) struct ViewChunk {
    first: u32,
    buf: Vec<i64>,
    src: Vec<usize>,
    vals: Vec<i64>,
}

const NONE_READ: u32 = u32::MAX;

impl ViewChunk {
    fn new() -> Self {
        ViewChunk { first: NONE_READ, ..ViewChunk::default() }
    }
}

/// A scan's columns past a relation's: a binding's values (`BIND + k`), and a pair's right row's (`RIGHT + c`).
const BIND: usize = 1 << 40;
const RIGHT: usize = 1 << 32;

/// A level's pairs as a scan reads them: each place's left and right rows.
struct PairRows<'a> {
    right: Data<'a>,
    lids: Vec<u32>,
    rids: Vec<u32>,
}

impl Scanned<'_> {
    /// A binding's rows (`First`, `RangedFirst`), a view's source's where `source`: read afresh, the last binding's
    /// chunk not kept (`read` is keyed by its first place, and each binding's rows start at place 0).
    fn bind_rows(&mut self, ids: Vec<u32>, source: bool) {
        self.ids = Some(ids);
        self.ids_source = source;
        self.read.get_mut().first = NONE_READ;
    }
    /// Its rows to read.
    fn total(&self) -> u32 {
        if let Some(p) = &self.pairs {
            return p.lids.len() as u32;
        }
        self.ids.as_ref().map_or(self.hi - self.lo, |v| v.len() as u32)
    }
    /// The row at place `p`.
    #[inline(always)]
    fn id(&self, p: u32) -> u32 {
        match &self.ids {
            Some(v) => v[p as usize],
            None => self.lo + p,
        }
    }
    /// The source's row at place `p` of a view whose rows are `of` (`View::ids`): a probe's row as it is (`ids_source`),
    /// else the view's place's row in its source.
    #[inline(always)]
    fn source_row(&self, of: Option<&[u32]>, p: u32) -> u32 {
        let id = self.id(p);
        if self.ids_source && self.ids.is_some() { id } else { of.map_or(id, |of| of[id as usize]) }
    }
    /// A view's rows from place `at` (up to a chunk, to the window's end), each of its columns, read where its source
    /// holds them: a whole view's range in one walk of its source (`for_rows_in`, as the walk's scan reads it); else
    /// a row at a time (`row_at`).
    fn read_view(&self, v: &View, at: u32, rc: &mut ViewChunk) {
        let n = (self.to.get() - at).min(CHUNK as u32) as usize;
        if rc.src.is_empty() {
            rc.src.extend(self.cols.iter().filter(|&&c| c < BIND).map(|&c| v.cols[c]));
            rc.vals.resize(rc.src.len(), 0);
        }
        // Its rows `0..n` of each column written, and no more read (`read_range` copies a window's of them): the
        // buffer is sized once, never zeroed; its thread's buffer of an earlier scan where it has one (`VIEW_BUFS`,
        // given back as the scan ends).
        if rc.buf.is_empty() {
            rc.buf = VIEW_BUFS.with(|b| b.borrow_mut().pop()).unwrap_or_default();
        }
        if rc.buf.len() < rc.src.len() * CHUNK {
            rc.buf.resize(rc.src.len() * CHUNK, 0);
        }
        let ViewChunk { buf, src, vals, .. } = rc;
        if self.ids.is_none() && v.whole() {
            let first = (self.lo + at) as usize;
            v.src.for_rows_in(first..first + n, src, &mut |row, got| {
                let k = row - first;
                for (i, &g) in got.iter().enumerate() {
                    buf[i * CHUNK + k] = g;
                }
                true
            });
        } else {
            for k in 0..n {
                v.src.row_at(self.source_row(v.ids(), at + k as u32) as usize, src, vals);
                for (i, &g) in vals.iter().enumerate() {
                    buf[i * CHUNK + k] = g;
                }
            }
        }
    }
}

thread_local! {
    /// Scans' view buffers given back (`Scanned`'s drop), at most a few.
    static VIEW_BUFS: RefCell<Vec<Vec<i64>>> = const { RefCell::new(Vec::new()) };
}

impl Drop for Scanned<'_> {
    fn drop(&mut self) {
        let buf = std::mem::take(&mut self.read.get_mut().buf);
        if !buf.is_empty() {
            let _ = VIEW_BUFS.try_with(|b| {
                let mut b = b.borrow_mut();
                if b.len() < 4 {
                    b.push(buf);
                }
            });
        }
    }
}

impl RelRows for Scanned<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.to.get() - self.from.get()) as usize
    }
    #[inline(never)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        let at = self.from.get() + from;
        if c >= BIND {
            let k = c - BIND;
            match &self.bind_of {
                Some(of) => {
                    let ny = self.bind.len();
                    for (o, &b) in out.iter_mut().zip(&of[at as usize..]) {
                        *o = self.binds[b as usize * ny + k];
                    }
                }
                None => out.fill(self.bind[k]),
            }
            return;
        }
        if let Some(p) = &self.pairs {
            let (data, ids, c) = if c >= RIGHT { (&p.right, &p.rids, c - RIGHT) } else { (&self.data, &p.lids, c) };
            // The matches' rows: a component relation's gathered where they lie (each was a `get`).
            let ids = &ids[at as usize..];
            let m = out.len().min(ids.len());
            data.gather(&ids[..m], c, &mut out[..m]);
            return;
        }
        match (&self.data, &self.ids) {
            (Data::Rows(r), None) => r.read_range(c, self.lo + at, out),
            // A list of ids (a scan's rows in an order, `Held::ids`): gathered where they lie (`Rows::gather`, a part
            // found once for a run of them), not a `get` each.
            (Data::Rows(r), Some(ids)) => {
                let ids = &ids[at as usize..];
                let m = out.len().min(ids.len());
                r.gather(c, &ids[..m], &mut out[..m]);
            }
            // A whole view's source's relation in a block: its column's rows read where they lie, a chunk at a time.
            (Data::Block(v, b), None) if v.whole() && !b.0.relation().continues() => b.0.relation().rows.read_range(v.cols[c], self.lo + at, out),
            // A view's rows by their places (a filtered view's, its source's rows `View::ids`), each read where it lies.
            (Data::Block(v, ..) | Data::Tape(v, _) | Data::Rel(v, ..) | Data::Held(v, _) | Data::Through(v, ..) | Data::Stored(v, _), _) => {
                let of = v.ids();
                for (k, o) in out.iter_mut().enumerate() {
                    *o = self.data.get(self.source_row(of, at + k as u32), c);
                }
            }
            (Data::Batch(..), _) => unreachable!("a node read's batch is a probe's, no scan's rows"),
            (Data::View(v), _) => {
                let mut read = self.read.borrow_mut();
                if read.first != at {
                    self.read_view(v, at, &mut read);
                    read.first = at;
                }
                let i = self.cols.iter().filter(|&&x| x < BIND).position(|&x| x == c).expect("a column the scan reads");
                out.copy_from_slice(&read.buf[i * CHUNK..i * CHUNK + out.len()]);
            }
        }
    }
    fn dead_word(&self, w: usize) -> u64 {
        if !self.some_dead {
            return 0;
        }
        let first = self.from.get() + 64 * w as u32;
        let end = self.to.get();
        let mut word = 0u64;
        for b in 0..64u32 {
            let p = first + b;
            if p >= end {
                break;
            }
            word |= u64::from(self.dead.of(self.id(p))) << b;
        }
        word
    }
}

/// A probe of a relation as the walk's probe reads it (`cands::candidates`): each key's candidate rows by the
/// relation's own index (`Form`), each candidate's keys checked by the probe (not `EXACT`), as the walk checks them;
/// dead rows are none. A place is a row id.
pub(super) struct Ordered<'a> {
    data: Data<'a>,
    k: usize,
    /// How many of `cols` are its keys.
    nkeys: usize,
    /// The relation's columns the probe reads (its keys', then its binds' and tests').
    cols: Vec<usize>,
    form: Form<'a>,
    dead: Dead<'a>,
    some_dead: bool,
    hints: RefCell<[u32; runs::HINTS]>,
    /// A chunk's spans as found in its keys' order (`Runs`'s merge), before they are put in the keys' places' order.
    scratch: RefCell<Vec<(u16, u32, u32)>>,
    /// A chunk's per-key buffers, kept between its probes and sized to each one's keys: arrays of a whole chunk
    /// (`[0; CHUNK]`), zeroed a probe, were 0.55 s of `all`'s classes (a probe often holds a few keys).
    bufs: RefCell<ChunkBufs>,
    /// Under `RERAIL_PROFILE_PROBES=1`: the relation probed and its key columns, which its probe's span names.
    label: Option<String>,
    /// The range a later comparison sets on a column its order holds after the key's (`Ranged`, `Rel::probe_at`):
    /// each key's candidates narrowed to it (`Found::within`), as the walk's probe narrows them. A `Runs` form's alone.
    range: Option<Range>,
    /// The rule's chunk's cells: a document range's ends are its document's cells (`Cells::range`), as the walk's.
    cells: Option<&'a dyn crate::code_rule_dsl::facts::vtab::Cells>,
    /// The relation's columns the rule reads of a candidate (its keys', the binds a later step or the head reads, the
    /// tested ones), where the rule's head is a set no step folds or counts into (`repeating`): a candidate equal on
    /// them to the one before it of its key makes the same bindings, and is passed over (flow0's `base_edges` under
    /// labels no rule reads, about 35% of its derivations). Empty: every candidate is taken.
    repeat: Vec<usize>,
    /// The pass's (`pass_repeats`): a chunk's candidates, their values of a column, and their keys' places.
    passed: RefCell<(Vec<u32>, Vec<i64>, Vec<u16>)>,
    /// A view's chunk of keys looked up at once (`View::keyed_batch`): each key's rows, and its sorted keys.
    batch: RefCell<(Vec<(u16, u32)>, Vec<(i64, i64, u16)>)>,
}

/// Candidates passed over as repeats on the columns their rules read (`Ordered::repeat`), every run's.
static REPEATS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

thread_local! {
    /// This thread's (a class runs on one): a checked run's (`Made::repeats`).
    static REPEATED: Cell<u64> = const { Cell::new(0) };
}

/// The candidates passed over as repeats since the last take: a run whose class passed some makes fewer bindings at
/// its later steps than the walk, whose counts are then not the class's (its rows are).
pub fn take_repeats() -> u64 {
    REPEATS.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// A probe's range (`Ranged`) as the class reads it: the column, and each end's place among the probe's `ends`
/// (`ProbeSetup::bounded`) with whether it is inclusive; a document's (`doc`) both ends from its one value.
#[derive(Clone, Copy)]
pub(super) struct Range {
    col: usize,
    lo: Option<(usize, bool)>,
    hi: Option<(usize, bool)>,
    doc: bool,
}

impl Range {
    /// The ends of row `j` of a chunk, its `nkeys` keys' values then the ends' in `kv`, as `Ranged::within` reads them.
    #[inline(always)]
    fn ends(&self, nkeys: usize, kv: &[i64], j: usize, cells: Option<&dyn crate::code_rule_dsl::facts::vtab::Cells>) -> (runs::End, runs::End) {
        let v = |e: usize| kv[(nkeys + e) * CHUNK + j];
        if self.doc {
            // Its document's cells, as the chunk's batch makes them (`Ranged::within`'s); its located ids where the
            // rule has no cells.
            let d = v(0);
            let [lo, past] = match cells {
                Some(c) => c.range(d).unwrap_or([0, 0]),
                None => [rerail_blocks::located::Located::of(d, 0).0, rerail_blocks::located::Located::of(d + 1, 0).0],
            };
            return (Some((lo, true)), Some((past, false)));
        }
        (self.lo.map(|(e, eq)| (v(e), eq)), self.hi.map(|(e, eq)| (v(e), eq)))
    }
}

/// Where a probe finds a key's candidates.
enum Form<'a> {
    /// A sorted order (`Index`): each run's rows of the key's values in the order's leading columns (`perm`, each
    /// the key's place in the probe's keys), a delta's runs alone (`wave`); and rows no order holds yet (`pending`).
    Runs { order: &'a Index, perm: Vec<usize>, wave: Option<u32>, pending: Option<(u32, u32)> },
    /// Every row of a range: a probe by no index (a delta's, or all).
    All(u32, u32),
    /// A membership test of a view by a composite key (every key exact, no column read): the source's own test
    /// (`Source::holds`, the walk's in `cands::candidates`: `within` with both bound, a place by its node and
    /// document); where it has none, the key's rows by its `lead`th column, each checked (`Form::Tested`'s).
    Holds(&'a View, &'a [usize], usize),
    /// A membership test of a whole view keyed on the column its source keeps its rows' own ids in (a node's): the
    /// chunk's nodes read at once (`Source::read_own_batch`, the walk's node read, `kinds::OwnRead`), each other key
    /// checked against its column read (`checks`: each key's place among the probe's keys and its read's); a node the
    /// source leaves to a probe (`found` 2) tested as `Form::Tested`'s fallback. The source's cursor kept from chunk
    /// to chunk. A read that binds (`rows`, decision 0706 E1: `field(p, f, n)` by `n`, the walk's lookup a chunk at
    /// once) reads every column of the view, and each row that holds its keys is a row of `rows` (the view's columns,
    /// its node's at its own), its place there (the probe's `Data::Batch`); a node left to a probe gives its key's rows
    /// so too.
    /// A view chosen by constants (`field(p, #f, c)`) reads each constant's column with the others (`eqs`: its place
    /// among `reads` and its value), each row checked against it, as the walk's node read checks it (`lookups`).
    Own { v: &'a View, cols: &'a [usize], lead: usize, own: usize, col: usize, reads: Vec<usize>, checks: Vec<(usize, usize)>, eqs: Vec<(usize, i64)>, cursor: RefCell<crate::code_rule_dsl::facts::vtab::ProbeCursor>, out: RefCell<Vec<i64>>, rows: Option<Rc<RefCell<Vec<i64>>>> },
    /// An input's rows of its keyed column's value (`InRel::keyed_rows`), the key's `lead`th.
    Keyed(&'a InRel, usize),
    /// A hashed index in the rows' block relation (`Csr::block`): the key's bucket.
    Group(&'a rerail_blocks::relation::Relation, usize),
    /// Every row of a view that keeps some of its source's (`View::ids`): those source rows (a probe reads source
    /// rows), not places `0..len`.
    Listed(&'a [u32]),
    /// A view's index not its source's (`Csr::source` false) in its block (`Csr::get`): the key's bucket, whose rows
    /// are places among the view's rows, each read as the source's row it is (`View::ids`; none: its own). The walk's
    /// `Rows::In` read of `ix.get`.
    Places(&'a rerail_blocks::relation::Relation, usize, Option<&'a [u32]>),
    /// A view's source's rows of the key by its index of the key's `lead`th column, those that pass the view's
    /// filters (`View::find_keyed_into`); the step checks every key. The last key's rows are kept with the key (its
    /// `nkeys` values, none before the first probe), and a probe of the same key reads them again: the walk's memo
    /// (`LastProbe::memo`). A probe by a constant kind looked the view up for each of `reference_def`'s 480 rows.
    Source(&'a View, &'a [usize], usize, RefCell<(Vector<u32>, Option<[i64; MAX_KEY]>)>, Grows<'a>),
    /// A membership test of a view (a semi or anti probe that reads no column and tests nothing else): the source's
    /// own test of the key (`View::tests_keys`), else its matches by the lead compared, as the walk's
    /// (`cands::candidates`, `keys_tested`). A key held has one candidate, its answer (`Probed::exact`). Listing a
    /// view's rows to test each of `reference_def`'s 289,634 `docof` keys was its class's costliest step.
    Tested(&'a View, &'a [usize], usize, RefCell<crate::code_rule_dsl::facts::vtab::ProbeCursor>, Grows<'a>),
    /// An input's rows of its one key column's value by its value-keyed index in the rows' block (`Csr::by_value`, the
    /// walk's read of a key no order, keyed column or block index finds): none where it has none.
    ByValue(&'a InRel, &'a Csr),
    /// A probe with no key whose rows a later comparison's range narrows: each row's those the walk's probe reads
    /// under the range (`cands::candidates`, `within`), a relation's own rows (no view's: `part_at`).
    Ranged(&'a JoinRule, &'a Store, &'a Src),
    /// A membership test of a derived input's whole key by its sorted hash (`Csr::hashed`), as the walk's test
    /// (`cands::test`, t50 step 5): the chunk's keys hashed a column at a time in the index's columns' order (each
    /// its place among the probe's keys), their candidates found a word of keys at once (`candidates_word`), each
    /// candidate's key checked in place. A key held has one candidate, its answer. `named`'s test of `shared` by
    /// its runs (a search a key) was 574 ms against the walk's 762 by this hash's.
    ///
    /// Where the input has an order on the key's columns (`Merged`), its keys are first merged with that order while
    /// they come in it, and the hash is built only once the keys out of it are many against the rows: built at the
    /// first test, it was 790 instructions a row, 1.8 G over dead code's run (`public_route`'s 290,363 rows, tested by
    /// keys that came sorted by the scan before it, 230 M).
    Hashed(Hashing<'a>, Vec<usize>, &'a [usize]),
    /// The rows of a derived input's whole key by its sorted hash, as the walk's probe reads them
    /// (`cands::ask_derived_chunk`): the chunk's keys hashed in the index's columns' order, their candidates found a
    /// word of keys at once (`candidates_word`), each candidate's key checked in place and its row given. Read by its
    /// runs (a search a key, its columns decoded), `rf_local`'s probe of `rf_bind` made twice the walk's instructions.
    HashedRows(&'a super::sorted_hash::SortedHash, Vec<usize>, &'a [usize]),
    /// A lookup that binds, of a view never grown an index (`read_as_found`: an axis, a source made on lookup) or chosen
    /// by constants (`field(p, #f, c)`) probed by one column, as the walk's probe reads it (`View::find_read`,
    /// `cands::candidates`' `Probed::Read`): each key's matches read by the source with the columns the probe reads and
    /// its keys (`need`, bit `c`: column `c`), a view's constants given to the source (which may keep its matches to
    /// them), each row checked against the key as found. No list of the matches made first, each then read a value a
    /// call (`Form::Source`'s: `rf_in`'s `rr_near_child_fdef` by `(n, f)`, 0.47 s against the walk's 0.14; `near_child
    /// WHERE f = …`, twice the walk's CPU). Its rows are a batch of its own (`rows`, the probe's `Data::Batch`), a key's
    /// repeat in a chunk its span again; a key the source has no such read of is listed (`each_keyed`).
    Read { v: &'a View, cols: &'a [usize], lead: usize, need: u64, cursor: RefCell<crate::code_rule_dsl::facts::vtab::ProbeCursor>, rows: Rc<RefCell<Vec<i64>>> },
    /// A derived input's value bitmaps (`Csr::value_bits`, the order planner's `Form::Bitmaps`): a key's candidates the
    /// rows in each bitmapped column's bitmap of its value (`bitmaps::holding`), each entry's place among the probe's
    /// keys; the step checks every candidate, as a group's.
    Bits(&'a Csr, Vec<usize>),
    /// No index and no rows.
    None,
}

/// The chunks out of an order a membership test merges before it takes the hash (`Merged`).
const MERGE_BREAKS: u32 = 4;

/// Whether a membership test merges its keys with an order before it builds a sorted hash (`Merged`), under
/// `RERAIL_MERGE_TESTS=on`, a measurement aid. Off by default: placed by its hashes' top bits (8088b940f0), the hash
/// costs less than the merge and the order it reads, which the sorted settle's rows (0750) rarely come in: dead code's
/// six public strata 10.4 G against 11.6, its run 416–419 G against 421–425.
fn merge_tests_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_MERGE_TESTS").is_ok_and(|v| v == "on"))
}

/// A membership test's sorted hash (`Form::Hashed`), made at its first use, and the input's order on the key's columns
/// its keys are merged with until then (`Merged`).
pub(super) struct Hashing<'a> {
    ix: &'a Csr,
    rel: &'a InRel,
    merged: Option<Merged<'a>>,
}

/// A membership test merged with an order on its whole key (`Form::Hashed`): its keys searched forward from where the
/// last ended (`find_at`'s hints, kept from chunk to chunk), while they come in the order's order. A chunk out of it
/// (the scan's runs meeting) is sorted and searched; past `MERGE_BREAKS` of them the keys come in no order, and the
/// test is the hash's. Searched to a quarter of the input's rows first, `public_route`'s and `public_methods`'s
/// unsorted keys cost 2 G each more than the hash.
struct Merged<'a> {
    order: &'a Index,
    /// Each order column's place among the probe's keys.
    perm: Vec<usize>,
    /// The last key searched, in the order's columns.
    last: RefCell<Option<[i64; MAX_KEY]>>,
    /// Chunks whose keys came out of the order's order.
    out: Cell<u32>,
    on: Cell<bool>,
}

/// A whole view probed by its source a key at a time (`Form::Source`, `Form::Tested`), until its keys are many against
/// its rows: then its index in a block (`InRel::view_block`, kept with the probe's index for every later run), whose
/// buckets a chunk's keys read at once (`Ordered::groups`). A view whose index was made reads it from its first chunk.
pub(super) struct Grows<'a> {
    rel: &'a InRel,
    ix: &'a Csr,
    /// The keys looked up a key at a time so far.
    asked: Cell<u64>,
    /// Whether it is never grown (a source made on lookup, one whose scan reads more than its rows, a key the source
    /// reads by its own ids), decided at its first chunk: asked again each call, `reads_own` a call of the source.
    never: Cell<Option<bool>>,
}

/// A view's keys looked up one at a time, against its rows, past which its index in a block is made: a key's lookup
/// reads its source's index, a row of the index's build its keys' values once.
const GROW_AT: u64 = 8;

impl<'a> Grows<'a> {
    fn new(rel: &'a InRel, ix: &'a Csr) -> Self {
        Grows { rel, ix, asked: Cell::new(0), never: Cell::new(None) }
    }
    /// The view's index in a block for a chunk of `n` keys: made where its keys looked up so far, these too, are many
    /// against its rows; `None` while they are few, or where it has none.
    fn block(&self, n: usize) -> Option<&'a (crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        // Its index holds the rows the view had when it was made, which its source's own rows (`for_rows`) gave: a
        // layered view's tape values, admitted in the fixpoint past them (decision 0431 §8), are not in it, and the
        // walk's lookups find them. Read while it holds every row the view has; by lookups otherwise.
        let whole = |b: &(crate::code_rule_dsl::facts::rows::InBlock, usize)| self.rel.view.is_none() || b.0.rows as usize == self.rel.len();
        if let Some(b) = self.ix.grouped.get() {
            return b.as_ref().filter(|b| whole(b));
        }
        // A source made on lookup (an axis, containment) is probed through its lookups whatever their number: an index
        // of every row would make every one (`Source::made_on_lookup`; containment's batch solve, made by the class's
        // probe, where the device walks the tree).
        // So is a source whose scan reads more than the rows it gives (a text test, `Source::scan_cost`): counting its
        // rows, as an index of them would read them, tests every string of the batch, every document made.
        // A key on a column the source reads its rows by their own id in (a node's facts by the node, `reads_own`) is
        // read by the walk a node at a time or in batches (`kinds::OwnRead`), never an index of every row: grown, it
        // hashed the rows a whole read gives, which a lookup's key need not match (a Vue file's guest documents' nodes:
        // `no-mutating-props` and `no-unused-refs` found nothing where the walk finds their rows).
        // All three are the view's and its key's: decided once.
        let never = self.never.get().unwrap_or_else(|| {
            let never = self.rel.view.as_ref().is_some_and(|v| v.src.made_on_lookup() || v.src.scan_cost() > 1.0 || self.ix.cols.iter().any(|&c| super::reads_own(v, c)));
            self.never.set(Some(never));
            never
        });
        if never {
            return None;
        }
        let asked = self.asked.get() + n as u64;
        self.asked.set(asked);
        // Its rows bounded without making them: a filtered view's count is its list of ids (`View::ids`, every source
        // row tested), made a chunk for this test alone (`impmod`'s `child WHERE idx = 1`: 0.8 ms a key on `all`); its
        // source's rows bound it until a read made them.
        let rows = match &self.rel.view {
            Some(v) => v.ids.as_ref().and_then(std::sync::OnceLock::get).map_or_else(|| v.src.len(), |ids| ids.len()),
            None => self.rel.len(),
        };
        if asked * GROW_AT < rows as u64 {
            return None;
        }
        let b = self.rel.view_block(self.ix).filter(|b| whole(b));
        if b.is_some() {
            counted(super::CLASS_GROWN);
        }
        b
    }
}

impl Ordered<'_> {
    /// Its form's name, as a profile's span names it: `Group` is the block's hashed index the join program read.
    fn form_name(&self) -> &'static str {
        match &self.form {
            Form::Runs { .. } => "runs (sorted orders)",
            Form::All(..) => "all rows",
            Form::Keyed(..) => "keyed column",
            Form::Group(..) => "group (block hashed index)",
            Form::Source(..) => "source (a call a key)",
            Form::Tested(..) => "tested (a view's test)",
            Form::ByValue(..) => "by value",
            Form::Ranged(..) => "ranged",
            Form::Hashed(..) => "sorted hash",
            Form::HashedRows(..) => "sorted hash rows",
            Form::Holds(..) => "holds (a set's test)",
            Form::Own { .. } => "own (a node read)",
            Form::Read { .. } => "read (a view's values as found)",
            Form::Listed(..) => "listed (a view's places)",
            Form::Places(..) => "places (a block's)",
            Form::Bits(..) => "value bitmaps",
            Form::None => "none",
        }
    }
    /// Each of `n` keys' bucket of index `i` of `rel`: the keys' hashes made a column at a time over the chunk, then
    /// each bucket's rows of the key's tag (`Relation::group_of_tag`, decision 0671's marks), checked against the keys
    /// by the step.
    #[inline(never)]
    fn groups(&self, rel: &rerail_blocks::relation::Relation, i: usize, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        // The index's buckets resolved once for the keys (`Buckets`), not its fields loaded again a key.
        let buckets = rel.buckets_marked(i);
        // Each key's hash made as its bucket is read: an array of a chunk's hashes filled first (`[SEED; CHUNK]`) was
        // annotation_reachable's largest cost by class, chunks of a few keys each.
        for j in 0..n {
            let h = (0..nkeys).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q * CHUNK + j]));
            buckets.group_of_tag(h, |id| {
                if !(self.some_dead && self.dead.of(id)) {
                    spans.push((j as u16, id, id + 1));
                }
            });
        }
        counted(super::CLASS_BUCKETS);
    }
    /// Whether some row of `n` keys' each bucket of index `i` of `rel` holds the key in view columns `cols` (a view's
    /// membership test, `Form::Tested`): a key held one candidate, its answer.
    #[inline(never)]
    fn group_tests(&self, rel: &rerail_blocks::relation::Relation, i: usize, cols: &[usize], kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let buckets = rel.buckets_marked(i);
        for j in 0..n {
            let h = (0..cols.len()).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q * CHUNK + j]));
            let mut held = false;
            buckets.group_of_tag(h, |r| held = held || cols.iter().enumerate().all(|(q, &c)| self.data.get(r, c) == kv[q * CHUNK + j]));
            if held {
                spans.push((j as u16, 0, 1));
            }
        }
    }
    /// A membership test's `n` keys merged with the order (`Merged`): a held key's one span its answer, as the hash's.
    /// `false` (nothing done) once the keys out of the order's order are too many: the hash's from then on.
    fn merged_tests(&self, m: &Merged, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) -> bool {
        let &Data::Rows(data) = &self.data else { unreachable!("an order of a relation's own rows") };
        let w = m.perm.len();
        let key_of = |j: usize| {
            let mut key = [0i64; MAX_KEY];
            for (t, &q) in m.perm.iter().enumerate() {
                key[t] = kv[q * CHUNK + j];
            }
            key
        };
        // The chunk's keys in its order where they come in the order's, from the last chunk's last; else sorted.
        let mut by = [0u16; CHUNK];
        let by = &mut by[..n];
        for (i, b) in by.iter_mut().enumerate() {
            *b = i as u16;
        }
        let mut last = m.last.borrow_mut();
        let in_order = (0..n).all(|j| {
            let k = key_of(j);
            let prev = if j == 0 { *last } else { Some(key_of(j - 1)) };
            prev.is_none_or(|p| p[..w] <= k[..w])
        });
        if !in_order {
            m.out.set(m.out.get() + 1);
            if m.out.get() > MERGE_BREAKS {
                m.on.set(false);
                return false;
            }
            by.sort_unstable_by(|&a, &b| key_of(a as usize)[..w].cmp(&key_of(b as usize)[..w]));
        }
        counted(super::CLASS_MERGED);
        let mut hints = self.hints.borrow_mut();
        let mut held = [false; CHUNK];
        for &j in by.iter() {
            let j = j as usize;
            let key = key_of(j);
            let found = m.order.find_at(data, self.k, &key[..w], None, &mut hints);
            held[j] = found.parts().any(|part| match part {
                runs::Part::Rows(lo, hi) => (lo..hi).any(|id| !(self.some_dead && self.dead.of(id))),
                runs::Part::Ids(ids) => ids.iter().any(|&id| !(self.some_dead && self.dead.of(id))),
            });
        }
        if n > 0 {
            *last = Some(key_of(by[n - 1] as usize));
        }
        for (j, &h) in held[..n].iter().enumerate() {
            if h {
                spans.push((j as u16, 0, 1));
            }
        }
        true
    }
    #[inline(always)]
    fn push_range(&self, j: u16, lo: u32, hi: u32, spans: &mut Vec<(u16, u32, u32)>) {
        if !self.some_dead {
            if lo < hi {
                spans.push((j, lo, hi));
            }
            return;
        }
        for id in lo..hi {
            if !self.dead.of(id) {
                spans.push((j, id, id + 1));
            }
        }
    }
    #[inline(always)]
    fn push_ids(&self, j: u16, ids: &[u32], spans: &mut Vec<(u16, u32, u32)>) {
        for &id in ids {
            if !(self.some_dead && self.dead.of(id)) {
                spans.push((j, id, id + 1));
            }
        }
    }
}

impl At for Ordered<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.data.get(p, self.cols[c])
    }
}

impl Probed for Ordered<'_> {
    const EXACT: bool = false;
    fn empty(&self) -> bool {
        matches!(self.form, Form::None)
    }
    #[inline(always)]
    fn exact(&self) -> bool {
        // A sorted order whose leading columns are every key, with no rows past it (`pending`), and a value-keyed
        // index, find the key's rows alone: no candidate compared again (`rf_site`'s 530,039 `kind` rows each read back
        // and compared, 74 ms of the class's 196 where the walk's whole join took 144).
        match &self.form {
            Form::Tested(..) | Form::Hashed(..) | Form::Holds(..) | Form::Own { .. } | Form::ByValue(..) => true,
            Form::Runs { perm, pending: None, .. } => perm.len() == self.nkeys,
            _ => false,
        }
    }
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        // `RERAIL_SPIKE_INDEX`: each form's keys, spans found and time, over the run (a spike, `spike_probe`).
        let spike = spike_probe::on().then(|| (std::time::Instant::now(), spans.len()));
        let from = spans.len();
        self.found(nkeys, kv, n, spans);
        if !self.repeat.is_empty() {
            self.pass_repeats(spans, from);
        }
        if let Some((t0, s0)) = spike {
            spike_probe::add(&self.form, n, spans.len() - s0, t0.elapsed().as_nanos() as u64);
        }
        // `RERAIL_PROFILE_PROBES=1`: the keys it was asked and the rows it found, under its span's name less the keys a
        // call (`found`), so its span's CPU divides by its keys.
        if let Some(l) = &self.label {
            let rows: usize = spans[from..].iter().map(|&(_, lo, hi)| (hi - lo) as usize).sum();
            crate::code_rule_dsl::prof::count_named_args(format_args!("class probe keys: {} {l}", self.form_name()), n);
            crate::code_rule_dsl::prof::count_named_args(format_args!("class probe rows: {} {l}", self.form_name()), rows);
        }
    }
}

impl Ordered<'_> {
    /// Passes over the candidates found from `from` on that repeat the one before them of their key on the columns
    /// the rule reads (`repeat`): a column at a time over them all (`FactRows::gather`), each candidate compared with
    /// the one just before it (equal on every column to it, it is equal to the one kept before it); the spans made
    /// again of those kept, in order. A candidate read a value at a time cost flow0 more than the bindings it saved.
    #[inline(never)]
    fn pass_repeats(&self, spans: &mut Vec<(u16, u32, u32)>, from: usize) {
        let (ids, vals, keep) = &mut *self.passed.borrow_mut();
        ids.clear();
        keep.clear();
        for &(j, lo, hi) in &spans[from..] {
            for id in lo..hi {
                ids.push(id);
                // Its key's place, a candidate's first rival its key's candidate before it.
                keep.push(j);
            }
        }
        let n = ids.len();
        if n < 2 {
            return;
        }
        // `dup[t]`: candidate t is its key's candidate before it again, so far on every column compared.
        let mut dup: Vec<bool> = (0..n).map(|t| t > 0 && keep[t] == keep[t - 1]).collect();
        vals.resize(n, 0);
        for &c in &self.repeat {
            match &self.data {
                Data::Rows(rows) => rows.gather(c, ids, vals),
                d => {
                    for (v, &id) in vals.iter_mut().zip(ids.iter()) {
                        *v = d.get(id, c);
                    }
                }
            }
            for t in 1..n {
                dup[t] &= vals[t] == vals[t - 1];
            }
        }
        let passed = dup.iter().filter(|&&d| d).count();
        if passed == 0 {
            return;
        }
        spans.truncate(from);
        for t in (0..n).filter(|&t| !dup[t]) {
            let (j, id) = (keep[t], ids[t]);
            let ours = spans.len() > from;
            match spans.last_mut() {
                Some(l) if ours && l.0 == j && l.2 == id => l.2 = id + 1,
                _ => spans.push((j, id, id + 1)),
            }
        }
        REPEATS.fetch_add(passed as u64, std::sync::atomic::Ordering::Relaxed);
        REPEATED.with(|r| r.set(r.get() + passed as u64));
    }

    /// Passes over a candidate equal to the one before it of its key on relation columns `cols` (`repeat`), where they
    /// are fewer than the relation's (else two rows equal on them are one row) and it lists its candidates (not a
    /// membership's answers, `exact`).
    fn repeating(mut self, cols: Vec<usize>) -> Self {
        // `RERAIL_CLASS_REPEATS=0`: every candidate taken (the skip's A/B).
        let on = crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_CLASS_REPEATS").is_none_or(|v| v != "0"));
        if on && !cols.is_empty() && cols.len() < self.k && cols.len() <= MAX_KEY && !matches!(self.form, Form::Tested(..) | Form::Hashed(..) | Form::None) {
            self.repeat = cols;
        }
        self
    }

    fn found(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        // `RERAIL_PROFILE_PROBES=1`, profiled: each chunk's probe under its form's name, so a stratum's probe time splits
        // by what it reads. A measurement aid alone: a span a chunk (7.5 M on `all`, a span's names made, its CPU clock
        // read twice) put 7.9 s on the classes' profiled strata CPU against the walk's.
        // Named by the relation and its keys, and the keys a call (1, under 16, under 256, more): a probe a key reads
        // otherwise than one a chunk.
        let _form = self.label.as_ref().map(|l| crate::code_rule_dsl::logic::profile::span(|| format!("class probe: {} {l} n{}", self.form_name(), match n { 0..=1 => "1", 2..16 => "<16", 16..256 => "<256", _ => "256+" })));
        match &self.form {
            Form::Runs { order, perm, wave, pending } => {
                // The chunk's keys searched in the order's order: each run searched forward from where the key before
                // ended (`hints`), one merge of the keys with the runs, not a search of each run's whole a key. Their
                // spans are then put in the keys' places' order, as the step reads them.
                let &Data::Rows(data) = &self.data else { unreachable!("an order of a relation's own rows") };
                let mut hints = self.hints.borrow_mut();
                let mut bufs = self.bufs.borrow_mut();
                let ChunkBufs { by, at: found_at, .. } = &mut *bufs;
                by.clear();
                by.extend(0..n as u16);
                found_at.clear();
                found_at.resize(n, (0, 0));
                let m = perm.len();
                // By packed keys in lanes (`keysort`), keys already in order as they are; by comparison where even
                // ranked the packed keys need more than 63 bits.
                if n > 1 {
                    counted(super::CLASS_MERGED);
                }
                if n > 1 && !super::keysort::sorted_slots(kv, perm, n, by) {
                    by.sort_unstable_by(|&a, &b| {
                        let (a, b) = (a as usize, b as usize);
                        (0..m).map(|t| kv[perm[t] * CHUNK + a].cmp(&kv[perm[t] * CHUNK + b])).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
                    });
                }
                let mut tmp = self.scratch.borrow_mut();
                tmp.clear();
                let mut key = [0i64; MAX_KEY];
                for &j in by.iter() {
                    let j = j as usize;
                    for (t, &q) in perm.iter().enumerate() {
                        key[t] = kv[q * CHUNK + j];
                    }
                    let from = tmp.len() as u32;
                    let mut found = order.find_at(data, self.k, &key[..m], *wave, &mut hints);
                    // Narrowed to the range where the walk narrows it (`cands::candidates`): an order of every key whose
                    // next column is the range's, its key's rows in that column's order (`Part::within` searches them).
                    if let Some(r) = &self.range
                        && m == nkeys
                        && order.cols.get(m) == Some(&r.col)
                    {
                        let (lo, hi) = r.ends(nkeys, kv, j, self.cells);
                        found = found.within(data, self.k, r.col, lo, hi);
                    }
                    for part in found.parts() {
                        match part {
                            runs::Part::Rows(lo, hi) => self.push_range(j as u16, lo, hi, &mut tmp),
                            runs::Part::Ids(ids) => self.push_ids(j as u16, ids, &mut tmp),
                        }
                    }
                    if let Some((lo, hi)) = *pending {
                        self.push_range(j as u16, lo, hi, &mut tmp);
                    }
                    found_at[j] = (from, tmp.len() as u32);
                }
                for &(a, b) in found_at.iter() {
                    spans.extend_from_slice(&tmp[a as usize..b as usize]);
                }
            }
            &Form::Listed(ids) => {
                for j in 0..n {
                    self.push_ids(j as u16, ids, spans);
                }
            }
            &Form::All(lo, hi) => {
                for j in 0..n {
                    self.push_range(j as u16, lo, hi, spans);
                }
            }
            &Form::Keyed(rel, lead) => {
                for j in 0..n {
                    let r = rel.keyed_rows(kv[lead * CHUNK + j]);
                    self.push_range(j as u16, r.start, r.end, spans);
                }
            }
            &Form::Group(rel, i) => {
                // A derived input's block index asked by the chunk's keys' hashes at once (the walk's
                // `cands::ask_derived_chunk`, counted as it is); a view's is its source's.
                if matches!(self.data, Data::Rows(_)) {
                    super::run_counts().chunk_asks[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                self.groups(rel, i, nkeys, kv, n, spans)
            }
            &Form::Places(rel, i, ids) => {
                let from = spans.len();
                self.groups(rel, i, nkeys, kv, n, spans);
                if let Some(ids) = ids {
                    for (_, lo, hi) in &mut spans[from..] {
                        // A bucket's rows are single places (`groups`): each its source's row.
                        *lo = ids[*lo as usize];
                        *hi = *lo + 1;
                    }
                }
            }
            Form::Bits(ix, at) => {
                let mut keyed: Vec<(&super::bitmaps::ValueBitmaps, i64)> = Vec::with_capacity(at.len());
                for j in 0..n {
                    keyed.clear();
                    keyed.extend(ix.value_bits.iter().zip(at).map(|((_, b), &q)| (&**b, kv[q * CHUNK + j])));
                    super::bitmaps::holding(&keyed).any(|id| {
                        if !(self.some_dead && self.dead.of(id)) {
                            spans.push((j as u16, id, id + 1));
                        }
                        false
                    });
                }
            }
            Form::Source(v, cols, lead, buf, grows) => {
                if let Some((ib, i)) = grows.block(n) {
                    return self.groups(ib.relation(), *i, nkeys, kv, n, spans);
                }
                // The chunk's keys looked up together: one lookup of the source by their lead values.
                {
                    let (rows, sorted) = &mut *self.batch.borrow_mut();
                    rows.clear();
                    if v.keyed_batch(cols, kv, n, *lead, rows, sorted) {
                        for &(j, r) in rows.iter() {
                            if !(self.some_dead && self.dead.of(r)) {
                                spans.push((j, r, r + 1));
                            }
                        }
                        return;
                    }
                }
                // A view whose lookup is not by its lead's values (constants of its own, columns looked up together):
                // a key at a time, counted.
                crate::code_rule_dsl::prof::count("setfix class: view keys looked up one at a time", n);
                let (buf, last) = &mut *buf.borrow_mut();
                let mut key = [0i64; MAX_KEY];
                for j in 0..n {
                    for (q, k) in key[..nkeys].iter_mut().enumerate() {
                        *k = kv[q * CHUNK + j];
                    }
                    if last.is_none_or(|l| l[..nkeys] != key[..nkeys]) {
                        v.find_keyed_into(cols, &key[..nkeys], *lead, buf);
                        *last = Some(key);
                    }
                    self.push_ids(j as u16, buf, spans);
                }
            }
            Form::Read { v, cols, lead, need, cursor, rows } => {
                let w = v.cols.len();
                let mut rows = rows.borrow_mut();
                rows.clear();
                let mut cursor = cursor.borrow_mut();
                let mut key = [0i64; MAX_KEY];
                let mut last: Option<([i64; MAX_KEY], u32, u32)> = None;
                for j in 0..n {
                    for (q, k) in key[..nkeys].iter_mut().enumerate() {
                        *k = kv[q * CHUNK + j];
                    }
                    if let Some((l, a, b)) = last
                        && l[..nkeys] == key[..nkeys]
                    {
                        if a < b {
                            spans.push((j as u16, a, b));
                        }
                        continue;
                    }
                    let keys = &key[..nkeys];
                    let at = (rows.len() / w) as u32;
                    // Each match's values straight into the rows as the source finds them, each checked against its key
                    // (`need` holds the key's columns): the walk's stream, no list of them first (`within`'s 1.1 M matches
                    // were listed, then copied).
                    let read = v.read_found(cols, keys, *lead, *need, &mut cursor, &mut |_, vals| {
                        if cols.iter().zip(keys).all(|(&c, &x)| vals[c] == x) {
                            rows.extend_from_slice(&vals[..w]);
                        }
                    });
                    match read {
                        true => {}
                        // No read as found (the source's): its rows listed, each checked against its key, the columns
                        // the probe reads read.
                        false => v.each_keyed(cols, keys, *lead, &mut |r| {
                            let val = |c: usize| v.src.value(r as usize, v.cols[c]);
                            if cols.iter().zip(keys).all(|(&c, &x)| val(c) == x) {
                                rows.extend((0..w).map(|c| if *need >> c & 1 != 0 { val(c) } else { 0 }));
                            }
                        }),
                    }
                    let to = (rows.len() / w) as u32;
                    if to > at {
                        spans.push((j as u16, at, to));
                    }
                    last = Some((key, at, to));
                }
            }
            Form::Tested(v, cols, lead, cursor, grows) => {
                if let Some((ib, i)) = grows.block(n) {
                    return self.group_tests(ib.relation(), *i, cols, kv, n, spans);
                }
                let mut cursor = cursor.borrow_mut();
                let mut key = [0i64; MAX_KEY];
                for j in 0..n {
                    for (q, k) in key[..nkeys].iter_mut().enumerate() {
                        *k = kv[q * CHUNK + j];
                    }
                    let key = &key[..nkeys];
                    let held = v.tests_keys(cols, key, *lead, &mut cursor).unwrap_or_else(|| {
                        let mut hit = false;
                        v.each_keyed(cols, key, *lead, &mut |r| hit = hit || cols.iter().zip(key).all(|(&c, &k)| self.data.get(r, c) == k));
                        hit
                    });
                    if held {
                        spans.push((j as u16, 0, 1));
                    }
                }
            }
            Form::Own { v, cols, lead, own, col, reads, checks, eqs, cursor, out, rows } => {
                let mut bufs = self.bufs.borrow_mut();
                let ChunkBufs { nodes, found, .. } = &mut *bufs;
                nodes.clear();
                nodes.extend_from_slice(&kv[own * CHUNK..own * CHUNK + n]);
                let k = reads.len();
                let mut out = out.borrow_mut();
                out.clear();
                out.resize(n * k, 0);
                found.clear();
                found.resize(n, 0);
                let read = v.src.read_own_batch(*col, nodes, reads, &mut out, found, &mut cursor.borrow_mut());
                debug_assert!(read, "a node read's source reads batches (checked when it was chosen)");
                super::kinds::count_for_tests(n);
                let mut key = [0i64; MAX_KEY];
                if let Some(rows) = rows {
                    // A read that binds: each holding row's view columns into the batch, its place there.
                    super::run_counts().view_looks.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
                    let (w, own_col) = (v.cols.len(), cols[*own]);
                    let mut rows = rows.borrow_mut();
                    rows.clear();
                    for j in 0..n {
                        match found[j] {
                            0 => {}
                            1 => {
                                if checks.iter().all(|&(q, at)| out[j * k + at] == kv[q * CHUNK + j]) && eqs.iter().all(|&(at, x)| out[j * k + at] == x) {
                                    let at = (rows.len() / w) as u32;
                                    // `reads` are the view's columns but its own, in order (`own_form`).
                                    let mut r = 0;
                                    for c in 0..w {
                                        if c == own_col {
                                            rows.push(nodes[j]);
                                        } else {
                                            rows.push(out[j * k + r]);
                                            r += 1;
                                        }
                                    }
                                    spans.push((j as u16, at, at + 1));
                                }
                            }
                            _ => {
                                for (q, x) in key[..nkeys].iter_mut().enumerate() {
                                    *x = kv[q * CHUNK + j];
                                }
                                let key = &key[..nkeys];
                                let at = (rows.len() / w) as u32;
                                v.each_keyed(cols, key, *lead, &mut |r| {
                                    let val = |c: usize| v.src.value(r as usize, v.cols[c]);
                                    if cols.iter().zip(key).all(|(&c, &x)| val(c) == x) {
                                        rows.extend((0..w).map(val));
                                    }
                                });
                                let to = (rows.len() / w) as u32;
                                if to > at {
                                    spans.push((j as u16, at, to));
                                }
                            }
                        }
                    }
                    return;
                }
                for j in 0..n {
                    let held = match found[j] {
                        0 => false,
                        1 => checks.iter().all(|&(q, at)| out[j * k + at] == kv[q * CHUNK + j]) && eqs.iter().all(|&(at, x)| out[j * k + at] == x),
                        _ => {
                            for (q, x) in key[..nkeys].iter_mut().enumerate() {
                                *x = kv[q * CHUNK + j];
                            }
                            let key = &key[..nkeys];
                            let mut hit = false;
                            v.each_keyed(cols, key, *lead, &mut |r| hit = hit || cols.iter().zip(key).all(|(&c, &x)| self.data.get(r, c) == x));
                            hit
                        }
                    };
                    if held {
                        spans.push((j as u16, 0, 1));
                    }
                }
            }
            &Form::Holds(v, cols, lead) => {
                let mut key = [0i64; MAX_KEY];
                let mut eq = [(0usize, 0i64); MAX_KEY];
                for j in 0..n {
                    for (q, k) in key[..nkeys].iter_mut().enumerate() {
                        *k = kv[q * CHUNK + j];
                    }
                    let key = &key[..nkeys];
                    for (t, (&c, &k)) in cols.iter().zip(key).enumerate() {
                        eq[t] = (v.cols[c], k);
                    }
                    let held = v.src.holds(&eq[..cols.len()]).unwrap_or_else(|| {
                        let mut hit = false;
                        v.each_keyed(cols, key, lead, &mut |r| hit = hit || cols.iter().zip(key).all(|(&c, &k)| self.data.get(r, c) == k));
                        hit
                    });
                    if held {
                        spans.push((j as u16, 0, 1));
                    }
                }
            }
            &Form::ByValue(rel, ix) => {
                // The chunk's keys asked by value, a chunk at once (the walk's `cands::ask_chunk`, counted as it is).
                super::run_counts().chunk_asks[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let mut hints = self.hints.borrow_mut();
                for (j, &key) in kv[..n].iter().enumerate() {
                    if let Some(ids) = ix.by_value(rel, key, &mut hints[0]) {
                        self.push_ids(j as u16, ids, spans);
                    }
                }
            }
            &Form::Ranged(jr, store, src) => {
                let r = self.range.as_ref().expect("a ranged probe's range");
                let mut hints = self.hints.borrow_mut();
                // An input whose order leads with the range's column (the walk's `index_then`): each key's range of
                // it found in place, two searches a run, the chunk's keys one after another from where the last ended.
                if let Src::In(ri, xi) = src
                    && let (rel, ix) = jr.src_in(ri, xi)
                    && ix.then == Some(r.col)
                    && let Some(index) = ix.runs(rel)
                {
                    for j in 0..n {
                        let (lo, hi) = r.ends(nkeys, kv, j, self.cells);
                        let found = index.find_at(&rel.rows, rel.k, &[], None, &mut hints).within(&rel.rows, rel.k, r.col, lo, hi);
                        for part in found.parts() {
                            match part {
                                runs::Part::Rows(a, b) => self.push_range(j as u16, a, b, spans),
                                runs::Part::Ids(ids) => self.push_ids(j as u16, ids, spans),
                            }
                        }
                    }
                    return;
                }
                crate::code_rule_dsl::prof::count("setfix class: ranged keys read by the walk's candidates", n);
                let mut ids = Vec::new();
                for j in 0..n {
                    let (lo, hi) = r.ends(nkeys, kv, j, self.cells);
                    let (_, cands) = super::cands::candidates(jr, src, store, &[], &[], &mut hints, &mut LastProbe::default(), 0, Some((r.col, lo, hi)), false);
                    ids.clear();
                    cands.any(|id| {
                        ids.push(id);
                        false
                    });
                    self.push_ids(j as u16, &ids, spans);
                }
            }
            Form::Hashed(hashing, at, cols) => {
                if let Some(m) = &hashing.merged
                    && m.on.get()
                    && self.merged_tests(m, kv, n, spans)
                {
                    return;
                }
                let hashed = hashing.ix.hashed(hashing.rel);
                counted(super::CLASS_HASHED);
                // The chunk's keys asked by their hashes, a word at once (the walk's `cands::ask_derived_chunk`).
                super::run_counts().chunk_asks[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let mut hs = [0u64; 64];
                let mut out = [(0u32, 0u32); 64];
                for w in (0..n).step_by(64) {
                    let m = (n - w).min(64);
                    for (t, h) in hs[..m].iter_mut().enumerate() {
                        *h = super::sorted_hash::hash_key(at.iter().map(|&q| kv[q * CHUNK + w + t]));
                    }
                    let live = if m == 64 { u64::MAX } else { (1u64 << m) - 1 };
                    hashed.candidates_word(&hs, live, &mut out);
                    for (t, &found) in out[..m].iter().enumerate() {
                        let j = w + t;
                        let held = hashed.ids(found).iter().any(|&id| {
                            !(self.some_dead && self.dead.of(id)) && cols.iter().zip(at.iter()).all(|(&c, &q)| self.data.get(id, c) == kv[q * CHUNK + j])
                        });
                        if held {
                            spans.push((j as u16, 0, 1));
                        }
                    }
                }
            }
            Form::HashedRows(hashed, at, cols) => {
                counted(super::CLASS_HASHED);
                let mut hs = [0u64; 64];
                let mut out = [(0u32, 0u32); 64];
                for w in (0..n).step_by(64) {
                    let m = (n - w).min(64);
                    for (t, h) in hs[..m].iter_mut().enumerate() {
                        *h = super::sorted_hash::hash_key(at.iter().map(|&q| kv[q * CHUNK + w + t]));
                    }
                    let live = if m == 64 { u64::MAX } else { (1u64 << m) - 1 };
                    hashed.candidates_word(&hs, live, &mut out);
                    for t in 0..m {
                        let j = w + t;
                        for &id in hashed.ids(out[t]) {
                            if !(self.some_dead && self.dead.of(id)) && cols.iter().zip(at.iter()).all(|(&c, &q)| self.data.get(id, c) == kv[q * CHUNK + j]) {
                                spans.push((j as u16, id, id + 1));
                            }
                        }
                    }
                }
            }
            Form::None => {}
        }
    }
}

/// The head's rows, as the walk's `emit_head` makes them: its terms of each row's slots, each offered to the head's
/// fresh rows (counted in `emitted`), up to the run's width cap (decision 0462); or collected.
pub(super) struct Heads<'a> {
    st: RefCell<HeadState<'a>>,
}

struct HeadState<'a> {
    terms: Vec<Out>,
    /// Where a term is a made text (`Out::Made`): its rows held until the run's texts are interned in one batch.
    made: Option<MadeHead<'a>>,
    fresh: &'a mut [Fresh],
    head: usize,
    rel: Option<&'a Rel>,
    cap: usize,
    n: u64,
    error: Option<Error>,
    row: Vec<i64>,
    collect: Option<&'a mut Vector<i64>>,
    /// The check's (`Mode::Check`): the rows made, kept here, none offered.
    aside: Option<Vec<i64>>,
    /// A chunk's rows, offered to the head's fresh rows in one batch (`emit_all`), and how many.
    batch: Vec<i64>,
    batched: usize,
    /// The order its plan says its rows arrive in (`planned_arrives`, AD-010): its rows a planned run of the head's
    /// fresh rows where it covers the head's first order, and debug builds check each row offered by it.
    order: Option<HeadOrder>,
}

/// A class run's planned order: its columns, the last row offered, and whether its rows are a planned run.
struct HeadOrder {
    cols: Vec<usize>,
    last: Option<Vec<i64>>,
    /// Planned runs of the head's fresh rows (AD-010), led by the first order's first `led` columns alone (AD-013).
    led: Option<usize>,
    runs: bool,
    /// Each recorded run of its scan: its first place in the scan, the head's order from it, and its leading columns
    /// (`led`). The scan is read a window a run, each window's head rows a planned run of their own.
    parts: Vec<(u32, Vec<usize>, Option<usize>)>,
    /// Where its scan's rows are a binding's ids of a range read as it lies (`RangedFirst`): each part's first row id,
    /// its place among each binding's ids found when they are (`parts`).
    starts: Option<Vec<u32>>,
    /// The class's plan, as a violation of its order says it (`order_verify`); empty when no check is made.
    spec: String,
}

/// A head's made texts, as the walk's morsels defer theirs (`Deferred`, `settle_deferred`): each row held with its
/// made terms' indexes into `order` (the book's places in first-read order), then the texts not yet interned
/// interned in one `intern_all`, the held rows' indexes read as their atoms, and the rows passed on. Per text, under
/// the arena's lease and write lock, `syms.id` was the class's head's whole cost (91.7 ms of `reference_def`'s
/// 0.26 s; the walk's 0.6 ms).
struct MadeHead<'a> {
    book: Texts,
    /// Per book place, its index in `order` plus one (0: not read yet).
    index: Vec<u32>,
    order: Vec<usize>,
    /// The atoms of `order`'s first texts, interned so far.
    atoms: Vec<i64>,
    held: Vec<i64>,
    /// The planned runs (AD-010) started while rows are held, each its first held row and its lead
    /// (`Fresh::plan_run_led`): each starts where its rows do when the held rows are offered (`HeadState::settle`).
    runs: Vec<(usize, Option<usize>)>,
    syms: &'a mut Interner,
}

impl MadeHead<'_> {
    /// The index of book place `at`, the first read of it taking the next.
    fn index(&mut self, at: usize) -> i64 {
        if self.index.len() <= at {
            self.index.resize(at + 1, 0);
        }
        if self.index[at] == 0 {
            self.order.push(at);
            self.index[at] = self.order.len() as u32;
        }
        i64::from(self.index[at] - 1)
    }
    /// The texts read since the last settle interned, one batch (a morsel's deferred values where the walk defers).
    fn intern(&mut self) {
        let new = &self.order[self.atoms.len()..];
        if new.is_empty() {
            return;
        }
        let book = self.book.borrow();
        // SAFETY: the book's texts are its own (setfix's book holds every text it makes).
        let texts: Vec<&str> = new.iter().map(|&at| std::str::from_utf8(unsafe { book.get(at as i64) }.unwrap_or(&[])).expect("a made text of texts")).collect();
        if self.syms.deferred.is_some() {
            for t in texts {
                self.atoms.push(self.syms.id(t));
            }
            return;
        }
        match self.syms.atoms.intern_all(&texts) {
            Ok(a) => self.atoms.extend(a.iter().map(|&a| i64::from(a))),
            Err(e) => {
                self.syms.failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(|| e.to_string());
                self.atoms.resize(self.order.len(), -1);
            }
        }
    }
}

impl HeadState<'_> {
    /// A planned run of its rows starts (AD-010), the rows batched before it offered first. Where a made head holds
    /// its rows until their texts are interned (`MadeHead`), it starts at its first held row, when they are offered
    /// (`settle`): started now, every run would start before any of its rows and none would hold them.
    fn plan_run_led(&mut self, led: Option<usize>) {
        self.emit_all();
        let w = self.terms.len().max(1);
        match &mut self.made {
            Some(m) if self.aside.is_none() && self.collect.is_none() => m.runs.push((m.held.len() / w, led)),
            _ => self.fresh[self.head].plan_run_led(led),
        }
    }
    /// The rows made since the last (`batch`, `batched` of them, the head's terms each): set aside, collected, or
    /// offered to the head's fresh rows up to the run's width cap, in one batch (`Fresh::offer_batch`: their hashes
    /// made and their slots asked of memory ahead of the probes, where a row offered alone waited on two misses).
    fn emit_all(&mut self) {
        let n = std::mem::take(&mut self.batched);
        if n == 0 {
            return;
        }
        let batch = std::mem::take(&mut self.batch);
        match (&mut self.aside, &mut self.collect, self.rel) {
            (Some(out), _, _) => out.extend_from_slice(&batch),
            (None, Some(out), _) => out.extend_from_slice(&batch),
            (None, None, rel) => {
                let rel = rel.expect("a head relation where nothing collects");
                // Each row offered checked against its plan's order (AD-010), in the order the batch holds them.
                if rel.k > 0 && (cfg!(debug_assertions) || super::order_verify()) && let Some(o) = &mut self.order {
                    for row in batch.chunks_exact(rel.k) {
                        if let Some(last) = &o.last {
                            let on: &[usize] = if o.runs { &rel.idx[0].cols[..o.led.unwrap_or(rel.k)] } else { &o.cols };
                            if runs::cmp_vals(on, last, row).is_gt() {
                                super::order_violated(&rel.table, on, last, row, if o.spec.is_empty() { "a class's" } else { &o.spec });
                            }
                        }
                        o.last = Some(row.to_vec());
                        #[cfg(any(test, feature = "test-hooks"))]
                        super::ORDER_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                let fresh = &mut self.fresh[self.head];
                fresh.emitted += n as u64;
                if rel.k == 0 {
                    // A head of no terms: its one row (`offer_batch` reads rows of `k` values).
                    if fresh.n + rel.n >= self.cap {
                        self.error = Some(super::super::width::too_wide(&rel.table, self.cap));
                    } else {
                        fresh.offer(&[], rel);
                    }
                } else if !fresh.offer_batch(&batch, rel, self.cap) {
                    self.error = Some(super::super::width::too_wide(&rel.table, self.cap));
                }
            }
        }
        self.batch = batch;
        self.batch.clear();
    }
    /// The held rows (`MadeHead`) passed on, their texts interned in one batch.
    fn settle(&mut self) {
        let Some(mut m) = self.made.take() else { return };
        m.intern();
        let w = self.terms.len();
        // Offered together where nothing sets them aside or collects them (`Fresh::offer_batch`, as `Heads::take`).
        if self.aside.is_none() && self.collect.is_none() && self.error.is_none() {
            let rel = self.rel.expect("a head relation where nothing collects");
            let fresh = &mut self.fresh[self.head];
            fresh.emitted += (m.held.len() / w.max(1)) as u64;
            // Each stretch of held rows offered in the planned run started at its first row (`runs`), then the rest.
            let runs = std::mem::take(&mut m.runs);
            let rows = m.held.len() / w.max(1);
            let mut from = 0;
            // `None` past the last: the rest, no run started after it.
            for (to, led) in runs.iter().map(|&(at, led)| (at, Some(led))).chain([(rows, None)]) {
                if to > from {
                    self.row.clear();
                    for r in m.held[from * w..to * w].chunks_exact(w) {
                        self.row.extend(r.iter().zip(&self.terms).map(|(&v, t)| if matches!(t, Out::Made(_)) { m.atoms[v as usize] } else { v }));
                    }
                    if !fresh.offer_batch(&self.row, rel, self.cap) {
                        self.error = Some(super::super::width::too_wide(&rel.table, self.cap));
                        break;
                    }
                    from = to;
                }
                if let Some(led) = led {
                    fresh.plan_run_led(led);
                }
            }
            m.held.clear();
            self.made = Some(m);
            return;
        }
        for r in m.held.chunks_exact(w) {
            if self.error.is_some() {
                break;
            }
            self.batch.extend(r.iter().zip(&self.terms).map(|(&v, t)| if matches!(t, Out::Made(_)) { m.atoms[v as usize] } else { v }));
            self.batched += 1;
            if self.batched >= CHUNK {
                self.emit_all();
            }
        }
        self.emit_all();
        m.held.clear();
        self.made = Some(m);
    }
    /// The rows made so far, held ones too.
    fn aside_len(&self) -> usize {
        self.aside.as_ref().map_or(0, Vec::len) + self.made.as_ref().map_or(0, |m| if self.aside.is_some() { m.held.len() } else { 0 })
    }
}

/// A head term as the class reads it: a slot of its row, a constant (a preset slot's too), or a slot holding a made
/// text (its place in the run's book), its atom the head's.
#[derive(Clone, Copy)]
enum Out {
    Slot(usize),
    Const(i64),
    Made(usize),
}

impl Sink for Heads<'_> {
    fn take<const S: usize>(&self, _slots: &[usize], c: &Chunk<S>) {
        let st = &mut *self.st.borrow_mut();
        // The chunk's rows offered as one batch (`Fresh::offer_batch`: hashes made and the dedup tables' slots asked of
        // memory ahead of each offer), where every term is a slot or a constant and the rows go to the head: a row at a
        // time, each offer waited on its slots' lines. Not a head of no terms: `offer_batch` reads rows of `k` values,
        // and offered none of its one row (`emit_all` offers it); a guest's request (`string_annotation`'s) was lost.
        if st.error.is_none() && st.made.is_none() && st.aside.is_none() && st.collect.is_none() && let Some(rel) = st.rel.filter(|r| r.k > 0) {
            let mut rows = std::mem::take(&mut st.batch);
            rows.clear();
            let mut n = 0u64;
            c.each_live(|r| {
                let r = r & (CHUNK - 1);
                for t in &st.terms {
                    rows.push(match *t {
                        Out::Slot(s) => c.cols[s][r],
                        Out::Const(v) => v,
                        Out::Made(_) => unreachable!("a made text's head holds its rows"),
                    });
                }
                n += 1;
            });
            st.n += n;
            let fresh = &mut st.fresh[st.head];
            fresh.emitted += n;
            if !fresh.offer_batch(&rows, rel, st.cap) {
                st.error = Some(super::super::width::too_wide(&rel.table, st.cap));
            }
            // Left empty: `batch` holds the `batched` rows `emit_all` offers, none here.
            rows.clear();
            st.batch = rows;
            return;
        }
        // Its live rows read off its mask (`each_live`): a chunk's places listed into an array made zeroed, 2 KB a
        // chunk, cost more than the few rows annotation_reachable's chunks hold.
        c.each_live(|r| {
            if st.error.is_some() {
                return;
            }
            let r = r & (CHUNK - 1);
            st.row.clear();
            for t in &st.terms {
                st.row.push(match *t {
                    Out::Slot(s) => c.cols[s][r],
                    Out::Const(v) => v,
                    Out::Made(s) => st.made.as_mut().expect("a made text's book").index(c.cols[s][r] as usize),
                });
            }
            st.n += 1;
            if let Some(m) = &mut st.made {
                m.held.extend_from_slice(&st.row);
                // A runaway's guard: the rows held are past the run's width cap.
                if let Some(rel) = st.rel
                    && m.held.len() / st.terms.len().max(1) >= st.cap
                {
                    st.error = Some(super::super::width::too_wide(&rel.table, st.cap));
                    return;
                }
                return;
            }
            let HeadState { row, batch, .. } = st;
            batch.extend_from_slice(row);
            st.batched += 1;
        });
        st.emit_all();
    }
}

/// How a step runs in its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Scan,
    /// The bindings as rows (a batch's, else a run's one): a scan whose program is the rule's leading filters, its
    /// steps before its first atom that test the slots the bindings give (`look_rr_dk`'s `@doc(x) < key`). Named
    /// `Scan`, the source of its chain; its first atom a probe after it, keyed by the slots it bound.
    Bindings,
    Probe,
    Anti,
    Semi,
    /// A run of filters over the bindings (`Lt`, `Eq`, `Ne`, `Doc`, `DocOf` that tests, `In`): one row program, as
    /// the device's `FILTER` stage runs them.
    Filter,
    /// A run of slots set (`Let`, `DocOf` that binds): one map, as the device's.
    Map,
    /// A step that does nothing (`Unused`): every row passed on, as the device's.
    Pass,
    /// An aggregate (`Scalar`: a count, a sum, a least or a most) of each binding's matches, bound or tested.
    Agg,
    /// An atom over a view the device reads in place (`setfix::device_read`), or a first one keyed by constants alone
    /// (`class::first_by_consts`): the device's view parts, read by setfix's probe (`Viewed`).
    ViewScan,
    ViewJoin,
    ViewSemi,
    ViewAnti,
    /// The rest of the steps past the tail as one witness per binding (`device::witness_stage`, decision 0277): an
    /// atom over an input that binds, then its probes, of inputs or the component's relations (`witness_at`).
    Witness,
    /// A text a row makes (a cat, `str_concat`, a text function: `TextPart::Made`), as the device's `ROWTEXT` stage.
    MadeText,
    /// The text a `MadeText` just made, compared with a symbol (`TextPart::Is`), as the device's `TEXTOP` after it.
    TextIs,
    /// Two texts compared, a held cat's or a symbol's (`TextPart::Op`), as the device's `TEXTOP`.
    TextOp,
    /// A node's text whole (`rr_node_text_any`: `TextPart::Node`), read where its document's source lies through the
    /// walk's node source, as the device's node-text `ROWTEXT`.
    NodeText,
    /// Any other function of the row's values (`TextPart::Func`), computed as the walk computes it
    /// (`strings::functions::eval`): its number bound or compared, its text made or found.
    Func,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan | Kind::Bindings => "Scan",
            Kind::Probe => "Probe",
            Kind::Anti => "Anti",
            Kind::Semi => "Semi",
            Kind::Filter => "Filter",
            Kind::Map => "Map",
            Kind::Pass => "Pass",
            Kind::Agg => "Agg",
            Kind::ViewScan => "ViewScan",
            Kind::ViewJoin => "ViewJoin",
            Kind::ViewSemi => "ViewSemi",
            Kind::ViewAnti => "ViewAnti",
            Kind::Witness => "Witness",
            Kind::MadeText => "MadeText",
            Kind::TextIs => "TextIs",
            Kind::TextOp => "TextOp",
            Kind::NodeText => "NodeText",
            Kind::Func => "Func",
        }
    }
}

/// A rule's class, chosen from its steps once (`plan`): each step's part, and the slots bound before it. A walk
/// that offers its rows takes one witness past the tail (`cut`: its last step a semi-join there); one that collects
/// takes every row (`all`). Either is `None` where its chain of parts is not built. A walk that offers, with no cut
/// (an atom past its tail that binds), takes every row too: its head's rows the same, those past the first a binding
/// made again and dropped by the head's dedup (`kinds`).
pub(super) struct Plan {
    /// Whether a part folds a sum (`sums`).
    sum: bool,
    cut: Option<Vec<Kind>>,
    all: Option<Vec<Kind>>,
    /// The forms of a walk from a level's pairs (`level::Paired`): the pairs a scan in place of the first two steps.
    pcut: Option<Vec<Kind>>,
    pall: Option<Vec<Kind>>,
    /// Each part's: the slots bound before it, its steps (the first, how many), and its fused row program (an
    /// atom's, `JoinRule::device_fused_at`; a filter's).
    before: Vec<Vec<usize>>,
    steps: Vec<(usize, usize)>,
    fused: Vec<Option<rowcode::Fused>>,
    /// Each part's text, where it is a text part (`Kind::MadeText`, `TextIs`, `TextOp`).
    texts: Vec<Option<TextPart>>,
    /// The head's slots that hold a made text (its place in the run's book), interned at the head (`Out::Made`).
    made_head: Vec<usize>,
    /// Each joined head term's (`Term::Cat`) column and the slot its text is made into (a `made_head` slot).
    cat_head: Vec<(usize, usize)>,
    /// Each made text a negated atom reads (its slot) and the slot of its own that holds the atom it is, else
    /// `NO_ATOM` (`TextPart::Node`'s `none`): the negated atoms' keys read the latter (`anti_step`).
    anti: Vec<(usize, usize)>,
    /// Its first step's keys constants: a view's scan first reads its rows a window at a time (`ViewSetup::scan_rows`),
    /// under a budget or for each value.
    first_consts: bool,
}

/// A text a text part reads, as the device's operand (`Opnd`): a symbol (a slot's or a constant), a held cat of two
/// (dotted or not, read from its parts where it is read), or a text a part made (its slot's place in the run's book).
#[derive(Clone, Copy, Debug)]
enum TOp {
    Sym(Key),
    Cat(Key, Key, bool),
    Made(usize),
}

/// How a made text is made of its X (`Make`'s): X whole, a cat of X and Y, X between Y and Z (`str_between`), Y's every
/// place in X replaced by Z (`sql_replace`), a number's digits (`rr_to_string`, `zero_pad`'s width).
#[derive(Clone, Copy, Debug)]
enum TMake {
    Copy,
    Cat { dot: bool, y: TOp },
    Between { y: TOp, z: TOp },
    LitReplace { y: Key, z: Key },
    Digits { n: Key, width: Option<Key> },
    /// A split's part at the last "." (`Make::LastDot`).
    LastDot { after: bool },
}

/// A text part's text, as the device stages the step: a text made into slot `to` (its place in the run's book, or,
/// `found`, the atom it is, no row where none is: the walk's `PROBE_OUT`); a made text in slot `range` compared with
/// symbol `y`; two texts compared, or (`split`) a literal text test, X its patterns (a set, split at its separator,
/// as the walk's `strings::test` splits it), Y its subject. `op`: the two equal (0), X Y's prefix (1), its suffix (2).
/// `keep`: rows whose verdict holds kept (`eq`, a test wanted), else those whose does not (`ne`).
#[derive(Clone, Copy, Debug)]
enum TextPart {
    /// A made text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none is, or
    /// (`none` too) `NO_ATOM` there, which no relation holds (an atom's key, `Plan::anti`).
    Made { x: TOp, make: TMake, to: usize, found: bool, none: bool },
    Is { range: usize, y: Key, keep: bool },
    Op { x: TOp, y: TOp, op: u32, keep: bool, split: bool },
    /// Node `from`'s text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none
    /// is, or (`none` too) `NO_ATOM` there, which no relation holds (a negated atom's key, `Plan::anti`).
    Node { from: usize, to: usize, found: bool, none: bool },
    /// Its step's function (`Kind::Func`) into slot `to`, or (`test`) compared with it: a text made (its place in the
    /// book) or (`found`) the atom it is. `made`: bit `k` where argument `k` is a made text (read from the book).
    Func { to: usize, found: bool, test: bool, made: u8 },
    /// Its step's node read of a number (`NODE_NUMS`: `@node_path`'s path), through the step's node source as the
    /// walk's `func_value` reads it, into slot `to`, or (`test`) compared with it.
    NodeNum { to: usize, test: bool },
    /// Its step's text test (`Kind::Func`, `Step::Test` not a literal part's), the row kept where its verdict is the
    /// step's; `made` as `Func`'s, of its subject (bit 0) and pattern (bit 1).
    Test { made: u8 },
    /// Its step's string join (`Kind::Func`, `Step::StrJoin`): its matches' texts, sorted and distinct, joined, into
    /// slot `to` as a made text, or (`test`) found and compared with it.
    StrJoin { to: usize, test: bool },
}

/// The slots `step` binds.
fn binds_of(step: &Step) -> Vec<usize> {
    match step {
        Step::Atom { binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Let { a, .. } => vec![*a],
        Step::DocOf { out, bind: true, .. } | Step::Func { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } | Step::Cat { out, bind: true, .. } => vec![*out],
        Step::Split { a, b, .. } => a.iter().chain(b).copied().collect(),
        _ => Vec::new(),
    }
}

/// A record's most columns, parameters, binds and outputs, and operations (`metal_join::Stage`'s, which a part's
/// row program is read from: `rerail_join_classes::class::row_prog`).
const RECORD_MOST: usize = 16;
const RECORD_OPS: usize = 64;

/// Fused program `f` as a part's row program, into `prog`, as the device's record holds it (its `program` and
/// `binds`) and the class reads it back (`row_prog`): its columns read by `col` (an atom's row's column, or a
/// binding's slot), its parameters by `par`. `filter`: a filter's, whose binds of a slot to itself are left out. Why
/// none: a program larger than a record holds, an operation none holds, or a parameter `par` cannot read.
fn record_prog(f: &rowcode::Fused, col: &mut dyn FnMut(usize) -> Col, par: &mut dyn FnMut(Key) -> Result<Col, &'static str>, filter: bool, prog: &mut RowProg) -> Result<(), &'static str> {
    use rerail_compiler::block::{BlockOp, CmpOp, Rhs};
    let (ops, outputs) = (f.program.ops(), f.program.outputs());
    if f.columns.len() > RECORD_MOST || f.params.len() > RECORD_MOST || ops.len() > RECORD_OPS || outputs.len() > RECORD_MOST || f.steps > RECORD_MOST || f.binds.len() > RECORD_MOST {
        return Err("a row program larger than a record holds");
    }
    let cols = f.columns.iter().map(|w| match *w {
        rowcode::Word::Col(c) => Ok(Read { src: col(c), doc: false }),
        rowcode::Word::Doc(c) => Ok(Read { src: col(c), doc: true }),
        _ => Err("a fused test of an input"),
    }).collect::<Result<Vec<Read>, &'static str>>()?;
    let pars = f.params.iter().map(|p| Ok(Read { src: par(p.key)?, doc: p.doc })).collect::<Result<Vec<Read>, &'static str>>()?;
    prog.ops = ops.iter().map(|op| Ok(match *op {
        BlockOp::Cmp { col, op, rhs, width } => {
            let b = match rhs { Rhs::Col(c) => u32::from(c), Rhs::Param(p) => 0x8000_0000 | u32::from(p) };
            let o = match op { CmpOp::Eq => 0, CmpOp::Ne => 1, CmpOp::Lt => 2, CmpOp::Le => 3 };
            [0, u32::from(col), b, o | (u32::from(width) << 8)]
        }
        BlockOp::Const(0) => [1, 0, 0, 0],
        BlockOp::Const(u64::MAX) => [1, 1, 0, 0],
        BlockOp::Not(a) => [2, u32::from(a), 0, 0],
        BlockOp::And(a, b) => [3, u32::from(a), u32::from(b), 0],
        BlockOp::Or(a, b) => [4, u32::from(a), u32::from(b), 0],
        BlockOp::Xor(a, b) => [5, u32::from(a), u32::from(b), 0],
        BlockOp::AndNot(a, b) => [6, u32::from(a), u32::from(b), 0],
        _ => return Err("a row program's operation no record holds"),
    })).collect::<Result<Vec<[u32; 4]>, &'static str>>()?;
    prog.last = Some(u32::from(outputs[f.last]));
    prog.passed = f.passed.iter().map(|q| q.map(|k| u32::from(outputs[k]))).collect();
    for &(slot, b) in &f.binds {
        let read = match b {
            rowcode::Bind::Column(k) if filter && f.columns[k] == rowcode::Word::Col(slot) => continue,
            rowcode::Bind::Column(k) => cols[k],
            rowcode::Bind::Param(k) => pars[k],
        };
        prog.binds.push((Bind::Read(read), slot));
    }
    prog.cols = cols;
    prog.pars = pars;
    Ok(())
}

/// The class of `j`, where its shape has one: every step an atom of a component relation or of an input held as
/// rows (no view) probed by its order; its first a positive scan with no key; past the tail (`tail`) one witness, as
/// the walk's `cut_from` takes (`chain`: the device's `Witness`, or parts that make at most a row a binding, a last
/// step that binds a semi-join); its head slots and constants; and the chain of
/// parts built (`classes::BUILT`). `None`: it walks.
pub(super) fn plan(j: &JoinRule) -> Result<Plan, &'static str> {
    let Chain { kinds, cut, before, steps: spans, fused, texts, made_head, cat_head, anti } = chain(j)?;
    // A document read of a node cell (decision 0724 §9: below `1 << 32`, its document its base's) is the chunk's
    // cells' (`Cells::document`), as the walk's: each row program and map is given them (`docs_of`,
    // `rowprog::doc_of`), so such a rule has its class (`parsed_strings_are_reached_through_parsed`).
    let steps = &j.steps;
    let built = |kinds: Vec<Kind>| {
        let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
        let built = rerail_join_classes::class::built(&names);
        // Each chain the site looks up and finds no class of, as the site names it: what `join-lab gen-classes
        // --unfit` builds (`class::UNFIT`, `class::UNBUILT`), the cut's, the whole's, and each from a level's pairs.
        if !built && crate::code_rule_dsl::prof::on() {
            use rerail_join_classes::class::{UNBUILT, UNFIT};
            crate::code_rule_dsl::prof::count_named_args(format_args!("{UNFIT}{UNBUILT}{}", names.join(",")), 1);
        }
        built.then_some(kinds)
    };
    // From a level's pairs, the walk's first two steps' (each an input's rows, no view, each its own part): a scan of
    // the pairs (the second's fused steps its program's), and the parts after them.
    let pairs = steps.len() >= 2 && spans.len() >= 2 && spans[0] == (0, 1) && spans[1].0 == 1 && match (&steps[0], &steps[1]) {
        (Step::Atom { src: Src::In(r0, _), neg: false, .. }, Step::Atom { src: Src::In(r1, _), neg: false, .. }) => j.bound(r0).view.is_none() && j.bound(r1).view.is_none(),
        _ => false,
    };
    let paired = |k: &[Kind]| pairs.then(|| [&[Kind::Scan][..], &k[2..]].concat()).and_then(built);
    let (pcut, pall) = (cut.as_deref().and_then(paired), kinds.as_deref().and_then(paired));
    let (cut, all) = (cut.and_then(built), kinds.and_then(built));
    if cut.is_none() && all.is_none() && pcut.is_none() && pall.is_none() {
        return Err("no class of its parts built");
    }
    let first_consts = matches!(&steps[0], Step::Atom { keys, .. } if keys.iter().all(|&(_, k)| matches!(k, Key::Const(_))));
    let sum = steps.iter().any(|s| matches!(s, Step::Scalar { kind: ScalarKind::Sum, .. }));
    Ok(Plan { sum, cut, all, pcut, pall, before, steps: spans, fused, texts, made_head, cat_head, anti, first_consts })
}

/// A rule's chain of parts (`chain`): each part's kind (every step's, `kinds`; an offering walk's, `cut`), the slots
/// bound before it, its steps (the first, how many), and its fused row program.
struct Chain {
    /// None where a step past a witness has no part (the offering walk's witness takes them).
    kinds: Option<Vec<Kind>>,
    cut: Option<Vec<Kind>>,
    before: Vec<Vec<usize>>,
    steps: Vec<(usize, usize)>,
    fused: Vec<Option<rowcode::Fused>>,
    texts: Vec<Option<TextPart>>,
    made_head: Vec<usize>,
    cat_head: Vec<(usize, usize)>,
    anti: Vec<(usize, usize)>,
}

std::thread_local! {
    /// The step `chain` last refused at, where a step's part refused (`refused_at`).
    static REFUSED_AT: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The step at which `j`'s chain of parts refuses (`chain`'s): `None` where its chain is made, or a refusal is of the
/// whole (its size) or of its head, not of a step (`walked`'s dump).
pub(super) fn refused_at(j: &JoinRule) -> Option<usize> {
    REFUSED_AT.set(None);
    let _ = chain(j);
    REFUSED_AT.take()
}

/// The parts of `j`'s steps, built or not, as the device's plan of them stages them (the shape's one form): an atom
/// with the filters after it fused (`JoinRule::device_fused_at`), a run of filters one, a run of slots set one. Every
/// step's (`kinds`; none where a step past a witness has no part), and an offering walk's past its tail (`cut`: one
/// witness, the device's where it stages one, else parts that make at most a row a binding, a last step that binds a
/// semi-join; none where an atom that binds lies past it, not last). Why it has none: a step no part is of.
fn chain(j: &JoinRule) -> Result<Chain, &'static str> {
    let steps = &j.steps;
    if steps.is_empty() || j.nslots > SLOTS || steps.len() + 1 > STEPS_MOST {
        return Err("its size");
    }
    // Where the chunk's nodes are cells (`JoinRule::cells`), a based cell's document is the cells' (`Cells::document`),
    // not its value's top half (0 for every one): each row program and map is given the cells' read (`docs_of`,
    // `rowprog::doc_of`), and a document range's ends are its document's cells (`Range::ends`), as the walk's. So such
    // a rule has its class (`a_based_cells_document_is_the_cells`; the guard that walked it came back in a merge of a
    // branch without that read, and walked 311 rules, 49.8 M join rows of idc_tree_new over all).
    let cut = tail(j);
    let (mut kinds, mut before, mut spans, mut fuseds, mut texts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut bound: Vec<usize> = Vec::new();
    let mut ts = TextState { held: Vec::new(), made: Vec::new(), extra: j.nslots, last: None, anti: Vec::new() };
    // Where the steps past the tail are one witness, as the device stages them: its part's place, and its step.
    let mut witness: Option<(usize, usize)> = None;
    let mut whole = true;
    let mut i = 0;
    while i < steps.len() {
        if witness.is_none() && i > 0 && witness_at(j, i, cut, &bound) {
            witness = Some((kinds.len(), i));
        }
        // A negated first step keyed by the run's bindings or constants (rf_head_open's `!kind(h, …)`): a scan of the
        // bindings first (`Kind::Bindings`, no step of its own), each tested by the step's anti-join (`part_at`).
        if i == 0 && matches!(&steps[0], Step::Atom { neg: true, keys, .. } if !keys.is_empty()) {
            before.push(Vec::new());
            kinds.push(Kind::Bindings);
            spans.push((0, 0));
            fuseds.push(None);
            texts.push(None);
        }
        // A text step's parts (`text_step`, the device's staging of it), else the step's part.
        let made = match text_step(j, i, &bound, &mut ts) {
            Some(r) => r.map(|ps| ps.into_iter().map(|(k, n, t)| (k, n, None, t)).collect::<Vec<_>>()),
            None => part_at(j, i, &bound, &ts).map(|(k, n, f)| vec![(k, n, f, None)]),
        };
        let made = match made {
            Ok(p) => p,
            // The walk that offers its rows runs the witness; one that collects walks.
            Err(_) if witness.is_some() => {
                before.push(bound.clone());
                whole = false;
                break;
            }
            Err(e) => {
                REFUSED_AT.set(Some(i));
                return Err(e);
            }
        };
        if made.iter().all(|p| p.3.is_none()) {
            ts.last = None;
        }
        let mut span = 0;
        for (kind, n, fused, text) in made {
            before.push(bound.clone());
            kinds.push(kind);
            spans.push((i + span, n));
            fuseds.push(fused);
            texts.push(text);
            span += n;
        }
        for s in &steps[i..i + span] {
            bound.extend(binds_of(s));
        }
        // A made text's atom for its negated atoms (`Plan::anti`): bound as its text is, carried to them.
        for &(_, to) in &ts.anti {
            if !bound.contains(&to) {
                bound.push(to);
            }
        }
        i += span;
    }
    // A joined head term (`Term::Cat`, a dotted cat, as the walk's `cat`): a text made after the steps into a slot of
    // the class's own, named at the head as a made text is (`made_head`).
    let mut cat_head = Vec::new();
    for (col, t) in j.out.iter().enumerate() {
        let Term::Cat(a, b) = *t else { continue };
        if witness.is_some() || !whole {
            return Err("a joined head past a witness");
        }
        let to = ts.extra;
        ts.extra += 1;
        let (x, y) = (ts.op(Key::Slot(a)), ts.op(Key::Slot(b)));
        before.push(bound.clone());
        kinds.push(Kind::MadeText);
        spans.push((steps.len() - 1, 0));
        fuseds.push(None);
        texts.push(Some(TextPart::Made { x, make: TMake::Cat { dot: true, y }, to, found: false, none: false }));
        ts.made.push(to);
        bound.push(to);
        cat_head.push((col, to));
    }
    if ts.extra > SLOTS {
        return Err("its size");
    }
    let mut made_head: Vec<usize> = ts.made.iter().copied().filter(|&x| j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x))).collect();
    made_head.extend(cat_head.iter().map(|&(_, s)| s));
    let c = if let Some((p, w)) = witness {
        // Its part's slots bound before it, its first step (the rest its probes), no program. A part between the
        // tail and it that makes more than a row a binding (an atom that binds) makes the same head row again for
        // each: the walk's one witness starts at the tail. Such a class has no cut (`cut` none), as below: offering, it
        // runs its whole chain, and the head's dedup drops the rows made again (`Plan::kinds`). The data layer's
        // `demand_p50_rr_h_cover`, a probe of `p50_reset` past its tail, made 1,810 rows for the walk's 844.
        let more = spans[..p].iter().zip(&kinds[..p]).any(|(&(i, _), k)| i >= cut && matches!(k, Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin));
        let cut = [&kinds[..p], &[Kind::Witness][..]].concat();
        if !whole {
            before.truncate(p + 1);
            spans.truncate(p);
            fuseds.truncate(p);
            texts.truncate(p);
            spans.push((w, 1));
            fuseds.push(None);
            texts.push(None);
        }
        Chain { kinds: whole.then_some(kinds), cut: (!more).then_some(cut), before, steps: spans, fused: fuseds, texts, made_head, cat_head, anti: ts.anti }
    } else {
        // Past the tail one witness: its parts each make at most one row a binding (a filter, a map, a semi- or
        // anti-join, an aggregate, a lookup), so the walk's first row made ends nothing they would make; a last step there that
        // binds its own part, a semi-join. A part past it that makes more (an atom that binds, not last), walks.
        let mut k = kinds.clone();
        let mut one = true;
        for (p, &(i, span)) in spans.iter().enumerate().filter(|&(_, &(i, _))| i >= cut) {
            match k[p] {
                // A last probe, with the filter after it fused: a semi-join whose match passes it (`RowProg::filters`),
                // counted as the walk's fused probe (`ProbeSetup::exists`): its every match, then a row out a binding.
                // One filter: what the walk counts of it is the part's rows out.
                Kind::Probe if i + span == steps.len() && i > 0 && span <= 2 => k[p] = Kind::Semi,
                Kind::ViewJoin if span == 1 && i + 1 == steps.len() && i > 0 => k[p] = Kind::ViewSemi,
                // A lookup (`JoinRule::lookups`: its key measured to name at most one row) makes at most a row a binding.
                Kind::Probe if span == 1 && j.lookups.get(i).copied().unwrap_or(false) => {}
                Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => one = false,
                _ => {}
            }
        }
        // A joined head's text is made of the binding's every slot: the offering walk (its last step a semi-join) walks.
        let cut = one.then_some(k).filter(|_| cat_head.is_empty());
        Chain { kinds: Some(kinds), cut, before, steps: spans, fused: fuseds, texts, made_head, cat_head, anti: ts.anti }
    };
    Ok(c)
}

/// Whether `j`'s steps from `i` are one witness as the device stages them (`device::witness_stage`, decision 0277),
/// `bound` the slots bound before `i`: past the tail (`tail`), an atom over an input that binds slots, then at most
/// `WITNESS_PROBES` atoms (or negated atoms), keyed by slots bound before `i`, constants or the first atom's columns;
/// none with a fused program, each within a stage's keys and tests, an input read where the device reads it
/// (`device_readable`). A probe may read a relation of the component (a delta, or its rows so far): the class reads it
/// as any probe does (`witness_reader`'s `ordered`), and the device's class has no witness part. The dead-code
/// program's `flow0(m)` past its tail binds `$pn` by `dead_traits`, then tests `flow_dispatch`, a relation of its own
/// recursion: walked, 316 ms of the run, where the order a directive forced ran by class (decision 0137's
/// `.shape decl_class bound m`). `cut`: the rule's tail (`tail`), asked once by the chain, not a step (its head's
/// slots listed again each time: a third of the chain's cost, made for each rule run).
fn witness_at(j: &JoinRule, i: usize, cut: usize, bound: &[usize]) -> bool {
    if i < cut {
        return false;
    }
    let Step::Atom { src: Src::In(rel, ix), neg: false, keys, binds, tests } = &j.steps[i] else { return false };
    let rest = &j.steps[i + 1..];
    if binds.is_empty() || j.device_fused_at(i).is_some() || rest.len() > super::WITNESS_PROBES || keys.len() > super::STAGE_KEYS || tests.len() > super::STAGE_TESTS {
        return false;
    }
    if super::device_readable(j.src_in(rel, ix).0, keys.len(), false).is_err() {
        return false;
    }
    rest.iter().enumerate().all(|(m, st)| {
        let Step::Atom { src: ps, keys: bk, tests: bt, .. } = st else { return false };
        j.device_fused_at(i + 1 + m).is_none()
            && bk.len() <= super::STAGE_KEYS
            && bt.len() <= super::STAGE_TESTS
            && match ps {
                Src::In(r, rx) => super::device_readable(j.src_in(r, rx).0, bk.len(), false).is_ok(),
                Src::Delta(_) | Src::Full(_) | Src::FullMulti(..) => true,
            }
            && bk.iter().all(|&(_, k)| match k {
                Key::Slot(x) => bound.contains(&x) || binds.iter().any(|&(_, b)| b == x),
                Key::Const(_) => true,
            })
    })
}

/// Whether a witness reads `rel` by `keys` keys: its reader is setfix's probe (`witness_reader`), a lookup a key,
/// which reads every source but one whose scan makes more than its rows (`Source::scan_cost`, `device_readable`'s
/// last arm). Not `device_readable` itself: that asks the source for its device forms, and asking chooses them (a
/// walked axis's views' directory built, `has_walk`; a kind-set axis's batch solve chosen, `complete_rows`, after
/// which every lookup of it solves the batch), work no witness reads. Data layer, 50 files: those cost the classes
/// 9.5 G over the walk (the solves 5.1 G, the directory 2.7 G, the solve's rows by outer node 2.1 G).
fn witness_readable(rel: &InRel, keys: usize) -> bool {
    !rel.view.as_ref().is_some_and(|v| keys > 0 && v.src.scan_cost() > 1.0)
}

/// A witness's reader of an atom's rows (`Kind::Witness`): setfix's probe of `src` by `keys`, checked against them
/// and the atom's `tests` (`Viewed`); a row's columns read by the relation's, columns `reads` (its probes' keys) read
/// with them.
fn witness_reader<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, keys: &[(usize, Key)], tests: &[(usize, usize)], reads: &[usize]) -> Viewed<'a> {
    let (mut cols, mut prog) = prog_of(keys, &[], tests);
    // The columns its probes are keyed by (`WKey::Col`), read with its keys': a form that reads only the columns it
    // is given (`Form::Read`'s batch) left them 0, and `rel_base`'s `!child(c, _, 1)` asked of node 0 for every `c`.
    for &c in reads {
        if !cols.contains(&c) {
            cols.push(c);
        }
    }
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let tests = std::mem::take(&mut prog.tests);
    Viewed { probed: ordered(j, store, src, &kcols, cols, None), nkeys: keys.len(), ends: Vec::new(), tests, kv: RefCell::new(Vec::new()), spans: RefCell::new(Vec::new()), walked: Cell::new(0), scanned: RefCell::new(None) }
}

/// The texts a chain's steps so far hold (`text_step`): the held cats (a slot's two parts and whether dotted, read
/// where they are read, the device's `deferred`), the slots holding a made text (their places in the run's book, the
/// device's arena texts), the next slot of the class's own (past the rule's: a made text compared, not bound), and
/// the slot the part just before made a text into (a `TextIs` reads it there).
struct TextState {
    held: Vec<(usize, (Key, Key, bool))>,
    made: Vec<usize>,
    extra: usize,
    last: Option<usize>,
    /// Each made text a negated atom reads and the slot of the atom it is (`Plan::anti`).
    anti: Vec<(usize, usize)>,
}

impl TextState {
    fn held(&self, x: usize) -> Option<(Key, Key, bool)> {
        self.held.iter().find(|&&(s, _)| s == x).map(|&(_, h)| h)
    }
    fn is_made(&self, x: usize) -> bool {
        self.made.contains(&x)
    }
    /// Whether slot `x` holds a text no symbol is (a held cat's or a made text).
    fn texty(&self, x: usize) -> bool {
        self.is_made(x) || self.held(x).is_some()
    }
    /// Key `k` as a text part reads it.
    fn op(&self, k: Key) -> TOp {
        match k {
            Key::Slot(x) if self.is_made(x) => TOp::Made(x),
            Key::Slot(x) => match self.held(x) {
                Some((a, b, dot)) => TOp::Cat(a, b, dot),
                None => TOp::Sym(k),
            },
            Key::Const(_) => TOp::Sym(k),
        }
    }
    fn mentions_text(&self, step: &Step) -> bool {
        // An atom reads a made text's atom from a slot of its own (`Plan::anti`).
        let anti = |x: usize| matches!(step, Step::Atom { .. }) && self.anti.iter().any(|a| a.0 == x);
        self.made.iter().chain(self.held.iter().map(|(s, _)| s)).any(|&x| step.mentions(x) && !anti(x))
    }
}

/// A text made of two names (`cat`'s, dotted; `str_concat`'s, not), unless it is bound already: its slot, its two
/// parts, whether it binds, and whether dotted (the device's `joined`).
fn joined(step: &Step) -> Option<(usize, Key, Key, bool, bool)> {
    match step {
        Step::Cat { out, a, b, bind } => Some((*out, *a, *b, *bind, true)),
        Step::Func { name, args, out, bind, .. } if name.as_str() == "str_concat" && args.len() == 2 => Some((*out, args[0], args[1], *bind, false)),
        _ => None,
    }
}

/// The literal text tests (the device's `literal_test`).
fn literal_test(op: &str) -> bool {
    matches!(op, "equals" | "prefix" | "suffix")
}

/// Whether `s` reads a held cat in slot `out` where it is (the device's `held_reader`): what the device holds a cat
/// for rather than make it.
fn held_reader(s: &Step, out: usize) -> bool {
    use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn};
    let me = |k: &Key| matches!(k, Key::Slot(x) if *x == out);
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(name.as_str(), "str_cmp" | "rr_strlen"))
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Test { p, matcher: rerail_section::ArchivedOption::Some(_), .. } if !me(p))
        || matches!(s, Step::Func { name, args, bind: true, .. } if caps::device_fn(name) == Some(DeviceFn::RegexReplace) && args.len() == 3 && me(&args[0]) && !args[1..].iter().any(me))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name.as_str() == "str_between" && args.len() == 3 && args[1..].iter().any(me) && !me(&args[0]))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// Whether the class reads a held cat in slot `out` as `s` does: compared (`TextOp`), a cat's part, or a
/// `str_between`'s prefix or suffix (its operands).
fn held_read_here(s: &Step, out: usize) -> bool {
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name.as_str() == "str_between" && args.len() == 3 && !matches!(args[0], Key::Slot(x) if x == out))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// A text function a text part makes (`TMake`): `str_between`, `sql_replace`, `rr_to_string`, `zero_pad`, as the
/// device's `ROWTEXT` makes them (`text_function`), its text and number arguments.
fn made_fn(name: &str) -> Option<(usize, usize)> {
    use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn, TextFn};
    match caps::device_fn(name)? {
        DeviceFn::Text { f: TextFn::StrBetween | TextFn::Replace | TextFn::ToString | TextFn::ZeroPad, texts, nums } => Some((texts, nums)),
        _ => None,
    }
}

/// The node reads whose value is a number (the node source's `node_read`, `Value::Integer`), which a class computes
/// as the walk's `func_value` does (`TextPart::NodeNum`): not a path's base text read off its atom
/// (`PATH_ATOM_READS`), nor a text (a node's text is `Kind::NodeText`'s).
const NODE_NUMS: [&str; 7] = ["node_path", "path_node", "text_len", "indent", "line_text_len", "line_indent", "rr_node_order"];

/// Whether `step` is a function the class computes as the walk does (`Kind::Func`): one of known signature
/// (`strings::functions::signature`), at most 8 arguments, not a node's read (its `texts`), not one a filter
/// computes (`arith_of`), a text part makes (`made_fn`), or a cat is (`joined`).
fn generic_fn(step: &Step) -> bool {
    use crate::code_rule_dsl::logic::strings::functions::signature;
    matches!(step, Step::Func { name, kinds, args, texts, .. }
        if texts.is_none() && args.len() <= 8 && kinds.len() == args.len() && signature(name).is_some() && made_fn(name).is_none())
        && arith_of(step).is_none()
        && joined(step).is_none()
}

/// Why the class cannot read slot `x`'s made text as each step after step `i` reads it (none: it can): a cat of
/// it, a text function of it, a comparison of it (`text_step` checks the form of each). The head reads it as its
/// atom (`Out::Made`).
fn made_readers(j: &JoinRule, i: usize, x: usize) -> Result<(), &'static str> {
    made_readers_but(j, i, x, false)
}

/// `made_readers`, an atom keyed by it (negated or not) read too where `atoms` (its key the atom it is, else
/// `NO_ATOM`, which no relation holds: `Plan::anti`).
fn made_readers_but(j: &JoinRule, i: usize, x: usize, atoms: bool) -> Result<(), &'static str> {
    for s in j.steps[i + 1..].iter().filter(|s| s.mentions(x)) {
        let ok = match s {
            Step::Atom { binds, .. } if atoms => binds.iter().all(|&(_, y)| y != x),
            Step::Eq { .. } | Step::Ne { .. } => true,
            Step::Test { op, p, .. } if literal_test(op) => !matches!(p, Key::Slot(y) if *y == x),
            // Any other test reads its texts from the book (`TextPart::Test`).
            Step::Test { .. } => true,
            _ if joined(s).is_some() => true,
            Step::Func { name, .. } if made_fn(name).is_some() => true,
            // Read as a text argument, from the book (`TextPart::Func`'s `made`).
            Step::Func { kinds, args, out, .. } if generic_fn(s) => {
                *out != x && args.iter().zip(kinds.iter()).all(|(a, k)| !matches!(a, Key::Slot(y) if *y == x) || *k == crate::code_rule_dsl::logic::strings::functions::Kind::Text)
            }
            _ => false,
        };
        if !ok {
            return Err("a made text read otherwise than as a text");
        }
    }
    Ok(())
}

/// A negated atom's key `k` (`Plan::anti`): a made text's slot read as the slot of the atom it is.
fn anti_key(anti: &[(usize, usize)], k: Key) -> Key {
    match k {
        Key::Slot(x) => Key::Slot(anti.iter().find(|a| a.0 == x).map_or(x, |a| a.1)),
        k => k,
    }
}

/// Step `i`'s parts where it makes or compares texts, as the device stages it (`device::compile`'s cats, text
/// functions and comparisons of texts), `bound` the slots bound before it and `ts` the texts the steps before hold:
/// `None` where it is no such step. A cat read only as text is held (`Pass`); one read otherwise, a text function,
/// and a cat of a made text are made (`MadeText`), compared with a bound slot where not bound (a slot of the class's
/// own, then `TextIs`); a comparison of a held cat is `TextOp`. Why none: a form the device has none of, or the class.
fn text_step(j: &JoinRule, i: usize, bound: &[usize], ts: &mut TextState) -> Option<Result<Vec<(Kind, usize, Option<TextPart>)>, &'static str>> {
    let step = &j.steps[i];
    let unbound = |k: &Key| matches!(k, Key::Slot(x) if !bound.contains(x));
    let in_head = |x: usize| j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x));
    let finds = |bind: bool| bind && j.probes.get(i).is_some_and(|p| p & super::PROBE_OUT != 0);
    // A made text, compared with bound slot `out` (`bind` false): into a slot of the class's own, then compared. Bound,
    // its atom where the walk only looks it up (`found`), no row where none is.
    let made = |ts: &mut TextState, x: TOp, make: TMake, out: usize, bind: bool, found: bool| -> Result<Vec<(Kind, usize, Option<TextPart>)>, &'static str> {
        if bind {
            let mut parts = Vec::with_capacity(2);
            if !found {
                if made_readers(j, i, out).is_err() {
                    // Read by an atom's key too (reach_edges' `probe1-exists` by a cat compared by `ne` first): its
                    // atom, else `NO_ATOM`, into a slot of the class's own first, which the atoms' keys read
                    // (`Plan::anti`), as a node's text's is.
                    made_readers_but(j, i, out, true)?;
                    let to = ts.extra;
                    ts.extra += 1;
                    ts.anti.push((out, to));
                    parts.push((Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: true, none: true })));
                }
                ts.made.push(out);
            }
            ts.last = Some(out);
            parts.push((Kind::MadeText, 1, Some(TextPart::Made { x, make, to: out, found, none: false })));
            return Ok(parts);
        }
        if ts.texty(out) {
            // Compared with a text no symbol is (a made text, a held cat): made into a slot of the class's own, then the
            // two texts compared (`TextOp`), as the walk compares the atoms of the two (equal where the texts are).
            let y = ts.op(Key::Slot(out));
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            return Ok(vec![(Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: false, none: false })), (Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Made(to), y, op: 0, keep: true, split: false }))]);
        }
        let to = ts.extra;
        ts.extra += 1;
        ts.made.push(to);
        ts.last = None;
        Ok(vec![(Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: false, none: false })), (Kind::TextIs, 1, Some(TextPart::Is { range: to, y: Key::Slot(out), keep: true }))])
    };
    if let Some((out, a, b, bind, dot)) = joined(step) {
        if i == 0 || unbound(&a) || unbound(&b) {
            return Some(Err("a cat of an unbound slot"));
        }
        let of_made = [a, b].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x)));
        let r = if of_made {
            let (x, y) = (ts.op(a), ts.op(b));
            made(ts, x, TMake::Cat { dot, y }, out, bind, finds(bind))
        } else if bind && !in_head(out) && j.steps[i + 1..].iter().filter(|s| s.mentions(out)).all(|s| held_reader(s, out) && held_read_here(s, out)) {
            // Held: read where it is read, from its parts (the device's `deferred`). One read otherwise (a function
            // of it) is made, below.
            ts.held.push((out, (a, b, dot)));
            ts.last = None;
            Ok(vec![(Kind::Pass, 1, None)])
        } else if bind {
            made(ts, TOp::Cat(a, b, dot), TMake::Copy, out, true, finds(true))
        } else {
            let y = ts.op(Key::Slot(out));
            ts.last = None;
            Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Cat(a, b, dot), y, op: 0, keep: true, split: false }))])
        };
        return Some(r);
    }
    // A split at its last "." (`split_dot`'s, `Step::Split::last`: at most one a row): each part it binds a text made
    // of the whole (`TMake::LastDot`), its atom where the walk only looks it up (`PROBE_A`, `PROBE_B`), none where no
    // step reads it (the walk's 0); a part it compares (`ka`, `kb`) made into a slot of the class's own and compared.
    // One part at least, so a whole whose first byte is its last "." makes no row, as the walk's split makes none.
    if let Step::Split { whole, a, b, ka, kb, last } = step {
        if !*last {
            return Some(Err("a split at every \".\""));
        }
        if i == 0 || unbound(whole) {
            return Some(Err("a split of an unbound slot"));
        }
        let probe = j.probes.get(i).copied().unwrap_or(0);
        let x = ts.op(*whole);
        let own = |ts: &mut TextState, after: bool, y: Option<Key>| {
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            let made = (Kind::MadeText, 0, Some(TextPart::Made { x, make: TMake::LastDot { after }, to, found: false, none: false }));
            match y {
                Some(y) => vec![made, (Kind::TextIs, 0, Some(TextPart::Is { range: to, y, keep: true }))],
                None => vec![made],
            }
        };
        let mut parts = Vec::new();
        for (after, part, k, look, unread) in [(false, *a, *ka, super::PROBE_A, super::UNREAD_A), (true, *b, *kb, super::PROBE_B, super::UNREAD_B)] {
            match part {
                Some(_) if probe & unread != 0 => {}
                Some(out) => match made(ts, x, TMake::LastDot { after }, out, true, probe & look != 0) {
                    Ok(p) => parts.extend(p),
                    Err(e) => return Some(Err(e)),
                },
                None if matches!(k, Key::Slot(y) if ts.texty(y)) => return Some(Err("a made text compared with a text no symbol is")),
                None => parts.extend(own(ts, after, Some(k))),
            }
        }
        if parts.is_empty() {
            parts.extend(own(ts, false, None));
        }
        // The step's one span, its last part's.
        for p in &mut parts {
            p.1 = 0;
        }
        parts.last_mut().expect("a split's part").1 = 1;
        return Some(Ok(parts));
    }
    match step {
        // A node's text whole, read through the walk's node source (`Step::Func`'s `texts`). A node's path is a number
        // (`NODE_NUMS`, `TextPart::NodeNum`).
        Step::Func { name, args, out, bind: true, texts, .. } if name.as_str() == "rr_node_text_any" && texts.is_some() => {
            let [Key::Slot(from)] = args[..] else { return Some(Err("a node's text of a constant")) };
            if !bound.contains(&from) || ts.texty(from) {
                return Some(Err("a node's text of an unbound slot or a text"));
            }
            let found = finds(true);
            let mut parts = Vec::with_capacity(2);
            if !found {
                if made_readers(j, i, *out).is_err() {
                    // Read by a negated atom too: its atom, else `NO_ATOM`, into a slot of the class's own first, which
                    // the negated atoms' keys read (`anti_step`).
                    if let Err(e) = made_readers_but(j, i, *out, true) {
                        return Some(Err(e));
                    }
                    let to = ts.extra;
                    ts.extra += 1;
                    ts.anti.push((*out, to));
                    parts.push((Kind::NodeText, 0, Some(TextPart::Node { from, to, found: true, none: true })));
                }
                ts.made.push(*out);
            }
            ts.last = Some(*out);
            parts.push((Kind::NodeText, 1, Some(TextPart::Node { from, to: *out, found, none: false })));
            Some(Ok(parts))
        }
        // A node's text compared with a bound slot's symbol: read into a slot of the class's own, then compared
        // (`TextIs`), as a made text compared is.
        Step::Func { name, args, out, bind: false, texts, .. } if name.as_str() == "rr_node_text_any" && texts.is_some() => {
            let [Key::Slot(from)] = args[..] else { return Some(Err("a node's text of a constant")) };
            if !bound.contains(&from) || ts.texty(from) {
                return Some(Err("a node's text of an unbound slot or a text"));
            }
            if ts.texty(*out) {
                return Some(Err("a node's text compared with a text no symbol is"));
            }
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            Some(Ok(vec![
                (Kind::NodeText, 0, Some(TextPart::Node { from, to, found: false, none: false })),
                (Kind::TextIs, 1, Some(TextPart::Is { range: to, y: Key::Slot(*out), keep: true })),
            ]))
        }
        Step::Func { name, kinds, args, out, bind, .. } if made_fn(name).is_some() => {
            use crate::code_rule_dsl::logic::strings::functions::Kind as Of;
            let (nt, nn) = made_fn(name).expect("a made text's function");
            if i == 0 || args.len() != nt + nn || args.iter().any(unbound) || kinds.len() != args.len() || kinds[..nt].iter().any(|k| *k != Of::Text) || kinds[nt..].iter().any(|k| *k != Of::Number) {
                return Some(Err("a text function of other arguments"));
            }
            if args[nt..].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x))) {
                return Some(Err("a text function of a text where a number is"));
            }
            let make = match name.as_str() {
                "str_between" => TMake::Between { y: ts.op(args[1]), z: ts.op(args[2]) },
                "sql_replace" if args[1..].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x))) => return Some(Err("a replacement of made texts")),
                "sql_replace" => TMake::LitReplace { y: args[1], z: args[2] },
                "rr_to_string" => TMake::Digits { n: args[0], width: None },
                _ => TMake::Digits { n: args[0], width: Some(args[1]) },
            };
            let x = if nt > 0 { ts.op(args[0]) } else { TOp::Sym(Key::Const(0)) };
            Some(made(ts, x, make, *out, *bind, finds(*bind)))
        }
        Step::Eq { a, b } | Step::Ne { a, b } if [a, b].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x))) => {
            let keep = matches!(step, Step::Eq { .. });
            let r = match (*a, *b) {
                // The text the part before made, compared with a symbol.
                (Key::Slot(x), y) if ts.is_made(x) => {
                    if ts.last != Some(x) || matches!(y, Key::Slot(s) if ts.texty(s)) {
                        Err("a made text compared apart from its making")
                    } else {
                        Ok(vec![(Kind::TextIs, 1, Some(TextPart::Is { range: x, y, keep }))])
                    }
                }
                (x, y) => Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: ts.op(x), y: ts.op(y), op: 0, keep, split: false }))]),
            };
            ts.last = None;
            Some(r)
        }
        // A literal text test of a bound pattern, or of a held or made text (the device's `TEXTOP`): its patterns X,
        // its subject Y. A pattern made by the rule is none the device reads.
        Step::Test { op, s: subj, p, want, .. } if literal_test(op) && (matches!(p, Key::Slot(_)) || [subj, p].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x)))) => {
            ts.last = None;
            if i == 0 || unbound(subj) || unbound(p) {
                return Some(Err("a text test of an unbound slot"));
            }
            if matches!(*p, Key::Slot(x) if ts.is_made(x)) {
                return Some(Err("a text test of a made pattern"));
            }
            let o = match &**op {
                "equals" => 0,
                "prefix" => 1,
                _ => 2,
            };
            Some(Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: ts.op(*p), y: ts.op(*subj), op: o, keep: *want, split: true }))]))
        }
        // Any other text test (a pattern, a regex: the walk's `strings::test`, its matcher where it has one), its
        // subject and pattern the row's values, a made text's read from the book.
        Step::Test { op, s: subj, p, .. } if i > 0 && !(literal_test(op) && (matches!(p, Key::Slot(_)) || [subj, p].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x))))) => {
            ts.last = None;
            if unbound(subj) || unbound(p) {
                return Some(Err("a text test of an unbound slot"));
            }
            let mut made = 0u8;
            for (k, a) in [subj, p].into_iter().enumerate() {
                let Key::Slot(x) = *a else { continue };
                if ts.held(x).is_some() {
                    return Some(Err("a text test of a held cat"));
                }
                if ts.is_made(x) {
                    made |= 1 << k;
                }
            }
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Test { made }))]))
        }
        // A string join (the walk's `Step::StrJoin`): its probe's matches joined into a made text.
        Step::StrJoin { keys, out, bind, .. } if i > 0 => {
            ts.last = None;
            if keys.iter().any(|(_, k)| unbound(k) || matches!(*k, Key::Slot(x) if ts.texty(x))) {
                return Some(Err("a string join keyed by an unbound slot or a text"));
            }
            if !*bind {
                if ts.texty(*out) {
                    return Some(Err("a string join compared with a text no symbol is"));
                }
                return Some(Ok(vec![(Kind::Func, 1, Some(TextPart::StrJoin { to: *out, test: true }))]));
            }
            if let Err(e) = made_readers(j, i, *out) {
                return Some(Err(e));
            }
            ts.made.push(*out);
            ts.last = Some(*out);
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::StrJoin { to: *out, test: false }))]))
        }
        // A node read of a number (`NODE_NUMS`), its node and further arguments the row's numbers.
        Step::Func { name, args, out, bind, texts, kept, .. } if i > 0 && texts.is_some() && kept.is_none() && NODE_NUMS.contains(&name.as_str()) => {
            if args.iter().any(unbound) {
                return Some(Err("a node's read of an unbound slot"));
            }
            if args.iter().any(|a| matches!(*a, Key::Slot(x) if ts.texty(x))) || (!*bind && ts.texty(*out)) {
                return Some(Err("a node's read of a text"));
            }
            ts.last = None;
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::NodeNum { to: *out, test: !*bind }))]))
        }
        // Any other function (`generic_fn`): its arguments the row's values, a made text's read from the book.
        Step::Func { name, kinds, args, out, bind, .. } if i > 0 && generic_fn(step) => {
            use crate::code_rule_dsl::logic::strings::functions::{signature, Kind as Of};
            if args.iter().any(unbound) {
                return Some(Err("a function of an unbound slot"));
            }
            let mut made = 0u8;
            for (k, (a, kind)) in args.iter().zip(kinds.iter()).enumerate() {
                let Key::Slot(x) = *a else { continue };
                if ts.held(x).is_some() {
                    return Some(Err("a function of a held cat"));
                }
                if ts.is_made(x) {
                    if *kind != Of::Text {
                        return Some(Err("a text function of a text where a number is"));
                    }
                    made |= 1 << k;
                }
            }
            let text = signature(name).is_some_and(|(_, _, k)| k == Of::Text);
            ts.last = None;
            if !*bind {
                if ts.texty(*out) {
                    return Some(Err("a function compared with a text no symbol is"));
                }
                return Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Func { to: *out, found: text, test: true, made }))]));
            }
            let found = text && finds(true);
            if text && !found {
                if let Err(e) = made_readers(j, i, *out) {
                    return Some(Err(e));
                }
                ts.made.push(*out);
                ts.last = Some(*out);
            }
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Func { to: *out, found, test: false, made }))]))
        }
        _ => None,
    }
}

/// Step `i`'s part, `bound` the slots bound before it: its kind, how many steps it spans, and its fused program;
/// none of them reads a text `ts` holds (a filter's run stops before one). Why none: a step no part is of.
fn part_at(j: &JoinRule, i: usize, bound: &[usize], ts: &TextState) -> Result<(Kind, usize, Option<rowcode::Fused>), &'static str> {
    let steps = &j.steps;
    let step = &steps[i];
    if ts.mentions_text(step) {
        return Err("a made text read otherwise than as a text");
    }
    // The steps a filter's run or an atom's fused filters may take: up to the first that reads a held text.
    let stop = (i..steps.len()).find(|&k| ts.mentions_text(&steps[k])).unwrap_or(steps.len());
    // A fused program's fit to a record, its reads aside.
    let fits = |f: &rowcode::Fused, filter: bool| record_prog(f, &mut |x| Col::Col(x), &mut |_| Ok(Col::Const(0)), filter, &mut RowProg::default());
    Ok(match step {
            // Leading filters: a scan of the bindings (`Kind::Bindings`), its program theirs, each slot a column of the
            // binding's row (`run_into`: its value, or the preset constant).
            Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } if i == 0 => {
                // The slots the filters read, the bindings' (a document's they bind aside).
                let lead = steps[..stop].iter().take_while(|s| matches!(s, Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. })).collect::<Vec<_>>();
                let made: Vec<usize> = lead.iter().filter_map(|s| match s { Step::DocOf { out, bind: true, .. } => Some(*out), _ => None }).collect();
                let slots: Vec<(usize, usize)> = (0..j.nslots).filter(|&x| !made.contains(&x) && lead.iter().any(|s| s.mentions(x))).map(|s| (s, s)).collect();
                let f = rowcode::fused(&slots, &steps[..stop], false, &[]).filter(|f| f.steps > 0).ok_or("a first filter with no row program")?;
                fits(&f, true)?;
                (Kind::Bindings, f.steps, Some(f))
            }
            Step::Scalar { src, keys, col, kind, out, bind, bound: limit, .. } if i > 0 => {
                // A sum past 64 bits is the walk's (its pending sum: the class leaves its run to the walk,
                // `Plan::sums`); a least or most joined back at its extreme reads its rows there
                // (`back_at_extreme`): it walks.
                if !matches!(kind, ScalarKind::Count | ScalarKind::Sum | ScalarKind::Min | ScalarKind::Max) || (*kind != ScalarKind::Count && col.is_none()) {
                    return Err("an aggregate other than a count, a sum, a least or a most");
                }
                // A bounded one (decision 0511) is a least or a most, folded on its bound's side (`AggSetup::bound`).
                if limit.is_some() && !matches!(kind, ScalarKind::Min | ScalarKind::Max) {
                    return Err("a bounded aggregate other than a least or a most");
                }
                if back_at_extreme(j, i) {
                    return Err("an aggregate joined back at its extreme");
                }
                if !*bind && !bound.contains(out) {
                    return Err("an aggregate's test of a slot no step binds");
                }
                probed_by(j, src, keys)?;
                (Kind::Agg, 1, None)
            }
            Step::Atom { src, neg, keys, binds, tests } => {
                probed_by(j, src, keys)?;
                // A first step that binds nothing is the walk's test: the rest runs once a binding if a row holds its
                // key. Its rows found by its keys alone, the first stands for them (`run_into`); one its tests or
                // filters choose among, or with no key, walks.
                if i == 0 && !*neg && binds.is_empty() && (keys.is_empty() || !tests.is_empty() || j.fused_at(0).is_some()) {
                    return Err("a first step's test of rows other than by its keys");
                }
                // As the device reads it: a view in place (`device_viewed`: `device_read`'s answer, asked without making a
                // row, so naming a part solves no axis), and a first join keyed by constants alone,
                // are its view parts' (`DeviceRead::viewed`, `first_by_consts`).
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let viewed = match src {
                    Src::In(rel, ix) => super::device_viewed(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS),
                    _ => false,
                };
                let consts = keys.iter().all(|&(_, k)| matches!(k, Key::Const(_)));
                let kind = match (i, *neg) {
                    (0, false) if !binds.is_empty() && consts && (viewed || !keys.is_empty()) => Kind::ViewScan,
                    // A first step's key is the walk's preset slots' or constants: its rows found by the probe
                    // (`run_into`).
                    (0, false) => Kind::Scan,
                    // Keyed, the bindings' scan before it tests each (`chain`); with no key it walks.
                    (0, true) if keys.is_empty() => return Err("a negated first step with no key"),
                    (_, true) if viewed => Kind::ViewAnti,
                    (_, true) => Kind::Anti,
                    // An atom that binds nothing is a test: the rest runs once if a row matches (the walk's `exists`).
                    _ if binds.is_empty() && viewed => Kind::ViewSemi,
                    _ if binds.is_empty() => Kind::Semi,
                    _ if viewed => Kind::ViewJoin,
                    _ => Kind::Probe,
                };
                // A scan or a probe with no key of a view a range narrows reads the view's source's rows
                // (`scan_within`): the class's rows of the view are its source's (`Data::View`), the same where the
                // view reads every source row unfiltered (`whole`, no equalities); else it walks.
                if matches!(kind, Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti) && keys.is_empty() && j.ranges.get(i).copied().flatten().is_some() && matches!(src, Src::In(rel, _) if j.bound(rel).view.as_ref().is_some_and(|v| !v.whole() || !v.eqs.is_empty())) {
                    return Err("a view with no key a range narrows");
                }
                let fused = match kind {
                    Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => j.device_fused_at(i).map(std::borrow::Cow::into_owned),
                    _ => None,
                };
                if fused.as_ref().is_some_and(|f| i + 1 + f.steps > stop) {
                    return Err("a made text read otherwise than as a text");
                }
                if let Some(f) = &fused {
                    fits(f, false)?;
                }
                (kind, 1 + fused.as_ref().map_or(0, |f| f.steps), fused)
            }
            Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { bind: false, .. } | Step::In { .. } if i > 0 => {
                // The filters over the bindings, every slot bound so far a column of its own (the device's).
                let mut slots: Vec<usize> = bound.iter().copied().filter(|&s| !ts.texty(s)).collect();
                slots.sort_unstable();
                slots.dedup();
                let slots: Vec<(usize, usize)> = slots.into_iter().map(|s| (s, s)).collect();
                let f = rowcode::fused(&slots, &steps[i..stop], false, &[]).filter(|f| f.steps > 0).ok_or("a filter with no row program")?;
                fits(&f, true)?;
                (Kind::Filter, f.steps, Some(f))
            }
            Step::Func { args, bind: true, .. } if i > 0 && arith_of(step).is_some() => {
                if args.iter().any(|a| matches!(a, Key::Slot(x) if !bound.contains(x))) {
                    return Err("a function of an unbound slot");
                }
                (Kind::Filter, 1, None)
            }
            Step::Unused { .. } if i > 0 => (Kind::Pass, 1, None),
            Step::Let { .. } | Step::DocOf { bind: true, .. } if i > 0 => {
                // Consecutive binds of slots: one map, as many as a record binds.
                let n = steps[i..stop].iter().take(RECORD_MOST).take_while(|s| matches!(s, Step::Let { .. } | Step::DocOf { bind: true, .. })).count();
                (Kind::Map, n, None)
            }
            _ => return Err(unparted(step)),
        })
}

/// Step `step`'s integer arithmetic, where it is one the device's filter computes (`caps::device_fn`'s): its
/// operation (`RowProg::arith`'s), as the walk's `strings::functions` computes it (none: its row dropped).
fn arith_of(step: &Step) -> Option<u32> {
    use crate::code_rule_dsl::logic::device::caps::{self, Arith, DeviceFn};
    use crate::code_rule_dsl::logic::strings::functions::Kind as Of;
    let Step::Func { name, kinds, args, bind: true, .. } = step else { return None };
    let Some(DeviceFn::Arith(op)) = caps::device_fn(name) else { return None };
    if args.len() != 2 || !kinds.iter().all(|k| *k == Of::Number) {
        return None;
    }
    Some(match op {
        Arith::Add => 0,
        Arith::Sub => 1,
        Arith::Mul => 2,
        Arith::Div => 3,
        Arith::Mod => 4,
        Arith::Max => 5,
        Arith::Min => 6,
    })
}

/// Why a part cannot probe `src` by `keys` as the walk does (`ordered`).
fn probed_by(j: &JoinRule, src: &Src, keys: &[(usize, Key)]) -> Result<(), &'static str> {
    match src {
        Src::Delta(_) | Src::Full(_) => Ok(()),
        Src::In(rel, ix) => {
            let (rel, ix) = j.src_in(rel, ix);
            if rel.view.is_some() && rel.ndead > 0 {
                return Err("a view with dead rows");
            }
            if rel.view.is_none() && !keys.is_empty() && ix.ordered.is_none() && ix.chain.is_none() && !ix.keyed && !ix.blocked() && !(keys.len() == 1 && ix.by_value_kind()) && rel.len() > 0 {
                return Err("an input's probe by another index");
            }
            Ok(())
        }
        // The component's relation probed across its orders (`Rel::probe_at`), its key columns the keys': the class's
        // probe of it by its best order, every key checked (`ordered`), finds the same rows.
        Src::FullMulti(_, cols) if cols.len() == keys.len() && cols.iter().zip(keys).all(|(&c, &(k, _))| c == k) => Ok(()),
        Src::FullMulti(..) => Err("a probe by several orders of other columns than its keys'"),
    }
}

/// Why no part is of `step`.
fn unparted(step: &Step) -> &'static str {
    match step {
        Step::Unused { .. } => "an unused step",
        Step::Atom { .. } => "an atom",
        Step::Cat { .. } => "a cat",
        Step::Split { .. } => "a split",
        Step::Scalar { .. } => "an aggregate",
        Step::Func { .. } => "a function",
        Step::Test { .. } => "a text test",
        Step::StrJoin { .. } => "a string join",
        Step::In { set, .. } if set.len() > 64 => "a set test of more than 64",
        Step::Eq { .. } | Step::Ne { .. } | Step::Lt { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } | Step::Let { .. } => "a first step not an atom",
    }
}

/// The parts of `j`'s class as its walk offers its rows (`chain`'s `cut`), built or not: the name it maps its shape
/// to, the one the device's plan of `j` maps to (the shape-mapping test). Why none: a step no part is of, or steps
/// past its tail.
pub fn shape_parts(j: &JoinRule) -> Result<Vec<&'static str>, &'static str> {
    let Chain { cut, .. } = chain(j)?;
    Ok(cut.ok_or("an atom past its tail that binds, not its last step")?.iter().map(|k| k.name()).collect())
}

/// The parts a class of `j` would be of (`shape_parts`), else those of its collecting walk (`chain`'s `all`, a walk
/// whose atom past its tail binds): the chain `join-lab gen-classes --unfit` builds where none is.
pub fn wanted_parts(j: &JoinRule) -> Result<Vec<&'static str>, &'static str> {
    let Chain { cut, kinds, .. } = chain(j)?;
    Ok(cut.or(kinds).ok_or("no chain of its parts")?.iter().map(|k| k.name()).collect())
}

impl Plan {
    /// Its parts as a profile names them: each kind of its collecting form with the steps it spans, then whether it
    /// has the form that offers (`cut`).
    pub(super) fn parts(&self) -> String {
        let all = self.all.as_deref().unwrap_or(&[]);
        let named: Vec<String> = all.iter().zip(&self.steps).map(|(k, &(i, n))| format!("{}@{i}+{n}", k.name())).collect();
        format!("{}; cut {}", named.join(","), self.cut.as_deref().map_or("none".to_owned(), |c| c.iter().map(|k| k.name()).collect::<Vec<_>>().join(",")))
    }
    /// Whether a part folds a sum: a sum past 64 bits is the walk's (its pending sum), so the class runs offering,
    /// not from a level's pairs, and leaves its run to the walk where one passes them (`run`'s `None`).
    pub(super) fn sums(&self) -> bool {
        self.sum
    }
    /// Its parts for a walk that collects (`collect`) or offers: one that offers with no cut takes every row (a
    /// joined head, made of every row's slots, aside).
    fn kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.all.as_deref() } else { self.cut.as_deref().or(self.all.as_deref().filter(|_| self.cat_head.is_empty())) }
    }
    /// Its parts from a level's pairs, for a walk that collects (`collect`) or offers.
    fn paired_kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.pall.as_deref() } else { self.pcut.as_deref().or(self.pall.as_deref().filter(|_| self.cat_head.is_empty())) }
    }
}

/// A based cell's document as the walk reads it (`JoinRule::document`): the rule's chunk's cells', where it has
/// them. A class's `doc` reads (a map's `@doc`, a filter's document column) read through them; else a node's top half.
fn docs_of(j: &JoinRule) -> Option<rerail_join_classes::rowprog::Docs> {
    let cells = j.cells.clone()?;
    Some(rerail_join_classes::rowprog::Docs(Arc::new(move |v| cells.document(v).unwrap_or(-1))))
}

/// The columns an atom's part reads (its keys', then its binds', then its tests'), and its row program over them:
/// its tests, and its binds into their slots.
fn prog_of(keys: &[(usize, Key)], binds: &[(usize, usize)], tests: &[(usize, usize)]) -> (Vec<usize>, RowProg) {
    let mut cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let place = |c: usize, cols: &mut Vec<usize>| match cols.iter().position(|&x| x == c) {
        Some(p) => p,
        None => {
            cols.push(c);
            cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(c, s) in binds {
        let p = place(c, &mut cols);
        prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), s));
    }
    for &(a, b) in tests {
        let (pa, pb) = (place(a, &mut cols), place(b, &mut cols));
        prog.tests.push((pa, pb));
    }
    (cols, prog)
}

/// An atom's part's fused program (`record_prog`) into its columns `cols` and program `prog` (`prog_of`'s, with no
/// binds: the program's are the atom's too): a column of its row `c` the part's column `at(c)`; a parameter the
/// walk's preset value (`val`), a slot its own row binds where the part is a scan (`scanned`: the row's column; a
/// scan's program reads no slot), or else its binding's slot.
fn fuse_into(cols: &mut Vec<usize>, prog: &mut RowProg, f: &rowcode::Fused, at: &dyn Fn(usize) -> usize, val: &dyn Fn(Key) -> Val, scanned: Option<&dyn Fn(usize) -> Option<usize>>) {
    let cols = RefCell::new(cols);
    let place = |c: usize| {
        let cols = &mut **cols.borrow_mut();
        Col::Col(cols.iter().position(|&x| x == c).unwrap_or_else(|| {
            cols.push(c);
            cols.len() - 1
        }))
    };
    let made = record_prog(f, &mut |c| place(at(c)), &mut |k| Ok(match (val(k), scanned) {
        (Val::Const(v), _) => Col::Const(v),
        (Val::Slot(s), Some(row)) => place(row(s).expect("a scan's parameter preset or its row's")),
        (Val::Slot(s), None) => Col::Slot(s),
    }), false, prog);
    made.expect("a planned part's program fits its record (`chain`)");
}

/// What a run of a rule's class reads of the walk's arguments.
pub(super) struct Args<'a, 'c> {
    pub j: &'a JoinRule,
    pub head: usize,
    pub store: &'a Store,
    pub fresh: &'a mut [Fresh],
    pub preset: &'a [(usize, i64)],
    pub collect: Option<&'c mut Vector<i64>>,
    /// A level's pairs of the first two steps (`level::Paired`): the class's source in their place.
    pub paired: Option<&'a level::Paired>,
    /// The walk's interner: its atoms' texts read where they lie (a run's directory of them), a made text the head
    /// reads interned by it.
    pub syms: &'a mut Interner,
    /// The walk's screen (decision 0488, `join_filter`), as the walk chose it (`screen_of`): its first step's rows
    /// selected by it, as the walk's are (`Screening::select`).
    pub screen: Option<&'a super::join_filter::JoinFilter>,
}

/// How a class runs over its bindings, the walk's entry forms: once; for each value `next` gives (`each`: their
/// slots, `next` handed the rows of the value before, as the walk hands them); or over the values a walk took
/// (the check's: their slots, the values a binding at a time, how many).
pub(super) enum Drive<'d> {
    Once,
    Each(&'d [usize], &'d mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool),
    Bindings(&'d [usize], &'d [i64], u64),
    /// `n` bindings of `ys` (their values `n` rows of `ys.len()`) run at once, where the class's first part is a scan
    /// of a probe by them (`First`): every binding's rows in one scan, each row with its binding's values (`BIND + k`
    /// place by place), so each later part takes a chunk of many bindings' rows, not one binding's row or two. Each
    /// head row made carries its binding's values after the head's terms (`run_join_batch` splits them by binding).
    /// Without such a first part, each binding is run in turn, as `Bindings`, its rows carrying its values the same.
    /// A closure's adjacency run a node at a time read `child` one key a call, 1,048,009 calls (`rf_in_annot`).
    Batch(&'d [usize], &'d [i64], u64),
}

/// Whether the class of `plan` runs where the walk would: its form for the walk's (a collecting walk's or not),
/// from a level's pairs (`paired`) or not, run once with no budget (`once`) or not. A view's scan first takes its rows
/// whole: it runs once (no binding's slots, no chunk a budget cuts at). A class with a sum runs offering, not from
/// a level's pairs (`Plan::sums`): where a sum passes 64 bits the walk runs after it, over the same rows.
pub(super) fn fits(plan: &Plan, collect: bool, paired: bool, once: bool) -> bool {
    let kinds = if paired { plan.paired_kinds(collect) } else { plan.kinds(collect) };
    kinds.is_some_and(|k| once || k[0] != Kind::ViewScan || plan.first_consts) && (!plan.sum || (!collect && !paired))
}

/// The rows source `src` reads, a delta's or all, with their dead rows. A view's rows are counted (its end) only where
/// `count`: a probe by keys reads the rows its keys find, and a source whose scan reads more than the rows it gives
/// makes every row to count them (a text test's `len`: every document of the batch made).
fn rows_of<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, count: bool) -> (Data<'a>, usize, u32, u32, Dead<'a>, Option<u32>, Option<&'a Rel>) {
    match src {
        Src::Delta(r) => {
            let rel = &store.rels[*r];
            (Data::Rows(&rel.data), rel.k, rel.lo as u32, rel.hi as u32, Dead::Comp(rel), Some(rel.wave), Some(rel))
        }
        Src::Full(r) => {
            let rel = &store.rels[*r];
            (Data::Rows(&rel.data), rel.k, 0, rel.n as u32, Dead::Comp(rel), None, Some(rel))
        }
        Src::In(rel, _) => {
            let rel = j.bound(rel);
            match &rel.view {
                // Not counted where read by keys: a keyed form reads the rows its keys find, never `lo..hi`, and a
                // filtered view's count is its list of ids (`View::ids`), every source row tested (`kind` by one kind:
                // 0.5 s of `all`'s classes, `rf_unparen_in` 0.65 s against the walk's 0.11 s), as is a scan reading more
                // than the rows it gives. A whole view's scan lists every row the walk's does (`cands::candidates`),
                // a chunk's tape values too: hiding's document bound keeps them from a rule that does not reach them
                // (decision 0431 §8), each cell's document read through the chunk's cells (`docs_of`).
                Some(v) => {
                    let n = if count { rel.len() } else { 0 };
                    (Data::of_view(v), rel.k, 0, n as u32, Dead::None, None, None)
                }
                None => (Data::Rows(&rel.rows), rel.k, 0, rel.len() as u32, Dead::In(&rel.dead), None, None),
            }
        }
        Src::FullMulti(r, _) => {
            let rel = &store.rels[*r];
            (Data::Rows(&rel.data), rel.k, 0, rel.n as u32, Dead::Comp(rel), None, Some(rel))
        }
    }
}

/// `Ordered::label`: under `RERAIL_PROFILE_PROBES=1`, the relation `src` reads and its key columns.
fn probe_label(j: &JoinRule, store: &Store, src: &Src, kcols: &[usize]) -> Option<String> {
    if !crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_PROFILE_PROBES").is_some_and(|v| v == "1")) {
        return None;
    }
    let name = match src {
        Src::In(r, x) => j.src_in(r, x).0.name.get().cloned().unwrap_or_else(|| "?input".into()),
        &Src::Delta(r) => format!("{} (delta)", store.rels[r].table),
        &Src::Full(r) | &Src::FullMulti(r, _) => store.rels[r].table.clone(),
    };
    Some(format!("{name}({})", kcols.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")))
}

/// A chunk's per-key buffers of a probe (`Ordered::bufs`): the keys' merge order and each key's spans (`Runs`), a
/// node read's nodes and what it found of each (`Own`).
#[derive(Default)]
struct ChunkBufs {
    by: Vec<u16>,
    at: Vec<(u32, u32)>,
    nodes: Vec<i64>,
    found: Vec<u8>,
}

/// The probe of step `src` by keys of the columns `kcols`, as the walk's probe takes them (`cands::candidates`):
/// a component relation's best order and the rows no order holds (`Rel::probe_at`); an input's order or chain
/// (`Csr::runs`), keyed column, or block index (`Csr::get`).
fn ordered<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, kcols: &[usize], cols: Vec<usize>, range: Option<Range>) -> Ordered<'a> {
    ordered_as(j, store, src, kcols, cols, range, false, true)
}

/// `ordered`, of a probe that only tests its keys where `test` (a semi or anti reading no column, testing nothing
/// else): a view's membership test (`Form::Tested`) where the walk's probe takes it. A node read that binds reads its
/// rows into a batch of its own (`Form::Own`'s `rows`) only where `batch`: its places then the batch's, which a reader
/// of the probe's places as the view's rows (`First`) cannot take.
#[allow(clippy::too_many_arguments)]
fn ordered_as<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, kcols: &[usize], cols: Vec<usize>, range: Option<Range>, test: bool, batch: bool) -> Ordered<'a> {
    // Its end where it is read whole (no key): a keyed form reads the rows its keys find.
    let (data, k, lo, hi, dead, wave, comp) = rows_of(j, store, src, kcols.is_empty());
    let some_dead = dead.any();
    let perm = |ix: &Index, m: usize| -> Vec<usize> { ix.key_cols()[..m].iter().map(|c| kcols.iter().position(|x| x == c).expect("a key column")).collect() };
    let form = match (src, comp) {
        _ if kcols.is_empty() && range.is_some() => Form::Ranged(j, store, src),
        // A view's places are its rows' ids among its source's (`View::ids`).
        (Src::In(r, x), _) if kcols.is_empty() && let Some(ids) = j.src_in(r, x).0.view.as_ref().and_then(|v| v.ids()) => Form::Listed(&ids[lo as usize..hi as usize]),
        _ if kcols.is_empty() => Form::All(lo, hi),
        (Src::In(r, x), _) if let (rel, ix) = j.src_in(r, x) && let Some(v) = &rel.view => {
            match &ix.block {
                // A whole view's rows are its source's: an index of them in a block holds the source's rows.
                Some((ib, i)) if v.whole() => Form::Group(ib.relation(), *i),
                // An index of the view's own rows, not its source's (the walk's last branch, `ix.get`): its places.
                Some((ib, i)) if ix.walks_places(rel) => Form::Places(ib.relation(), *i, v.ids()),
                None if ix.walks_places(rel) => Form::None,
                // The walk's branch (`cands::candidates`): a view's index read by its source, no sorted or composite read.
                // A test keyed on the source's own ids (a node's): the walk's node read, a chunk at once.
                _ if test && ix.runs(rel).is_none() && !ix.keyed && cols_exact(&ix.cols, kcols) && let Some(f) = own_form(v, &ix.cols, ix.lead, false) => f,
                // A lookup that binds, keyed on the source's own ids: the walk's node read a chunk at once (decision 0706
                // E1, `kinds::OwnRead`), its rows the batch's (`Data::Batch`).
                _ if batch && !test && ix.runs(rel).is_none() && !ix.keyed && cols_exact(&ix.cols, kcols) && let Some(f) = own_form(v, &ix.cols, ix.lead, true) => f,
                // A composite key's test (every key exact, nothing read): the source's own (`cands::candidates`'s).
                _ if test && ix.composite && ix.runs(rel).is_none() && !ix.keyed && cols_exact(&ix.cols, kcols) => Form::Holds(v, &ix.cols, ix.lead),
                _ if test && ix.runs(rel).is_none() && !ix.keyed && !(kcols.len() == 1 && ix.by_value_kind()) && ix.source && !ix.composite && !ix.sorted && v.keys_tested(&ix.cols) => Form::Tested(v, &ix.cols, ix.lead, RefCell::new(Default::default()), Grows::new(rel, ix)),
                // A lookup that binds, of a view never grown an index or chosen by constants by one column: its rows
                // read as found (`View::find_read`, the walk's), a batch of the probe's own (`Form::Read`).
                _ if batch && !test && read_as_found(v, &ix.cols, ix) => {
                    // Every column, each row found checked against its key: read by the probe's columns and its key's
                    // alone, `in_first_iter`'s `kind(c, k)` beside `comp_scope(k)` found no row (a5f3c23a0a).
                    let need = (1u64 << v.cols.len()) - 1;
                    Form::Read { v, cols: &ix.cols, lead: ix.lead, need, cursor: RefCell::default(), rows: Rc::new(RefCell::new(Vec::new())) }
                }
                _ => Form::Source(v, &ix.cols, ix.lead, RefCell::new((Vector::new(), None)), Grows::new(rel, ix)),
            }
        }
        (Src::In(rel, ix), _) => {
            let (rel, ix) = j.src_in(rel, ix);
            // A test by the whole key: the input's sorted hash (`Form::Hashed`); a lookup by it, below
            // (`Form::HashedRows`), as the walk's fused ask reads them (`cands::ask_derived_chunk`). Not a lookup with a
            // range: the runs narrow a key's rows to it (`p0_cand(f, at, n, r, _), q < r`), the walk's count.
            if test && rel.view.is_none() && kcols.len() == ix.cols.len() && ix.runs_kind() && super::cands::sorted_hash_on() && ix.cols.iter().all(|c| kcols.contains(c)) {
                let at = ix.cols.iter().map(|c| kcols.iter().position(|x| x == c).expect("a key column")).collect();
                // Merged first where an order leads with the whole key (`Merged`).
                let merged = merge_tests_on().then(|| ix.runs(rel)).flatten().and_then(|index| {
                    let m = index.cols.iter().take_while(|c| kcols.contains(c)).count();
                    (m == kcols.len()).then(|| Merged { order: index, perm: perm(index, m), last: RefCell::new(None), out: Cell::new(0), on: Cell::new(true) })
                });
                Form::Hashed(Hashing { ix, rel, merged }, at, &ix.cols)
            } else if !ix.value_bits.is_empty() {
                Form::Bits(ix, ix.value_bits.iter().map(|&(at, _)| kcols.iter().position(|&c| c == ix.cols[at]).expect("a bitmapped key column")).collect())
            } else if !test && range.is_none() && rel.view.is_none() && kcols.len() == ix.cols.len() && ix.runs_kind() && super::cands::sorted_hash_on() && ix.cols.iter().all(|c| kcols.contains(c)) {
                let at = ix.cols.iter().map(|c| kcols.iter().position(|x| x == c).expect("a key column")).collect();
                Form::HashedRows(ix.hashed(rel), at, &ix.cols)
            } else if !test && kcols.len() == 1 && ix.by_value_kind() && ix.by_value(rel, 0, &mut 0).is_some() {
                // A lookup by one column's value: its rows by the value-keyed index, as the walk's probe reads them first
                // (`cands::candidates`, `cands::ask_chunk`'s lookup).
                Form::ByValue(rel, ix)
            } else if let Some(index) = ix.runs(rel) {
                let m = index.served(|c| ix.cols.contains(c));
                Form::Runs { order: index, perm: perm(index, m), wave: None, pending: None }
            } else if ix.keyed {
                Form::Keyed(rel, ix.lead)
            } else if let Some((ib, i)) = ix.block_of(rel) {
                Form::Group(ib.relation(), *i)
            } else if kcols.len() == 1 && ix.by_value_kind() {
                Form::ByValue(rel, ix)
            } else {
                Form::None
            }
        }
        (_, Some(rel)) => match rel.best(kcols) {
            Some((ix, m)) => {
                let pending = (wave.is_none() && rel.indexed < rel.n).then_some((rel.indexed as u32, rel.n as u32));
                Form::Runs { order: ix, perm: perm(ix, m), wave, pending }
            }
            None => Form::All(lo, hi),
        },
        _ => unreachable!("a component's source has its relation"),
    };
    // The range narrows a key's rows where the order holds its column after the key's: the walk's (`probe_at`).
    let range = range.filter(|r| match &form {
        Form::Runs { order, perm, .. } => perm.len() == kcols.len() && order.key_cols().get(perm.len()) == Some(&r.col),
        Form::Ranged(..) => true,
        _ => false,
    });
    // A node read that binds reads its batch's rows (`Form::Own`'s `rows`), not the view's.
    let data = match &form {
        Form::Own { v, rows: Some(rows), .. } | Form::Read { v, rows, .. } => Data::Batch(rows.clone(), v.cols.len()),
        _ => data,
    };
    Ordered { data, k, nkeys: kcols.len(), cols, form, dead, some_dead, hints: RefCell::new([0; runs::HINTS]), scratch: RefCell::default(), bufs: RefCell::default(), label: probe_label(j, store, src, kcols), range, cells: j.cells.as_deref(), repeat: Vec::new(), passed: RefCell::default(), batch: RefCell::default() }
}

/// A test of whole view `v` keyed by `cols` (its columns, each a key in turn) as the walk's node read (`kinds::own_read`):
/// one key on the column its source reads batches by, every other key a column read and checked. Where it `binds`,
/// every column of the view but the node's is read, in order, and its rows are a batch's (`Form::Own`'s `rows`).
fn own_form<'a>(v: &'a View, cols: &'a [usize], lead: usize, binds: bool) -> Option<Form<'a>> {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    // A version's or a pick's rows (`ids`, no constants) are not the source's; a view chosen by constants is, each
    // row checked against them.
    if (v.ids.is_some() && v.eqs().is_empty()) || v.cols.len() + v.eqs().len() > super::READ {
        return None;
    }
    let src = v.src.as_ref();
    let own = cols.iter().position(|&c| v.cols.get(c).is_some_and(|&c| src.read_own_batch(c, &[], &[], &mut [], &mut [], &mut ProbeCursor::default())))?;
    let col = v.cols[cols[own]];
    let mut reads: Vec<usize> = Vec::new();
    let mut checks = Vec::new();
    for (q, &c) in cols.iter().enumerate() {
        if q == own {
            continue;
        }
        let sc = *v.cols.get(c)?;
        let at = reads.iter().position(|&r| r == sc).unwrap_or_else(|| {
            reads.push(sc);
            reads.len() - 1
        });
        checks.push((q, at));
    }
    let rows = binds.then(|| {
        // Every column but the node's, in the view's order: a key's check reads its column's place among them.
        let own_col = cols[own];
        reads = (0..v.cols.len()).filter(|&c| c != own_col).map(|c| v.cols[c]).collect();
        checks = cols.iter().enumerate().filter(|&(q, _)| q != own).map(|(q, &c)| (q, c - usize::from(c > own_col))).collect();
        Rc::new(RefCell::new(Vec::new()))
    });
    // Each constant's column read after the others (a bound row's view columns are `reads`' first, in order), a
    // column read already checked where it is.
    let eqs = v
        .eqs()
        .iter()
        .map(|&(c, x)| {
            let at = reads.iter().position(|&r| r == c).unwrap_or_else(|| {
                reads.push(c);
                reads.len() - 1
            });
            (at, x)
        })
        .collect();
    Some(Form::Own { v, cols, lead, own, col, reads, checks, eqs, cursor: RefCell::default(), out: RefCell::default(), rows })
}

/// Whether a lookup of view `v` by `cols` (its index `ix`'s) reads each key's rows as its source finds them
/// (`Form::Read`): a view no index is grown of (`Grows::block`'s `never`: a source made on lookup, one whose scan
/// reads more than its rows, a key on its own ids), whose columns a read holds, of a probe `View::find_read` takes.
fn read_as_found(v: &View, cols: &[usize], ix: &Csr) -> bool {
    let never = v.src.made_on_lookup() || v.src.scan_cost() > 1.0 || ix.cols.iter().any(|&c| super::reads_own(v, c));
    // A view chosen by constants, keyed by one column: the walk's read gives the source a constant (`ProbeCursor::also`)
    // and reads each match's values with it. By ids (`Form::Source`) each key was a list of the constants' rows and each
    // value a source call: `field WHERE f = K`'s probes were 0.24 s, 0.15, 0.14 ... where the walk's step took 0.08.
    let chosen = !v.eqs().is_empty() && cols.len() == 1;
    let never = never || chosen;
    let doc_kept = v.src.doc_column().is_some_and(|dc| cols.iter().any(|&k| v.cols[k] == dc)) && cols.iter().any(|&k| v.src.kept_to_doc(v.cols[k]));
    never
        && v.cols.len() <= super::READ
        && !(v.ids.is_some() && v.eqs().is_empty())
        && (v.eqs().is_empty() || (cols.len() == 1 && v.eqs().len() <= 2))
        && !doc_kept
}

/// Whether the probe's keys are the index's columns, in its order: a key's values read as the index's columns.
fn cols_exact(ix: &[usize], kcols: &[usize]) -> bool {
    ix == kcols
}

/// A profiled walk's step clock as a class's (`Clock`): a part's place is its first step's (`.1`, a place a part and
/// the sink's last: the head's).
struct Ticking(RefCell<Box<StepClock>>, Vec<usize>);

/// A class's clock, ticking or not (`None`, the clock `()`'s): one type, so setfix builds each class once rather than
/// once per clock, at a branch per step entered.
struct Clocked<'a>(Option<&'a Ticking>);

impl rerail_join_classes::parts::Clock for Clocked<'_> {
    #[inline(always)]
    fn to(&self, at: usize) -> usize {
        let Some(t) = self.0 else { return 0 };
        let was = t.0.borrow_mut().to(t.1[at.min(t.1.len() - 1)]);
        t.1.iter().position(|&s| s >= was).unwrap_or(t.1.len() - 1)
    }
}

/// What a class's run made: its rows (`n`), each step's bindings in and out as the walk counts them (`arrive_at`),
/// and the rows themselves where it kept them aside (the check's), each binding's ending at its place in `ends`.
pub(super) struct Made {
    pub n: u64,
    pub counts: Vec<[u64; 2]>,
    /// What it did (`class_work`): its lookups and rows, as the walk's work is the steps it entered.
    pub work: u64,
    pub aside: Option<Vec<i64>>,
    pub ends: Vec<usize>,
    /// Under a budget, what it spent and where it cut (`Spent`, as the walk hands it back).
    pub spent: Option<Spent>,
    /// Candidates it passed over as repeats (`Ordered::repeat`): its bindings past them fewer than the walk's.
    pub repeats: u64,
    /// Whether a sum passed 64 bits (`AggSetup::over`): its binding's rows not made, the walk's to make.
    pub over: bool,
    /// Where an offering run had no cut (`Plan::kinds`: its whole chain), the rule's tail (`tail`): the walk's steps
    /// from it end at the first head row a binding makes, the class's take every row, so their counts there differ.
    pub uncut: Option<usize>,
}

/// The rule's class run over the walk's arguments, as the walk runs (`run_join_in_each_unframed`): its head rows
/// offered (or collected), the join's counts added as the walk's are, and its rows made (`n`) or the walk's error.
/// `None` where a sum passed 64 bits (`Plan::sums`): the walk is to run after it, under the same budget (what the
/// class spent not handed back).
pub(super) fn run(plan: &Plan, a: Args<'_, '_>, limit: Option<&Limit>, limited: Option<&mut Limited>, drive: Drive<'_>) -> Result<Option<u64>> {
    let (j, collecting) = (a.j, a.collect.is_some());
    let made = run_into(plan, a, collecting, false, limit, drive)?;
    j.class_runs.add(1);
    j.classed.add(1);
    j.class_work.add(made.work);
    j.class_repeats.add(made.repeats);
    for (c, m) in j.counts.iter().zip(&made.counts) {
        c[0].add(m[0]);
        c[1].add(m[1]);
    }
    if made.over {
        return Ok(None);
    }
    if let (Some(l), Some(spent)) = (limited, made.spent) {
        l.spent = Some(spent);
    }
    Ok(Some(made.n))
}

/// The rule's class run aside (the check's), in the form of a walk that collects (`collecting`) or not: its rows
/// kept, none offered or collected, the join's counts untouched.
pub(super) fn run_aside(plan: &Plan, a: Args<'_, '_>, collecting: bool, only: Option<&Rows0>, drive: Drive<'_>) -> Result<Made> {
    let limit = only.map(|o| Limit { budget: u64::MAX, only: Some((0, o.clone())) });
    run_into(plan, a, collecting, true, limit.as_ref(), drive)
}

/// The walk's screen for `j` (decision 0488, `JoinFilter::choose`), chosen as the walk chooses it, and whether the
/// class takes it: one that selects the first step's rows (`Screening::select`, a scan with no key) is the class's
/// too; one asked a binding at a time (a negated probe's, or past a first step with a key) is the walk's alone.
pub(super) fn screen_of(j: &JoinRule, store: &Store, unscreened: bool) -> (Option<super::join_filter::JoinFilter>, bool) {
    if unscreened {
        return (None, true);
    }
    let screen = super::join_filter::JoinFilter::choose(j, store);
    let fits = screen.as_ref().is_none_or(|f| f.scan_col().is_some() && matches!(&j.steps[0], Step::Atom { keys, .. } if keys.is_empty()));
    (screen, fits)
}

/// Whether the class runs under `limit`: its rows restricted, if at all, at its first step (a later step's rows
/// restricted walk).
pub(super) fn takes(limit: Option<&Limit>) -> bool {
    limit.is_none_or(|l| l.only.as_ref().is_none_or(|o| o.0 == 0))
}

/// A first step's key (`Drive`'s values, or constants: the walk's preset slots'), its rows found for each binding as
/// the walk's probe finds them (`ordered`), in its order: those holding the key, and of the rows a cut left (`only`).
/// Its rows are the view's source's, which the scan reads as they are (`Scanned::ids_source`).
struct First<'a, 'l> {
    probed: Ordered<'a>,
    key: Vec<Val>,
    ends: Vec<Val>,
    only: Option<&'l Rows0>,
    kv: RefCell<Vec<i64>>,
    /// The binding's candidates' spans, kept: a class run a binding at a time (`Drive::Each`, annotation_reachable's
    /// every call) made them, its key and its ids each a new allocation a binding.
    spans: RefCell<Vec<(u16, u32, u32)>>,
}

impl First<'_, '_> {
    /// The binding's rows into `ids` (cleared first: the scan's ids of the binding before, their room kept).
    fn ids_into(&self, ys: &[usize], vals: &[i64], ids: &mut Vec<u32>) {
        let _ids = crate::code_rule_dsl::logic::profile::span(|| format!("class: a first step's ids ({})", self.probed.form_name()));
        ids.clear();
        let v = |x: Val| match x {
            Val::Const(c) => c,
            Val::Slot(s) => vals[ys.iter().position(|&y| y == s).expect("a first step's key preset or a binding's")],
        };
        let nk = self.key.len();
        let mut key = [0i64; MAX_KEY];
        for (k, &x) in key.iter_mut().zip(&self.key) {
            *k = v(x);
        }
        let key = &key[..nk];
        let kv = &mut *self.kv.borrow_mut();
        kv.resize((nk + self.ends.len()) * CHUNK, 0);
        for (q, x) in key.iter().copied().chain(self.ends.iter().map(|&e| v(e))).enumerate() {
            kv[q * CHUNK] = x;
        }
        let spans = &mut *self.spans.borrow_mut();
        spans.clear();
        if !self.probed.empty() {
            self.probed.spans(nk, kv, 1, spans);
        }
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("class: a first step's candidates ({})", self.probed.form_name()), spans.iter().map(|&(_, a, b)| (b - a) as usize).sum());
        }
        let exact = self.probed.exact();
        ids.extend(
            spans.iter().flat_map(|&(_, a, b)| a..b)
                .filter(|&id| exact || key.iter().enumerate().all(|(q, &x)| self.probed.at(id, q) == x))
                .filter(|&id| self.only.is_none_or(|o| o.has(id))),
        );
    }
}

impl First<'_, '_> {
    /// `n` bindings' rows (`Drive::Batch`; their values `all`, a row of `ys.len()` each) into `ids`, each one's binding
    /// at its place in `of` (both cleared first): a chunk of bindings' keys probed at once (`Ordered::spans`), each
    /// candidate checked against its own key. Where the first step binds nothing (`tests`), a binding's first row alone.
    fn ids_batch(&self, ys: &[usize], all: &[i64], n: usize, tests: bool, ids: &mut Vec<u32>, of: &mut Vec<u32>) {
        ids.clear();
        of.clear();
        let ny = ys.len();
        let nk = self.key.len();
        let pos = |s: usize| ys.iter().position(|&y| y == s).expect("a first step's key preset or a binding's");
        let kv = &mut *self.kv.borrow_mut();
        kv.resize((nk + self.ends.len()) * CHUNK, 0);
        let spans = &mut *self.spans.borrow_mut();
        let mut taken = [0u64; CHUNK / 64];
        let mut b0 = 0;
        while b0 < n {
            let m = (n - b0).min(CHUNK);
            for (q, &x) in self.key.iter().chain(&self.ends).enumerate() {
                let col = &mut kv[q * CHUNK..q * CHUNK + m];
                match x {
                    Val::Const(c) => col.fill(c),
                    Val::Slot(s) => {
                        let k = pos(s);
                        for (jj, v) in col.iter_mut().enumerate() {
                            *v = all[(b0 + jj) * ny + k];
                        }
                    }
                }
            }
            spans.clear();
            if !self.probed.empty() {
                self.probed.spans(nk, kv, m, spans);
            }
            taken.fill(0);
            let exact = self.probed.exact();
            for &(jj, a, b) in spans.iter() {
                let jj = jj as usize;
                for id in a..b {
                    if tests && taken[jj / 64] >> (jj % 64) & 1 != 0 {
                        break;
                    }
                    if (exact || (0..nk).all(|q| self.probed.at(id, q) == kv[q * CHUNK + jj])) && self.only.is_none_or(|o| o.has(id)) {
                        ids.push(id);
                        of.push((b0 + jj) as u32);
                        taken[jj / 64] |= 1 << (jj % 64);
                    }
                }
            }
            b0 += m;
        }
    }
}

/// A first scan with no key whose rows a later comparison's range narrows (`Ranged`, the walk's `within`): its rows
/// for each binding those the walk's first step reads (`cands::candidates`, its range's ends read from the preset
/// slots and the binding's), less those a cut's rerun does not read again.
struct RangedFirst<'a, 'l> {
    j: &'a JoinRule,
    store: &'a Store,
    src: &'a Src,
    ranged: Ranged,
    preset: &'a [(usize, i64)],
    only: Option<&'l Rows0>,
}

impl RangedFirst<'_, '_> {
    /// Its rows, and whether they are a view's source's rows (`cands::Rows::Source`), not places of the view.
    fn ids(&self, ys: &[usize], vals: &[i64]) -> (Vec<u32>, bool) {
        let mut slots = vec![0i64; self.j.nslots.max(1)];
        for &(s, v) in self.preset.iter().chain(ys.iter().copied().zip(vals.iter().copied()).collect::<Vec<_>>().iter()) {
            slots[s] = v;
        }
        let within = self.ranged.within(&slots, self.j.cells.as_deref());
        let mut hints = [0; runs::HINTS];
        let (rows, cands) = super::cands::candidates(self.j, self.src, self.store, &[], &[], &mut hints, &mut LastProbe::default(), 0, within, false);
        let mut ids = Vec::new();
        cands.any(|id| {
            if self.only.is_none_or(|o| o.has(id)) {
                ids.push(id);
            }
            false
        });
        (ids, matches!(rows, super::cands::Rows::Source(_)))
    }
}

/// A level's pairs as a scan (`PairRows`), in place of the first two steps, as the walk takes them
/// (`run_join_in_each_unframed`): each pair's right row checked by its step's keys and tests, its left row's
/// slots and the preset ones read, and not dead; each pair that passes a place, its left row's columns and its
/// right row's binding their steps' slots. Also the left rows the walk of the same rows enters: every left row the
/// batch took (`lids`), whether a pair holds it or not (decision 0742 §3 item 9, as `run_join_in_each_unframed`
/// counts them).
fn pairs_scan<'a>(j: &'a JoinRule, p: &level::Paired, val: &dyn Fn(Key) -> Val, fused: Option<&rowcode::Fused>) -> (ScanSetup<'a, SetfixSite>, u64) {
    let (Step::Atom { src: Src::In(r0, _), binds: b0, .. }, Step::Atom { src: Src::In(r1, _), keys: k1, binds: b1, tests: t1, .. }) = (&j.steps[0], &j.steps[1]) else {
        unreachable!("a level's pairs are of two inputs' atoms")
    };
    let (l, r) = (j.bound(r0), j.bound(r1));
    let (left, right) = (&l.rows, &r.rows);
    let (mut lids, mut rids) = (Vec::new(), Vec::new());
    let (mut last, mut id0) = (u32::MAX, 0u32);
    let mut bound: Vec<(usize, i64)> = Vec::with_capacity(b0.len());
    for (li, rid) in p.pairs.iter() {
        if li != last {
            last = li;
            id0 = p.lids[li as usize];
            bound.clear();
            bound.extend(b0.iter().map(|&(c, s)| (s, left.get(id0, c))));
        }
        if is_dead(&r.dead, rid) {
            continue;
        }
        let of = |k: Key| match val(k) {
            Val::Const(v) => v,
            Val::Slot(s) => bound.iter().find(|&&(b, _)| b == s).expect("a pair's key of its left row or preset").1,
        };
        if !k1.iter().all(|&(c, k)| right.get(rid, c) == of(k)) || !t1.iter().all(|&(c, c0)| right.get(rid, c) == right.get(rid, c0)) {
            continue;
        }
        lids.push(id0);
        rids.push(rid);
    }
    // The second step's fused steps (`fuse_into`): its columns the right row's, a slot the left row binds its column.
    let binds: Vec<(usize, usize)> = b0.iter().copied().chain(b1.iter().filter(|_| fused.is_none()).map(|&(c, s)| (RIGHT + c, s))).collect();
    let (mut cols, mut prog) = prog_of(&[], &binds, &[]);
    if let Some(f) = fused {
        let left = |s: usize| b0.iter().find(|&&(_, x)| x == s).map(|&(c, _)| c);
        fuse_into(&mut cols, &mut prog, f, &|c| RIGHT + c, val, Some(&left));
        prog.docs = docs_of(j);
    }
    let n = lids.len() as u32;
    let rows = Scanned {
        data: Data::Rows(left), cols: cols.clone(), read: RefCell::new(ViewChunk::new()), lo: 0, hi: n, ids: None, ids_source: false, from: Cell::new(0), to: Cell::new(0),
        dead: Dead::None, some_dead: false, bind: Vec::new(), bind_of: None, binds: Vec::new(), pairs: Some(PairRows { right: Data::Rows(right), lids, rids }),
    };
    (ScanSetup::over(rows, cols, prog), p.lids.len() as u64)
}

/// A directory of the arena's runs (`AtomsDir`) and their blocks, held while a run reads its atoms' texts.
type MadeTextsDir = Rc<(rerail_blocks::atoms::AtomsDir, Vec<(rerail_blocks::atoms::Run, Arc<rerail_blocks::block::Block>)>)>;

thread_local! {
    /// The thread's last directory of an arena's runs, by the arena (weakly: its address no other's while kept, the
    /// arena not kept alive) and its count of atoms then: read again while no atom has been added since.
    static MADE_TEXTS_DIR: RefCell<Option<(std::sync::Weak<crate::content_store::atoms::Atoms>, usize, MadeTextsDir)>> = const { RefCell::new(None) };
}

/// The directory of `atoms`' runs as they are now, for a run's made texts: the thread's last where no atom has been
/// added since it was made. Made a run, a block of four pages and more mapped and each run's block and descriptor
/// found: `imported_module`'s 12 runs spent 33 ms outside every step, its walk 34 ms in all.
fn made_texts_dir(atoms: &Arc<crate::content_store::atoms::Atoms>) -> MadeTextsDir {
    let n = atoms.len();
    if let Some(d) = MADE_TEXTS_DIR.with(|c| c.borrow().as_ref().filter(|(a, m, _)| std::ptr::eq(a.as_ptr(), Arc::as_ptr(atoms)) && *m == n).map(|(_, _, d)| Rc::clone(d))) {
        return d;
    }
    let _dir = crate::code_rule_dsl::logic::profile::span(|| "class: made texts' directory".to_owned());
    let runs = atoms.runs();
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("class: made texts' directory runs"), runs.len());
    }
    let dir = rerail_blocks::atoms::AtomsDir::new(&runs.iter().map(|(r, _)| *r).collect::<Vec<_>>());
    let d = Rc::new((dir, runs));
    MADE_TEXTS_DIR.with(|c| *c.borrow_mut() = Some((Arc::downgrade(atoms), n, Rc::clone(&d))));
    d
}

fn run_into(plan: &Plan, a: Args<'_, '_>, collecting: bool, aside: bool, limit: Option<&Limit>, mut drive: Drive<'_>) -> Result<Made> {
    let Args { j, head, store, fresh, preset, collect, paired, syms, screen } = a;
    // Profiled: its parts made, before its first binding.
    let setup = (!aside).then(|| crate::code_rule_dsl::logic::profile::span(|| "class: a run's parts made".to_owned()));
    let repeated0 = REPEATED.with(Cell::get);
    // Whether a repeat of a binding makes nothing new (`Ordered::repeat`): the head a set, nothing collected, no step
    // that folds or counts the rows it reads (an aggregate's, a string join's), not from a level's pairs.
    // A run that collects (`run_join_collect`) has no head relation to read: the store may hold none (and a
    // collecting run's head is no relation of the store's: read last).
    let sets_only = !collecting && collect.is_none() && paired.is_none() && store.rels.get(head).is_some_and(|r| r.lat.is_none())
        && !j.steps.iter().any(|st| matches!(st, Step::Scalar { .. } | Step::StrJoin { .. }));
    // A run's made texts (`Book::of_ids`), its atoms' texts read through a directory of the arena's runs as they are
    // now, their blocks held while it runs: every row it reads holds atoms from before it.
    let book: Option<Texts> = plan.texts.iter().any(Option::is_some).then(Book::of_ids);
    // Read on the host through the directory (`atoms::str_in`: its runs named by reference, decision 0740, resolved
    // through the host's table), the runs' blocks held beside it while the run reads them.
    let dir = book.as_ref().map(|_| made_texts_dir(&syms.atoms));
    let atoms = dir.as_ref().map_or(std::ptr::null(), |d| d.0.root());
    // From a level's pairs, the class's source stands for the first two steps.
    let shift = usize::from(paired.is_some());
    let kinds = if paired.is_some() { plan.paired_kinds(collecting) } else { plan.kinds(collecting) }.expect("a class of the walk's form");
    let uncut = (!collecting && if paired.is_some() { plan.pcut.is_none() } else { plan.cut.is_none() }).then(|| super::tail(j));
    let ys: &[usize] = match &drive {
        Drive::Once => &[],
        Drive::Each(ys, _) | Drive::Bindings(ys, _, _) | Drive::Batch(ys, _, _) => ys,
    };
    let preset_of = |s: usize| preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    // Each node-text part's node source, as the walk reads it (`Step::Func`'s `texts`), held while the run is.
    let node_srcs: Vec<Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>> = j
        .steps
        .iter()
        .map(|st| match st {
            Step::Func { name, texts, .. } if name.as_str() == "rr_node_text_any" || NODE_NUMS.contains(&name.as_str()) => match texts.as_ref().map(|h| &**j.bound(h)) {
                Some(NodeTexts::Held(n)) => Some(Arc::clone(n)),
                Some(NodeTexts::At(at)) => at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES)),
                None => None,
            },
            _ => None,
        })
        .collect();
    let mut parts: Vec<Part<'_, SetfixSite>> = Vec::with_capacity(kinds.len());
    let side = |k: Key| match val(k) {
        Val::Slot(s) => Ok(s),
        Val::Const(v) => Err(v),
    };
    let mut first: Option<First<'_, '_>> = None;
    // Whether the first step binds nothing (a test, `part_at`): its first row found stands for the rest.
    let mut first_tests = false;
    let mut ranged_first: Option<RangedFirst<'_, '_>> = None;
    // The columns a first scan going on from a cut reads its rows in order on (`Rows0::by`, the cut's), where it
    // reads them in the cut's order.
    let mut left_by: Option<Vector<usize>> = None;
    let mut lefts = 0u64;
    // Each part's steps (the first, how many): from a level's pairs, the pairs' scan the second step's part's.
    // A witness's part its first step and the rest (its probes).
    let mut spans = plan.steps[shift..][..kinds.len()].to_vec();
    if kinds.last() == Some(&Kind::Witness) {
        let w = spans.last_mut().expect("a witness's part");
        *w = (w.0, j.steps.len() - w.0);
    }
    if let Some(p) = paired {
        let (scan, l) = pairs_scan(j, p, &val, plan.fused[1].as_ref());
        parts.push(Part::Scan(scan));
        lefts = l;
    }
    for (q, &(i, span)) in spans.iter().enumerate().skip(shift) {
        let (kind, before, fused) = (kinds[q], &plan.before[q + shift], plan.fused[q + shift].as_ref());
        let step = &j.steps[i];
        match kind {
            Kind::Filter if fused.is_none() => {
                // An arithmetic filter (the device's): its value bound into its slot, a row where it has none dropped.
                let (Some(op), Step::Func { args, out, .. }) = (arith_of(step), step) else { unreachable!("a filter's program or arithmetic") };
                let mut prog = RowProg::default();
                let mut sources = 0u32;
                let mut at = [0u32; 2];
                for (k, &a) in args.iter().enumerate() {
                    match val(a) {
                        Val::Slot(x) => {
                            prog.cols.push(Read { src: Col::Slot(x), doc: false });
                            at[k] = (prog.cols.len() - 1) as u32;
                        }
                        Val::Const(v) => {
                            prog.pars.push(Read { src: Col::Const(v), doc: false });
                            at[k] = (prog.pars.len() - 1) as u32;
                            sources |= 1 << k;
                        }
                    }
                }
                prog.arith.push([op, at[0], at[1], sources]);
                prog.binds.push((Bind::Arith(0), *out));
                prog.passed.push(None);
                prog.docs = docs_of(j);
                parts.push(Part::Filter(FilterSetup::new(prog)));
                continue;
            }
            Kind::Filter => {
                // Its columns the bindings' slots (the device's `LEFT`), its parameters the preset values or slots.
                let mut prog = RowProg::default();
                let f = fused.expect("a filter's program");
                let made = record_prog(f, &mut Col::Slot, &mut |k| Ok(match val(k) {
                    Val::Const(v) => Col::Const(v),
                    Val::Slot(s) => Col::Slot(s),
                }), true, &mut prog);
                made.expect("a planned filter's program fits its record (`chain`)");
                prog.docs = docs_of(j);
                parts.push(Part::Filter(FilterSetup::new(prog)));
                continue;
            }
            Kind::Map => {
                let binds = j.steps[i..i + span].iter().map(|s| {
                    let (a, b, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n, bind: true } => (out, n, true),
                        _ => unreachable!("a map's steps bind slots"),
                    };
                    let src = match side(b) {
                        Ok(s) => Col::Slot(s),
                        Err(v) => Col::Const(v),
                    };
                    (Read { src, doc }, a)
                });
                parts.push(Part::Map(MapSetup { binds: binds.collect(), docs: docs_of(j) }));
                continue;
            }
            Kind::Pass => {
                parts.push(Part::Pass);
                continue;
            }
            Kind::NodeText => {
                let Some(TextPart::Node { from, to, found, none }) = plan.texts[q + shift] else { unreachable!("a node text's part (`text_step`)") };
                let book = book.clone().expect("a text part's book");
                let src = node_srcs[i].as_deref();
                let Step::Func { name, .. } = step else { unreachable!("a node text's part is of a function") };
                let name = name.as_str();
                // The walk's read (`node_read_ref`): a text lent from its tape, or one the source makes; none, no row.
                let read = Box::new(move |n: i64| -> Option<NodeBytes<'_>> {
                    use crate::code_rule_dsl::facts::vtab::NodeRead;
                    match src?.node_read_ref(name, n, &[])? {
                        NodeRead::Text(t) => Some(NodeBytes::Lent(t.as_bytes())),
                        NodeRead::Value(rusqlite::types::Value::Text(t)) => Some(NodeBytes::Made(t.into_bytes())),
                        _ => None,
                    }
                });
                let mut p = NodeTextSetup::reading(read, from, to, book);
                if let Some(v) = preset_of(from) {
                    p = p.of_node(v);
                }
                if found {
                    p = p.found(atoms, atom_hash);
                }
                parts.push(Part::NodeText(if none { p.or_none() } else { p }));
                super::run_counts().class_node_texts.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            Kind::Func if let Some(TextPart::StrJoin { to, test }) = plan.texts[q + shift] => {
                let Step::StrJoin { keys, .. } = step else { unreachable!("a string join's part is of a string join") };
                let book = book.clone().expect("a text part's book");
                let call = strjoin_call(j, store, step, Arc::clone(&syms.atoms));
                // A slot bound before the first step (a recheck's head, `preset`) is a constant here, as `val` reads it: no
                // column of the chunk holds it.
                let into = if test { FuncInto::Eq(val(Key::Slot(to))) } else { FuncInto::Bind(to) };
                let p = FuncSetup::new(keys.iter().map(|&(_, k)| val(k)).collect(), call, into, book);
                parts.push(Part::Func(if test { p.found(atoms, atom_hash) } else { p }));
                super::run_counts().class_funcs.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            Kind::Func if let Some(TextPart::Test { made }) = plan.texts[q + shift] => {
                let Step::Test { s: subj, p, .. } = step else { unreachable!("a test's part is of a test") };
                let book = book.clone().expect("a text part's book");
                let call = test_call(j, step, made, Arc::clone(&syms.atoms), book.clone());
                parts.push(Part::Func(FuncSetup::new(vec![val(*subj), val(*p)], call, FuncInto::Keep, book)));
                super::run_counts().class_funcs.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            Kind::Func if let Some(TextPart::NodeNum { to, test }) = plan.texts[q + shift] => {
                let Step::Func { name, args, .. } = step else { unreachable!("a node read's part is of a function") };
                let name = NODE_NUMS.iter().copied().find(|n| *n == name.as_str()).expect("a node read of a number (`text_step`)");
                let book = book.clone().expect("a text part's book");
                let src = node_srcs[i].clone();
                // As the walk's `func_value`: the node source's read of the node and its further arguments; a number,
                // else no row (no source bound, or no value).
                let read = src.clone();
                let call: rerail_join_classes::text::FuncCall<'_> = Box::new(move |vals: &[i64], _: &mut Vec<u8>| {
                    use crate::code_rule_dsl::facts::vtab::NodeRead;
                    match read.as_deref().and_then(|s| s.node_read_ref(name, vals[0], &vals[1..])) {
                        Some(NodeRead::Value(rusqlite::types::Value::Integer(n))) => rerail_join_classes::text::FuncOut::Num(n),
                        _ => rerail_join_classes::text::FuncOut::None,
                    }
                });
                // A slot bound before the first step (a recheck's head, `preset`) is a constant here, as `val` reads it: no
                // column of the chunk holds it.
                let into = if test { FuncInto::Eq(val(Key::Slot(to))) } else { FuncInto::Bind(to) };
                let mut p = FuncSetup::new(args.iter().map(|&a| val(a)).collect(), call, into, book);
                // The chunk's nodes read together (`Source::node_reads_ahead`), as the walk's fused call reads them.
                if let Some(s) = src {
                    p = p.ahead(Box::new(move |ns: &[i64]| s.node_reads_ahead(name, ns)));
                }
                parts.push(Part::Func(p));
                super::run_counts().class_funcs.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            Kind::Func => {
                let Some(TextPart::Func { to, found, test, made }) = plan.texts[q + shift] else { unreachable!("a function's part (`text_step`)") };
                let Step::Func { name, kinds, args, kept, .. } = step else { unreachable!("a function's part is of a function") };
                let book = book.clone().expect("a text part's book");
                // Its text kept by its symbol argument's (`func_call`), as the walk's: not of a constant or a made text.
                let kept = kept.filter(|_| made & 1 == 0 && matches!(args.first().map(|&a| val(a)), Some(Val::Slot(_))));
                let call = func_call(name.as_str(), kinds.iter().copied().collect(), made, kept, Arc::clone(&syms.atoms), book.clone());
                // A slot bound before the first step (a recheck's head, `preset`) is a constant here, as `val` reads it: no
                // column of the chunk holds it.
                let into = if test { FuncInto::Eq(val(Key::Slot(to))) } else { FuncInto::Bind(to) };
                let p = FuncSetup::new(args.iter().map(|&a| val(a)).collect(), call, into, book);
                parts.push(Part::Func(if found { p.found(atoms, atom_hash) } else { p }));
                super::run_counts().class_funcs.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            Kind::MadeText | Kind::TextIs | Kind::TextOp => {
                let text = plan.texts[q + shift].expect("a text part's text (`text_step`)");
                let book = book.clone().expect("a text part's book");
                let op = |o: TOp| match o {
                    TOp::Sym(k) => Opnd::Sym(val(k)),
                    TOp::Cat(a, b, dot) => Opnd::Cat(val(a), val(b), dot),
                    TOp::Made(x) => Opnd::Made(Val::Slot(x)),
                };
                parts.push(match text {
                    TextPart::Made { x, make, to, found, none } => {
                        let make = match make {
                            TMake::Copy => Make::Copy,
                            TMake::Cat { dot, y } => Make::Cat { dot, y: op(y) },
                            TMake::Between { y, z } => Make::Between { y: op(y), z: op(z) },
                            TMake::LitReplace { y, z } => Make::LitReplace { y: Opnd::Sym(val(y)), z: Opnd::Sym(val(z)) },
                            TMake::Digits { n, width } => Make::Digits { n: val(n), width: width.map(val) },
                            TMake::LastDot { after } => Make::LastDot { after },
                        };
                        let m = MadeTextSetup::new(atoms, book, op(x), make, to);
                        Part::MadeText(match (found, none) {
                            (true, true) => m.found(atom_hash).or_none(),
                            (true, false) => m.found(atom_hash),
                            _ => m,
                        })
                    }
                    TextPart::Is { range, y, keep } => Part::TextIs(TextIsSetup::new(atoms, range, range, val(y), 0, keep).of_book(book)),
                    TextPart::Op { x, y, op: o, keep, split } => Part::TextOp(TextOpSetup { atoms, book, x: op(x), y: op(y), op: o, keep, split, host: false, unheld: Default::default() }),
                    TextPart::Node { .. } => unreachable!("a node text's part is `Kind::NodeText`'s"),
                    TextPart::Func { .. } | TextPart::NodeNum { .. } | TextPart::Test { .. } | TextPart::StrJoin { .. } => unreachable!("a function's part is `Kind::Func`'s"),
                });
                continue;
            }
            Kind::Witness => {
                // Its first atom read by its keys, then each probe by its own (setfix's probes, `Viewed`); a probe's
                // key a slot bound before, a constant, or a column of the first atom's match (`witness_at`).
                let Step::Atom { src, keys, binds, tests, .. } = step else { unreachable!("a witness's first step an atom (`witness_at`)") };
                let probes = j.steps[i + 1..]
                    .iter()
                    .map(|st| {
                        let Step::Atom { src: ps, neg, keys: pk, tests: pt, .. } = st else { unreachable!("a witness's probes atoms (`witness_at`)") };
                        let wk: Vec<WKey> = pk
                            .iter()
                            .map(|&(_, k)| match k {
                                Key::Slot(x) if !before.contains(&x) => WKey::Col(binds.iter().find(|&&(_, b)| b == x).expect("a probe's key the first atom's column (`witness_at`)").0 as u32),
                                k => match val(anti_key(&plan.anti, k)) {
                                    Val::Slot(x) => WKey::Slot(x),
                                    Val::Const(v) => WKey::Const(v),
                                },
                            })
                            .collect();
                        (witness_reader(j, store, ps, pk, pt, &[]), wk, *neg)
                    })
                    .collect::<Vec<_>>();
                // The first atom's columns its probes are keyed by, read with its match.
                let reads: Vec<usize> = probes.iter().flat_map(|(_, wk, _)| wk.iter().filter_map(|k| match *k {
                    WKey::Col(c) => Some(c as usize),
                    _ => None,
                })).collect();
                parts.push(Part::Witness(WitnessSetup::over(witness_reader(j, store, src, keys, tests, &reads), keys.iter().map(|&(_, k)| val(anti_key(&plan.anti, k))).collect(), probes)));
                continue;
            }
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, ref tests, col, kind, out, bind, bound: limit, .. } = step else { unreachable!("an aggregate's part") };
                // Its probe's columns: its keys', its tests', then the value's.
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let vcol = col;
                let col = col.map(|c| cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                }));
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), q)).collect();
                // A bounded least or most: its key's rows narrowed to the bound where its order holds the value after
                // the key (`indexed`'s), as an atom's range; the walk's fold read every row of the key and tested each
                // (`rf_fn_seen_at`'s most below a read, 885,392 folds at 821 ns).
                let range = limit.zip(vcol).map(|((_, strict), c)| {
                    let end = Some((0, !strict));
                    Range { col: c, lo: if kind == ScalarKind::Min { end } else { None }, hi: if kind == ScalarKind::Max { end } else { None }, doc: false }
                });
                let ends: Vec<Val> = limit.iter().map(|&(k, _)| val(k)).collect();
                let probe = ProbeSetup::over(ordered(j, store, src, &kcols, cols, range), kv, prog).bounded(ends);
                let kind = match kind {
                    ScalarKind::Count => 0,
                    ScalarKind::Sum => 1,
                    ScalarKind::Min => 2,
                    ScalarKind::Max => 3,
                    _ => unreachable!("a planned aggregate's fold (`chain`)"),
                };
                let bound = limit.map(|(k, strict)| (val(anti_key(&plan.anti, k)), strict));
                parts.push(Part::Agg(AggSetup { probe, kind, col, bind, slot: out, over: Default::default(), bound, folds: Default::default() }));
                continue;
            }
            Kind::Bindings => {
                // The bindings' scan: each binding a row, its values its columns (`BIND + k`), its slots bound from
                // them; the leading filters its program, a slot's column its binding's value or the preset constant.
                let (mut cols, mut prog) = (Vec::new(), RowProg::default());
                let place = |cols: &mut Vec<usize>, s: usize| match (ys.iter().position(|&y| y == s), preset_of(s)) {
                    (Some(k), _) => Col::Col(cols.iter().position(|&x| x == BIND + k).unwrap_or_else(|| {
                        cols.push(BIND + k);
                        cols.len() - 1
                    })),
                    (None, Some(v)) => Col::Const(v),
                    (None, None) => unreachable!("a leading filter's slot a binding's or preset"),
                };
                let cols_at = RefCell::new(&mut cols);
                // Before a negated first step (`chain`) it has no filter: its program binds the bindings' slots alone.
                if let Some(fused) = fused {
                    let made = record_prog(fused, &mut |s| place(&mut cols_at.borrow_mut(), s), &mut |k| Ok(match k {
                        Key::Const(v) => Col::Const(v),
                        Key::Slot(s) => place(&mut cols_at.borrow_mut(), s),
                    }), true, &mut prog);
                    made.expect("a planned filter's program fits its record (`chain`)");
                }
                prog.docs = docs_of(j);
                for (k, &y) in ys.iter().enumerate() {
                    let p = cols.iter().position(|&x| x == BIND + k).unwrap_or_else(|| {
                        cols.push(BIND + k);
                        cols.len() - 1
                    });
                    prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), y));
                }
                // A run's one binding (`bind`), or a batch's every one (`bind_of`, set as the batch runs).
                let rows = Scanned {
                    data: Data::Batch(Rc::default(), 0), cols: cols.clone(), read: RefCell::new(ViewChunk::new()), lo: 0, hi: 1, ids: None, ids_source: false, from: Cell::new(0), to: Cell::new(0),
                    dead: Dead::None, some_dead: false, bind: vec![0; ys.len()], bind_of: None, binds: Vec::new(), pairs: None,
                };
                parts.push(Part::Scan(ScanSetup::over(rows, cols, prog)));
                continue;
            }
            Kind::Scan | Kind::Probe | Kind::Anti | Kind::Semi | Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti => {}
        }
        let Step::Atom { src, keys, binds, tests, .. } = step else { unreachable!("an atom's part is of an atom") };
        // A fused atom's binds are its program's (`fuse_into`).
        let (mut cols, mut prog) = prog_of(keys, if fused.is_some() { &[] } else { binds }, tests);
        let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
        // A later comparison's range of a column it binds (`Ranged`), its ends handed after the keys.
        let mut ends = Vec::new();
        let mut end = |k: Key| {
            ends.push(val(k));
            ends.len() - 1
        };
        let range = j.ranges.get(i).copied().flatten().map(|r| Range {
            col: r.col,
            lo: r.lo.map(|(k, eq)| (end(k), eq)),
            hi: if r.doc { None } else { r.hi.map(|(k, eq)| (end(k), eq)) },
            doc: r.doc,
        });
        if matches!(kind, Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti) {
            // A view's part (`ViewSetup`), its reader setfix's probe (`Viewed`): the atom's tests the reader's, its
            // program's the rest. A scan's runs once, its keys and its range's ends constants (`fits`).
            let first = kind == Kind::ViewScan;
            if let Some(f) = fused {
                let none = |_: usize| None;
                fuse_into(&mut cols, &mut prog, f, &|c| c, &val, first.then_some(&none as &dyn Fn(usize) -> Option<usize>));
                prog.docs = docs_of(j);
            }
            let tests = std::mem::take(&mut prog.tests);
            let konst = |v: Val| match v {
                Val::Const(c) => c,
                Val::Slot(_) => unreachable!("a view's scan's keys and ends constants (`chain`, `fits`)"),
            };
            let ends = if first { ends.iter().map(|&e| konst(e)).collect() } else { Vec::new() };
            let probed = ordered(j, store, src, &kcols, cols.clone(), if first { range } else { None });
            let reader = Viewed { probed, nkeys: keys.len(), ends, tests, kv: RefCell::new(Vec::new()), spans: RefCell::new(Vec::new()), walked: Cell::new(0), scanned: RefCell::new(None) };
            let carry = if first { Vec::new() } else { before.iter().chain(ys).copied().filter(|&s| preset_of(s).is_none()).collect() };
            let v = ViewSetup::over(reader, keys.iter().map(|&(_, k)| val(anti_key(&plan.anti, k))).collect(), cols, prog, carry);
            parts.push(match kind {
                Kind::ViewScan => Part::ViewScan(v),
                Kind::ViewJoin => Part::ViewJoin(v),
                Kind::ViewSemi => Part::ViewSemi(v),
                _ => Part::ViewAnti(v),
            });
            continue;
        }
        if kind == Kind::Scan {
            if let Some(f) = fused {
                // A slot a scan's program reads is a binding's (`BIND + k`).
                let bound = |s: usize| ys.iter().position(|&y| y == s).map(|k| BIND + k);
                fuse_into(&mut cols, &mut prog, f, &|c| c, &val, Some(&bound));
                prog.docs = docs_of(j);
            }
            let (data, _, lo, hi, dead, _, _) = rows_of(j, store, src, true);
            // A run going on from a cut reads the rows it left (decision 0206), in their order where it has one.
            let only = limit.and_then(|l| l.only.as_ref()).filter(|o| o.0 == 0 && o.1.of == RowsOf::of(j, src)).map(|o| &o.1);
            let ranged = j.ranges.first().copied().flatten().filter(|_| keys.is_empty());
            let ids = if let Some(ranged) = ranged {
                // Its rows those the walk's first step reads under the range, a binding's at a time.
                ranged_first = Some(RangedFirst { j, store, src, ranged, preset, only });
                None
            } else if keys.is_empty() {
                // The cut's order of the rows it left, less those a planner's trial ran since (`keep_trial_rows` takes
                // them from its bits, not its order): their rows were made, and the walk's list reads `has` (a cut
                // `rf_site_rr_dk` made 80 rows twice).
                only.map(|o| match &o.order {
                    Some(order) => {
                        left_by.clone_from(&o.by);
                        order.iter().copied().filter(|&id| (lo..hi).contains(&id) && o.has(id)).collect()
                    }
                    None => (lo..hi).filter(|&id| o.has(id)).collect::<Vec<u32>>(),
                })
            } else {
                // Its rows found for each binding (`First::ids`).
                first_tests = binds.is_empty();
                let key = keys.iter().map(|&(_, k)| val(anti_key(&plan.anti, k))).collect();
                // Its probe's places are the view's source rows, the scan reads them (`ids_source`): no batch's.
                first = Some(First { probed: ordered_as(j, store, src, &kcols, kcols.clone(), range, false, false), key, ends, only, kv: RefCell::new(Vec::new()), spans: RefCell::default() });
                None
            };
            // Screened as the walk's first step is (decision 0488, `Screening::select`): only the rows whose key the
            // screened step's filter may hold go on, a block of keys at a time, none tested again at that step.
            // Unscreened, flow0's seed scan offered its semi-join 678,391 rows where the walk's offered 1,756.
            let ids = match (screen.and_then(super::join_filter::JoinFilter::scan_col), ranged, keys.is_empty()) {
                (Some(c), None, true) => {
                    let f = screen.expect("a screen");
                    let key = |id: u32| data.get(id, c);
                    let mut screening = super::join_filter::Screening::default();
                    let kept = match &ids {
                        Some(ids) => screening.select(f, ids.iter().copied(), key),
                        None => screening.select(f, lo..hi, key),
                    };
                    f.record(&screening);
                    Some(kept.iter().copied().collect())
                }
                _ => ids,
            };
            // A binding's slots, bound by the scan from its values (`BIND + k`).
            for (k, &y) in ys.iter().enumerate() {
                let p = cols.iter().position(|&x| x == BIND + k).unwrap_or_else(|| {
                    cols.push(BIND + k);
                    cols.len() - 1
                });
                prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), y));
            }
            let rows = Scanned {
                data, cols: cols.clone(), read: RefCell::new(ViewChunk::new()), lo, hi, ids, ids_source: false, from: Cell::new(0), to: Cell::new(0), dead, some_dead: dead.any(),
                bind: vec![0; ys.len()], bind_of: None, binds: Vec::new(), pairs: None,
            };
            parts.push(Part::Scan(ScanSetup::over(rows, cols, prog)));
            continue;
        }
        if let Some(f) = fused {
            fuse_into(&mut cols, &mut prog, f, &|c| c, &val, None);
            prog.docs = docs_of(j);
        }
        let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(i, &(_, k))| (val(anti_key(&plan.anti, k)), i)).collect();
        let test = matches!(kind, Kind::Semi | Kind::Anti) && prog.tests.is_empty() && prog.binds.is_empty() && cols.len() == kcols.len() && range.is_none();
        // A probe's candidates that repeat, on the columns the rule reads, the one before them of their key make the
        // same bindings: passed over (`Ordered::repeat`).
        let repeat = match step {
            Step::Atom { binds, tests, neg: false, .. } if kind == Kind::Probe && sets_only && range.is_none() && !binds.is_empty() => {
                let used = |x: usize| j.steps[i + 1..].iter().any(|t| t.mentions(x)) || j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x) || matches!(*t, Term::Cat(a, b) if a == x || b == x));
                let mut rc: Vec<usize> = kcols.clone();
                for c in binds.iter().filter(|b| used(b.1)).map(|b| b.0).chain(tests.iter().flat_map(|t| [t.0, t.1])) {
                    if !rc.contains(&c) {
                        rc.push(c);
                    }
                }
                rc
            }
            _ => Vec::new(),
        };
        let probe = ProbeSetup::over(ordered_as(j, store, src, &kcols, cols, range, test, true).repeating(repeat), kv, prog).bounded(ends);
        // A match carries the slots bound before its step: its steps' before it, and a binding's.
        let carry = before.iter().chain(ys).copied().filter(|&s| preset_of(s).is_none()).collect();
        parts.push(match kind {
            Kind::Probe => Part::Probe(probe.carrying(carry)),
            Kind::Anti => Part::Anti(probe),
            Kind::Semi => Part::Semi(probe),
            _ => unreachable!("an atom's part"),
        });
    }
    let terms = j.out.iter().enumerate().map(|(col, t)| match *t {
        Term::Slot(s) if plan.made_head.contains(&s) => Out::Made(s),
        Term::Slot(s) => preset_of(s).map_or(Out::Slot(s), Out::Const),
        Term::Const(v) => Out::Const(v),
        Term::Cat(..) => Out::Made(plan.cat_head.iter().find(|c| c.0 == col).expect("a joined head's slot (`chain`)").1),
    }).collect::<Vec<_>>();
    // A batch's head rows each with its binding's values after them (`Drive::Batch`).
    let batched = matches!(drive, Drive::Batch(..));
    let mut terms = terms;
    if batched {
        terms.extend(ys.iter().map(|&y| preset_of(y).map_or(Out::Slot(y), Out::Const)));
    }
    let rel = (collect.is_none() && !aside).then(|| &store.rels[head]);
    let made = (!plan.made_head.is_empty()).then(|| MadeHead { book: book.clone().expect("a made text's book"), index: Vec::new(), order: Vec::new(), atoms: Vec::new(), held: Vec::new(), runs: Vec::new(), syms });
    // The rows a first scan going on from a cut reads (decision 0206), where they are those it left in place (in
    // the order they lie): the recorded runs hold them as they hold the range's.
    let left_in_place = match parts.first() {
        Some(Part::Scan(s)) => s.rel.ids.as_ref().map_or(Some(None), |v| v.is_sorted().then_some(Some(v))),
        _ => None,
    };
    // A view's scan first is read a window at a time (its rows listed first) under a budget or for each binding.
    let windowed_view = limit.is_some_and(|l| l.budget != u64::MAX) || !ys.is_empty();
    // The plan's order of the rows (AD-010): run once over a first scan of its whole range as it lies, or of the rows
    // a cut left in it, rows offered.
    let order = match (&drive, parts.first(), &j.steps[spans[0].0]) {
        (Drive::Once, Some(Part::Scan(_)), Step::Atom { src, keys, .. }) if shift == 0 && keys.is_empty() && first.is_none() && ranged_first.is_none() && rel.is_some()
            && left_in_place.is_some() =>
        {
            let (_, _, lo, hi, _, _, _) = rows_of(j, store, src, true);
            // A run's first row's place among the scan's rows.
            let place = |at: u32| left_in_place.flatten().map_or(at - lo, |v| v.partition_point(|&id| id < at) as u32);
            let ranges = match src {
                Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].sorted.ranges(lo, hi),
                Src::In(r, _) => j.bound(r).orders().ranges(lo, hi),
            };
            // A check of the plan (`order_verify`): whether the scan's recorded runs hold, its rows read where they lie.
            let ranges_hold = (cfg!(debug_assertions) || super::order_verify()).then(|| {
                let value = |id: u32, c: usize| match src {
                    Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].data.value(id, store.rels[*r].k, c),
                    Src::In(r, _) => j.bound(r).value(id as usize, c),
                };
                ranges.iter().map(|(a, b, c)| (*a, *b, (a + 1..*b).find(|&id| c.iter().map(|&x| value(id - 1, x).cmp(&value(id, x))).find(|o| o.is_ne()).is_some_and(|o| o.is_gt())))).collect::<Vec<_>>()
            });
            match super::planned_arrives(j, store, true, spans[0].0, &ranges, lo, hi, &[], None, &store.rels[head].idx[0].cols) {
                Ok(parts) => {
                    let parts: Vec<(u32, Vec<usize>, Option<usize>)> = parts.into_iter().map(|(at, a)| {
                        let led = super::led_by(&a, &store.rels[head].idx[0].cols);
                        if led != Some(None) && crate::code_rule_dsl::prof::on() {
                            crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: class order {:?} fixed {:?}, first {:?} :: {}", a.cols, a.fixed, &store.rels[head].idx[0].cols[..], super::spec_line(j, store)), (hi - lo) as usize);
                        }
                        // Leading with none of the head's first order: the writer writes that run sorted.
                        (place(at), a.cols, led.unwrap_or(Some(0)))
                    }).collect();
                    let (_, cols, led) = parts[0].clone();
                    let spec = ranges_hold.map(|h| format!("scan {lo}..{hi} left in place {:?}, its runs (from, to, first row out of order) {h:?}", left_in_place.map(|v| v.map(|v| v.len())))).unwrap_or_default();
                    Some(HeadOrder { runs: true, led, cols, last: None, parts, starts: None, spec })
                }
                Err(why) => {
                    super::why_unplanned(why);
                    if crate::code_rule_dsl::prof::on() {
                        let (what, name) = match src {
                            Src::Delta(r) => ("class, a delta", store.rels[*r].table.to_string()),
                            Src::Full(r) | Src::FullMulti(r, _) => ("class, a component's whole", store.rels[*r].table.to_string()),
                            Src::In(r, _) => { let r = j.bound(r); (if r.view.is_some() { "class, a view" } else { "class, a held relation" }, r.name.get().map_or("?".to_string(), |n| n.to_string())) }
                        };
                        crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: {why}: {what} {name}"), (hi - lo) as usize);
                        if why == "its plan derives no order of its head" {
                            crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned plan: class {:?} :: {} | {}", ranges.first().map(|r| r.2.clone()), super::spec_line(j, store), super::plan_detail(j, store, true, spans[0].0)), (hi - lo) as usize);
                        }
                    }
                    // Its plan derives no order of the head: the writer writes the run sorted.
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        // Its first scan going on from a cut, the rows it left read in the order it recorded (`Rows0::by`): the head's
        // order from that order, one run.
        (Drive::Once, Some(Part::Scan(scan0)), Step::Atom { keys, src, .. }) if shift == 0 && keys.is_empty() && first.is_none() && ranged_first.is_none() && rel.is_some()
            && let Some(by) = left_by.as_ref() =>
        {
            match super::arrives_from(j, store, true, spans[0].0, by, &[]) {
                Ok(a) => {
                    // Leading with none of the head's first order: the writer writes the run sorted.
                    let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                    // A check of the plan (`order_verify`): whether the rows the cut left lie in its recorded order.
                    let spec = if cfg!(debug_assertions) || super::order_verify() {
                        let value = |id: u32, c: usize| match src {
                            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].data.value(id, store.rels[*r].k, c),
                            Src::In(r, _) => j.bound(r).value(id as usize, c),
                        };
                        let ids: Vec<u32> = (0..scan0.rel.total()).map(|p| scan0.rel.id(p)).collect();
                        let out = ids.windows(2).position(|w| by.iter().map(|&c| value(w[0], c).cmp(&value(w[1], c))).find(|o| o.is_ne()).is_some_and(|o| o.is_gt()));
                        format!("a cut's rows left, {} in its order {:?}: first out of it at {out:?}, ascending ids {}", ids.len(), &by[..], ids.is_sorted())
                    } else {
                        String::new()
                    };
                    Some(HeadOrder { runs: true, led, cols: a.cols.clone(), last: None, parts: vec![(0, a.cols, led)], starts: None, spec })
                }
                Err(why) => {
                    super::why_unplanned(why);
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        // Its first scan probed by a key (`First`): each binding's probe's rows in its order (`probed_arrives`), the
        // head's rows of each a planned run.
        (Drive::Once | Drive::Bindings(..), Some(Part::Scan(_)), Step::Atom { .. }) if shift == 0 && first.is_some() && rel.is_some() && limit.is_none_or(|l| l.only.is_none()) => {
            match super::probed_arrives(j, store, true, spans[0].0, &[]) {
                Ok(a) => {
                    let led = super::led_by(&a, &store.rels[head].idx[0].cols);
                    if led != Some(None) && crate::code_rule_dsl::prof::on() {
                        crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: class order {:?} fixed {:?}, first {:?} :: {}", a.cols, a.fixed, &store.rels[head].idx[0].cols[..], super::spec_line(j, store)), 1);
                    }
                    // Leading with none of the head's first order: the writer writes each run sorted.
                    let led = led.unwrap_or(Some(0));
                    Some(HeadOrder { runs: true, led, cols: a.cols.clone(), last: None, parts: vec![(0, a.cols, led)], starts: None, spec: String::new() })
                }
                Err(why) => {
                    super::why_unplanned(why);
                    if crate::code_rule_dsl::prof::on() {
                        crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned plan: class, probed first: {why} :: {} | {}", super::spec_line(j, store), super::plan_detail(j, store, true, spans[0].0)), 1);
                    }
                    // Its plan derives no order of the head: the writer writes each run sorted.
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        // Its first scan narrowed by a range (`RangedFirst`): each binding's rows in the order the range is read in
        // (`ranged_arrives`), the head's rows of each a planned run.
        (Drive::Once | Drive::Bindings(..), Some(Part::Scan(_)), Step::Atom { .. }) if shift == 0 && ranged_first.is_some() && rel.is_some() && limit.is_none_or(|l| l.only.is_none()) => {
            let as_lies = super::ranged_as_lies(j, store, spans[0].0);
            match super::ranged_arrives(j, store, true, spans[0].0, &[]) {
                Ok(a) => {
                    // Leading with none of the head's first order: the writer writes each run sorted.
                    let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                    Some(HeadOrder { runs: true, led, cols: a.cols.clone(), last: None, parts: vec![(0, a.cols, led)], starts: None, spec: String::new() })
                }
                // The range read as it lies, its rows those of it the range holds (`cands::scan_within`'s range): in
                // its recorded runs, each binding's ids ascending.
                Err(_) if let Some((src, true)) = as_lies => {
                    let (_, _, lo, hi, _, _, _) = rows_of(j, store, src, true);
                    let ranges = match src {
                        Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].sorted.ranges(lo, hi),
                        Src::In(r, _) => j.bound(r).orders().ranges(lo, hi),
                    };
                    match super::planned_arrives(j, store, true, spans[0].0, &ranges, lo, hi, &[], None, &store.rels[head].idx[0].cols) {
                        Ok(parts) => {
                            let parts: Vec<(u32, Vec<usize>, Option<usize>)> = parts.into_iter().map(|(at, a)| {
                                // Leading with none of the head's first order: the writer writes that run sorted.
                                let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                                (at, a.cols, led)
                            }).collect();
                            let starts = parts.iter().map(|p| p.0).collect();
                            let (_, cols, led) = parts[0].clone();
                            Some(HeadOrder { runs: true, led, cols, last: None, parts, starts: Some(starts), spec: String::new() })
                        }
                        Err(why) => {
                            super::why_unplanned(why);
                            (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                        }
                    }
                }
                Err(why) => {
                    super::why_unplanned(why);
                    // Its plan derives no order of the head: the writer writes each run sorted.
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        (Drive::Once, Some(Part::Scan(_)), Step::Atom { keys, .. }) if shift == 0 => {
            super::why_unplanned(if rel.is_none() {
                "class: its rows put aside"
            } else if limit.is_some_and(|l| l.only.is_some()) {
                "class: its first scan going on from a cut"
            } else if ranged_first.is_some() {
                "class: its first scan ranged"
            } else if !keys.is_empty() {
                "class: its first scan probed, no binding's probe"
            } else {
                "class: its first scan probed, ranged or cut"
            });
            None
        }
        (Drive::Once, Some(Part::Scan(_)), _) if shift == 0 => { super::why_unplanned("class: its first scan probed, ranged or cut"); None }
        // A level's pairs (`PairRows`), in left row order then right row order (`Kernel::Join`): left rows ascending
        // are the first atom's as they lie, its recorded runs planning the head's (the right rows for one left row in
        // no order known); a run starts at its first left row's first pair.
        // The pairs' part stands for steps 0 (the left rows) and 1 (`spans` start at the second).
        (Drive::Once, Some(Part::Scan(scan)), _) if shift == 1 && rel.is_some() && limit.is_none_or(|l| l.only.is_none())
            && let Step::Atom { src: Src::In(r0, _), .. } = &j.steps[0]
            && scan.rel.pairs.as_ref().is_some_and(|p| !p.lids.is_empty() && p.lids.is_sorted()) =>
        {
            let lids = &scan.rel.pairs.as_ref().expect("a level's pairs").lids;
            let (lo, hi) = (lids[0], lids[lids.len() - 1] + 1);
            let ranges = j.bound(r0).orders().ranges(lo, hi);
            match super::planned_arrives(j, store, true, 0, &ranges, lo, hi, &[], Some(1), &store.rels[head].idx[0].cols) {
                Ok(parts) => {
                    let parts: Vec<(u32, Vec<usize>, Option<usize>)> = parts.into_iter().map(|(at, a)| {
                        // Leading with none of the head's first order: the writer writes that run sorted.
                        let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                        (lids.partition_point(|&l| l < at) as u32, a.cols, led)
                    }).collect();
                    let (_, cols, led) = parts[0].clone();
                    Some(HeadOrder { runs: true, led, cols, last: None, parts, starts: None, spec: String::new() })
                }
                Err(why) => {
                    super::why_unplanned(why);
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        // A view's scan first, its rows found through a block's index (`Form::Group`): a bucket holds its rows in id
        // order (`Index::offs`), so a key's are some of the relation's rows as they lie, in its recorded runs, each
        // run's first place found among them; a scan run whole (not windowed) of one run alone.
        (Drive::Once, Some(Part::ViewScan(v)), Step::Atom { src: Src::In(r0, _), .. }) if shift == 0 && rel.is_some() && limit.is_none_or(|l| l.only.is_none())
            && matches!(v.reader().probed.form, Form::Group(..)) =>
        {
            let n = j.bound(r0).len() as u32;
            let ranges = j.bound(r0).orders().ranges(0, n);
            // Read through a block's index, a scan of several runs is windowed alone: its runs are not cut by document else.
            let cut_by = if windowed_view { &store.rels[head].idx[0].cols[..] } else { &[][..] };
            match super::planned_arrives(j, store, true, spans[0].0, &ranges, 0, n, &[], None, cut_by) {
                Ok(parts) if parts.len() == 1 || windowed_view => {
                    let parts: Vec<(u32, Vec<usize>, Option<usize>)> = parts.into_iter().map(|(at, a)| {
                        // Leading with none of the head's first order: the writer writes that run sorted.
                        let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                        (at, a.cols, led)
                    }).collect();
                    let starts = (parts.len() > 1).then(|| parts.iter().map(|p| p.0).collect());
                    let (_, cols, led) = parts[0].clone();
                    Some(HeadOrder { runs: true, led, cols, last: None, parts, starts, spec: String::new() })
                }
                Ok(_) => {
                    super::why_unplanned("class: a view's scan of several runs, run whole");
                    None
                }
                Err(why) => {
                    super::why_unplanned(why);
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        // A view's part's scan first, read through any other form: a key's rows in its probe's order where it has one
        // (`probed_arrives`, as `ordered_as` reads them), one run.
        (Drive::Once, Some(Part::ViewScan(_)), Step::Atom { .. }) if shift == 0 && rel.is_some() && limit.is_none_or(|l| l.only.is_none()) => {
            match super::probed_arrives(j, store, true, spans[0].0, &[]) {
                Ok(a) => {
                    // Leading with none of the head's first order: the writer writes the run sorted.
                    let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                    Some(HeadOrder { runs: true, led, cols: a.cols.clone(), last: None, parts: vec![(0, a.cols, led)], starts: None, spec: String::new() })
                }
                Err(why) => {
                    super::why_unplanned(why);
                    (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
                }
            }
        }
        (Drive::Once, _, _) => { super::why_unplanned(if shift == 1 { "class: a level's pairs" } else { "class: its first part a view's" }); None }
        _ => { super::why_unplanned("class: for each value"); None }
    };
    let order = order.map(|mut o| {
        if cfg!(debug_assertions) || super::order_verify() {
            o.spec = format!("class: {} | {} | parts {:?} | {}", super::spec_line(j, store), super::plan_detail(j, store, true, spans[0].0), o.parts, o.spec);
        }
        o
    });
    if let Some(o) = order.as_ref().filter(|o| o.runs) {
        fresh[head].plan_run_led(o.led);
    }
    let st = HeadState { terms, made, fresh, head, rel, cap: super::super::width::Limits::here().cap, n: 0, error: None, row: Vec::new(), collect, aside: aside.then(Vec::new), batch: Vec::new(), batched: 0, order };
    let heads = Heads { st: RefCell::new(st) };
    let counts: [Cell<u64>; STEPS_MOST] = Default::default();
    let steps = j.steps.len();
    // Decision 0206: the work is what the class did (`class_work`): its lookups and rows, as the walk's is the steps
    // it entered (`arrive_at`). Under a budget the scan's rows go a chunk at a time, and the
    // run stops at the first chunk that took it past the budget; the rows after are left.
    let budget = limit.map_or(u64::MAX, |l| l.budget);
    let work = |counts: &[Cell<u64>; STEPS_MOST], parts: &[Part<'_, SetfixSite>], runs: u64| class_work(&step_outs(parts, kinds, &spans, counts, steps, runs, shift, lefts), parts, &spans);
    // Profiled, each part's own time to its step's place (`StepClock`, as the walk's: the source and each part a
    // step, the sink the head's rows made), added to the join's `step_ns`; not for a run aside (the check's walk
    // adds its own).
    let clock = (!aside).then(|| StepClock::start(j, store.rels.get(head).map_or("", |r| &*r.table))).flatten().map(|c| Ticking(RefCell::new(c), spans.iter().map(|&(i, _)| i).chain([steps]).collect()));
    let profiled = !aside && crate::code_rule_dsl::logic::profile::on();
    if profiled && rerail_prof::code_rule_dsl::logic::profile::bound::<Keys>().0 {
        for l in parts.iter().flat_map(Part::lookups) {
            l.counting();
        }
    }
    // Measured (`repeats_on`): each part's lookups into its step's repeats, as the walk's asks (`KeysSeen`): each
    // distinct key of a chunk an ask, the rows that shared it apart (`KeysSeen::shared`).
    if !aside && super::repeats_on() {
        for (p, &(i, _)) in spans.iter().enumerate() {
            for (q, l) in parts[p].lookups().into_iter().enumerate() {
                let Some(mut ks) = super::KeysSeen::of(j, i + q) else { continue };
                l.noting(Box::new(move |n| match n {
                    rerail_join_classes::parts::Note::Key(k, read) => {
                        ks.key(k);
                        ks.cands(read);
                    }
                    rerail_join_classes::parts::Note::Shared(m) => ks.shared(m),
                }));
            }
        }
    }
    let (mut at, mut total, mut cut, mut runs) = (0u32, 0u32, false, 0u64);
    // The rows of the bindings before this one, for the work a row takes (a budget's windows).
    let mut done_rows = 0u64;
    // A view's scan first, under a budget or for each value: the rows its scan gives, read a window at a time, those
    // a cut left where the run goes on from one (decision 0206).
    let view_only = limit.and_then(|l| l.only.as_ref()).filter(|o| o.0 == 0 && matches!(&j.steps[0], Step::Atom { src, neg: false, .. } if o.1.of == RowsOf::of(j, src))).map(|o| &o.1);
    // Windowed where it has a budget, runs for each value, or reads the rows a cut left (a checked class run aside
    // from a cut walk's rerun, whose budget is unspent: read whole, it made every row of the scan again).
    let windowed = budget != u64::MAX || !ys.is_empty() || view_only.is_some();
    let mut view_rows: Vec<u32> = Vec::new();
    let mut vals = vec![0i64; ys.len()];
    let mut ends = Vec::new();
    // A batch run whole: its first part a scan of a probe by the bindings (`First`), not a ranged one, or of the
    // bindings themselves (`Kind::Bindings`).
    let bindings = kinds.first() == Some(&Kind::Bindings);
    let whole_batch = batched && (first.is_some() || bindings) && matches!(parts[0], Part::Scan(_));
    drop(setup);
    {
        let emit = EmitSetup::<SetfixSite> { slots: Vec::new(), out: &heads };
        // A run a binding: the walk's once, for each value `next` gives, or for each a walk took.
        loop {
            match &mut drive {
                Drive::Once if runs > 0 => break,
                Drive::Once => {}
                Drive::Each(_, next) => {
                    let st = &mut *heads.st.borrow_mut();
                    st.settle();
                    let out = st.collect.as_deref_mut().expect("a join run for each value collects");
                    if !next(out, &mut vals) {
                        break;
                    }
                    out.clear();
                }
                Drive::Batch(..) if whole_batch && runs > 0 => break,
                Drive::Batch(..) if whole_batch => {}
                Drive::Bindings(_, all, n) | Drive::Batch(_, all, n) => {
                    if runs == *n {
                        break;
                    }
                    let k = runs as usize * ys.len();
                    vals.copy_from_slice(&all[k..k + ys.len()]);
                }
            }
            runs += 1;
            // Each binding's rows after the first: a planned run of their own. The rows held for their made texts
            // (`MadeHead`) are the run before's: passed on first, so each lands in its own run.
            if runs > 1 {
                let st = &mut *heads.st.borrow_mut();
                // The rows batched before it offered first: a planned run starts where its rows do.
                st.emit_all();
                if let Some(o) = st.order.as_mut() {
                    o.last = None;
                    // A scan of several parts: its window at the binding's first row starts the run (below).
                    if o.runs && o.parts.len() <= 1 {
                        let led = o.led;
                        st.plan_run_led(led);
                    }
                }
            }
            // A scan's rows a window at a time; a view's scan's whole, once (`fits`).
            match &mut parts[0] {
                Part::Scan(scan) if whole_batch && bindings => {
                    let Drive::Batch(_, all, n) = &drive else { unreachable!("a whole batch") };
                    // Every binding a row, each its own (`Scanned::bind_of`).
                    let mut of = scan.rel.bind_of.take().unwrap_or_default();
                    of.clear();
                    of.extend(0..*n as u32);
                    scan.rel.binds.clear();
                    scan.rel.binds.extend_from_slice(all);
                    scan.rel.bind_of = Some(of);
                    scan.rel.hi = *n as u32;
                    total = scan.rel.total();
                }
                Part::Scan(scan) if whole_batch => {
                    let (Drive::Batch(_, all, n), Some(f)) = (&drive, &first) else { unreachable!("a whole batch's first probe") };
                    // Every binding's rows, each place's binding beside it (`Scanned::bind_of`).
                    let mut ids = scan.rel.ids.take().unwrap_or_default();
                    let mut of = scan.rel.bind_of.take().unwrap_or_default();
                    f.ids_batch(ys, all, *n as usize, first_tests, &mut ids, &mut of);
                    scan.rel.binds.clear();
                    scan.rel.binds.extend_from_slice(all);
                    scan.rel.bind_of = Some(of);
                    scan.rel.read.get_mut().first = NONE_READ;
                    scan.rel.bind_rows(ids, true);
                    total = scan.rel.total();
                }
                Part::Scan(scan) => {
                    scan.rel.bind.copy_from_slice(&vals);
                    // A view's rows read before are the last binding's (`Scanned::read`, by place): this binding's
                    // ids (`First::ids`) or window are others.
                    scan.rel.read.get_mut().first = NONE_READ;
                    if let Some(f) = &first {
                        // A probe's rows: a view's source's (`Ordered` reads them as they are), into the room of the
                        // binding before's; a test's first row alone.
                        let mut ids = scan.rel.ids.take().unwrap_or_default();
                        f.ids_into(ys, &vals, &mut ids);
                        if first_tests {
                            ids.truncate(1);
                        }
                        scan.rel.bind_rows(ids, true);
                    } else if let Some(f) = &ranged_first {
                        let (ids, source) = f.ids(ys, &vals);
                        // Each part's first place among the binding's ids, where they are the view's places (the
                        // parts' starts are; a source's rows are not).
                        if !source && let Some(o) = heads.st.borrow_mut().order.as_mut() && let Some(starts) = &o.starts {
                            for (p, &at) in o.parts.iter_mut().zip(starts) {
                                p.0 = ids.partition_point(|&id| id < at) as u32;
                            }
                            if !o.spec.is_empty() && !ids.is_sorted() {
                                let w = ids.windows(2).position(|w| w[0] > w[1]).unwrap_or(0);
                                o.spec.push_str(&format!(" | ranged ids NOT ascending: {} ids, at {w}: {:?}", ids.len(), &ids[w.saturating_sub(2)..(w + 3).min(ids.len())]));
                            }
                        }
                        scan.rel.bind_rows(ids, source);
                    }
                    total = scan.rel.total();
                }
                Part::ViewScan(v) if windowed => {
                    view_rows = v.scan_rows().expect("a view's scan first of constant keys (`fits`)");
                    if let Some(o) = view_only {
                        view_rows = match &o.order {
                            Some(order) => {
                                // The cut's order, of the rows this scan gives.
                                let mut given = view_rows;
                                given.sort_unstable();
                                order.iter().copied().filter(|&id| o.has(id) && given.binary_search(&id).is_ok()).collect()
                            }
                            None => view_rows.into_iter().filter(|&id| o.has(id)).collect(),
                        };
                    }
                    // Each part's first place among the scan's rows.
                    if let Some(o) = heads.st.borrow_mut().order.as_mut() && let Some(starts) = &o.starts {
                        for (p, &at) in o.parts.iter_mut().zip(starts) {
                            p.0 = view_rows.partition_point(|&id| id < at) as u32;
                        }
                    }
                    total = view_rows.len() as u32;
                }
                _ => total = 1,
            }
            let window = if budget == u64::MAX || !matches!(parts[0], Part::Scan(_) | Part::ViewScan(_)) || (matches!(parts[0], Part::ViewScan(_)) && !windowed) { total.max(1) } else { CHUNK as u32 };
            let budgeted = window < total.max(1) || (budget != u64::MAX && window == CHUNK as u32);
            at = 0;
            loop {
                // Under a budget, each window sized to the budget left at the work a row took so far (the first a
                // few rows), so a cut overshoots it by a window's rows at most, as the walk's by a row (0206).
                let window = if budgeted {
                    let spent = work(&counts, &parts, runs);
                    let rows = done_rows + u64::from(at);
                    if rows == 0 { FIRST_WINDOW.min(window) } else { (u128::from(budget.saturating_sub(spent)) * u128::from(rows)).div_ceil(u128::from(spent.max(1))).clamp(1, u128::from(window)) as u32 }
                } else {
                    window
                };
                let mut end = (at + window).min(total);
                // A planned run a recorded run of the scan: its window ends where the next run starts.
                {
                    let st = &mut *heads.st.borrow_mut();
                    // The rows batched before it offered first: a planned run starts where its rows do.
                    st.emit_all();
                    if let Some(o) = st.order.as_mut().filter(|o| o.parts.len() > 1) {
                        let k = o.parts.partition_point(|p| p.0 <= at);
                        if let Some(next) = o.parts.get(k) {
                            end = end.min(next.0);
                        }
                        let (start, cols, led) = &o.parts[k - 1];
                        if *start == at && (at > 0 || runs > 1) {
                            o.cols.clone_from(cols);
                            o.led = *led;
                            o.last = None;
                            if o.runs {
                                let led = o.led;
                                st.plan_run_led(led);
                            }
                        }
                    }
                }
                match &parts[0] {
                    Part::Scan(scan) => {
                        scan.rel.from.set(at);
                        scan.rel.to.set(end);
                    }
                    Part::ViewScan(v) if windowed => *v.rows.borrow_mut() = Some(view_rows[at as usize..end as usize].to_vec()),
                    _ => {}
                }
                let ran = rerail_join_classes::class::run_site(&parts, &counts, &Clocked(clock.as_ref()), &emit);
                if !ran {
                    unreachable!("a planned class is built");
                }
                at = end;
                if at >= total || heads.st.borrow().error.is_some() {
                    break;
                }
                if work(&counts, &parts, runs) > budget {
                    cut = true;
                    break;
                }
            }
            done_rows += u64::from(at);
            let st = heads.st.borrow();
            ends.push(st.aside_len());
            if st.error.is_some() || cut {
                break;
            }
        }
    }
    if let Some(k) = clock {
        k.0.borrow_mut().end(j, "class");
    }
    // Profiled, its parts' lookups into the join's, each at the step it looks up for (`JoinRule::step_lookups`), as the
    // walk counts its own; and the parts that ran.
    if profiled {
        for (p, &(i, _)) in spans.iter().enumerate() {
            let walked = match &parts[p] {
                Part::ViewScan(v) | Part::ViewJoin(v) | Part::ViewSemi(v) | Part::ViewAnti(v) => Some(v.reader().walked.get()),
                _ => None,
            };
            for (q, l) in parts[p].lookups().into_iter().enumerate() {
                let Some(x) = j.step_lookups.get(i + q) else { continue };
                x[0].add(l.asks.get());
                x[1].add(walked.unwrap_or(l.walked.get()));
                x[2].add(l.found.get());
                x[4].add(l.distinct().unwrap_or(0));
            }
        }
        *j.class_parts.lock().unwrap() = kinds.iter().zip(&spans).map(|(k, &(i, n))| (k.name(), i, n)).collect();
        // Measured (`repeats_on`): a scan's rows, each by its id, as the walk's (`KeysSeen::row`).
        if !aside && super::repeats_on() && let (Part::Scan(scan), Some(&(i, _))) = (&parts[0], spans.first())
            && let Some(mut ks) = super::KeysSeen::of(j, i)
        {
            ks.key(&[]);
            for p in 0..if cut { at } else { total } {
                ks.row(scan.rel.id(p));
            }
        }
    }
    let spent = (budget != u64::MAX).then(|| {
        // The bindings' scan first reads no source's rows: cut, it leaves every row the walk was to read, as the walk's
        // whose first step reads none (no rows known, `led` not).
        if bindings {
            return Spent { work: work(&counts, &parts, runs), left: cut.then_some(None), done: 0, led: false };
        }
        let Step::Atom { src, .. } = &j.steps[0] else { unreachable!() };
        // The rows left, listed only where it was cut: under a budget it was listed after every run, cut or not
        // (decision 0206 sets a probe's budget before each of its runs).
        let left_ids = || -> Vec<u32> {
            match &parts[0] {
                Part::Scan(scan) => (at..total).map(|p| scan.rel.id(p)).collect(),
                Part::ViewScan(_) => view_rows[at as usize..].to_vec(),
                _ => unreachable!("a class's first part under a budget is its scan or a view's"),
            }
        };
        // The order it read them in, where known: a cut's (`left_by`), or a ranged scan's through its order
        // (`ranged_order`); rows read as they lie are ascending.
        let by = match (&parts[0], &ranged_first) {
            (Part::Scan(_), Some(_)) => super::ranged_order(j, store, 0).map(|c| c.into_iter().collect()),
            (Part::Scan(_), None) => left_by.clone(),
            _ => None,
        };
        let left = cut.then(|| Some(Rows0::left(RowsOf::of(j, src), &left_ids(), by)));
        Spent { work: work(&counts, &parts, runs), left, done: if cut { u64::from(at) } else { u64::from(total) }, led: true }
    });
    // A whole batch is one run of its every binding, each entering its first step as the walk's does (`n`).
    let entered = match &drive {
        Drive::Batch(_, _, n) if whole_batch => *n,
        _ => runs,
    };
    let out = step_outs(&parts, &kinds, &spans, &counts, steps, entered, shift, lefts);
    let work = class_work(&out, &parts, &spans);
    let st = &mut *heads.st.borrow_mut();
    if st.error.is_none() {
        st.settle();
    }
    // Its planned run ends with it, its rows offered.
    st.emit_all();
    if st.order.take().is_some_and(|o| o.runs) {
        st.fresh[st.head].plan_end();
    }
    match st.error.take() {
        Some(e) => Err(e),
        None => Ok(Made { n: st.n, counts: out, work, aside: st.aside.take(), ends, spent, repeats: REPEATED.with(Cell::get) - repeated0, over: parts.iter().any(|p| matches!(p, Part::Agg(a) if a.over.get())), uncut }),
    }
}

/// The text of value `v` into `buf`: a made text's from `book` (`made`), else a symbol's as `Interner::with_name`
/// reads it (no text for a value no atom is).
fn push_text(buf: &mut String, v: i64, made: bool, atoms: &crate::content_store::atoms::Atoms, book: &Texts) {
    if made {
        // SAFETY: the book's texts are its own or lie where their sources are, live while the run is.
        buf.push_str(std::str::from_utf8(unsafe { book.borrow().get(v) }.unwrap_or(&[])).unwrap_or(""));
    } else if let Ok(a) = crate::content_store::atoms::Sym::try_from(v)
        && atoms.with_str(a, |s| buf.push_str(s)).is_none()
    {
        buf.push_str(&atoms.value(a).ok().flatten().unwrap_or_default());
    }
}

/// A text test's call as the walk's `Step::Test` makes it: its matcher's verdict where it has one (kept by symbol,
/// decision 0478 step 2d, where it has a test's place and its subject is a symbol), else `strings::test` of its
/// subject and pattern; a value (the row kept) where the verdict is the step's `want`.
fn test_call<'a>(j: &'a JoinRule, step: &'a Step, made: u8, atoms: Arc<crate::content_store::atoms::Atoms>, book: Texts) -> FuncCall<'a> {
    let Step::Test { op, matcher, test, want, .. } = step else { unreachable!("a test's call is of a test") };
    let m = matcher.as_ref().map(|h| &**j.bound(h));
    let (op, test, want) = (op.as_str(), test.as_ref().copied(), *want);
    Box::new(move |vals: &[i64], _out: &mut Vec<u8>| {
        let (v, p) = (vals[0], vals[1]);
        let mut subject = String::new();
        let hit = match (m, test, u32::try_from(v)) {
            (Some(m), Some(t), Ok(sym)) if made & 1 == 0 => {
                let verdicts = atoms.kept();
                match verdicts.get(t, sym) {
                    crate::content_store::atoms::PASSES => true,
                    crate::content_store::atoms::FAILS => false,
                    _ => {
                        push_text(&mut subject, v, false, &atoms, &book);
                        let hit = m.is_match(&subject);
                        verdicts.put(t, sym, hit);
                        hit
                    }
                }
            }
            (Some(m), ..) => {
                push_text(&mut subject, v, made & 1 != 0, &atoms, &book);
                m.is_match(&subject)
            }
            (None, ..) => {
                let mut pattern = String::new();
                push_text(&mut pattern, p, made & 2 != 0, &atoms, &book);
                push_text(&mut subject, v, made & 1 != 0, &atoms, &book);
                crate::code_rule_dsl::logic::strings::test(op, &subject, &pattern)
            }
        };
        if hit == want { FuncOut::Num(1) } else { FuncOut::None }
    })
}

/// A string join's call as the walk's `Step::StrJoin` makes it: its probe of a row's key values (`cands::candidates`,
/// the step's own hints and memo), each live match that holds its keys and tests read as its `by` columns then `x`
/// (numbers before symbols, a symbol by its text), sorted, distinct, and their `x` texts joined by `sep`.
fn strjoin_call<'a>(j: &'a JoinRule, store: &'a Store, step: &'a Step, atoms: Arc<crate::content_store::atoms::Atoms>) -> FuncCall<'a> {
    let Step::StrJoin { src, keys, tests, x, by, sep, .. } = step else { unreachable!("a string join's call is of a string join") };
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    enum Sortable {
        Number(i64),
        Text(String),
    }
    let none = Book::of_ids();
    let name = move |v: i64| {
        let mut t = String::new();
        push_text(&mut t, v, false, &atoms, &none);
        t
    };
    let sep_text = name(*sep);
    let state = RefCell::new(([0u32; runs::HINTS], LastProbe::default()));
    Box::new(move |vals: &[i64], out: &mut Vec<u8>| {
        let (hints, last) = &mut *state.borrow_mut();
        let (rows, cands) = super::cands::candidates(j, src, store, vals, keys, hints, last, 0, None, false);
        let sortable = |v: i64, sym: bool| if sym { Sortable::Text(name(v)) } else { Sortable::Number(v) };
        let mut got: Vec<(Vec<Sortable>, String)> = Vec::new();
        cands.any(|id| {
            if rows.dead(id) {
                return false;
            }
            let row = rows.row(id);
            if keys.iter().zip(vals).all(|(&(c, _), &k)| row.at(c) == k) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) {
                let value = if x.1 { name(row.at(x.0)) } else { row.at(x.0).to_string() };
                got.push((by.iter().chain([x]).map(|&(c, sym)| sortable(row.at(c), sym)).collect(), value));
            }
            false
        });
        got.sort();
        got.dedup();
        let joined = got.into_iter().map(|(_, v)| v).collect::<Vec<_>>().join(&sep_text);
        out.extend_from_slice(joined.as_bytes());
        FuncOut::Text
    })
}

/// A function's call as the walk's `Step::Func` makes it (`strings::functions::eval`): each text argument a symbol's
/// text (`Interner::with_name`'s: no text for a value no atom is) or, its bit in `made`, a made text's from the
/// book; each number argument its value. A number for a function of a number, a text for one of a text; else none.
/// `kept`: the id its text is kept by in the store's rolling cache for its first argument's symbol (decision 0478
/// step 2e, `setfix::kept_text`): the cache's text is taken where it holds one, and a text made is kept.
fn func_call<'a>(name: &'a str, kinds: Vec<crate::code_rule_dsl::logic::strings::functions::Kind>, made: u8, kept: Option<u32>, atoms: Arc<crate::content_store::atoms::Atoms>, book: Texts) -> FuncCall<'a> {
    use crate::code_rule_dsl::logic::strings::functions::{eval, signature, Kind as Of};
    use rusqlite::types::Value;
    let text = signature(name).is_some_and(|(_, _, k)| k == Of::Text);
    Box::new(move |vals: &[i64], out: &mut Vec<u8>| {
        let keep = kept.filter(|_| text).and_then(|f| u32::try_from(vals[0]).ok().map(|s| (f, s)));
        if let Some((f, s)) = keep
            && let Some(t) = atoms.kept().text(f, s)
        {
            out.extend_from_slice(t.as_bytes());
            return FuncOut::Text;
        }
        const ARGS: usize = 8;
        let keep = kept.zip(vals.first().and_then(|&v| u32::try_from(v).ok()));
        if text && let Some((f, s)) = keep && let Some(t) = atoms.kept().text(f, s) {
            out.extend_from_slice(t.as_bytes());
            return FuncOut::Text;
        }
        let mut buf = String::new();
        let (mut ends, mut numbers) = ([0usize; ARGS], [0i64; ARGS]);
        let (mut nt, mut nn) = (0, 0);
        for (k, (&v, kind)) in vals.iter().zip(&kinds).enumerate() {
            match kind {
                Of::Text => {
                    push_text(&mut buf, v, made >> k & 1 != 0, &atoms, &book);
                    ends[nt] = buf.len();
                    nt += 1;
                }
                Of::Number => {
                    numbers[nn] = v;
                    nn += 1;
                }
            }
        }
        let mut strs = [""; ARGS];
        let mut from = 0;
        for (s, &end) in strs.iter_mut().zip(&ends[..nt]) {
            *s = &buf[from..end];
            from = end;
        }
        match eval(name, &strs[..nt], &numbers[..nn]) {
            Value::Integer(n) if !text => FuncOut::Num(n),
            Value::Text(t) if text => {
                if let Some((f, s)) = keep {
                    atoms.kept().keep_text(f, s, &t);
                }
                out.extend_from_slice(t.as_bytes());
                FuncOut::Text
            }
            _ => FuncOut::None,
        }
    })
}

/// The store's hash of a made text (`rerail_atoms::hash_str`, its atoms' tables'), by which its atom is found.
fn atom_hash(b: &[u8]) -> u64 {
    std::str::from_utf8(b).map_or(0, rerail_atoms::hash_str)
}

/// The walk's counts (`arrive_at`) of a class's run so far, a step's rows in and out: its first step entered once a
/// binding (`runs`: a whole batch's, its bindings), each step's rows out the next one's in, and the last step's the head's. From a level's pairs
/// (`shift`), the first step's rows out are the left rows it entered (`lefts`), and the class's source's are the
/// second step's. A part over several steps counts each one's rows out by its program's passed counts
/// (`RowProg::filter`: an atom's its matches, then each fused step's; a filter's its rows in, then each step's; a
/// witness's its first atom's matches tried, then each probe's held), a map's each its rows.
#[allow(clippy::too_many_arguments)]
fn step_outs(parts: &[Part<'_, SetfixSite>], kinds: &[Kind], spans: &[(usize, usize)], counts: &[Cell<u64>; STEPS_MOST], steps: usize, runs: u64, shift: usize, lefts: u64) -> Vec<[u64; 2]> {
    let mut out = vec![[0u64; 2]; steps];
    out[0][0] = runs;
    if shift == 1 {
        out[0][1] = lefts;
    }
    for (p, &(i, span)) in spans.iter().enumerate() {
        let passed = match &parts[p] {
            Part::Scan(s) => s.passed.borrow().clone(),
            Part::Probe(s) | Part::Semi(s) => s.passed.borrow().clone(),
            Part::Filter(s) => s.passed.borrow().clone(),
            Part::ViewScan(s) | Part::ViewJoin(s) => s.passed.borrow().clone(),
            Part::Witness(s) => s.passed.borrow().clone(),
            _ => Vec::new(),
        };
        for q in 0..span {
            out[i + q][1] = match kinds[p] {
                // Its rows in its first count, then each step's out (a filter's, the bindings' scan's).
                Kind::Filter | Kind::Bindings => passed[1 + q],
                Kind::Map | Kind::Pass => counts[p].get(),
                _ if q + 1 < span => passed[q],
                _ => counts[p].get(),
            };
        }
    }
    for s in 1..steps {
        out[s][0] = out[s - 1][1];
    }
    out
}

/// A class's work (decision 0206's budget, spent): what it did, as the walk's is the steps it entered (`arrive_at`,
/// factored). Its first step once a binding; a step it looks up for, its lookups (`Lookups::asks`: a chunk's distinct
/// keys, once each, and the witness's probes once a candidate); any other, the rows into it (`out`, the step before's
/// rows out); and the head its rows. Unlooked-up, it is the walk's counts' work unfactored.
fn class_work(out: &[[u64; 2]], parts: &[Part<'_, SetfixSite>], spans: &[(usize, usize)]) -> u64 {
    let mut entered: Vec<u64> = (0..out.len()).map(|s| if s == 0 { out[0][0] } else { out[s - 1][1] }).collect();
    for (p, &(i, _)) in spans.iter().enumerate() {
        for (q, l) in parts[p].lookups().into_iter().enumerate() {
            if let Some(e) = entered.get_mut(i + q).filter(|_| i + q > 0) {
                *e = l.asks.get();
            }
        }
    }
    entered.iter().sum::<u64>() + out.last().map_or(0, |o| o[1])
}

/// The rows of a budgeted run's first window, before the work a row takes is known.
const FIRST_WINDOW: u32 = 16;

/// How rules whose shape has a class run (`RERAIL_SETFIX_CLASS`), the run's setting: by their class (`on`, the
/// default: decision 0724, the classes are the CPU's joins), by the walk (`off`, the join lab's reference), or both (`check`: the class's rows kept aside, the walk's offered, and the two
/// compared: rows, rows made and counts).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Off,
    On,
    Check,
}

pub(super) fn mode() -> Mode {
    if let Some(m) = rerail_prof::code_rule_dsl::logic::profile::bound::<Forced>().0 {
        return m;
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_SETFIX_CLASS").as_deref() {
        // The cone baseline lab's capture reads the walk's steps (`cone_capture`: a node read's text as the walk makes
        // it): a captured run walks, as `off`.
        _ if super::cone_capture::dir().is_some() => Mode::Off,
        Ok("off") => Mode::Off,
        Ok("check") => Mode::Check,
        _ => Mode::On,
    })
}

/// The mode bound for a run's scope (`with_mode`), over the run's setting: the relational lab's walk-or-class switch.
#[derive(Clone, Copy, Default)]
struct Forced(Option<Mode>);

/// Runs `f` with rules whose shape has a class run in mode `m`, in its jobs too (the run's context).
pub(super) fn with_mode<R>(m: Mode, f: impl FnOnce() -> R) -> R {
    let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(Forced(Some(m)));
    f()
}

/// Whether a class's parts count the distinct keys they look up (`with_keys`): a profile's counting run.
#[derive(Clone, Copy, Default)]
struct Keys(bool);

/// Runs `f` with each class's parts counting the distinct keys they look up (`Lookups::counting`, into
/// `JoinRule::step_lookups`): a counting run of the relational lab's, apart from its timed ones.
pub(super) fn with_keys<R>(f: impl FnOnce() -> R) -> R {
    let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(Keys(true));
    f()
}

/// A walk checked against its class (`Mode::Check`): the class's run, and the walk's rows as `emit_head` makes them.
/// A walk for each value (`each`) runs its class after it, over the values it took: their values a binding at a
/// time, how many, and where each binding's rows end in `walked`.
pub(super) struct Check {
    pub class: Option<Made>,
    pub walked: Vec<i64>,
    pub each: Option<(Vec<i64>, u64, Vec<usize>)>,
    /// The class's run aside, its thread CPU (ns), and the thread's CPU as the walk began (s): a capture's
    /// (`capture`).
    pub class_ns: u64,
    pub walk_t0: f64,
}

/// `RERAIL_CLASS_CAPTURE=<dir>`, under `RERAIL_SETFIX_CLASS=check`: each checked join run that took at least
/// `RERAIL_CLASS_CAPTURE_MIN_US` of the walk's CPU (default 200), at most `RERAIL_CLASS_CAPTURE_EACH` of a rule's
/// (default 2), written as a class capture (`join_classes::capture`): its device form (`device_class`), its blocks,
/// the atoms, the walk's rows and the two's CPU. The class lab (`class-lab`) runs it again. Why one is not written
/// (no device form, a far block) is counted on stderr once a reason.
pub(super) fn capture(plan: &Plan, j: &JoinRule, preset: &[(usize, i64)], atoms: &crate::content_store::atoms::Atoms, walked: &[i64], walk_ns: u64, class_ns: u64) {
    use rerail_join_classes::capture::{HeadCol, Record, write};
    use std::sync::Mutex;
    static TAKEN: Mutex<Option<(std::path::PathBuf, u64, usize, std::collections::HashMap<String, usize>, std::collections::HashSet<&'static str>)>> = Mutex::new(None);
    let mut g = TAKEN.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let Some(dir) = std::env::var_os("RERAIL_CLASS_CAPTURE") else { return };
        let num = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        *g = Some((dir.into(), num("RERAIL_CLASS_CAPTURE_MIN_US", 200) * 1000, num("RERAIL_CLASS_CAPTURE_EACH", 2) as usize, Default::default(), Default::default()));
    }
    let Some((dir, min_ns, each, taken, why)) = g.as_mut() else { return };
    if walk_ns < *min_ns {
        return;
    }
    let rule = shape_key(j);
    let k = taken.entry(rule.clone()).or_insert(0);
    if *k >= *each {
        return;
    }
    let mut refuse = |w: &'static str| {
        if why.insert(w) {
            eprintln!("class capture: not written: {w} ({rule})");
        }
    };
    let c = match device_class(plan, j, preset, &Inputs, atoms) {
        Ok(c) => c,
        Err(w) => return refuse(w),
    };
    if c.blocks.iter().any(|b| b.far().is_some()) {
        return refuse("a relation whose rows reach a far block");
    }
    // A probe of an index not built: the device's launch builds it (`DeviceClass::wants`), a replay of the capture none.
    if !c.wants.is_empty() {
        return refuse("a probe of no index built");
    }
    let mut ins = c.blocks.iter();
    // Each part's block, the chain's in order (its emit, past the chain, none: the replay collects its rows).
    let mut part_block: Vec<Option<&rerail_blocks::block::Block>> = c.chain.iter().map(|name| rerail_join_classes::device::reads_block(name).then(|| ins.next().map(|b| &*b.facts.block)).flatten()).collect();
    part_block.resize(c.parts.len(), None);
    let head: Vec<HeadCol> = j.out.iter().enumerate().map(|(col, t)| match *t {
        Term::Slot(s) => HeadCol::Slot(s),
        Term::Const(v) => HeadCol::Const(v),
        Term::Cat(..) => HeadCol::Slot(plan.cat_head.iter().find(|&&(c, _)| c == col).map_or(usize::MAX, |&(_, s)| s)),
    }).collect();
    let runs = atoms.runs();
    let runs: Vec<(rerail_blocks::atoms::Run, &rerail_blocks::block::Block)> = runs.iter().map(|(r, b)| (*r, &**b)).collect();
    let chain: Vec<&str> = c.chain.clone();
    let rec = Record { rule: &rule, chain: &chain, head: &head, made: &plan.made_head, walk_ns, class_ns, parts: &c.parts, part_block: &part_block, runs: &runs, walked };
    let name = format!("{:016x}-{}", {
        use std::hash::{BuildHasher, BuildHasherDefault};
        BuildHasherDefault::<rustc_hash::FxHasher>::default().hash_one(&rule)
    }, *k);
    match write(dir, &name, &rec) {
        Ok(_) => *k += 1,
        Err(e) => eprintln!("class capture: {name}: {e}"),
    }
}

/// Each step's input as a check's message names it: its rows and its dead ones.
fn first_rows(j: &JoinRule) -> String {
    let each: Vec<String> = j.steps.iter().enumerate().filter_map(|(i, s)| match s {
        Step::Atom { src: Src::In(r, ix), .. } => {
            let rel = j.src_in(r, ix).0;
            let dead: u32 = rel.dead.iter().map(|w| w.count_ones()).sum();
            Some(format!("step {i}: {} rows, {dead} dead{}", rel.len(), if rel.view.is_some() { ", a view" } else { "" }))
        }
        Step::Atom { src: Src::Delta(_), .. } => Some(format!("step {i}: a delta")),
        _ => None,
    }).collect();
    let fused: Vec<String> = (0..j.steps.len()).filter_map(|i| j.fused_at(i).map(|f| format!("step {i} fuses {} steps, tests at {:?}", f.steps, f.tests.iter().map(|t| i + 1 + t.at).collect::<Vec<_>>()))).collect();
    let ranges: Vec<String> = j.ranges.iter().enumerate().filter_map(|(i, r)| r.map(|r| format!("step {i} ranged col {} lo {:?} hi {:?} doc {}", r.col, r.lo.map(|(k, e)| (format!("{k:?}"), e)), r.hi.map(|(k, e)| (format!("{k:?}"), e)), r.doc))).collect();
    let plan = j.class.get().and_then(|p| p.as_ref().ok()).map(|p| p.parts());
    format!("its inputs {}; {}; ranges {:?}; cells {}; class parts {plan:?}", each.join("; "), fused.join("; "), ranges, j.cells.is_some())
}

/// Where a class's rows (`class`) and the walk's (`walked`), each `w` wide, differ as a check's message names it: the
/// rows only one side made (a few of each), and its repeats.
fn row_diff(class: &[i64], walked: &[i64], w: usize, doc: &dyn Fn(i64) -> i64) -> String {
    let count = |v: &[i64]| {
        let mut m: std::collections::BTreeMap<Vec<i64>, u64> = std::collections::BTreeMap::new();
        for r in v.chunks(w) {
            *m.entry(r.to_vec()).or_default() += 1;
        }
        m
    };
    let (c, k) = (count(class), count(walked));
    let only = |a: &std::collections::BTreeMap<Vec<i64>, u64>, b: &std::collections::BTreeMap<Vec<i64>, u64>| {
        a.iter().filter(|(r, n)| b.get(*r) != Some(*n)).take(4).map(|(r, n)| format!("{r:?} (documents {:?})x{n}/{}", r.iter().map(|&v| doc(v)).collect::<Vec<_>>(), b.get(r).copied().unwrap_or(0))).collect::<Vec<_>>()
    };
    format!("rows the class made otherwise {:?}, the walk {:?}", only(&c, &k), only(&k, &c))
}

impl Check {
    /// The walk's rows made (`n`), rows (a binding's at a time) and counts (`arrive_at`'s), against the class's: a
    /// difference is a defect of the class, named with the rule's steps.
    pub(super) fn compare(self, j: &JoinRule, n: u64, counts: &[[u64; 2]], work: u64) {
        let class = self.class.expect("a checked walk's class run");
        let w = j.out.len().max(1);
        // A class that passed over repeats (`Ordered::repeat`) made a binding's rows fewer times: its distinct rows the
        // walk's, its counts past them fewer.
        let repeats = class.repeats > 0;
        // An offering class with no cut made a binding's rows past the tail again (the head's dedup drops them):
        // its distinct rows the walk's, its counts the walk's before the tail.
        let uncut = class.uncut;
        let sorted = |v: &[i64]| {
            let mut rows: Vec<&[i64]> = v.chunks(w).collect();
            rows.sort_unstable();
            if repeats || uncut.is_some() {
                rows.dedup();
            }
            rows.into_iter().flatten().copied().collect::<Vec<i64>>()
        };
        let shape = shape_key(j);
        let rows = class.aside.as_deref().unwrap_or(&[]);
        // An uncut class makes a binding's head row again for each row past the tail: at least the walk's.
        assert!(
            repeats || if uncut.is_some() { class.n >= n } else { class.n == n },
            "a class made other rows than the walk ({shape}): {} against {n}; its steps' counts {:?} against {counts:?}, {}; {}; {}\n{}",
            class.n,
            class.counts,
            if self.each.is_some() { "for each value" } else { "once" },
            first_rows(j),
            row_diff(rows, &self.walked, w, &|v| j.document(v)),
            super::rule_detail(j)
        );
        let (cends, wends) = match &self.each {
            Some((_, _, ends)) => (class.ends.clone(), ends.clone()),
            None => (vec![rows.len()], vec![self.walked.len()]),
        };
        assert_eq!(cends.len(), wends.len(), "a class ran other bindings than the walk ({shape})");
        let (mut c0, mut w0) = (0, 0);
        for (&c1, &w1) in cends.iter().zip(&wends) {
            let (c, wk) = (sorted(&rows[c0..c1]), sorted(&self.walked[w0..w1]));
            assert!(c == wk, "a class's rows differ from the walk's ({shape}): {} against {} values", c.len(), wk.len());
            (c0, w0) = (c1, w1);
        }
        let upto = uncut.map_or(counts.len(), |t| t.min(counts.len()));
        assert!(repeats || class.counts.get(..upto) == counts.get(..upto), "a class counts otherwise than the walk ({shape}): {:?} against {counts:?}\n{}\nparts: {}\ncells: {}", class.counts, super::rule_detail(j), j.class.get().and_then(|p| p.as_ref().ok()).map_or(String::new(), |p| p.parts().to_string()), j.cells.is_some());

        j.class_runs.add(1);
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: walks checked: {shape}"), 1);
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: rows checked"), n as usize);
            // Each one's work as its budget spends it (decision 0206, where the two cut): the class's lookups and rows
            // (`class_work`), the walk's steps entered, factored (a probe repeated is reused).
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: work, checked: the class's"), class.work as usize);
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: work, checked: the walk's"), work as usize);
        }
    }
}

/// The rows a class on the device reads that are not an input's (decision 0724, step 4): a recursive component's
/// heads, which its rounds read on the device (`join_classes::device::run_rounds`). `head(r)`: relation `r`'s head,
/// its relation in its block and its place among the component's heads. `map(h, cols, delta)`: the place of head
/// `h`'s map by columns `cols` (in order), of its delta or its rows so far, among the component's maps, made the
/// first time one asks for it; a probe of the head keyed by them reads it.
pub trait CompRows {
    fn head(&self, r: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>;
    fn map(&self, h: usize, cols: &[u32], delta: bool) -> usize;
}

/// A stratum's inputs alone: no component's rows.
pub struct Inputs;
impl CompRows for Inputs {
    fn head(&self, _: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        None
    }
    fn map(&self, _: usize, _: &[u32], _: bool) -> usize {
        unreachable!("no head, no map")
    }
}

/// The rows an atom over `src` reads on the device: the block holding them, each of `cols` where it lies there (a
/// whole view's source's column), and where a component's head, the head's place and whether its delta.
fn source(j: &JoinRule, src: &Src, cols: &[usize], comp: &dyn CompRows) -> std::result::Result<(crate::code_rule_dsl::facts::rows::InBlock, Vec<usize>, Option<(usize, bool)>), &'static str> {
    match src {
        Src::In(rel, _) => {
            // Its dead rows marked in its block (`InRel::in_block`'s kills), which every part skips.
            let rel = j.bound(rel);
            let (b, _) = super::device_placed(rel).ok_or("an input in no block")?;
            Ok((b, cols.iter().map(|&x| super::owner_col(rel, x)).collect(), None))
        }
        &Src::Delta(r) | &Src::Full(r) => {
            let (b, h) = comp.head(r).ok_or("an atom over a component's rows")?;
            Ok((b, cols.to_vec(), Some((h, matches!(src, Src::Delta(_))))))
        }
        Src::FullMulti(..) => Err("an atom over a component's rows of several waves"),
    }
}

/// A rule's class as the device runs it (decision 0724, step 4): its chain's parts' names, each part's record (the
/// emit's last, its head's relation set when the head is made), and the blocks its relation-reading parts read, in
/// the chain's order, each held while the run reads it (`InBlock`).
pub struct DeviceClass {
    pub chain: Vec<&'static str>,
    pub parts: Vec<rerail_join_classes::device::ClassPart>,
    pub blocks: Vec<crate::code_rule_dsl::facts::rows::InBlock>,
    /// The far base of each of `blocks`' relations' chains (`InBlock::far`, decision 0353 step 6: an export's parts,
    /// each batch's rows in its own block), at its place: the block it lies in, bound beside it, and the chain's far
    /// link's offset in the relation's block (`InBlock::far_link_at`), which the kernel reads it through
    /// (`RuleRun::fars`).
    pub fars: Vec<Option<(std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, usize)>>,
    /// The head's slots (its columns not constants).
    pub slots: Vec<usize>,
    /// Whether a part of it reads or makes texts (`MadeText`, `TextIs`, `TextOp`, `Func`): its run binds the atoms'
    /// directory they read symbols through.
    pub texts: bool,
    /// Whether a part of it walks a text test's table (`Func`): its run binds the automata block that holds it
    /// (`text::automata`), and the store's one rolling cache its verdicts are kept in.
    pub automata: bool,
    /// Whether a part of it keeps its texts in the store's one rolling cache (a text function's, decision 0478 step
    /// 2e): its run binds the cache, as a text test's does.
    pub kept: bool,
    /// Its probes' screens' filters (decision 0488, `screened`), held while the run reads them: their blocks bound among
    /// its slots (`RuleRun::screens`).
    pub screens: Vec<std::sync::Arc<crate::code_rule_dsl::logic::bloom::Kept>>,
    /// The head's columns of made texts (`Plan::made_head`'s): each the atom it is, else a value in the launch's
    /// arena the host names once the run is done (`StratumRan::arena`).
    pub made: Vec<usize>,
    /// Each part's steps (`Plan::steps`: its first and how many), and the rule's steps.
    pub steps: Vec<(usize, usize)>,
    pub nsteps: usize,
    /// The indexes its probes want that their relations have not built (the fixes' "index builds in the classes"):
    /// each its part, its relation's place in `blocks`, and its key's columns. Its part's index is the caller's to
    /// set: found built, taken from another's build, or built in the classes' own launch (`ClassPart::index`).
    pub wants: Vec<(usize, usize, Vec<u16>)>,
    /// The views its parts read in place (`ClassPart::viewed`, decision 0353 step 4d): each its part's place in the chain,
    /// what its reads reach (bound among the run's slots, `rerail_join_classes::device::ViewBinds`), and a `has` axis's
    /// set's kind atoms.
    pub views: Vec<(usize, crate::code_rule_dsl::facts::vtab::ViewInPlace, Option<std::sync::Arc<[i64]>>)>,
}

/// Whether `step` is an atom over a view the device reads in place (`device_read`'s `viewed`: a walked axis, a view
/// filtered by constants, a whole view), which a part of its class reads as the program's stage does.
fn in_place(j: &JoinRule, step: &Step) -> bool {
    let Step::Atom { src: Src::In(rel, ix), keys, .. } = step else { return false };
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    super::device_viewed(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS)
}

/// A probe's part `part` of `src` keyed by its first `nk` columns of `cols` (the relation's own), screened as the
/// program's stage is (`screen_of`, decision 0488): the kept filter of the first key's column whose sketch keeps one
/// (its sketches counting every row: `InRel::kept_keys`), by reference, held by the class. An input's only: a head's
/// rows have no sketch.
fn screened(j: &JoinRule, src: &Src, cols: &[usize], nk: usize, c: &mut DeviceClass, part: rerail_join_classes::device::ClassPart) -> rerail_join_classes::device::ClassPart {
    let Src::In(rel, _) = src else { return part };
    if !crate::code_rule_dsl::logic::bloom::kept_keys_read() {
        return part;
    }
    let rel = j.bound(rel);
    for (q, &col) in cols.iter().take(nk.min(8)).enumerate() {
        let Some(kept) = rel.kept_keys(col) else { continue };
        let b = kept.in_block();
        let Some(r) = rerail_blocks::descriptor::of_address(b.facts().block.ptr::<u8>(b.at()) as usize) else { continue };
        c.screens.push(kept.clone());
        return part.screened(q, r);
    }
    part
}

/// The index of `b`'s relation on `key` its probe (part `part`, `b` its `at`th block) reads: built, else wanted of
/// the caller (`DeviceClass::wants`), 0 meanwhile. Not a relation whose base lies in another block, which the classes'
/// builder reads no rows of.
fn index_or_wanted(b: &crate::code_rule_dsl::facts::rows::InBlock, key: &[u16], part: usize, at: usize, wants: &mut Vec<(usize, usize, Vec<u16>)>) -> std::result::Result<usize, &'static str> {
    if let Some(i) = b.relation().find_index_from(key, 0, b.rows) {
        return Ok(i);
    }
    let r = b.relation();
    if r.far_base() {
        return Err("a probe of no index built, of a relation whose base is in another block");
    }
    // A view's home of no columns: its keys are read elsewhere (`build_index_hashed`), not by the classes' builder.
    if r.arity == 0 {
        return Err("a probe of no index built, of a view's relation of no columns");
    }
    // A delta's rows (`base_rows..`) are no index of rows `0..` (the program's builds refuse it too).
    if r.base_rows != 0 && !r.continues() {
        return Err("a probe of no index built, of a delta's rows");
    }
    wants.push((part, at, key.to_vec()));
    Ok(0)
}

impl DeviceClass {
    /// Each step's rows in and out of `runs` runs of it on the device, as the CPU's class counts them (`step_outs`):
    /// from its parts' rows out (`counts`, `Ran::counts`) and passed counts (`passed`, `Ran::passed`). A filter's
    /// steps its passed bits', an atom's fused steps before its last its matches' then its bits', and any other
    /// step the part's rows out.
    pub fn step_counts(&self, runs: u64, counts: &[u32], passed: &[Vec<u32>]) -> Vec<[u64; 2]> {
        let mut out = vec![[0u64; 2]; self.nsteps];
        if let Some(o) = out.first_mut() {
            o[0] = runs;
        }
        for (p, &(i, span)) in self.steps.iter().enumerate() {
            let rows = u64::from(counts.get(p).copied().unwrap_or(0));
            let passed = passed.get(p).map_or(&[][..], Vec::as_slice);
            let bit = |x: usize| passed.get(x).map_or(rows, |&n| u64::from(n));
            for q in 0..span {
                out[i + q][1] = match self.chain[p] {
                    "Filter" => bit(1 + q),
                    "Map" | "Pass" => rows,
                    _ if q + 1 < span => bit(q),
                    _ => rows,
                };
            }
        }
        for s in 1..out.len() {
            out[s][0] = out[s - 1][1];
        }
        out
    }
}

/// `j`'s class as the device runs it (`DeviceClass`), its form the one that collects every row (`Plan::all`), with
/// the slots `preset` holds constants: or why it has none on the device. Its parts are the device's
/// (`join_classes/src/parts.uglykl`) and read their inputs where their blocks hold them (`device_placed`), each probe
/// by the relation's own index of its keys, built before (decision 0707); its head's terms are slots.
pub(super) fn device_class(plan: &Plan, j: &JoinRule, preset: &[(usize, i64)], comp: &dyn CompRows, atoms: &crate::content_store::atoms::Atoms) -> std::result::Result<DeviceClass, &'static str> {
    use rerail_join_classes::device::ClassPart;
    // The device's classes read a node's document as its top half: a based cell's (a chunk's node, decision 0724 §9)
    // is its page's, which the join program reads through the cells' node view (`Cells::node_view`).
    if j.cells.is_some() && (j.steps.iter().any(|s| matches!(s, Step::Doc { .. } | Step::DocOf { .. })) || plan.fused.iter().flatten().any(|f| f.columns.iter().any(|w| matches!(w, rowcode::Word::Doc(_))) || f.params.iter().any(|p| p.doc))) {
        return Err("a node's document where its chunk has cells (the classes read no node view of cells)");
    }
    let kinds = plan.kinds(true).ok_or("no class of the form that collects")?;
    let preset_of = |s: usize| preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    let mut c = DeviceClass { chain: Vec::new(), parts: Vec::new(), blocks: Vec::new(), fars: Vec::new(), slots: Vec::new(), texts: false, automata: false, kept: false, screens: Vec::new(), made: Vec::new(), steps: plan.steps.clone(), nsteps: j.steps.len(), wants: Vec::new(), views: Vec::new() };
    // The made texts kept in the store's one rolling cache (decision 0478 step 2e): each slot's source symbol's slot
    // and its chain of functions (`setfix::kept_text`'s naming, the join program's `keep_text`).
    let mut chains: std::collections::HashMap<usize, (usize, String)> = std::collections::HashMap::new();
    for (q, &kind) in kinds.iter().enumerate() {
        let (i, span) = plan.steps[q];
        let fused = plan.fused[q].as_ref();
        let step = &j.steps[i];
        // A first atom keyed by constants alone over a relation in its block is the device's scan of their bucket.
        c.chain.push(match kind {
            Kind::ViewScan => "Scan",
            Kind::ViewJoin => "Probe",
            Kind::ViewSemi => "Semi",
            Kind::ViewAnti => "Anti",
            Kind::NodeText => "MadeText",
            _ => kind.name(),
        });
        let part = match kind {
            // A view read in place (decision 0353 step 4d), as the program's stage reads it (`resident`): each column at
            // the view's place, its constants keys of the part, a binding's candidates found by the walk the program's
            // batch would choose (`Batch::by_has`, `by_parent`, `by_own`, `by_unit`, `by_kind`), each row read where the
            // view lies. A view probed by no walk is indexed by the program, which the classes have no form of.
            Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti | Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti if in_place(j, step) => {
                use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::{VIEW_CHILD, VIEW_FIELD, VIEW_LOC_DOCOF, VIEW_LOC_LINE, VIEW_NODE, VIEW_UNIT, read_kind};
                use rerail_join_classes::device::{CPW_HAS_DOWN, CPW_HAS_UP, CPW_KIND, CPW_OWN, CPW_PARENT, CPW_ROWS, CPW_UNIT, HAS_AXIS};
                let Step::Atom { src: Src::In(name, ix), keys, binds, tests, .. } = step else { unreachable!("`in_place`'s atom") };
                let rel = j.src_in(name, ix).0;
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let read = super::device_read(rel, &kcols, true, super::STAGE_KEYS);
                let view = rel.view.as_ref().ok_or("a view read in place of no view")?;
                // Each of its columns' place in the view (the program's `place`), its constants (a filtered view's), its
                // reads, its rows, and a walked axis's set and axis.
                let whole = |c: usize| Some(super::owner_col(rel, c)).filter(|&o| o != u32::MAX as usize);
                let (place, consts, at, rows, has): (Vec<Option<usize>>, Vec<(usize, i64)>, _, usize, Option<(std::sync::Arc<[i64]>, u32)>) = match read {
                    super::DeviceRead::Axis => {
                        let w = view.src.has_walk().ok_or("a walked axis of no walk")?;
                        let place = (0..rel.k).map(|c| whole(c).filter(|&o| o < 2)).collect();
                        (place, Vec::new(), w.view, w.nodes, Some((w.kinds, w.axis)))
                    }
                    super::DeviceRead::FilteredView => {
                        let d = view.src.device_view().ok_or("a filtered view the device reads in no place")?;
                        ((0..rel.k).map(|c| view.column_read(c)).collect(), view.eqs().to_vec(), d.in_place, d.rows, None)
                    }
                    _ => {
                        let d = view.src.device_view().ok_or("a whole view the device reads in no place")?;
                        ((0..rel.k).map(whole).collect(), Vec::new(), d.in_place, rel.len() - rel.ndead, None)
                    }
                };
                // Its keys, binds and tests over the view's columns; its constants keys after its own.
                let col = |c: usize| place.get(c).copied().flatten().unwrap_or(usize::MAX);
                let mut vkeys: Vec<(usize, Key)> = keys.iter().map(|&(c, k)| (col(c), k)).collect();
                vkeys.extend(consts.iter().map(|&(c, v)| (c, Key::Const(v))));
                let vbinds: Vec<(usize, usize)> = binds.iter().map(|&(c, s)| (col(c), s)).collect();
                let vtests: Vec<(usize, usize)> = tests.iter().map(|&(a, b)| (col(a), col(b))).collect();
                let (mut cols, mut prog) = prog_of(&vkeys, if fused.is_some() { &[] } else { &vbinds }, &vtests);
                if let Some(f) = fused {
                    let none = |_: usize| None;
                    fuse_into(&mut cols, &mut prog, f, &col, &val, matches!(kind, Kind::Scan | Kind::ViewScan).then_some(&none as &dyn Fn(usize) -> Option<usize>));
                }
                if cols.contains(&usize::MAX) {
                    return Err("a view's column it reads none of");
                }
                let (nk, by) = (vkeys.len(), &cols[..keys.len()]);
                let keyed = &cols[..nk];
                let dir = at.dir_ref().ok_or("a view's directory in no block")?;
                let k = at.kind;
                let own = if (1 + VIEW_LOC_LINE..=1 + VIEW_LOC_DOCOF).contains(&k) || k == read_kind(VIEW_UNIT) { 0 } else if k == 1 + VIEW_FIELD { 2 } else { 1 };
                let owns = k == 1 + VIEW_NODE || k == 1 + VIEW_CHILD || k == 1 + VIEW_FIELD || own == 0;
                let table = view.src.kind_table().filter(|t| at.dir != 0 && t.dir == at.dir);
                let (walk, vset, nset) = match &has {
                    Some((kinds, axis)) => {
                        if !tests.is_empty() || kinds.len() >= 1 << HAS_AXIS || *axis > 3 {
                            return Err("a walked axis tested on its columns, or its set past a part's bits");
                        }
                        let walk = match by {
                            [0] | [0, 1] | [1, 0] => CPW_HAS_UP,
                            [1] => CPW_HAS_DOWN,
                            _ => return Err("a has axis probed by none of its columns"),
                        };
                        (walk, 0, kinds.len() as u32 | axis << HAS_AXIS)
                    }
                    None if (k == 1 + VIEW_CHILD || k == 1 + VIEW_FIELD) && by.first() == Some(&0) && !by.contains(&own) => (CPW_PARENT, 0, 0),
                    None if owns && by.contains(&own) => (CPW_OWN, 0, 0),
                    None if k == read_kind(VIEW_UNIT) && by == [1] => (CPW_UNIT, 0, 0),
                    None if k == 1 + VIEW_NODE && keyed.contains(&2) && !keyed.contains(&1) && let Some(t) = table => (CPW_KIND, dir - t.dir_at + t.at, 0),
                    None if keys.is_empty() => (CPW_ROWS, 0, 0),
                    None => return Err("a view probed by no walk of it (its index is the program's)"),
                };
                let kv: Vec<(Val, usize)> = vkeys.iter().zip(keyed).map(|(&(_, k), &c)| (val(anti_key(&plan.anti, k)), c)).collect();
                if matches!(kind, Kind::Scan | Kind::ViewScan) && kv.iter().any(|(v, _)| matches!(v, Val::Slot(_))) {
                    return Err("a first atom keyed by a slot");
                }
                let part = ClassPart::probe(0, 0, &kv, &cols[nk..], &prog)?.viewed(dir, k, rows as u32, walk, vset, nset);
                c.views.push((c.parts.len(), at, has.map(|h| h.0)));
                part
            }
            Kind::Filter if fused.is_none() => {
                let (Some(op), Step::Func { args, out, .. }) = (arith_of(step), step) else { return Err("a filter of no program the device has") };
                let mut prog = RowProg::default();
                let (mut sources, mut at) = (0u32, [0u32; 2]);
                for (k, &a) in args.iter().enumerate().take(2) {
                    match val(a) {
                        Val::Slot(x) => {
                            prog.cols.push(Read { src: Col::Slot(x), doc: false });
                            at[k] = (prog.cols.len() - 1) as u32;
                        }
                        Val::Const(v) => {
                            prog.pars.push(Read { src: Col::Const(v), doc: false });
                            at[k] = (prog.pars.len() - 1) as u32;
                            sources |= 1 << k;
                        }
                    }
                }
                prog.arith.push([op, at[0], at[1], sources]);
                prog.binds.push((Bind::Arith(0), *out));
                ClassPart::filter(&prog)?
            }
            Kind::Filter => {
                let mut prog = RowProg::default();
                record_prog(fused.expect("a filter's program"), &mut Col::Slot, &mut |k| Ok(match val(k) {
                    Val::Const(v) => Col::Const(v),
                    Val::Slot(s) => Col::Slot(s),
                }), true, &mut prog)?;
                ClassPart::filter(&prog)?
            }
            Kind::Map => {
                let mut binds = Vec::new();
                for s in &j.steps[i..i + span] {
                    let (a, b, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n, bind: true } => (out, n, true),
                        _ => return Err("a map of steps that bind no slot"),
                    };
                    let src = match val(b) {
                        Val::Slot(s) => Col::Slot(s),
                        Val::Const(v) => Col::Const(v),
                    };
                    binds.push((Read { src, doc }, a));
                }
                ClassPart::map(&binds)?
            }
            Kind::Pass => ClassPart::pass(),
            Kind::ViewScan if q > 0 || !plan.first_consts => return Err("a view part (the device reads views in their blocks only)"),
            Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti | Kind::ViewScan => {
                let Step::Atom { src, keys, binds, tests, .. } = step else { return Err("an atom's part of no atom") };
                // A range a later comparison makes of its rows (`Ranged`) only narrows what the CPU reads: the comparison
                // is a step of its own, which the class's filter applies to every row the part reads.
                let (mut cols, mut prog) = prog_of(keys, if fused.is_some() { &[] } else { binds }, tests);
                if let Some(f) = fused {
                    let none = |_: usize| None;
                    fuse_into(&mut cols, &mut prog, f, &|c| c, &val, matches!(kind, Kind::Scan | Kind::ViewScan).then_some(&none as &dyn Fn(usize) -> Option<usize>));
                }
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let at = b.at as u64;
                // A part over a component's head: its delta or rows so far, a keyed one through the head's map of its
                // keys (`run_rounds`).
                let headed = |p: ClassPart| match over {
                    Some((h, d)) => p.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d))),
                    None => p,
                };
                let part = if kind == Kind::Scan {
                    if !keys.is_empty() {
                        return Err("a first atom keyed");
                    }
                    headed(ClassPart::scan(at, &owned, &prog)?)
                } else if kind == Kind::ViewScan {
                    if over.is_some() {
                        return Err("a first atom keyed by constants over a component's rows");
                    }
                    let index = index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)?;
                    let kv = keys.iter().enumerate().map(|(q, &(_, k))| match val(anti_key(&plan.anti, k)) {
                        Val::Const(v) => Ok((v, owned[q])),
                        Val::Slot(_) => Err("a first atom keyed by a slot"),
                    }).collect::<std::result::Result<Vec<(i64, usize)>, _>>()?;
                    ClassPart::scan_by(at, index, &kv, &owned[nk..], &prog)?
                } else {
                    // No keys: every row, by id (`cp_bucket`), no index; a head's through its map.
                    let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                    let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                    let p = headed(ClassPart::probe(at, index, &kv, &owned[nk..], &prog)?);
                    screened(j, src, &cols, nk, &mut c, p)
                };
                // Its input's dead rows marked by its kills' bits (`InRel::in_block`).
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, ref tests, col, kind, out, bind, bound: limit, .. } = step else { return Err("an aggregate's part of no aggregate") };
                // Decision 0511 §4: the device refuses a bounded least or most.
                if limit.is_some() {
                    return Err("a bounded aggregate (the device has no form of it)");
                }
                // Its probe's columns: its keys', its tests', then the value's (the CPU's `AggSetup`'s).
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let col = col.map(|c| cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                }));
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                let kind = match kind {
                    ScalarKind::Count => 0,
                    ScalarKind::Min => 2,
                    ScalarKind::Max => 3,
                    _ => return Err("an aggregate of no fold the device has"),
                };
                let mut part = ClassPart::agg(b.at as u64, index, &kv, &owned[nk..], &prog, kind, col, bind, out)?;
                part = screened(j, src, &cols, nk, &mut c, part);
                if let Some((h, d)) = over {
                    part = part.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d)));
                }
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            // A text part (`text_step`'s), a site of atoms' ids as the CPU's (`Book::of_ids`): a made text's value its
            // place in the launch's arena, read in its class alone (`made_readers`), or the atom it is.
            Kind::MadeText | Kind::TextIs | Kind::TextOp | Kind::NodeText => {
                use rerail_join_classes::text::{Make, Opnd};
                let op = |o: TOp| match o {
                    TOp::Sym(k) => Opnd::Sym(val(k)),
                    TOp::Cat(a, b, dot) => Opnd::Cat(val(a), val(b), dot),
                    TOp::Made(x) => Opnd::Made(Val::Slot(x)),
                };
                c.texts = true;
                match plan.texts[q].ok_or("a text part of no text")? {
                    TextPart::Made { x, make, to, found, none } => {
                        let make = match make {
                            TMake::Copy => Make::Copy,
                            TMake::Cat { dot, y } => Make::Cat { dot, y: op(y) },
                            TMake::Between { y, z } => Make::Between { y: op(y), z: op(z) },
                            TMake::LitReplace { y, z } => Make::LitReplace { y: Opnd::Sym(val(y)), z: Opnd::Sym(val(z)) },
                            TMake::Digits { n, width } => Make::Digits { n: val(n), width: width.map(val) },
                            TMake::LastDot { after } => Make::LastDot { after },
                        };
                        let p = ClassPart::made_text(op(x), make, to, found)?;
                        if none { p.or_none() } else { p }
                    }
                    TextPart::Is { range, y, keep } => ClassPart::text_op(Opnd::Made(Val::Slot(range)), Opnd::Sym(val(y)), 0, keep, false)?,
                    TextPart::Op { x, y, op: o, keep, split } => ClassPart::text_op(op(x), op(y), o, keep, split)?,
                    // A node's text whole, read where its document's source lies through the long-text nodes' view in
                    // place (`Source::node_texts_in_place`), as the program's node-text `ROWTEXT` reads it.
                    TextPart::Node { from, to, found, none } => {
                        let Step::Func { texts, name, .. } = step else { return Err("a node's text of no function") };
                        if name.as_str() != "rr_node_text_any" {
                            return Err("a node's path, which the device has no form of");
                        }
                        let h = texts.as_ref().ok_or("a node's text of no long-text nodes bound")?;
                        let src = match &**j.bound(h) {
                            NodeTexts::Held(n) => Some(std::sync::Arc::clone(n)),
                            NodeTexts::At(at) => at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES)),
                        };
                        let view = src.and_then(|s| s.node_texts_in_place()).ok_or("a node's text with no node view in place")?;
                        let dir = view.dir_ref().ok_or("a node view's directory in no block")?;
                        c.views.push((c.parts.len(), view, None));
                        let p = ClassPart::made_text(Opnd::Node(Val::Slot(from)), Make::Copy, to, found)?.node_view(dir);
                        if none { p.or_none() } else { p }
                    }
                    TextPart::Func { .. } | TextPart::NodeNum { .. } | TextPart::Test { .. } | TextPart::StrJoin { .. } => return Err("a text part the device has no form of"),
                }
            }
            // A string join (`TextPart::StrJoin`, the walk's `Step::StrJoin`): its relation probed by the binding's keys
            // as an aggregate's is, its matches' (by..., x) distinct and in order, x's texts joined (`cp_strjoin`).
            Kind::Func if let Some(TextPart::StrJoin { to, test }) = plan.texts[q] => {
                // The device's part compares its value with a slot's register: a slot bound before the first step (a
                // recheck's head, `preset`) is a constant no register holds.
                if test && preset_of(to).is_some() {
                    return Err("a function's value compared with a slot bound before the first step");
                }
                use rerail_join_classes::text::Opnd;
                let Step::StrJoin { src, keys, tests, x, by, sep, .. } = step else { return Err("a string join's part of no string join") };
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let mut place = |c: usize| cols.iter().position(|&y| y == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                });
                let xp = (place(x.0), x.1);
                let byp: Vec<(usize, bool)> = by.iter().map(|&(col, sym)| (place(col), sym)).collect();
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                c.texts = true;
                let mut part = ClassPart::strjoin(b.at as u64, index, &kv, &owned[nk..], &prog, xp, &byp, Opnd::Sym(Val::Const(*sep)), to, test)?;
                if let Some((h, d)) = over {
                    part = part.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d)));
                }
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            // A text test of constant patterns (`TextPart::Test`): their table (`text::table`, made once into the
            // automata block, where the device reads it), walked over its subject, a symbol or a made text.
            Kind::Func if let Some(TextPart::Test { made }) = plan.texts[q] => {
                use rerail_join_classes::text::Opnd;
                let Step::Test { s: subj, matcher, want, .. } = step else { return Err("a test's part of no test") };
                let m = matcher.as_ref().map(|h| j.bound(h)).ok_or("a text test of a pattern no constant")?;
                let table = crate::code_rule_dsl::text::table::table(m.plans()).map_err(|_| "a text test of no table (a backtracking pattern)")?;
                // A symbol's verdict kept in the store's one rolling cache by the test's id (decision 0478 step 2d),
                // the CPU's too; a made text's is made each time.
                let (x, test) = match (*subj, made & 1 != 0) {
                    (Key::Slot(x), true) => (Opnd::Made(Val::Slot(x)), None),
                    (k, _) => (Opnd::Sym(val(k)), crate::code_rule_dsl::text::table::test_id(m.plans())),
                };
                (c.texts, c.automata) = (true, true);
                // Its parts (`text::table::Table`, one where its plans fit one automaton's states), each walked from its
                // header in the automata block, the test any part's.
                ClassPart::text_test(x, table.automaton.at as u64, table.parts, *want, test)?
            }
            // Any other function (`TextPart::Func`): its device form (`caps::device_fn`), of the row's values, a made
            // text's its place in the arena.
            Kind::Func if let Some(TextPart::Func { to, found, test, made }) = plan.texts[q] => {
                // The device's part compares its value with a slot's register: a slot bound before the first step (a
                // recheck's head, `preset`) is a constant no register holds.
                if test && preset_of(to).is_some() {
                    return Err("a function's value compared with a slot bound before the first step");
                }
                use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn, Names, TextFn as F};
                use rerail_join_classes::device::{NumFn, TextFn};
                use rerail_join_classes::text::Opnd;
                let Step::Func { name, args, texts, .. } = step else { return Err("a function's part of no function") };
                if texts.is_some() {
                    return Err("a node's read (the device's classes read no node source)");
                }
                let text = |k: usize| -> Result<Opnd, &'static str> {
                    let a = *args.get(k).ok_or("a function of fewer arguments than its form")?;
                    Ok(match a {
                        Key::Slot(x) if made >> k & 1 != 0 => Opnd::Made(Val::Slot(x)),
                        a => Opnd::Sym(val(a)),
                    })
                };
                let num = |k: usize| args.get(k).map(|&a| val(a)).ok_or("a function of fewer arguments than its form");
                c.texts = true;
                match caps::device_fn(name.as_str()).ok_or("a function the device has no form of")? {
                    DeviceFn::Names { f, texts } => {
                        let f = match f {
                            Names::Cmp => NumFn::Cmp,
                            Names::Len => NumFn::Len,
                            Names::Instr => NumFn::Instr,
                        };
                        ClassPart::func_num(f, text(0)?, if texts > 1 { Some(text(1)?) } else { None }, to, test)?
                    }
                    dfn @ (DeviceFn::Text { .. } | DeviceFn::RegexReplace) => {
                        // A regex's replacement or capture group: its regex and its replacement or group constants,
                        // its automata or program made once (`text::table::replacer`, `group_program`) into the
                        // automata block, walked where it holds them.
                        let name_of = |k: usize| -> Result<String, &'static str> {
                            let Some(Val::Const(v)) = args.get(k).map(|&a| val(a)) else { return Err("a regex's function of a regex or argument not a constant") };
                            let a = crate::content_store::atoms::Sym::try_from(v).map_err(|_| "a regex's function of a regex or argument no symbol")?;
                            let mut b = String::new();
                            if atoms.with_str(a, |t| b.push_str(t)).is_none() {
                                b.push_str(&atoms.value(a).ok().flatten().ok_or("a regex's function of a regex or argument no atom")?);
                            }
                            Ok(b)
                        };
                        let rx: Option<(TextFn, u64)> = match dfn {
                            DeviceFn::RegexReplace => {
                                let (pattern, with) = (name_of(1)?, name_of(2)?);
                                if with.contains('$') {
                                    return Err("a regex's replacement naming a group ($)");
                                }
                                let r = crate::code_rule_dsl::text::table::replacer(&pattern).map_err(|_| "a regex the device's replacement has no automata of")?;
                                Some((TextFn::RxReplace, r.automaton.at as u64))
                            }
                            DeviceFn::Text { f: F::RxGroup | F::RxExtract, .. } => {
                                use crate::code_rule_dsl::text::table::{Group, group_program};
                                let group = if name.as_str() == "rx_extract" {
                                    let Some(Val::Const(i)) = args.get(2).map(|&a| val(a)) else { return Err("rx_extract of a group not a constant") };
                                    Group::Index(usize::try_from(i).map_err(|_| "rx_extract of a negative group")?)
                                } else {
                                    Group::Name(name_of(2)?)
                                };
                                let g = group_program(&name_of(1)?, &group).map_err(|_| "a capture group the device has no program of")?;
                                // Its scratch (64 bytes a unit) within a SIMD group's (`CP_RX_WORDS`).
                                if g.scratch * 16 > rerail_join_classes::device::RX_WORDS {
                                    return Err("a capture group's program past a SIMD group's scratch");
                                }
                                Some((TextFn::RxGroup, g.automaton.at as u64))
                            }
                            // Unicode's lowercase: its table (`text::table::lower`), made once into the automata block.
                            DeviceFn::Text { f: F::Lower, .. } => {
                                let l = crate::code_rule_dsl::text::table::lower().map_err(|_| "the device's lowercase table not made")?;
                                Some((TextFn::Lower, l.automaton.at as u64))
                            }
                            _ => None,
                        };
                        c.automata |= rx.is_some();
                        let f = match dfn {
                            DeviceFn::Text { f, .. } => f,
                            _ => F::Lower,
                        };
                        let (f, nums, set) = match f {
                            _ if let Some((form, _)) = rx => (form, 0, false),
                            F::Head => (TextFn::Head, 0, false),
                            F::Dir => (TextFn::Dir, 0, false),
                            F::Substr => (TextFn::Substr, 2, false),
                            F::Slice => (TextFn::Slice, 2, false),
                            F::SqlSubstr => (TextFn::SqlSubstr, 2, false),
                            F::AsciiLower => (TextFn::AsciiLower, 0, false),
                            F::AsciiUpper => (TextFn::AsciiUpper, 0, false),
                            F::PkgUp => (TextFn::PkgUp, 1, false),
                            F::Trim => (TextFn::Trim, 0, false),
                            F::LTrim => (TextFn::LTrim, 0, false),
                            F::TrimSet => (TextFn::TrimSet, 0, true),
                            F::LTrimSet => (TextFn::LTrimSet, 0, true),
                            F::RTrimSet => (TextFn::RTrimSet, 0, true),
                            _ => return Err("a text function the device's class has no form of"),
                        };
                        // Kept by its chain from a source symbol, an input's column's (or a kept text of one), where
                        // its other arguments are constants.
                        let consts: Option<Vec<i64>> = args[1..].iter().map(|a| match *a { Key::Const(c) => Some(c), Key::Slot(_) => None }).collect();
                        let kept = match (args.first(), consts) {
                            (Some(&Key::Slot(x)), Some(consts)) if !test => {
                                let from = if made & 1 == 0 && j.steps.iter().any(|s| matches!(s, Step::Atom { binds, .. } if binds.iter().any(|&(_, b)| b == x))) {
                                    Some((x, String::new()))
                                } else {
                                    chains.get(&x).cloned()
                                };
                                from.and_then(|(src, chain)| {
                                    let chain = format!("{chain}/{name}{consts:?}");
                                    let id = crate::code_rule_dsl::text::automata::text_functions(&chain)?;
                                    if !found {
                                        chains.insert(to, (src, chain));
                                    }
                                    Some((id, val(Key::Slot(src))))
                                })
                            }
                            _ => None,
                        };
                        c.kept |= kept.is_some();
                        let (n0, n1) = (if nums > 0 { Some(num(1)?) } else { None }, if nums > 1 { Some(num(2)?) } else { None });
                        let y = if f == TextFn::RxReplace { Some(text(2)?) } else if set { Some(text(1)?) } else { None };
                        let part = ClassPart::func_text(f, text(0)?, y, n0, n1, to, found, test, kept)?;
                        match rx {
                            Some((_, at)) => part.automata_at(at),
                            None => part,
                        }
                    }
                    _ => return Err("a function the device's class has no form of"),
                }
            }
            _ => return Err("a part the device has no form of"),
        };
        // A function binds a block (its string join's relation's, `cp_strjoin`): one of no relation its chain's first,
        // unread.
        if kind == Kind::Func && !matches!(plan.texts[q], Some(TextPart::StrJoin { .. })) {
            c.blocks.push(c.blocks.first().ok_or("a function before its chain's first block")?.clone());
        }
        c.parts.push(part);
    }
    let mut head = Vec::with_capacity(j.out.len());
    let mut made = Vec::new();
    for (col, t) in j.out.iter().enumerate() {
        head.push(match *t {
            Term::Slot(s) if plan.made_head.contains(&s) => {
                c.made.push(col);
                if !made.contains(&s) {
                    made.push(s);
                }
                Val::Slot(s)
            }
            Term::Slot(s) => val(Key::Slot(s)),
            Term::Const(v) => Val::Const(v),
            Term::Cat(..) => {
                let s = plan.cat_head.iter().find(|c| c.0 == col).ok_or("a joined head of no slot")?.1;
                c.made.push(col);
                made.push(s);
                Val::Slot(s)
            }
        });
    }
    c.slots = head.iter().filter_map(|v| match *v {
        Val::Slot(s) => Some(s),
        Val::Const(_) => None,
    }).collect();
    c.parts.push(ClassPart::emit_of(0, &head)?.head_texts(&made)?);
    c.texts |= !made.is_empty();
    c.fars = c.blocks.iter().map(|b| b.far().zip(b.far_link_at())).collect();
    Ok(c)
}

#[cfg(test)]
mod form_lab {
    use super::*;

    /// A class's probe of `form` over `data`'s `cols`, as `ordered` makes it, nothing dead, unlabelled.
    fn lab<'a>(data: Data<'a>, k: usize, cols: Vec<usize>, form: Form<'a>) -> Ordered<'a> {
        Ordered { data, k, nkeys: cols.len(), cols, form, dead: Dead::None, some_dead: false, hints: RefCell::new([0; runs::HINTS]), scratch: RefCell::default(), bufs: RefCell::default(), label: None, range: None, cells: None, repeat: Vec::new(), passed: RefCell::default(), batch: RefCell::default() }
    }

    /// A class's probe of a read made as value bitmaps (`Form::Bits`) finds every key's rows, as its block hash index's
    /// groups do (`Form::Group`), 64 keys a chunk, candidates checked: keys on two bitmapped columns, held and not.
    #[test]
    fn a_classs_probe_by_value_bitmaps_finds_what_a_groups_finds() {
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let (k, n) = (3usize, 5000usize);
        let flat: Vector<i64> = (0..n as i64).flat_map(|id| [id % 7, (id * 31) % 11, id]).collect();
        let rel = InRel::from_flat(flat.clone(), n, vec![b'i'; k]);
        let cols = vec![1usize, 0];
        let bits = rel.index_by_bitmaps(&cols, &cols);
        let at: Vec<usize> = bits.value_bits.iter().map(|&(a, _)| cols.iter().position(|&c| c == bits.cols[a]).expect("a key column")).collect();
        assert_eq!(at.len(), 2, "both key columns bitmapped");
        let (ib, i) = rel.block_index(&cols, true).expect("its block's index");
        let by_bits = lab(Data::Rows(&rel.rows), k, cols.clone(), Form::Bits(&bits, at));
        let by_group = lab(Data::Rows(&rel.rows), k, cols.clone(), Form::Group(ib.relation(), i));
        let keys: Vec<[i64; 2]> = (-2..13).flat_map(|a| (-1..9).map(move |b| [a, b])).collect();
        let found = |o: &Ordered<'_>| {
            let mut out: Vec<(usize, u32)> = Vec::new();
            let mut kv = vec![0i64; 2 * CHUNK];
            let mut spans = Vec::new();
            for (c, chunk) in keys.chunks(CHUNK).enumerate() {
                for (j, key) in chunk.iter().enumerate() {
                    kv[j] = key[0];
                    kv[CHUNK + j] = key[1];
                }
                spans.clear();
                o.spans(2, &kv, chunk.len(), &mut spans);
                for &(j, lo, hi) in &spans {
                    for id in lo..hi {
                        let row = rel.at(id as usize);
                        if row.at(1) == chunk[j as usize][0] && row.at(0) == chunk[j as usize][1] {
                            out.push((c * CHUNK + j as usize, id));
                        }
                    }
                }
            }
            out.sort_unstable();
            out
        };
        let want = found(&by_group);
        assert_eq!(found(&by_bits), want);
        let all: usize = (0..n).filter(|&id| (flat[id * k + 1] >= -2 && flat[id * k + 1] < 13) && flat[id * k] < 9).count();
        assert_eq!(want.len(), all, "every row of a held key found once");
    }

    /// Measurement aid (the design "The Order Planner"): a class's keyed probe that returns rows (`Ordered::spans`), by
    /// an order made from the frozen rows (`Form::Runs`, the planner's `Form::Order`) and by the block hash index's
    /// groups (`Form::Group`, today's shape), 64 keys a chunk as a class reads them, each candidate's row checked
    /// against its key; over rows shaped as the forms lab's (`block_index_tests::every_forms_make_and_probe_costs`: a
    /// node, a kind of 40, a node near the first, an id; 64 waves each sorted), keys at random and in key order. In CPU
    /// ns a key and a row found. Run in the profiling profile. Not the run's shapes (1.1 M rows, 64 keys a call, warm):
    /// the prices come from `a_classs_probe_at_the_runs_shapes`, which agrees with the run.
    #[test]
    #[ignore]
    fn a_classs_probe_by_an_order_and_by_a_block_hash_index() {
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let (k, n, waves) = (4usize, 1_100_000usize, 64usize);
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rand = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        let mut rows: Vec<[i64; 4]> = (0..n as i64).map(|i| {
            let node = ((i / 2000) << 32) | (rand() % 6000) as i64;
            [node, (rand() % 40) as i64, node + (rand() % 50) as i64, (rand() % 100_000) as i64]
        }).collect();
        for w in 0..waves {
            rows[n * w / waves..n * (w + 1) / waves].sort_unstable();
        }
        let flat: Vector<i64> = rows.iter().flatten().copied().collect();
        let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
        for cols in [vec![0usize, 2, 3], vec![0, 2], vec![2, 1], vec![0, 1], vec![0], vec![1]] {
            let rel = InRel::from_flat(flat.clone(), n, vec![b'i'; k]);
            let mut all: Vec<Vector<i64>> = (0..n).map(|r| cols.iter().map(|&c| flat[r * k + c]).collect()).collect();
            all.sort_unstable();
            all.dedup();
            let per_key = n as f64 / all.len() as f64;
            let probes = ((3e6 / per_key) as usize).clamp(256, n / 7);
            let random: Vec<Vector<i64>> = (0..probes).map(|p| { let r = p * (n / probes); cols.iter().map(|&c| flat[r * k + c]).collect() }).collect();
            let mut sorted = random.clone();
            sorted.sort_unstable();
            let ordered = Csr { ordered: Some(true), ..Csr::bare(&cols) };
            let order = ordered.runs(&rel).expect("its order");
            let m = order.served(|c| cols.contains(c));
            assert_eq!(m, cols.len(), "the order leads with the key");
            let perm: Vec<usize> = order.key_cols()[..m].iter().map(|c| cols.iter().position(|x| x == c).expect("a key column")).collect();
            let (ib, i) = rel.block_index(&cols, true).expect("its block's index");
            let by_runs = lab(Data::Rows(&rel.rows), k, cols.clone(), Form::Runs { order, perm, wave: None, pending: None });
            let by_group = lab(Data::Rows(&rel.rows), k, cols.clone(), Form::Group(ib.relation(), i));
            let probe = |o: &Ordered<'_>, keys: &[Vector<i64>]| {
                let (t0, mut found) = (cpu(), 0u64);
                let mut kv = vec![0i64; cols.len() * CHUNK];
                let mut spans = Vec::new();
                for chunk in keys.chunks(CHUNK) {
                    for (j, key) in chunk.iter().enumerate() {
                        for q in 0..cols.len() {
                            kv[q * CHUNK + j] = key[q];
                        }
                    }
                    spans.clear();
                    o.spans(cols.len(), &kv, chunk.len(), &mut spans);
                    for &(j, lo, hi) in &spans {
                        for id in lo..hi {
                            let row = rel.at(id as usize);
                            found += u64::from(cols.iter().enumerate().all(|(q, &c)| row.at(c) == chunk[j as usize][q]));
                        }
                    }
                }
                (cpu() - t0, found)
            };
            let t0 = cpu();
            let bits = rel.index_by_bitmaps(&cols, &cols);
            let bits_made = cpu() - t0;
            let at: Vec<usize> = bits.value_bits.iter().map(|&(a, _)| cols.iter().position(|&c| c == bits.cols[a]).expect("a key column")).collect();
            let by_bits = lab(Data::Rows(&rel.rows), k, cols.clone(), Form::Bits(&bits, at));
            println!("{cols:?}: {per_key:.1} rows a key, {probes} keys; bitmaps made {:.1} ns a row", bits_made / n as f64);
            let mut want = None;
            for (name, o) in [("order (Form::Runs)", &by_runs), ("block hash index (Form::Group)", &by_group), ("value bitmaps (Form::Bits)", &by_bits)] {
                let ((s, fs), (r, fr)) = (probe(o, &sorted), probe(o, &random));
                assert_eq!(fs, fr);
                assert_eq!(*want.get_or_insert(fr), fr, "{name}: every form finds the same rows");
                println!("{cols:?} {name:<32} in key order {:>7.0} ns a key   at random {:>7.0} ns a key   {:>6.1} ns a row found ({fr} rows)", s / probes as f64, r / probes as f64, r / fr.max(1) as f64);
            }
        }
    }

    /// Measurement aid (the design "The Order Planner", P1, its prices): a class's probe (`Ordered::spans`) at the
    /// run's shapes (`block_index_tests::runs_shaped_rows`, 8,000 and 30,000 rows) and with the run's calls: 2,
    /// 4 and 6 keys a call, as the all corpus's classes ask (an order's 2.4 keys a call, a block's groups' 5.8), and 64,
    /// a full chunk. By an order made from the frozen rows (`Form::Runs`), the block hash index's groups
    /// (`Form::Group`) and value bitmaps (`Form::Bits`), keys at random among the rows'. Apart, in CPU ns: the call
    /// (what the run's `O125 class probes` times) a key, warm (calls back to back) and cold (2 MB of other memory read
    /// between two calls, as the class's later steps do), its candidates, and each candidate's check after (the
    /// step's). Run in the profiling profile, pinned to one core.
    #[test]
    #[ignore]
    fn a_classs_probe_at_the_runs_shapes() {
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
        let k = 4usize;
        let other: Vec<u64> = (0..(2 << 20) / 8).map(|i| i as u64).collect();
        let evict = || { let mut s = 0u64; for i in (0..other.len()).step_by(8) { s = s.wrapping_add(other[i]); } std::hint::black_box(s); };
        let timer = { let t0 = std::time::Instant::now(); for _ in 0..100_000 { std::hint::black_box(std::time::Instant::now()); } t0.elapsed().as_nanos() as f64 / 100_000.0 };
        for n in [8_000usize, 30_000] {
            let (flat, keysets) = super::super::block_index_tests::runs_shaped_rows(n);
            for cols in keysets {
                let rel = InRel::from_flat(flat.clone(), n, vec![b'i'; k]);
                let mut x = 0x9E37_79B9_7F4A_7C15u64;
                let probes = (4 * n).min(60_000);
                let keys: Vec<Vector<i64>> = (0..probes).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; let r = (x % n as u64) as usize; cols.iter().map(|&c| flat[r * k + c]).collect() }).collect();
                let ordered = Csr { ordered: Some(true), ..Csr::bare(&cols) };
                let order = ordered.runs(&rel).expect("its order");
                let m = order.served(|c| cols.contains(c));
                let perm: Vec<usize> = order.key_cols()[..m].iter().map(|c| cols.iter().position(|x| x == c).expect("a key column")).collect();
                let (ib, i) = rel.block_index(&cols, true).expect("its block's index");
                let bits = rel.index_by_bitmaps(&cols, &cols);
                let at: Vec<usize> = bits.value_bits.iter().map(|&(a, _)| cols.iter().position(|&c| c == bits.cols[a]).expect("a key column")).collect();
                let new = |form| lab(Data::Rows(&rel.rows), k, cols.clone(), form);
                let forms = [("order (Form::Runs)", new(Form::Runs { order, perm, wave: None, pending: None })), ("block's groups (Form::Group)", new(Form::Group(ib.relation(), i))), ("value bitmaps (Form::Bits)", new(Form::Bits(&bits, at)))];
                for per in [2usize, 4, 6, 64] {
                    let mut found_by = Vec::new();
                    for (name, o) in &forms {
                        let run = |checked: bool, cold: bool| {
                            let (t0, mut cands, mut found, mut alone) = (cpu(), 0u64, 0u64, 0.0);
                            let mut kv = vec![0i64; cols.len() * CHUNK];
                            let mut spans = Vec::new();
                            for call in keys.chunks(per) {
                                for (j, key) in call.iter().enumerate() {
                                    for q in 0..cols.len() {
                                        kv[q * CHUNK + j] = key[q];
                                    }
                                }
                                spans.clear();
                                if cold {
                                    evict();
                                    let t0 = std::time::Instant::now();
                                    o.spans(cols.len(), &kv, call.len(), &mut spans);
                                    alone += t0.elapsed().as_nanos() as f64 - timer;
                                } else {
                                    o.spans(cols.len(), &kv, call.len(), &mut spans);
                                }
                                for &(j, lo, hi) in &spans {
                                    cands += u64::from(hi - lo);
                                    if checked {
                                        for id in lo..hi {
                                            let row = rel.at(id as usize);
                                            found += u64::from(cols.iter().enumerate().all(|(q, &c)| row.at(c) == call[j as usize][q]));
                                        }
                                    }
                                }
                            }
                            (if cold { alone } else { cpu() - t0 }, cands, found)
                        };
                        let ((probed, cands, _), (all, _, found), (cold, _, _)) = (run(false, false), run(true, false), run(false, true));
                        found_by.push(found);
                        println!("{n:>6} rows {cols:?} {per:>2} keys a call {name:<30} call warm {:>5.0} ns a key, cold {:>5.0}   {:>5.2} candidates   check {:>5.1} ns a candidate   in all (warm) {:>6.0} ns a key",
                            probed / probes as f64, cold / probes as f64, cands as f64 / probes as f64, (all - probed) / cands.max(1) as f64, all / probes as f64);
                    }
                    assert!(found_by.windows(2).all(|w| w[0] == w[1]), "{n} {cols:?}: every form finds the same rows: {found_by:?}");
                }
            }
        }
    }
}

/// A spike (`RERAIL_SPIKE_INDEX`): a class's probes by form over the run (calls, keys, spans found, ns), printed every
/// 2^16 calls as `O125 class probes`, the last line the run's.
mod spike_probe {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    const FORMS: [&str; 17] = ["Runs", "All", "Keyed", "Group", "Bits", "Source", "Tested", "Ranged", "Hashed", "ByValue", "HashedRows", "Read", "Places", "Holds", "Own", "Listed", "None"];
    static TOTALS: [[AtomicU64; 4]; 17] = [const { [const { AtomicU64::new(0) }; 4] }; 17];
    static CALLS: AtomicU64 = AtomicU64::new(0);
    pub(super) fn on() -> bool {
        static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
        *ON
    }
    pub(super) fn add(form: &super::Form<'_>, keys: usize, found: usize, ns: u64) {
        use super::Form as F;
        let i = match form { F::Runs { .. } => 0, F::All(..) => 1, F::Keyed(..) => 2, F::Group(..) => 3, F::Bits(..) => 4, F::Source(..) => 5, F::Tested(..) => 6, F::Ranged(..) => 7, F::Hashed(..) => 8, F::ByValue(..) => 9, F::HashedRows(..) => 10, F::Read { .. } => 11, F::Places(..) => 12, F::Holds(..) => 13, F::Own { .. } => 14, F::Listed(..) => 15, F::None => 16 };
        for (t, v) in TOTALS[i].iter().zip([1, keys as u64, found as u64, ns]) {
            t.fetch_add(v, Relaxed);
        }
        if CALLS.fetch_add(1, Relaxed).trailing_zeros() >= 16 {
            let line: Vec<String> = FORMS.iter().zip(&TOTALS).filter(|(_, t)| t[0].load(Relaxed) > 0).map(|(f, t)| format!("{f} {} {} {} {}", t[0].load(Relaxed), t[1].load(Relaxed), t[2].load(Relaxed), t[3].load(Relaxed))).collect();
            eprintln!("O125 class probes (calls keys found ns): {}", line.join(" | "));
        }
    }
}

#[cfg(test)]
pub(super) fn reads_through_source(v: &View) -> bool {
    matches!(Data::of_view(v), Data::View(_))
}

#[cfg(test)]
pub(super) fn grows_a_block(rel: &InRel, chunks: usize) -> bool {
    let ix = rel.index(&[0]);
    let g = Grows::new(rel, &ix);
    (0..chunks).any(|_| g.block(CHUNK).is_some())
}

#[cfg(test)]
pub(super) fn scan_reads_each_binding(v: &View, bindings: &[Vec<u32>]) -> Vec<Vec<i64>> {
    let mut s = Scanned {
        data: Data::of_view(v), cols: vec![0], read: RefCell::new(ViewChunk::new()), lo: 0, hi: 0, ids: None,
        ids_source: false, from: Cell::new(0), to: Cell::new(0), dead: Dead::None, some_dead: false, bind: Vec::new(), bind_of: None, binds: Vec::new(),
        pairs: None,
    };
    bindings
        .iter()
        .map(|ids| {
            s.bind_rows(ids.clone(), true);
            s.to.set(s.total());
            let mut out = vec![0i64; ids.len()];
            s.read_range(0, 0, &mut out);
            out
        })
        .collect()
}
